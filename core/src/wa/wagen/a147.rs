//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x51c010 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51c010(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51C010, 0);
        let mut pc = 0x51C010u32;
        loop {
            match pc {
            0x51C010 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x170)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51C049; continue; }
                pc = 0x51C019;
                continue;
            }
            0x51C019 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x28C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51C049; continue; }
                pc = 0x51C022;
                continue;
            }
            0x51C022 => {
                eax = self.m.r32(ecx.wrapping_add(0x36C));
                eax = self.m.r32(eax.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x51C049; continue; }
                pc = 0x51C033;
                continue;
            }
            0x51C033 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51C04C));
                continue;
            }
            0x51C03A => {
                fl_a = self.m.r32(ecx.wrapping_add(0x44)); fl_b = 0x68;
                if fl_a != fl_b { pc = 0x51C049; continue; }
                pc = 0x51C040;
                continue;
            }
            0x51C040 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x69; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C049);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51C049); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C010, 0x51C049);
                pc = 0x51C049;
                continue;
            }
            0x51C049 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51c060 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51c060(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51C060, 0);
        let mut pc = 0x51C060u32;
        loop {
            match pc {
            0x51C060 => {
                ecx = self.m.r32(eax.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                if fl_a > fl_b { pc = 0x51C239; continue; }
                pc = 0x51C06F;
                continue;
            }
            0x51C06F => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x51C240));
                continue;
            }
            0x51C076 => {
                ecx = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0xB;
                if fl_a > fl_b { pc = 0x51C239; continue; }
                pc = 0x51C085;
                continue;
            }
            0x51C085 => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x51C250));
                continue;
            }
            0x51C08C => {
                eax = 0x234;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C094 => {
                eax = 0x23A;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C09C => {
                eax = 0x20D;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C0A4 => {
                eax = 0x210;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C0AC => {
                eax = 0x213;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C0B4 => {
                eax = 0x216;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C0BC => {
                eax = 0x2AD;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C0C4 => {
                eax = 0x2B0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C0CC => {
                eax = 0x21F;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C0D4 => {
                eax = 0x22E;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C0DC => {
                eax = 0x204;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C0E4 => {
                eax = self.m.r32(eax.wrapping_add(0x60));
                let addo = 0xFFFFFFCE;
                eax = eax.wrapping_add(0xFFFFFFCE);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 6;
                if fl_a > fl_b { pc = 0x51C239; continue; }
                pc = 0x51C0F3;
                continue;
            }
            0x51C0F3 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51C280));
                continue;
            }
            0x51C0FA => {
                eax = 0x240;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C102 => {
                eax = 0x243;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C10A => {
                eax = 0x246;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C112 => {
                eax = 0x249;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C11A => {
                eax = 0x24C;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C122 => {
                ecx = self.m.r32(eax.wrapping_add(0x38));
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x51C195; continue; }
                pc = 0x51C12A;
                continue;
            }
            0x51C12A => {
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x51C239; continue; }
                pc = 0x51C133;
                continue;
            }
            0x51C133 => {
                eax = self.m.r32(eax.wrapping_add(0x60));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                let addo = 0xFFFFFFB6;
                eax = eax.wrapping_add(0xFFFFFFB6);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x63;
                if fl_a > fl_b { pc = 0x51C239; continue; }
                pc = 0x51C147;
                continue;
            }
            0x51C147 => {
                eax = (self.m.r8(eax.wrapping_add(0x51C2C0)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51C29C));
                continue;
            }
            0x51C155 => {
                eax = 0x151;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C15D => {
                eax = 0x14E;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C165 => {
                eax = 0x157;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C16D => {
                eax = 0x15A;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C175 => {
                eax = 0x154;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C17D => {
                eax = 0x163;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C185 => {
                eax = 0x15D;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C18D => {
                eax = 0x160;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C195 => {
                eax = 0x184;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C19D => {
                eax = 0x19C;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C1A5 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                edx = self.m.r32(ecx.wrapping_add(0x36C));
                eax = self.m.r32(edx.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x51C239; continue; }
                pc = 0x51C1BA;
                continue;
            }
            0x51C1BA => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51C324));
                continue;
            }
            0x51C1C1 => {
                eax = 0x199;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C1C9 => {
                eax = 0x166;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C1D1 => {
                eax = 0x207;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C1D9 => {
                eax = 0x16A;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C1E1 => {
                eax = 0x1A2;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C1E9 => {
                eax = 0x219;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C1F1 => {
                eax = 0xF2;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C1F9 => {
                eax = 0x107;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C201 => {
                eax = 0x10A;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C209 => {
                eax = 0x8F;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C211 => {
                eax = 0x148;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C219 => {
                eax = 0x133;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C221 => {
                eax = 0x136;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C229 => {
                eax = 0x18D;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C231 => {
                eax = 0x1D5;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C239 => {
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

    /// WA 0x51c390 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51c390(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51C390, 0);
        let mut pc = 0x51C390u32;
        loop {
            match pc {
            0x51C390 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C3AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51cb60(&mut r) { self.gen_bt.push(0x51C3AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C390, 0x51C3AF);
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = self.m.r32(esp.wrapping_add(8));
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C3CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c3d0(&mut r) { self.gen_bt.push(0x51C3CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C390, 0x51C3CA);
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

    /// WA 0x51c3d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51c3d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51C3D0, 0);
        let mut pc = 0x51C3D0u32;
        loop {
            match pc {
            0x51C3D0 => {
                fl_a = esp; fl_b = 0x444;
                esp = esp.wrapping_sub(0x444);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x454));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x45C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esi = 0;
                fl_a = 0; fl_b = 0;
                eax = esp.wrapping_add(0x18);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C3F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x51C3F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C3F9);
                ecx = self.m.r32(edi.wrapping_add(0x290));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x294));
                if fl_a != fl_b { pc = 0x51C43D; continue; }
                pc = 0x51C40A;
                continue;
            }
            0x51C40A => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x72E4), (0xE));
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x51C420;
                continue;
            }
            0x51C420 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x73B0), (esi));
                let addo = 0x14;
                eax = eax.wrapping_add(0x14);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x118;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51C420; continue; }
                pc = 0x51C434;
                continue;
            }
            0x51C434 => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x739C), (esi));
                pc = 0x51C43D;
                continue;
            }
            0x51C43D => {
                eax = self.m.r32(edi.wrapping_add(0x84));
                ecx = self.m.r32(edi.wrapping_add(0x88));
                edx = self.m.r32(esp.wrapping_add(0x458));
                esi = self.m.r32(edi.wrapping_add(0x94));
                self.m.w32(esp.wrapping_add(0x40), (eax));
                eax = self.m.r32(edi.wrapping_add(0xFC));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(edi.wrapping_add(0x100));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(esp.wrapping_add(0x45C));
                self.m.w32(esp.wrapping_add(0x44), (ecx));
                ecx = self.m.r32(edi.wrapping_add(0x2E0));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = self.m.r32(edi.wrapping_add(0x36C));
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x30));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                edx = self.m.r32(edi.wrapping_add(0x2E4));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                self.m.w32(esp.wrapping_add(0x30), (edx));
                self.m.w32(esp.wrapping_add(0x34), (0));
                if fl_a > fl_b { pc = 0x51C597; continue; }
                pc = 0x51C4B2;
                continue;
            }
            0x51C4B2 => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x51C9FC));
                continue;
            }
            0x51C4B9 => {
                eax = self.m.r32(eax.wrapping_add(0x38));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x51C597; continue; }
                pc = 0x51C4C8;
                continue;
            }
            0x51C4C8 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51CA0C));
                continue;
            }
            0x51C4CF => {
                eax = ebx.wrapping_add(ebx.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                ecx = ebp.wrapping_add(ebp.wrapping_mul(2));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                pc = 0x51C597;
                continue;
            }
            0x51C4EF => {
                ecx = self.m.r32(edi.wrapping_add(0x248));
                eax = ebx;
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
                self.m.w32(esp.wrapping_add(0x24), (edx));
                eax = ebp;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x51C597;
                continue;
            }
            0x51C527 => {
                ecx = ebx.wrapping_add(ebx.wrapping_mul(4));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                edx = ebp.wrapping_add(ebp.wrapping_mul(4));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (edx));
                pc = 0x51C597;
                continue;
            }
            0x51C540 => {
                ecx = self.m.r32(edi.wrapping_add(0x248));
                eax = ebx;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ebp;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x44)); fl_b = 0x79;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                if fl_a != fl_b { pc = 0x51C597; continue; }
                pc = 0x51C57C;
                continue;
            }
            0x51C57C => {
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x51C597;
                continue;
            }
            0x51C584 => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x51C597; continue; }
                pc = 0x51C58F;
                continue;
            }
            0x51C58F => {
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x28), (ebp));
                pc = 0x51C597;
                continue;
            }
            0x51C597 => {
                eax = self.m.r32(edi.wrapping_add(0x2C0));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(0);
                if fl_a == fl_b { pc = 0x51C5B1; continue; }
                pc = 0x51C5A2;
                continue;
            }
            0x51C5A2 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x51C5B9; continue; }
                pc = 0x51C5A7;
                continue;
            }
            0x51C5A7 => {
                self.m.w32(esp.wrapping_add(0x38), (0x3C));
                pc = 0x51C5B9;
                continue;
            }
            0x51C5B1 => {
                self.m.w32(esp.wrapping_add(0x38), (0x1E));
                pc = 0x51C5B9;
                continue;
            }
            0x51C5B9 => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9D0)) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                eax = ecx.wrapping_add(5);
                if fl_a == fl_b { pc = 0x51C5DB; continue; }
                pc = 0x51C5CC;
                continue;
            }
            0x51C5CC => {
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((0x1B) & 0xFF);
                eax = ecx.wrapping_add(0xA);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x51C5DB; continue; }
                pc = 0x51C5D8;
                continue;
            }
            0x51C5D8 => {
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                pc = 0x51C5DB;
                continue;
            }
            0x51C5DB => {
                edx = self.m.r32(edi.wrapping_add(0x2BC));
                esi = edx;
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = esi; fl_b = eax;
                if fl_a >= fl_b { pc = 0x51C5F8; continue; }
                pc = 0x51C5EB;
                continue;
            }
            0x51C5EB => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_mul(0x3E8);
                self.m.w32(esp.wrapping_add(0x3C), (edx));
                pc = 0x51C5F8;
                continue;
            }
            0x51C5F8 => {
                eax = self.m.r32(edi.wrapping_add(0x170));
                fl_a = eax; fl_b = 0x22;
                if fl_a == fl_b { pc = 0x51C608; continue; }
                pc = 0x51C603;
                continue;
            }
            0x51C603 => {
                fl_a = eax; fl_b = 0x24;
                if fl_a != fl_b { pc = 0x51C61D; continue; }
                pc = 0x51C608;
                continue;
            }
            0x51C608 => {
                fl_a = self.m.r32(edi.wrapping_add(0x2EC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51C61D; continue; }
                pc = 0x51C611;
                continue;
            }
            0x51C611 => {
                ecx = self.m.r32(edi.wrapping_add(0x288));
                self.m.w32(edi.wrapping_add(0x284), (ecx));
                pc = 0x51C61D;
                continue;
            }
            0x51C61D => {
                ecx = self.m.r32(edi.wrapping_add(0xFC));
                edx = self.m.r32(edi.wrapping_add(0x284));
                self.m.w32(esp.wrapping_add(0x64), (eax));
                eax = self.m.r32(edi.wrapping_add(0x288));
                self.m.w32(esp.wrapping_add(0x54), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x2CC)); fl_b = eax;
                self.m.w32(esp.wrapping_add(0x48), (ecx));
                ecx = self.m.r32(edi.wrapping_add(0x100));
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                self.m.w32(esp.wrapping_add(0x4C), (ecx));
                ecx = self.m.r32(edi.wrapping_add(0x290));
                self.m.w32(esp.wrapping_add(0x50), (edx));
                edx = self.m.r32(edi.wrapping_add(0x294));
                self.m.w32(esp.wrapping_add(0x58), (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x5C), (edx));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x64), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C677);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51C677); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C677);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51C691; continue; }
                pc = 0x51C67B;
                continue;
            }
            0x51C67B => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x48);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x49; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C691);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51C691); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C691);
                pc = 0x51C691;
                continue;
            }
            0x51C691 => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = (self.m.r8(edx.wrapping_add(0x7E3F)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x170));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C6A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565960(&mut r) { self.gen_bt.push(0x51C6A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C6A7);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x51C6DA; continue; }
                pc = 0x51C6AB;
                continue;
            }
            0x51C6AB => {
                eax = self.m.r32(edi.wrapping_add(0xFC));
                ecx = self.m.r32(edi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x550)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x550), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x550)); fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x550);
                pc = 0x51C6DA;
                continue;
            }
            0x51C6DA => {
                eax = self.m.r32(edi.wrapping_add(0x170));
                let addo = 0xFFFFFFC2;
                eax = eax.wrapping_add(0xFFFFFFC2);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 8;
                if fl_a > fl_b { pc = 0x51C71A; continue; }
                pc = 0x51C6E8;
                continue;
            }
            0x51C6E8 => {
                eax = self.m.r32(edi.wrapping_add(0xFC));
                ecx = self.m.r32(edi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x554)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x554), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x554)); fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x554);
                pc = 0x51C71A;
                continue;
            }
            0x51C71A => {
                eax = self.m.r32(edi.wrapping_add(0x170));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C725);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5658c0(&mut r) { self.gen_bt.push(0x51C725); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C725);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51C75B; continue; }
                pc = 0x51C729;
                continue;
            }
            0x51C729 => {
                eax = self.m.r32(edi.wrapping_add(0xFC));
                ecx = self.m.r32(edi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x558)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x558), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x558)); fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x558);
                pc = 0x51C75B;
                continue;
            }
            0x51C75B => {
                eax = self.m.r32(edi.wrapping_add(0x170));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C766);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565920(&mut r) { self.gen_bt.push(0x51C766); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C766);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51C79C; continue; }
                pc = 0x51C76A;
                continue;
            }
            0x51C76A => {
                eax = self.m.r32(edi.wrapping_add(0xFC));
                ecx = self.m.r32(edi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x55C)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x55C), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x55C)); fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x55C);
                pc = 0x51C79C;
                continue;
            }
            0x51C79C => {
                eax = self.m.r32(edi.wrapping_add(0x36C));
                ecx = self.m.r32(eax.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                if fl_a > fl_b { pc = 0x51C885; continue; }
                pc = 0x51C7B1;
                continue;
            }
            0x51C7B1 => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x51CA1C));
                continue;
            }
            0x51C7B8 => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xB;
                if fl_a > fl_b { pc = 0x51C885; continue; }
                pc = 0x51C7C7;
                continue;
            }
            0x51C7C7 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51CA2C));
                continue;
            }
            0x51C7CE => {
                fl_a = self.m.r32(edi.wrapping_add(0x3B0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51C7E6; continue; }
                pc = 0x51C7D7;
                continue;
            }
            0x51C7D7 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1004E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51C7E1;
                continue;
            }
            0x51C7E1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C7E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5150d0(&mut r) { self.gen_bt.push(0x51C7E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C7E6);
                pc = 0x51C7E6;
                continue;
            }
            0x51C7E6 => {
                self.m.w32(esp.wrapping_add(0x10), (0x73));
                pc = 0x51C7EE;
                continue;
            }
            0x51C7EE => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x528));
                ebp = self.m.r32(ecx.wrapping_add(0x22C));
                ecx = self.m.r32(eax.wrapping_add(0x45F0));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45F0), (ecx));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(edx.wrapping_add(0x45F0), (eax));
                esi = self.m.r32(edi.wrapping_add(0x1A8));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) <= 0) as u32) & 0xFF);
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                { let v = 0x1999; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 0x18000;
                eax = eax.wrapping_sub(0x18000);
                eax = eax.wrapping_mul(esi);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                { let v = 0xA0000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edx & 0x40000;
                fl_a = edx; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x18));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = edx; fl_b = addo;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = 0x18000;
                ecx = ecx.wrapping_sub(0x18000);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x54));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x5C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x80000;
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C885);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x51C885); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C885);
                pc = 0x51C885;
                continue;
            }
            0x51C885 => {
                eax = self.m.r32(edi.wrapping_add(0x36C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C895);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51ee60(&mut r) { self.gen_bt.push(0x51C895); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C895);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x444;
                esp = esp.wrapping_add(0x444);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51C8A2 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3B0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51C7E6; continue; }
                pc = 0x51C8AF;
                continue;
            }
            0x51C8AF => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1004F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51C7E1;
                continue;
            }
            0x51C8BE => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C8CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x51C8CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C8CE);
                self.m.w32(esp.wrapping_add(0x10), (0x75));
                pc = 0x51C7EE;
                continue;
            }
            0x51C8DB => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x52; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C8EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x51C8EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C8EB);
                pc = 0x51C7E6;
                continue;
            }
            0x51C8F0 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51C8F4;
                continue;
            }
            0x51C8F4 => {
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C900);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x51C900); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C900);
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C907);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515180(&mut r) { self.gen_bt.push(0x51C907); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C907);
                pc = 0x51C885;
                continue;
            }
            0x51C90C => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x49; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51C8F4;
                continue;
            }
            0x51C912 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51C8F4;
                continue;
            }
            0x51C918 => {
                fl_a = self.m.r32(edi.wrapping_add(0x2CC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51C92E; continue; }
                pc = 0x51C921;
                continue;
            }
            0x51C921 => {
                fl_a = self.m.r32(edi.wrapping_add(0x2C8)); fl_b = 1;
                if fl_a != fl_b { pc = 0x51C885; continue; }
                pc = 0x51C92E;
                continue;
            }
            0x51C92E => {
                ecx = self.m.r32(edi.wrapping_add(0xFC));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xF0);
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7768));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C953);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x51C953); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C953);
                pc = 0x51C885;
                continue;
            }
            0x51C958 => {
                ecx = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x51C885; continue; }
                pc = 0x51C967;
                continue;
            }
            0x51C967 => {
                ecx = (self.m.r8(ecx.wrapping_add(0x51CA74)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x51CA5C));
                continue;
            }
            0x51C975 => {
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C987);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x51C987); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C987);
                pc = 0x51C885;
                continue;
            }
            0x51C98C => {
                eax = self.m.r32(eax.wrapping_add(0x40));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C99E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x51C99E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C99E);
                pc = 0x51C885;
                continue;
            }
            0x51C9A3 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C9B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x51C9B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C9B3);
                pc = 0x51C885;
                continue;
            }
            0x51C9B8 => {
                fl_a = self.m.r32(edi.wrapping_add(0x208)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51C885; continue; }
                pc = 0x51C9C5;
                continue;
            }
            0x51C9C5 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x43; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C9D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x51C9D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C9D5);
                pc = 0x51C885;
                continue;
            }
            0x51C9DA => {
                fl_a = self.m.r32(edi.wrapping_add(0x3B0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51C885; continue; }
                pc = 0x51C9E7;
                continue;
            }
            0x51C9E7 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10035; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51C9F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5150d0(&mut r) { self.gen_bt.push(0x51C9F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51C3D0, 0x51C9F6);
                pc = 0x51C885;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51ca90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51ca90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51CA90, 0);
        let mut pc = 0x51CA90u32;
        loop {
            match pc {
            0x51CA90 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                fl_a = self.m.r32(ebx.wrapping_add(0x1A8)); fl_b = 0;
                eax = self.m.r32(ebx.wrapping_add(0x270));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51CAAF; continue; }
                pc = 0x51CAA6;
                continue;
            }
            0x51CAA6 => {
                ecx = 0x20000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = ecx;
                pc = 0x51CAAF;
                continue;
            }
            0x51CAAF => {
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
                edx = ecx;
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
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                self.m.w32(edx, (esi));
                edx = ecx;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                edi = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                let addo = 0x100;
                ecx = ecx.wrapping_add(0x100);
                fl_a = ecx; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx, (eax));
                ecx = self.m.r32(ebx.wrapping_add(0x84));
                edx = esi.wrapping_mul(8);
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                edx = ecx.wrapping_add(edx.wrapping_mul(2));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ecx, (edx));
                edx = eax.wrapping_mul(8);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(ebx.wrapping_add(0x88));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = eax.wrapping_add(edx.wrapping_mul(2));
                edx = self.m.r32(esp.wrapping_add(0x14));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edx, (ecx));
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

    /// WA 0x51cb60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51cb60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51CB60, 0);
        let mut pc = 0x51CB60u32;
        loop {
            match pc {
            0x51CB60 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(esi.wrapping_add(0x88));
                ebx = self.m.r32(esi.wrapping_add(0x36C));
                self.m.w32(edx, (ecx));
                edx = self.m.r32(ebx.wrapping_add(0x30));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0x84));
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 3;
                self.m.w32(edi, (eax));
                if fl_a > fl_b { pc = 0x51CE85; continue; }
                pc = 0x51CB96;
                continue;
            }
            0x51CB96 => {
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x51CE90));
                continue;
            }
            0x51CB9D => {
                fl_a = self.m.r32(esi.wrapping_add(0x1A8)); fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x24C));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51CBBB; continue; }
                pc = 0x51CBB0;
                continue;
            }
            0x51CBB0 => {
                ecx = 0x20000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                pc = 0x51CBBB;
                continue;
            }
            0x51CBBB => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51CBF8; continue; }
                pc = 0x51CBC2;
                continue;
            }
            0x51CBC2 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51CBCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507ce0(&mut r) { self.gen_bt.push(0x51CBCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51CB60, 0x51CBCA);
                ebx = self.m.r32(esi.wrapping_add(0x36C));
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                fl_a = self.m.r32(ebx.wrapping_add(0x38)); fl_b = 2;
                if fl_a != fl_b { pc = 0x51CBF8; continue; }
                pc = 0x51CBDB;
                continue;
            }
            0x51CBDB => {
                ecx = self.m.r32(ebx.wrapping_add(0x44));
                ecx = ecx.wrapping_mul(eax);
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
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = addo;
                pc = 0x51CBF8;
                continue;
            }
            0x51CBF8 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51CC0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575640(&mut r) { self.gen_bt.push(0x51CC0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51CB60, 0x51CC0A);
                self.m.w32(ebp, (eax));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51CC16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575670(&mut r) { self.gen_bt.push(0x51CC16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51CB60, 0x51CC16);
                ecx = self.m.r32(esp.wrapping_add(0x20));
                ebx = self.m.r32(ebx.wrapping_add(0x34));
                self.m.w32(ecx, (eax));
                eax = ebx.wrapping_sub(3);
                fl_a = eax; fl_b = 9;
                if fl_a > fl_b { pc = 0x51CE85; continue; }
                pc = 0x51CC2B;
                continue;
            }
            0x51CC2B => {
                edx = (self.m.r8(eax.wrapping_add(0x51CEB4)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x51CEA0));
                continue;
            }
            0x51CC39 => {
                ebp = self.m.r32(ebp);
                ecx = self.m.r32(ecx);
                eax = ebp.wrapping_add(ebp.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(edi).wrapping_add(eax)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(eax).wrapping_add(ecx)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51CC59 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x21;
                if fl_a == fl_b { pc = 0x51CE85; continue; }
                pc = 0x51CC6C;
                continue;
            }
            0x51CC6C => {
                ebp = self.m.r32(ebp);
                ecx = self.m.r32(ecx);
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = ebp.wrapping_mul(8);
                fl_a = edx; fl_b = ebp;
                edx = edx.wrapping_sub(ebp);
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(edi).wrapping_add(edx)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                edx = ecx.wrapping_mul(8);
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(eax).wrapping_add(edx)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51CC97 => {
                eax = self.m.r32(esi.wrapping_add(0x1A8));
                eax = eax.wrapping_mul(0x30000);
                let addo = eax;
                { let v = (self.m.r32(edi).wrapping_add(eax)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x51CCB4;
                continue;
            }
            0x51CCB0 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x51CCB4;
                continue;
            }
            0x51CCB4 => {
                ecx = self.m.r32(ecx);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(ebx);
                eax = self.m.r32(edx.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x18));
                let addo = self.m.r32(edx);
                ecx = ecx.wrapping_add(self.m.r32(edx));
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(eax);
                edx = self.m.r32(eax.wrapping_add(0x28));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp);
                ecx = ecx.wrapping_mul(ebx);
                let addo = self.m.r32(edi);
                ecx = ecx.wrapping_add(self.m.r32(edi));
                fl_a = ecx; fl_b = addo;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51CCE4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51CCE4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51CB60, 0x51CCE4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51CCF0; continue; }
                pc = 0x51CCE8;
                continue;
            }
            0x51CCE8 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51CCB0; continue; }
                pc = 0x51CCF0;
                continue;
            }
            0x51CCF0 => {
                eax = self.m.r32(ebp);
                ecx = self.m.r32(esp.wrapping_add(0x20));
                eax = eax.wrapping_mul(ebx);
                edx = self.m.r32(ecx);
                let addo = eax;
                { let v = (self.m.r32(edi).wrapping_add(eax)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                edx = edx.wrapping_mul(ebx);
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = edx;
                { let v = (self.m.r32(eax).wrapping_add(edx)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51CD0F => {
                fl_a = self.m.r32(esi.wrapping_add(0x1A8)); fl_b = 0;
                eax = 0xCCCC;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51CD22; continue; }
                pc = 0x51CD1D;
                continue;
            }
            0x51CD1D => {
                eax = 0x13334;
                pc = 0x51CD22;
                continue;
            }
            0x51CD22 => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                esi = eax;
                fl_c = (((esi as i32) >> (1 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (1 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51CD30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575640(&mut r) { self.gen_bt.push(0x51CD30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51CB60, 0x51CD30);
                self.m.w32(ebp, (eax));
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51CD3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575670(&mut r) { self.gen_bt.push(0x51CD3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51CB60, 0x51CD3A);
                ecx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(ecx, (eax));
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51CD48 => {
                edx = self.m.r32(esi.wrapping_add(0x2E8));
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(ebp, (edx));
                self.m.w32(eax, (0));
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51CD66 => {
                ebx = self.m.r32(ebx.wrapping_add(0x34));
                edx = ebx.wrapping_sub(1);
                fl_a = edx; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x51CE85; continue; }
                pc = 0x51CD75;
                continue;
            }
            0x51CD75 => {
                edx = (self.m.r8(edx.wrapping_add(0x51CED0)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x51CEC0));
                continue;
            }
            0x51CD83 => {
                esi = self.m.r32(esi.wrapping_add(0x1A8));
                edx = esi;
                fl_c = ((edx as u64) >> (32 - 18)) as u32 & 1;
                edx = edx.wrapping_shl(0x12 & 31);
                fl_a = edx; fl_b = 0;
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = 0xFFFD0000;
                ecx = ecx.wrapping_add(0xFFFD0000);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax, (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_c = ((esi as u64) >> (32 - 16)) as u32 & 1;
                esi = esi.wrapping_shl(0x10 & 31);
                fl_a = esi; fl_b = 0;
                self.m.w32(edi, (edx));
                self.m.w32(ebp, (esi));
                self.m.w32(ecx, (0));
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51CDB6 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1A8)); fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x24C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51CD22; continue; }
                pc = 0x51CDC9;
                continue;
            }
            0x51CDC9 => {
                edx = 0x20000;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = edx;
                pc = 0x51CD22;
                continue;
            }
            0x51CDD7 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(edx, (0));
                self.m.w32(ebp, (0));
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51CDF0 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x38;
                eax = self.m.r32(esi.wrapping_add(0x24C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51CE55; continue; }
                pc = 0x51CE05;
                continue;
            }
            0x51CE05 => {
                ecx = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x10000);
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                edi = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4000);
                edi = edi & 0xFFFFFF00;
                fl_a = edi; fl_b = 0;
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51CE2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575640(&mut r) { self.gen_bt.push(0x51CE2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51CB60, 0x51CE2C);
                self.m.w32(ebp, (eax));
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51CE36);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575670(&mut r) { self.gen_bt.push(0x51CE36); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51CB60, 0x51CE36);
                fl_a = self.m.r32(esi.wrapping_add(0x1A8)); fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(ecx, (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51CE85; continue; }
                pc = 0x51CE45;
                continue;
            }
            0x51CE45 => {
                edx = self.m.r32(ebp);
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                self.m.w32(ebp, (edx));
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51CE55 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1A8)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51CE67; continue; }
                pc = 0x51CE5E;
                continue;
            }
            0x51CE5E => {
                ecx = 0x20000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = ecx;
                pc = 0x51CE67;
                continue;
            }
            0x51CE67 => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                esi = eax;
                fl_c = (((esi as i32) >> (1 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (1 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51CE75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575640(&mut r) { self.gen_bt.push(0x51CE75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51CB60, 0x51CE75);
                self.m.w32(ebp, (eax));
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51CE7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575670(&mut r) { self.gen_bt.push(0x51CE7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51CB60, 0x51CE7F);
                edx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(edx, (eax));
                pc = 0x51CE85;
                continue;
            }
            0x51CE85 => {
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51cef0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51cef0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51CEF0, 0);
        let mut pc = 0x51CEF0u32;
        loop {
            match pc {
            0x51CEF0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                fl_c = (((eax as i32) >> (4 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (4 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                eax = eax & 0xFFF;
                fl_a = eax; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) <= 0 { pc = 0x51CFB6; continue; }
                pc = 0x51CF15;
                continue;
            }
            0x51CF15 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x51CF20;
                continue;
            }
            0x51CF20 => {
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (4 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (4 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x30));
                fl_c = (((ecx as i32) >> (4 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (4 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x14));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = ecx; fl_b = addo;
                { let v = 0x26B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x8000);
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x30));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esp.wrapping_add(0x28));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x8000);
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = edx & 0xFFFF0000;
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x524));
                eax = esi.wrapping_add(0xC0001);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51CF9F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x51CF9F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51CEF0, 0x51CF9F);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 0x10CCC;
                ebx = ebx.wrapping_add(0x10CCC);
                fl_a = ebx; fl_b = addo;
                let addo = 0x10000;
                ebp = ebp.wrapping_add(0x10000);
                fl_a = ebp; fl_b = addo;
                fl_a = esi; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51CF20; continue; }
                pc = 0x51CFB6;
                continue;
            }
            0x51CFB6 => {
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
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51cfc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51cfc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51CFC0, 0);
        let mut pc = 0x51CFC0u32;
        loop {
            match pc {
            0x51CFC0 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51CFDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51CFDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51CFC0, 0x51CFDD);
                fl_a = self.m.r32(esi.wrapping_add(0x268)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51D0F2; continue; }
                pc = 0x51CFEA;
                continue;
            }
            0x51CFEA => {
                ebp = self.m.r32(esi.wrapping_add(0x170));
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x51D0F2; continue; }
                pc = 0x51CFF8;
                continue;
            }
            0x51CFF8 => {
                edi = self.m.r32(esi.wrapping_add(0x24C));
                ebx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = ebx; fl_b = edi;
                if fl_a == fl_b { pc = 0x51D05F; continue; }
                pc = 0x51D006;
                continue;
            }
            0x51D006 => {
                eax = self.m.r32(esi.wrapping_add(0x36C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51D012);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c060(&mut r) { self.gen_bt.push(0x51D012); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51CFC0, 0x51D012);
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = eax;
                if fl_a != fl_b { pc = 0x51D05F; continue; }
                pc = 0x51D018;
                continue;
            }
            0x51D018 => {
                eax = ebx;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x16C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51D048; continue; }
                pc = 0x51D028;
                continue;
            }
            0x51D028 => {
                eax = 0x4CCC;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0xB333;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                pc = 0x51D048;
                continue;
            }
            0x51D048 => {
                fl_a = ebp; fl_b = 0x12;
                self.m.w32(esp.wrapping_add(0xC), (edi));
                if fl_a == fl_b { pc = 0x51D05F; continue; }
                pc = 0x51D051;
                continue;
            }
            0x51D051 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51D05F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51D05F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51CFC0, 0x51D05F);
                pc = 0x51D05F;
                continue;
            }
            0x51D05F => {
                ecx = self.m.r32(esi.wrapping_add(0x26C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x51D073; continue; }
                pc = 0x51D069;
                continue;
            }
            0x51D069 => {
                self.m.w32(esi.wrapping_add(0x3D0), (0x10000));
                pc = 0x51D073;
                continue;
            }
            0x51D073 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0x338)) as u32)) & 0xFF);
                edx = self.m.r32(esi.wrapping_add(0x1A8));
                self.m.w8(esi.wrapping_add(0x3E0), ((eax & 0xFF)) as u8);
                self.m.w32(esi.wrapping_add(0x3DC), (edx));
                eax = 0xCCCC;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esi.wrapping_add(0x270));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x3D4), (ecx));
                ecx = eax;
                eax = 0x3333;
                edx = 0x10000;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0xCCCC;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x26C), (ecx));
                ecx = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0x3333;
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x24C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x3D8), (edi));
                self.m.w32(esi.wrapping_add(0x270), (ecx));
                pc = 0x51D0F2;
                continue;
            }
            0x51D0F2 => {
                edi = self.m.r32(esp);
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

    /// WA 0x51d100 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51d100(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51D100, 0);
        let mut pc = 0x51D100u32;
        loop {
            match pc {
            0x51D100 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(esi.wrapping_add(0x28C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51D631; continue; }
                pc = 0x51D10E;
                continue;
            }
            0x51D10E => {
                fl_a = self.m.r32(esi.wrapping_add(0x170)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51D631; continue; }
                pc = 0x51D11B;
                continue;
            }
            0x51D11B => {
                ecx = self.m.r32(esi.wrapping_add(0x36C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x51D631; continue; }
                pc = 0x51D129;
                continue;
            }
            0x51D129 => {
                edx = (edx & !0xFF) | (((self.m.r8(esi.wrapping_add(0x338)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != 0 { pc = 0x51D143; continue; }
                pc = 0x51D135;
                continue;
            }
            0x51D135 => {
                ebx = self.m.r32(esi.wrapping_add(0x1D8));
                edi = self.m.r32(esi.wrapping_add(0x1D4));
                pc = 0x51D14F;
                continue;
            }
            0x51D143 => {
                ebx = self.m.r32(esi.wrapping_add(0x1D4));
                edi = self.m.r32(esi.wrapping_add(0x1D8));
                pc = 0x51D14F;
                continue;
            }
            0x51D14F => {
                eax = self.m.r32(ecx.wrapping_add(0x30));
                fl_a = eax; fl_b = 4;
                self.m.w32(esp.wrapping_add(8), (edi));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x51D548; continue; }
                pc = 0x51D160;
                continue;
            }
            0x51D160 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51D634));
                continue;
            }
            0x51D167 => {
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51D19F; continue; }
                pc = 0x51D18E;
                continue;
            }
            0x51D18E => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x67;
                if fl_a == fl_b { pc = 0x51D19F; continue; }
                pc = 0x51D194;
                continue;
            }
            0x51D194 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51D19F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51D19F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51D100, 0x51D19F);
                pc = 0x51D19F;
                continue;
            }
            0x51D19F => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x51D1AD; continue; }
                pc = 0x51D1A3;
                continue;
            }
            0x51D1A3 => {
                let addo = 0xFFFFFE00;
                { let v = (self.m.r32(esi.wrapping_add(0x24C)).wrapping_add(0xFFFFFE00)); self.m.w32(esi.wrapping_add(0x24C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24C)); fl_b = addo;
                pc = 0x51D1AD;
                continue;
            }
            0x51D1AD => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x51D1BB; continue; }
                pc = 0x51D1B1;
                continue;
            }
            0x51D1B1 => {
                let addo = 0x200;
                { let v = (self.m.r32(esi.wrapping_add(0x24C)).wrapping_add(0x200)); self.m.w32(esi.wrapping_add(0x24C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24C)); fl_b = addo;
                pc = 0x51D1BB;
                continue;
            }
            0x51D1BB => {
                eax = self.m.r32(esi.wrapping_add(0x36C));
                fl_a = self.m.r32(eax.wrapping_add(0x34)); fl_b = 0xA;
                if fl_a != fl_b { pc = 0x51D548; continue; }
                pc = 0x51D1CB;
                continue;
            }
            0x51D1CB => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                fl_a = eax; fl_b = 0x4000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51D1E2; continue; }
                pc = 0x51D1D8;
                continue;
            }
            0x51D1D8 => {
                eax = 0x4000;
                pc = 0x51D542;
                continue;
            }
            0x51D1E2 => {
                fl_a = eax; fl_b = 0xC000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51D542; continue; }
                pc = 0x51D1ED;
                continue;
            }
            0x51D1ED => {
                eax = 0xC000;
                pc = 0x51D542;
                continue;
            }
            0x51D1F7 => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x67;
                if fl_a == fl_b { pc = 0x51D62E; continue; }
                pc = 0x51D201;
                continue;
            }
            0x51D201 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51D20C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51D20C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51D100, 0x51D20C);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51D211 => {
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x51D223; continue; }
                pc = 0x51D215;
                continue;
            }
            0x51D215 => {
                edi = esi.wrapping_add(0x1B8);
                ebp = esi.wrapping_add(0x1B4);
                pc = 0x51D22F;
                continue;
            }
            0x51D223 => {
                edi = esi.wrapping_add(0x1B4);
                ebp = esi.wrapping_add(0x1B8);
                pc = 0x51D22F;
                continue;
            }
            0x51D22F => {
                eax = self.m.r32(ecx.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x51D548; continue; }
                pc = 0x51D23E;
                continue;
            }
            0x51D23E => {
                ecx = (self.m.r8(eax.wrapping_add(0x51D65C)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x51D648));
                continue;
            }
            0x51D24C => {
                edx = self.m.r32(esi.wrapping_add(0xFC));
                eax = self.m.r32(esi.wrapping_add(0x100));
                edx = edx.wrapping_mul(0x51C);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x9C);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51D284; continue; }
                pc = 0x51D273;
                continue;
            }
            0x51D273 => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x67;
                if fl_a == fl_b { pc = 0x51D284; continue; }
                pc = 0x51D279;
                continue;
            }
            0x51D279 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51D284);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51D284); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51D100, 0x51D284);
                pc = 0x51D284;
                continue;
            }
            0x51D284 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x51D29F; continue; }
                pc = 0x51D288;
                continue;
            }
            0x51D288 => {
                fl_a = self.m.r32(edi); fl_b = 0;
                if fl_a != fl_b { pc = 0x51D29F; continue; }
                pc = 0x51D28D;
                continue;
            }
            0x51D28D => {
                self.m.w32(edi, (0x10));
                let addo = 0xFFFFC000;
                { let v = (self.m.r32(esi.wrapping_add(0x24C)).wrapping_add(0xFFFFC000)); self.m.w32(esi.wrapping_add(0x24C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24C)); fl_b = addo;
                pc = 0x51D2BD;
                continue;
            }
            0x51D29F => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51D2BD; continue; }
                pc = 0x51D2A6;
                continue;
            }
            0x51D2A6 => {
                fl_a = self.m.r32(ebp); fl_b = 0;
                if fl_a != fl_b { pc = 0x51D2BD; continue; }
                pc = 0x51D2AC;
                continue;
            }
            0x51D2AC => {
                self.m.w32(ebp, (0x10));
                let addo = 0x4000;
                { let v = (self.m.r32(esi.wrapping_add(0x24C)).wrapping_add(0x4000)); self.m.w32(esi.wrapping_add(0x24C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24C)); fl_b = addo;
                pc = 0x51D2BD;
                continue;
            }
            0x51D2BD => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                eax = eax.wrapping_mul(4).wrapping_add(0x8000);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                pc = 0x51D542;
                continue;
            }
            0x51D2DE => {
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                edx = self.m.r32(esi.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51D316; continue; }
                pc = 0x51D305;
                continue;
            }
            0x51D305 => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x67;
                if fl_a == fl_b { pc = 0x51D316; continue; }
                pc = 0x51D30B;
                continue;
            }
            0x51D30B => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51D316);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51D316); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51D100, 0x51D316);
                pc = 0x51D316;
                continue;
            }
            0x51D316 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x38;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51D395; continue; }
                pc = 0x51D325;
                continue;
            }
            0x51D325 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x51D340; continue; }
                pc = 0x51D329;
                continue;
            }
            0x51D329 => {
                fl_a = self.m.r32(edi); fl_b = 0;
                if fl_a != fl_b { pc = 0x51D340; continue; }
                pc = 0x51D32E;
                continue;
            }
            0x51D32E => {
                self.m.w32(edi, (0x10));
                let addo = 0xFFFFE000;
                { let v = (self.m.r32(esi.wrapping_add(0x24C)).wrapping_add(0xFFFFE000)); self.m.w32(esi.wrapping_add(0x24C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24C)); fl_b = addo;
                pc = 0x51D35E;
                continue;
            }
            0x51D340 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51D35E; continue; }
                pc = 0x51D347;
                continue;
            }
            0x51D347 => {
                fl_a = self.m.r32(ebp); fl_b = 0;
                if fl_a != fl_b { pc = 0x51D35E; continue; }
                pc = 0x51D34D;
                continue;
            }
            0x51D34D => {
                self.m.w32(ebp, (0x10));
                let addo = 0x2000;
                { let v = (self.m.r32(esi.wrapping_add(0x24C)).wrapping_add(0x2000)); self.m.w32(esi.wrapping_add(0x24C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24C)); fl_b = addo;
                pc = 0x51D35E;
                continue;
            }
            0x51D35E => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                eax = eax.wrapping_mul(8).wrapping_add(0x8000);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = eax.wrapping_sub(3);
                fl_a = ecx; fl_b = 2;
                if fl_a <= fl_b { pc = 0x51D384; continue; }
                pc = 0x51D376;
                continue;
            }
            0x51D376 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 3;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(3);
                eax = edx;
                pc = 0x51D384;
                continue;
            }
            0x51D384 => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                pc = 0x51D542;
                continue;
            }
            0x51D395 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x51D3B0; continue; }
                pc = 0x51D399;
                continue;
            }
            0x51D399 => {
                fl_a = self.m.r32(edi); fl_b = 0;
                if fl_a != fl_b { pc = 0x51D3B0; continue; }
                pc = 0x51D39E;
                continue;
            }
            0x51D39E => {
                self.m.w32(edi, (0x10));
                let addo = 0xFFFFD556;
                { let v = (self.m.r32(esi.wrapping_add(0x24C)).wrapping_add(0xFFFFD556)); self.m.w32(esi.wrapping_add(0x24C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24C)); fl_b = addo;
                pc = 0x51D3CE;
                continue;
            }
            0x51D3B0 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51D3CE; continue; }
                pc = 0x51D3B7;
                continue;
            }
            0x51D3B7 => {
                fl_a = self.m.r32(ebp); fl_b = 0;
                if fl_a != fl_b { pc = 0x51D3CE; continue; }
                pc = 0x51D3BD;
                continue;
            }
            0x51D3BD => {
                self.m.w32(ebp, (0x10));
                let addo = 0x3333;
                { let v = (self.m.r32(esi.wrapping_add(0x24C)).wrapping_add(0x3333)); self.m.w32(esi.wrapping_add(0x24C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24C)); fl_b = addo;
                pc = 0x51D3CE;
                continue;
            }
            0x51D3CE => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x8000);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = eax.wrapping_sub(2);
                fl_a = ecx; fl_b = 2;
                if fl_a <= fl_b { pc = 0x51D3F7; continue; }
                pc = 0x51D3E9;
                continue;
            }
            0x51D3E9 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 2;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(2);
                eax = edx;
                pc = 0x51D3F7;
                continue;
            }
            0x51D3F7 => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = 0x2AAAAAAB;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                pc = 0x51D542;
                continue;
            }
            0x51D40F => {
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                edx = self.m.r32(esi.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51D447; continue; }
                pc = 0x51D436;
                continue;
            }
            0x51D436 => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x67;
                if fl_a == fl_b { pc = 0x51D447; continue; }
                pc = 0x51D43C;
                continue;
            }
            0x51D43C => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51D447);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51D447); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51D100, 0x51D447);
                pc = 0x51D447;
                continue;
            }
            0x51D447 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x51D455; continue; }
                pc = 0x51D44B;
                continue;
            }
            0x51D44B => {
                let addo = 0xFFFFFE00;
                { let v = (self.m.r32(esi.wrapping_add(0x24C)).wrapping_add(0xFFFFFE00)); self.m.w32(esi.wrapping_add(0x24C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24C)); fl_b = addo;
                pc = 0x51D455;
                continue;
            }
            0x51D455 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51D466; continue; }
                pc = 0x51D45C;
                continue;
            }
            0x51D45C => {
                let addo = 0x200;
                { let v = (self.m.r32(esi.wrapping_add(0x24C)).wrapping_add(0x200)); self.m.w32(esi.wrapping_add(0x24C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24C)); fl_b = addo;
                pc = 0x51D466;
                continue;
            }
            0x51D466 => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                fl_a = eax; fl_b = 0x8000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51D47D; continue; }
                pc = 0x51D473;
                continue;
            }
            0x51D473 => {
                eax = 0x8000;
                pc = 0x51D542;
                continue;
            }
            0x51D47D => {
                fl_a = eax; fl_b = 0xD999;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51D542; continue; }
                pc = 0x51D488;
                continue;
            }
            0x51D488 => {
                eax = 0xD999;
                pc = 0x51D542;
                continue;
            }
            0x51D492 => {
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                edx = self.m.r32(esi.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51D4CA; continue; }
                pc = 0x51D4B9;
                continue;
            }
            0x51D4B9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x67;
                if fl_a == fl_b { pc = 0x51D4CA; continue; }
                pc = 0x51D4BF;
                continue;
            }
            0x51D4BF => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51D4CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51D4CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51D100, 0x51D4CA);
                pc = 0x51D4CA;
                continue;
            }
            0x51D4CA => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x51D4D8; continue; }
                pc = 0x51D4CE;
                continue;
            }
            0x51D4CE => {
                let addo = 0xFFFFFE00;
                { let v = (self.m.r32(esi.wrapping_add(0x24C)).wrapping_add(0xFFFFFE00)); self.m.w32(esi.wrapping_add(0x24C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24C)); fl_b = addo;
                pc = 0x51D4D8;
                continue;
            }
            0x51D4D8 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51D4E9; continue; }
                pc = 0x51D4DF;
                continue;
            }
            0x51D4DF => {
                let addo = 0x200;
                { let v = (self.m.r32(esi.wrapping_add(0x24C)).wrapping_add(0x200)); self.m.w32(esi.wrapping_add(0x24C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24C)); fl_b = addo;
                pc = 0x51D4E9;
                continue;
            }
            0x51D4E9 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x510));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0x434A)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x51D510; continue; }
                pc = 0x51D4FC;
                continue;
            }
            0x51D4FC => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                fl_a = eax; fl_b = 0x3333;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51D536; continue; }
                pc = 0x51D509;
                continue;
            }
            0x51D509 => {
                eax = 0x3333;
                pc = 0x51D542;
                continue;
            }
            0x51D510 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                eax = self.m.r32(esi.wrapping_add(0x24C));
                if fl_a != fl_b { pc = 0x51D528; continue; }
                pc = 0x51D51A;
                continue;
            }
            0x51D51A => {
                fl_a = eax; fl_b = 0x8000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51D536; continue; }
                pc = 0x51D521;
                continue;
            }
            0x51D521 => {
                eax = 0x8000;
                pc = 0x51D542;
                continue;
            }
            0x51D528 => {
                fl_a = eax; fl_b = 0xC000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51D536; continue; }
                pc = 0x51D52F;
                continue;
            }
            0x51D52F => {
                eax = 0xC000;
                pc = 0x51D542;
                continue;
            }
            0x51D536 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51D542; continue; }
                pc = 0x51D53D;
                continue;
            }
            0x51D53D => {
                eax = 0x10000;
                pc = 0x51D542;
                continue;
            }
            0x51D542 => {
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                pc = 0x51D548;
                continue;
            }
            0x51D548 => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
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
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD95E)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x51D5E2; continue; }
                pc = 0x51D575;
                continue;
            }
            0x51D575 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x51D5A6; continue; }
                pc = 0x51D579;
                continue;
            }
            0x51D579 => {
                ecx = self.m.r32(esi.wrapping_add(0x1A8));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x270));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                { let v = ((self.m.r8(esi.wrapping_add(0x338)) as u32) ^ 1) as u8; self.m.w8(esi.wrapping_add(0x338), v); }
                fl_a = (((self.m.r8(esi.wrapping_add(0x338)) as u32)) & 0xFF); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x270), (eax));
                self.m.w32(esi.wrapping_add(0x1A8), (ecx));
                pc = 0x51D5FC;
                continue;
            }
            0x51D5A6 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51D5FC; continue; }
                pc = 0x51D5AD;
                continue;
            }
            0x51D5AD => {
                ecx = self.m.r32(esi.wrapping_add(0x1A8));
                edx = 0x20000;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = 0x20000;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x270));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x270)));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                { let v = ((self.m.r8(esi.wrapping_add(0x338)) as u32) ^ 1) as u8; self.m.w8(esi.wrapping_add(0x338), v); }
                fl_a = (((self.m.r8(esi.wrapping_add(0x338)) as u32)) & 0xFF); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x24C), (edx));
                self.m.w32(esi.wrapping_add(0x270), (eax));
                self.m.w32(esi.wrapping_add(0x1A8), (ecx));
                pc = 0x51D5FC;
                continue;
            }
            0x51D5E2 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x51D5EA; continue; }
                pc = 0x51D5E6;
                continue;
            }
            0x51D5E6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x51D5F6;
                continue;
            }
            0x51D5EA => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51D5F6; continue; }
                pc = 0x51D5F1;
                continue;
            }
            0x51D5F1 => {
                eax = 0x10000;
                pc = 0x51D5F6;
                continue;
            }
            0x51D5F6 => {
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                pc = 0x51D5FC;
                continue;
            }
            0x51D5FC => {
                fl_a = self.m.r32(esi.wrapping_add(0x170)); fl_b = 3;
                if fl_a != fl_b { pc = 0x51D62E; continue; }
                pc = 0x51D605;
                continue;
            }
            0x51D605 => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x51D61C; continue; }
                pc = 0x51D60F;
                continue;
            }
            0x51D60F => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51D61C => {
                fl_a = eax; fl_b = 0xFC00;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51D628; continue; }
                pc = 0x51D623;
                continue;
            }
            0x51D623 => {
                eax = 0xFC00;
                pc = 0x51D628;
                continue;
            }
            0x51D628 => {
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                pc = 0x51D62E;
                continue;
            }
            0x51D62E => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x51D631;
                continue;
            }
            0x51D631 => {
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

    /// WA 0x51d680 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51d680(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51D680, 0);
        let mut pc = 0x51D680u32;
        loop {
            match pc {
            0x51D680 => {
                fl_a = esp; fl_b = 0x30;
                esp = esp.wrapping_sub(0x30);
                fl_a = self.m.r32(esi.wrapping_add(0x170)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x51D9DA; continue; }
                pc = 0x51D693;
                continue;
            }
            0x51D693 => {
                fl_a = self.m.r32(esi.wrapping_add(0x268)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51D9DA; continue; }
                pc = 0x51D6A0;
                continue;
            }
            0x51D6A0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x67;
                if fl_a == fl_b { pc = 0x51D6D1; continue; }
                pc = 0x51D6A6;
                continue;
            }
            0x51D6A6 => {
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51D9DA; continue; }
                pc = 0x51D6D1;
                continue;
            }
            0x51D6D1 => {
                ebp = self.m.r32(esi.wrapping_add(0x26C));
                fl_a = ebp & ebp; fl_b = 0;
                edi = self.m.r32(esi.wrapping_add(0x270));
                self.m.w32(esp.wrapping_add(0x24), (edi));
                self.m.w8(esp.wrapping_add(0x12), (0) as u8);
                if fl_a == 0 { pc = 0x51D7EA; continue; }
                pc = 0x51D6EE;
                continue;
            }
            0x51D6EE => {
                fl_a = self.m.r32(esi.wrapping_add(0x3D0)); fl_b = 0x10000;
                if fl_a != fl_b { pc = 0x51D709; continue; }
                pc = 0x51D6FA;
                continue;
            }
            0x51D6FA => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x8150));
                self.m.w32(esi.wrapping_add(0x3D0), (ecx));
                pc = 0x51D709;
                continue;
            }
            0x51D709 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x8150));
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x3D0));
                ecx = ecx.wrapping_sub(self.m.r32(esi.wrapping_add(0x3D0)));
                eax = self.m.r32(esi.wrapping_add(0x24C));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x51D773; continue; }
                pc = 0x51D724;
                continue;
            }
            0x51D724 => {
                edx = self.m.r32(esi.wrapping_add(0x1A8));
                ebp = self.m.r32(esi.wrapping_add(0x3D4));
                edi = self.m.r32(esi.wrapping_add(0x3D8));
                let addo = 0x10000;
                ecx = ecx.wrapping_add(0x10000);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x3DC));
                if fl_a == fl_b { pc = 0x51D773; continue; }
                pc = 0x51D744;
                continue;
            }
            0x51D744 => {
                edx = (edx & !0xFF) | (((self.m.r8(esi.wrapping_add(0x3E0)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(esi.wrapping_add(0x338)) as u32)) & 0xFF);
                if fl_a == fl_b { pc = 0x51D773; continue; }
                pc = 0x51D752;
                continue;
            }
            0x51D752 => {
                edx = 0x20000;
                fl_a = edx; fl_b = edi;
                edx = edx.wrapping_sub(edi);
                edi = edx;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_a = edx; fl_b = 0x10000;
                self.m.w8(esp.wrapping_add(0x12), (1) as u8);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51D773; continue; }
                pc = 0x51D76A;
                continue;
            }
            0x51D76A => {
                let addo = 0x20000;
                eax = eax.wrapping_add(0x20000);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x51D773;
                continue;
            }
            0x51D773 => {
                eax = 0xCCCC;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ebx = eax;
                eax = 0x3333;
                edx = 0x10000;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = ebx; fl_b = ebp;
                ebx = ebx.wrapping_sub(ebp);
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0xCCCC;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0x3333;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x28)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = ebx; fl_b = edi;
                ebx = ebx.wrapping_sub(edi);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = (((self.m.r8(esp.wrapping_add(0x12)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esi.wrapping_add(0x270), (edi));
                if fl_a == fl_b { pc = 0x51D7EA; continue; }
                pc = 0x51D7E1;
                continue;
            }
            0x51D7E1 => {
                eax = 0x20000;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edi = eax;
                pc = 0x51D7EA;
                continue;
            }
            0x51D7EA => {
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51D804);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51ca90(&mut r) { self.gen_bt.push(0x51D804); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51D680, 0x51D804);
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esi.wrapping_add(0x270), (edx));
                ecx = ebp.wrapping_add(ebp.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = eax;
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ebx = (ebx >> 16) | (edx.wrapping_shl(16));
                fl_a = ebx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = 0x10000;
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x68;
                edx = edi.wrapping_add(ecx.wrapping_mul(2));
                self.m.w32(esp.wrapping_add(0x38), (eax));
                self.m.w32(esp.wrapping_add(0x34), (edx));
                if fl_a != fl_b { pc = 0x51D861; continue; }
                pc = 0x51D849;
                continue;
            }
            0x51D849 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x248));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51D861);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51cef0(&mut r) { self.gen_bt.push(0x51D861); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51D680, 0x51D861);
                pc = 0x51D861;
                continue;
            }
            0x51D861 => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1E4;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(esi.wrapping_add(0xFC));
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                eax = eax.wrapping_mul(0x51C);
                fl_a = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4628)) as u32) & 4) & 0xFF); fl_b = 0;
                self.m.w8(esp.wrapping_add(0x13), ((edx & 0xFF)) as u8);
                if fl_a == 0 { pc = 0x51D945; continue; }
                pc = 0x51D8A2;
                continue;
            }
            0x51D8A2 => {
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x51D8C2; continue; }
                pc = 0x51D8A6;
                continue;
            }
            0x51D8A6 => {
                edx = self.m.r32(esi.wrapping_add(0x100));
                edx = edx.wrapping_mul(0x9C);
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51D945; continue; }
                pc = 0x51D8C2;
                continue;
            }
            0x51D8C2 => {
                eax = esp.wrapping_add(0x2C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x2C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x38);
                eax = esp.wrapping_add(0x34);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51D8E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51fd90(&mut r) { self.gen_bt.push(0x51D8E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51D680, 0x51D8E5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51D945; continue; }
                pc = 0x51D8E9;
                continue;
            }
            0x51D8E9 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51D8F9; continue; }
                pc = 0x51D8F0;
                continue;
            }
            0x51D8F0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51D945; continue; }
                pc = 0x51D8F9;
                continue;
            }
            0x51D8F9 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x7E6C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51D945; continue; }
                pc = 0x51D90C;
                continue;
            }
            0x51D90C => {
                eax = self.m.r32(eax.wrapping_add(0x5CC));
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0x14;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x51D919)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(esp.wrapping_add(0x30));
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51D93E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51d9f0(&mut r) { self.gen_bt.push(0x51D93E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51D680, 0x51D93E);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51D945 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1E4;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51D967; continue; }
                pc = 0x51D957;
                continue;
            }
            0x51D957 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x51D967;
                continue;
            }
            0x51D967 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x51D9DA; continue; }
                pc = 0x51D96B;
                continue;
            }
            0x51D96B => {
                edx = self.m.r32(esp.wrapping_add(0x34));
                eax = edx.wrapping_add(edx.wrapping_mul(1));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x1A8)); fl_b = 0;
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF) ^ (self.m.r8(esp.wrapping_add(0x12)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x10C));
                fl_a = 0; fl_b = (((edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | ((0u32.wrapping_sub((edx & 0xFF))) & 0xFF);
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0xFFFC0000;
                fl_a = edx; fl_b = 0;
                let addo = 0x40000;
                edx = edx.wrapping_add(0x40000);
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x2000002);
                eax = self.m.r32(esp.wrapping_add(0x3C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x8000);
                edx = self.m.r32(esp.wrapping_add(0x20));
                edx = ebx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x8000);
                edx = edx & 0xFFFF0000;
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51D9DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x51D9DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51D680, 0x51D9DA);
                pc = 0x51D9DA;
                continue;
            }
            0x51D9DA => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51d9f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51d9f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51D9F0, 0);
        let mut pc = 0x51D9F0u32;
        loop {
            match pc {
            0x51D9F0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = edi; fl_b = 0x190;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x51DB17; continue; }
                pc = 0x51DA04;
                continue;
            }
            0x51DA04 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                ebx = ebx.wrapping_mul(edi);
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx.wrapping_add(ecx.wrapping_mul(4));
                ebp = ecx;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                ebp = ebp.wrapping_mul(edi);
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x38), (ebx));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x51DA34;
                continue;
            }
            0x51DA30 => {
                ebx = self.m.r32(esp.wrapping_add(0x38));
                pc = 0x51DA34;
                continue;
            }
            0x51DA34 => {
                ecx = edi.wrapping_add(1);
                ecx = ecx.wrapping_mul(edi);
                eax = ecx;
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x30)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                esi = eax;
                eax = ecx;
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x34)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0x2C));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                ebx = self.m.r32(ecx.wrapping_add(0x5E0));
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = eax; fl_b = addo;
                fl_c = (((esi as i32) >> (1 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (1 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x28));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = esi; fl_b = addo;
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51DB14; continue; }
                pc = 0x51DA78;
                continue;
            }
            0x51DA78 => {
                ecx = self.m.r32(ecx.wrapping_add(0x7324));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(edx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x732C));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = self.m.r32(ecx.wrapping_add(0x524));
                ebx = self.m.r32(edx.wrapping_add(0x10004));
                fl_a = ebx; fl_b = 0x800;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51DAF9; continue; }
                pc = 0x51DAA3;
                continue;
            }
            0x51DAA3 => {
                ecx = self.m.r32(edx);
                let addo = 0xFFFFFFE4;
                ecx = ecx.wrapping_add(0xFFFFFFE4);
                fl_a = ecx; fl_b = addo;
                if (fl_a as i32) < 0 { pc = 0x51DAF9; continue; }
                pc = 0x51DAAA;
                continue;
            }
            0x51DAAA => {
                self.m.w32(edx, (ecx));
                ecx = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4);
                self.m.w32(edx.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x10008), (ecx));
                ebx = self.m.r32(edx.wrapping_add(0x10004));
                ecx = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x10008));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(edx.wrapping_add(0x10004), (ebx));
                if fl_a == 0 { pc = 0x51DAF9; continue; }
                pc = 0x51DAD1;
                continue;
            }
            0x51DAD1 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ecx.wrapping_add(0x14), (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ecx, (0xB));
                self.m.w32(ecx.wrapping_add(4), (0x160000));
                self.m.w32(ecx.wrapping_add(0x10), (esi));
                self.m.w32(ecx.wrapping_add(0x18), (0));
                self.m.w32(ecx.wrapping_add(8), (edx));
                self.m.w32(ecx.wrapping_add(0xC), (eax));
                pc = 0x51DAF9;
                continue;
            }
            0x51DAF9 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = self.m.r32(esp.wrapping_add(0x18));
                ebp = ebp.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = ebp; fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x38)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x38), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x38)); fl_b = addo;
                let addo = 0x14;
                edi = edi.wrapping_add(0x14);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x190;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51DA30; continue; }
                pc = 0x51DB14;
                continue;
            }
            0x51DB14 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x51DB17;
                continue;
            }
            0x51DB17 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51db20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51db20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51DB20, 0);
        let mut pc = 0x51DB20u32;
        loop {
            match pc {
            0x51DB20 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                edx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(edx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                { let v = (self.m.r32(esp.wrapping_add(0x30)) & 0xFFBFFFFD); self.m.w32(esp.wrapping_add(0x30), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = 0;
                let addo = 0xD924;
                ecx = ecx.wrapping_add(0xD924);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp, (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                ecx = self.m.r32(edx.wrapping_add(0xFC));
                ecx = ecx.wrapping_mul(0x51C);
                ecx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                ecx = self.m.r32(eax.wrapping_add(8));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x51DB80;
                continue;
            }
            0x51DB80 => {
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51DC7E; continue; }
                pc = 0x51DB88;
                continue;
            }
            0x51DB88 => {
                esi = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(esi.wrapping_add(ebp.wrapping_mul(4)));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x51DB80; continue; }
                pc = 0x51DB95;
                continue;
            }
            0x51DB95 => {
                ecx = self.m.r32(esi.wrapping_add(0x30));
                edi = self.m.r32(esp.wrapping_add(0x40));
                eax = 1;
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                fl_a = edi & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51DCAE; continue; }
                pc = 0x51DBAB;
                continue;
            }
            0x51DBAB => {
                fl_a = esi; fl_b = edx;
                if fl_a == fl_b { pc = 0x51DCAE; continue; }
                pc = 0x51DBB3;
                continue;
            }
            0x51DBB3 => {
                edi = self.m.r32(esi.wrapping_add(0x84));
                edx = self.m.r32(esp.wrapping_add(0x30));
                ebx = self.m.r32(esi.wrapping_add(0x88));
                fl_a = ecx; fl_b = 0xA;
                ecx = ecx.wrapping_sub(0xA);
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = ecx & 0x80000;
                fl_a = ecx; fl_b = 0;
                let addo = 0x80000;
                ecx = ecx.wrapping_add(0x80000);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                fl_a = edi; fl_b = ecx;
                edi = edi.wrapping_sub(ecx);
                eax = edi;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x34)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ebx;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x38)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = ecx; fl_b = 0xA0000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51DCAA; continue; }
                pc = 0x51DC12;
                continue;
            }
            0x51DC12 => {
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x3C));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51DCAA; continue; }
                pc = 0x51DC23;
                continue;
            }
            0x51DC23 => {
                eax = ebx;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x34)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edi;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x38)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51DCAA; continue; }
                pc = 0x51DC4E;
                continue;
            }
            0x51DC4E => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x48));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51DC57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51DC57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51DB20, 0x51DC57);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51DC9E; continue; }
                pc = 0x51DC5B;
                continue;
            }
            0x51DC5B => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x51DC93; continue; }
                pc = 0x51DC75;
                continue;
            }
            0x51DC75 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0x38)) as u32)) & 0xFF);
                pc = 0x51DC9A;
                continue;
            }
            0x51DC7E => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x51DB95; continue; }
                pc = 0x51DC86;
                continue;
            }
            0x51DC86 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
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
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51DC93 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0x39)) as u32)) & 0xFF);
                pc = 0x51DC9A;
                continue;
            }
            0x51DC9A => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a >= fl_b { pc = 0x51DCAA; continue; }
                pc = 0x51DC9E;
                continue;
            }
            0x51DC9E => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x51DCAA;
                continue;
            }
            0x51DCAA => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x51DCAE;
                continue;
            }
            0x51DCAE => {
                ecx = self.m.r32(edx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x51DCC0;
                continue;
            }
            0x51DCC0 => {
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51DCD6; continue; }
                pc = 0x51DCC4;
                continue;
            }
            0x51DCC4 => {
                esi = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(esi.wrapping_add(ebp.wrapping_mul(4)));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x51DCC0; continue; }
                pc = 0x51DCD1;
                continue;
            }
            0x51DCD1 => {
                pc = 0x51DB95;
                continue;
            }
            0x51DCD6 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x51DB95; continue; }
                pc = 0x51DCDE;
                continue;
            }
            0x51DCDE => {
                eax = self.m.r32(esp.wrapping_add(0x14));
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
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51dcf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51dcf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51DCF0, 0);
        let mut pc = 0x51DCF0u32;
        loop {
            match pc {
            0x51DCF0 => {
                fl_a = esp; fl_b = 0x420;
                esp = esp.wrapping_sub(0x420);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x428));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x430));
                eax = self.m.r32(ebp.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51DD14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547cb0(&mut r) { self.gen_bt.push(0x51DD14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51DCF0, 0x51DD14);
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (((self.m.r16(edi.wrapping_add(0xE)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(esp.wrapping_add(0x38), (eax));
                eax = self.m.r32(edi.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((self.m.r16(edi.wrapping_add(0xA)) as u32) as u16 as i16 as i32) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51DD38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51db20(&mut r) { self.gen_bt.push(0x51DD38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51DCF0, 0x51DD38);
                fl_a = (((self.m.r8(ebp.wrapping_add(0x14)) as u32) & 2) & 0xFF); fl_b = 0;
                ecx = eax;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if fl_a == 0 { pc = 0x51DD91; continue; }
                pc = 0x51DD44;
                continue;
            }
            0x51DD44 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x6B;
                ecx = self.m.r32(edi.wrapping_add(0xC));
                eax = self.m.r32(edi.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51DD6C; continue; }
                pc = 0x51DD5D;
                continue;
            }
            0x51DD5D => {
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                ecx = ecx & 0xFFFF0000;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                pc = 0x51DD6C;
                continue;
            }
            0x51DD6C => {
                esi = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x24));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51DD8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51DD8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51DCF0, 0x51DD8B);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x51DD94;
                continue;
            }
            0x51DD91 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x51DD94;
                continue;
            }
            0x51DD94 => {
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if (fl_a as i32) < 0 { pc = 0x51DDA4; continue; }
                pc = 0x51DD9C;
                continue;
            }
            0x51DD9C => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x51DDAA; continue; }
                pc = 0x51DDA0;
                continue;
            }
            0x51DDA0 => {
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51DDAA; continue; }
                pc = 0x51DDA4;
                continue;
            }
            0x51DDA4 => {
                ecx = eax;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x51DDAA;
                continue;
            }
            0x51DDAA => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x51DF03; continue; }
                pc = 0x51DDB2;
                continue;
            }
            0x51DDB2 => {
                edx = self.m.r32(ebp.wrapping_add(0x28));
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                edx = self.m.r32(edi.wrapping_add(0x10));
                edx = edx.wrapping_mul(ecx);
                let addo = self.m.r32(edi.wrapping_add(8));
                edx = edx.wrapping_add(self.m.r32(edi.wrapping_add(8)));
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = self.m.r32(edi.wrapping_add(0x14));
                eax = eax.wrapping_mul(ecx);
                let addo = self.m.r32(edi.wrapping_add(0xC));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0xC)));
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                self.m.w32(esp.wrapping_add(0x34), (0));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                fl_a = (((self.m.r8(edx.wrapping_add(0x7E40)) as u32)) & 0xFF); fl_b = ((7) & 0xFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0xFFFFFFED;
                fl_a = edx; fl_b = 0;
                let addo = 0x14;
                edx = edx.wrapping_add(0x14);
                fl_a = edx; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51DE06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51DE06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51DCF0, 0x51DE06);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51DE20; continue; }
                pc = 0x51DE0A;
                continue;
            }
            0x51DE0A => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x76; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51DE20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51DE20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51DCF0, 0x51DE20);
                pc = 0x51DE20;
                continue;
            }
            0x51DE20 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ebp.wrapping_add(0x20));
                edx = self.m.r32(eax.wrapping_add(0x5F0));
                edx = edx.wrapping_mul(ecx);
                fl_a = edx; fl_b = 0x10;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51DE3D; continue; }
                pc = 0x51DE38;
                continue;
            }
            0x51DE38 => {
                edx = 0x10;
                pc = 0x51DE3D;
                continue;
            }
            0x51DE3D => {
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0x7E40)) as u32)) & 0xFF);
                ebp = self.m.r32(ebp.wrapping_add(0x1C));
                ecx = self.m.r32(edi.wrapping_add(0x14));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                self.m.w32(esp.wrapping_add(0x1C), (edx));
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
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = eax & 0x10;
                fl_a = eax; fl_b = 0;
                edx = edx | eax;
                fl_a = edx; fl_b = 0;
                edx = edx | 0x21C4C;
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                ebp = ebp.wrapping_mul(ecx);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x88888889;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                ebp = self.m.r32(ebx.wrapping_add(0x294));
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
                eax = eax.wrapping_mul(self.m.r32(ebx.wrapping_add(0x290)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x51DE9B)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                esi = self.m.r32(edi.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                eax = eax.wrapping_mul(esi);
                edx = eax;
                self.m.w32(esp.wrapping_add(0x28), (edx));
                eax = 0x88888889;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = self.m.r32(esp.wrapping_add(0x28));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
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
                eax = eax.wrapping_mul(self.m.r32(ebx.wrapping_add(0x290)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x51DED1)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edx = self.m.r32(esp.wrapping_add(0x30));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x38));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x3C));
                ecx = ecx.wrapping_mul(eax);
                esi = esi.wrapping_mul(eax);
                let addo = self.m.r32(edi.wrapping_add(0xC));
                ecx = ecx.wrapping_add(self.m.r32(edi.wrapping_add(0xC)));
                fl_a = ecx; fl_b = addo;
                let addo = self.m.r32(edi.wrapping_add(8));
                esi = esi.wrapping_add(self.m.r32(edi.wrapping_add(8)));
                fl_a = esi; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51DEF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5193d0(&mut r) { self.gen_bt.push(0x51DEF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51DCF0, 0x51DEF7);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x420;
                esp = esp.wrapping_add(0x420);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51DF03 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                ecx = ecx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (ecx));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                esi = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                esi = esi.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = esi; fl_b = addo;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                esi = esi.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                esi = esi.wrapping_add(0x3C6EF35F);
                fl_a = esi; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (esi));
                edx = self.m.r32(esp.wrapping_add(0x30));
                eax = self.m.r32(edi.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(edi.wrapping_add(0x14));
                eax = eax.wrapping_mul(ecx);
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                let addo = self.m.r32(edi.wrapping_add(0xC));
                edx = edx.wrapping_add(self.m.r32(edi.wrapping_add(0xC)));
                fl_a = edx; fl_b = addo;
                eax = ecx;
                ecx = ecx.wrapping_mul(self.m.r32(ebp.wrapping_add(0x2C)));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esi & 0xFFFF;
                fl_a = esi; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                let addo = self.m.r32(edi.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51DFA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547510(&mut r) { self.gen_bt.push(0x51DFA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51DCF0, 0x51DFA1);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x420;
                esp = esp.wrapping_add(0x420);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51dfb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51dfb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51DFB0, 0);
        let mut pc = 0x51DFB0u32;
        loop {
            match pc {
            0x51DFB0 => {
                fl_a = esp; fl_b = 0x30;
                esp = esp.wrapping_sub(0x30);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x3C));
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x48));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xB;
                edi = esp.wrapping_add(0x14);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                self.m.w32(esp.wrapping_add(0x48), (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51E0E5; continue; }
                pc = 0x51DFDC;
                continue;
            }
            0x51DFDC => {
                pc = 0x51DFE0;
                continue;
            }
            0x51DFE0 => {
                eax = self.m.r32(esp.wrapping_add(0x44));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                eax = eax.wrapping_mul(self.m.r32(ebx.wrapping_add(0x10)));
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
                ecx = eax;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                esi = eax;
                esi = esi & 0x3FF;
                fl_a = esi; fl_b = 0;
                ebp = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1C60));
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1C64));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 10)) as u32 & 1;
                ecx = ecx.wrapping_shl(0xA & 31);
                fl_a = ecx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ebp;
                edi = edi.wrapping_add(ebp);
                fl_a = edi; fl_b = addo;
                ebp = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1860));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x50));
                esi = self.m.r32(eax.wrapping_add(0x14));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                eax = edi;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                ebp = eax;
                eax = ecx;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ecx;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x14)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edi;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x48));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x1C);
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E0D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51dcf0(&mut r) { self.gen_bt.push(0x51E0D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51DFB0, 0x51E0D1);
                eax = self.m.r32(esp.wrapping_add(0x48));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(0x48), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51DFE0; continue; }
                pc = 0x51E0E5;
                continue;
            }
            0x51E0E5 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51e0f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51e0f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51E0F0, 0);
        let mut pc = 0x51E0F0u32;
        loop {
            match pc {
            0x51E0F0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x72A4));
                let addo = 7;
                ecx = ecx.wrapping_add(7);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x2BC;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51E15A; continue; }
                pc = 0x51E11E;
                continue;
            }
            0x51E11E => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x3C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51E1A5; continue; }
                pc = 0x51E12A;
                continue;
            }
            0x51E12A => {
                { let v = 0x70F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x4624), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E13E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x51E13E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E0F0, 0x51E13E);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x7EF4), (eax));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51E15A => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E165);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51E165); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E0F0, 0x51E165);
                { let v = 0x40C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E171);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x51E171); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E0F0, 0x51E171);
                { let v = 0x3EC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E180);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x51E180); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E0F0, 0x51E180);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(8), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0));
                if fl_a == 0 { pc = 0x51E1A5; continue; }
                pc = 0x51E193;
                continue;
            }
            0x51E193 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E1A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507d10(&mut r) { self.gen_bt.push(0x51E1A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E0F0, 0x51E1A5);
                pc = 0x51E1A5;
                continue;
            }
            0x51E1A5 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x51e1c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51e1c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51E1C0, 0);
        let mut pc = 0x51E1C0u32;
        loop {
            match pc {
            0x51E1C0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E1E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51E1E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E1C0, 0x51E1E7);
                { let v = 0x1BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E1F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x51E1F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E1C0, 0x51E1F3);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x19C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E205);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x51E205); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E1C0, 0x51E205);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0));
                if fl_a == 0 { pc = 0x51E22D; continue; }
                pc = 0x51E218;
                continue;
            }
            0x51E218 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E22D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_506660(&mut r) { self.gen_bt.push(0x51E22D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E1C0, 0x51E22D);
                pc = 0x51E22D;
                continue;
            }
            0x51E22D => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x51e240 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51e240(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51E240, 0);
        let mut pc = 0x51E240u32;
        loop {
            match pc {
            0x51E240 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E266);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51E266); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E240, 0x51E266);
                { let v = 0x17C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E272);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x51E272); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E240, 0x51E272);
                { let v = 0x15C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E281);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x51E281); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E240, 0x51E281);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a == 0 { pc = 0x51E2A5; continue; }
                pc = 0x51E294;
                continue;
            }
            0x51E294 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E2A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501a80(&mut r) { self.gen_bt.push(0x51E2A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E240, 0x51E2A5);
                pc = 0x51E2A5;
                continue;
            }
            0x51E2A5 => {
                ecx = self.m.r32(esp.wrapping_add(8));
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

    /// WA 0x51e2c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51e2c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51E2C0, 0);
        let mut pc = 0x51E2C0u32;
        loop {
            match pc {
            0x51E2C0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E2E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51E2E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E2C0, 0x51E2E9);
                { let v = 0x238; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E2F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x51E2F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E2C0, 0x51E2F5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x218; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E307);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x51E307); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E2C0, 0x51E307);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (0));
                if fl_a == 0 { pc = 0x51E339; continue; }
                pc = 0x51E31A;
                continue;
            }
            0x51E31A => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                esi = self.m.r32(esp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x194;
                esp = esp.wrapping_sub(0x194);
                edi = esp;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x65;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E339);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5553c0(&mut r) { self.gen_bt.push(0x51E339); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E2C0, 0x51E339);
                pc = 0x51E339;
                continue;
            }
            0x51E339 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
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
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51e350 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51e350(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51E350, 0);
        let mut pc = 0x51E350u32;
        loop {
            match pc {
            0x51E350 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E378);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51E378); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E350, 0x51E378);
                { let v = 0xA4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E384);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x51E384); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E350, 0x51E384);
                { let v = 0x84; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E393);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x51E393); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E350, 0x51E393);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0));
                if fl_a == 0 { pc = 0x51E3C3; continue; }
                pc = 0x51E3A6;
                continue;
            }
            0x51E3A6 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                esi = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                edi = esp;
                ecx = 7;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E3C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_550890(&mut r) { self.gen_bt.push(0x51E3C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E350, 0x51E3C3);
                pc = 0x51E3C3;
                continue;
            }
            0x51E3C3 => {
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
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51e3e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51e3e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51E3E0, 0);
        let mut pc = 0x51E3E0u32;
        loop {
            match pc {
            0x51E3E0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = (self.m.r8(eax.wrapping_add(0x7E40)) as u32);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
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
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x36C));
                ebx = self.m.r32(edi.wrapping_add(0x3C));
                eax = eax & 0x10;
                fl_a = eax; fl_b = 0;
                edx = edx | eax;
                fl_a = edx; fl_b = 0;
                edx = edx | 0x21C4C;
                fl_a = edx; fl_b = 0;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0x14));
                edx = edx.wrapping_mul(ebx);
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
                edx = self.m.r32(ecx.wrapping_add(0x10));
                { let v = 0x51; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edx.wrapping_mul(ebx);
                { let v = 0x61; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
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
                edx = self.m.r32(edi.wrapping_add(0x38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x1A8));
                edx = edx.wrapping_mul(0x1A0000);
                let addo = self.m.r32(ecx.wrapping_add(8));
                edx = edx.wrapping_add(self.m.r32(ecx.wrapping_add(8)));
                fl_a = edx; fl_b = addo;
                { let v = 0x1E0000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1A0000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E477);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5193d0(&mut r) { self.gen_bt.push(0x51E477); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E3E0, 0x51E477);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x51e480 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51e480(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51E480, 0);
        let mut pc = 0x51E480u32;
        loop {
            match pc {
            0x51E480 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x36C));
                eax = self.m.r32(ecx.wrapping_add(0x40));
                ecx = self.m.r32(ecx.wrapping_add(0x3C));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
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
                edx = eax;
                ecx = eax;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                ebp = eax;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                let addo = 0x100;
                ecx = ecx.wrapping_add(0x100);
                fl_a = ecx; fl_b = addo;
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                esi = self.m.r32(edi.wrapping_add(0x2C));
                ebx = (ebx & !0xFF) | (((self.m.r8(esi.wrapping_add(0x7E40)) as u32)) & 0xFF);
                ebp = ebp & 0x3F;
                fl_a = ebp; fl_b = 0;
                fl_c = ((ebp as u64) >> (32 - 10)) as u32 & 1;
                ebp = ebp.wrapping_shl(0xA & 31);
                fl_a = ebp; fl_b = 0;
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
                ebx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = eax | 0xC4C;
                fl_a = eax; fl_b = 0;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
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
                ebx = self.m.r32(esp.wrapping_add(0x20));
                ecx = ecx.wrapping_mul(ebx);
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
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x1A8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let addo = self.m.r32(esp.wrapping_add(0x28));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = ecx.wrapping_mul(ebx);
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                ecx = self.m.r32(edi.wrapping_add(0x36C));
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(ecx.wrapping_add(0x38));
                eax = eax.wrapping_mul(esi);
                esi = esi.wrapping_mul(0x60000);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x40));
                ecx = self.m.r32(eax.wrapping_add(0xC));
                let addo = self.m.r32(eax.wrapping_add(8));
                esi = esi.wrapping_add(self.m.r32(eax.wrapping_add(8)));
                fl_a = esi; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xC0000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xC0000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E5B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5193d0(&mut r) { self.gen_bt.push(0x51E5B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E480, 0x51E5B7);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51e5c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51e5c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51E5C0, 0);
        let mut pc = 0x51E5C0u32;
        loop {
            match pc {
            0x51E5C0 => {
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E5DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51E5DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E5C0, 0x51E5DB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51E5F1; continue; }
                pc = 0x51E5DF;
                continue;
            }
            0x51E5DF => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E5F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51E5F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E5C0, 0x51E5F1);
                pc = 0x51E5F1;
                continue;
            }
            0x51E5F1 => {
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51e600 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51e600(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51E600, 0);
        let mut pc = 0x51E600u32;
        loop {
            match pc {
            0x51E600 => {
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E61E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51E61E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E600, 0x51E61E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51E635; continue; }
                pc = 0x51E622;
                continue;
            }
            0x51E622 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x29; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E635);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51E635); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E600, 0x51E635);
                pc = 0x51E635;
                continue;
            }
            0x51E635 => {
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                esi = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                esi = esi.wrapping_add(0x4628);
                fl_a = esi; fl_b = addo;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                let addo = 0xE;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x590)).wrapping_add(0xE)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x590), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x590)); fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x590);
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

    /// WA 0x51e670 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51e670(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51E670, 0);
        let mut pc = 0x51E670u32;
        loop {
            match pc {
            0x51E670 => {
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(0x7E40)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a < fl_b { pc = 0x51E69E; continue; }
                pc = 0x51E687;
                continue;
            }
            0x51E687 => {
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((5) & 0xFF);
                if fl_a < fl_b { pc = 0x51E6A9; continue; }
                pc = 0x51E68C;
                continue;
            }
            0x51E68C => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x7D;
                if fl_a == fl_b { pc = 0x51E69E; continue; }
                pc = 0x51E694;
                continue;
            }
            0x51E694 => {
                fl_a = eax; fl_b = 0x78;
                if fl_a != fl_b { pc = 0x51E6A9; continue; }
                pc = 0x51E699;
                continue;
            }
            0x51E699 => {
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                if fl_a >= fl_b { pc = 0x51E6A9; continue; }
                pc = 0x51E69E;
                continue;
            }
            0x51E69E => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E6A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51E6A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E670, 0x51E6A9);
                pc = 0x51E6A9;
                continue;
            }
            0x51E6A9 => {
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                self.m.w32(esp.wrapping_add(8), (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E6BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51E6BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E670, 0x51E6BE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51E6D5; continue; }
                pc = 0x51E6C2;
                continue;
            }
            0x51E6C2 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E6D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51E6D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E670, 0x51E6D5);
                pc = 0x51E6D5;
                continue;
            }
            0x51E6D5 => {
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                esi = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                esi = esi.wrapping_add(0x4628);
                fl_a = esi; fl_b = addo;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                let addo = 7;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x590)).wrapping_add(7)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x590), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x590)); fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x590);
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

    /// WA 0x51e710 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51e710(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51E710, 0);
        let mut pc = 0x51E710u32;
        loop {
            match pc {
            0x51E710 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x208)); fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x51E7C9; continue; }
                pc = 0x51E725;
                continue;
            }
            0x51E725 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x36; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E735);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x51E735); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E710, 0x51E735);
                eax = self.m.r32(esi.wrapping_add(0x2E4));
                ecx = self.m.r32(esi.wrapping_add(0x2E0));
                { let v = 0x1999; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x258; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x80000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E75E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x51E75E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E710, 0x51E75E);
                edx = self.m.r32(esi.wrapping_add(0x2E0));
                ecx = self.m.r32(esi.wrapping_add(0x190));
                ebp = self.m.r32(esi.wrapping_add(0x34));
                edi = self.m.r32(esi.wrapping_add(0x2E4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x34), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E77C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x51E77C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E710, 0x51E77C);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(esi);
                self.m.w32(esi.wrapping_add(0x34), (ebp));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1C7;
                edx = self.m.r32(eax.wrapping_add(0x38));
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                ecx = ecx & 0x26;
                fl_a = ecx; fl_b = 0;
                let addo = 0x65;
                ecx = ecx.wrapping_add(0x65);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E7A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51E7A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E710, 0x51E7A7);
                self.m.w32(esi.wrapping_add(0x48), (ebx));
                self.m.w32(esi.wrapping_add(0x208), (ebx));
                self.m.w32(esi.wrapping_add(0x198), (ebx));
                self.m.w32(esi.wrapping_add(0x19C), (ebx));
                self.m.w32(esi.wrapping_add(0x1AC), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E7C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x51E7C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E710, 0x51E7C7);
                pc = 0x51E7D4;
                continue;
            }
            0x51E7C9 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x6F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E7D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51E7D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E710, 0x51E7D4);
                pc = 0x51E7D4;
                continue;
            }
            0x51E7D4 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x8144)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x51E8BA; continue; }
                pc = 0x51E7E3;
                continue;
            }
            0x51E7E3 => {
                self.m.w32(eax.wrapping_add(0x8144), (ebx));
                edi = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xEF38)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x51E8BA; continue; }
                pc = 0x51E7FB;
                continue;
            }
            0x51E7FB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E800);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x51E800); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E710, 0x51E800);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E818);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51E818); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E710, 0x51E818);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                edi = self.m.r32(edx.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = 0x6FF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E831);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x51E831); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E710, 0x51E831);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x51E83D; continue; }
                pc = 0x51E839;
                continue;
            }
            0x51E839 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51E899;
                continue;
            }
            0x51E83D => {
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E84D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x51E84D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E710, 0x51E84D);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x51E869; continue; }
                pc = 0x51E859;
                continue;
            }
            0x51E859 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E85F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51E85F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E710, 0x51E85F);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E864);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x51E864); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E710, 0x51E864);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x51E869;
                continue;
            }
            0x51E869 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x51E893; continue; }
                pc = 0x51E876;
                continue;
            }
            0x51E876 => {
                pc = 0x51E880;
                continue;
            }
            0x51E880 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x51E880; continue; }
                pc = 0x51E893;
                continue;
            }
            0x51E893 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51E899;
                continue;
            }
            0x51E899 => {
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E89F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51E89F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E710, 0x51E89F);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E8B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51E8B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E710, 0x51E8B7);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x51E8BA;
                continue;
            }
            0x51E8BA => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51e8c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51e8c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51E8C0, 0);
        let mut pc = 0x51E8C0u32;
        loop {
            match pc {
            0x51E8C0 => {
                ecx = self.m.r32(esi.wrapping_add(0x36C));
                ecx = self.m.r32(ecx.wrapping_add(0x3C));
                eax = 1;
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                ecx = ecx.wrapping_mul(0x51C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628));
                edi = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(edi.wrapping_add(0xD778)); fl_b = 0x1D;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51E907; continue; }
                pc = 0x51E8F4;
                continue;
            }
            0x51E8F4 => {
                fl_a = eax & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x51E907; continue; }
                pc = 0x51E8F8;
                continue;
            }
            0x51E8F8 => {
                eax = !eax;
                edx = edx & eax;
                fl_a = edx; fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628), (edx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51E907 => {
                edx = edx | eax;
                fl_a = edx; fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628), (edx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51e920 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51e920(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51E920, 0);
        let mut pc = 0x51E920u32;
        loop {
            match pc {
            0x51E920 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ebx = self.m.r32(esi.wrapping_add(0x2E0));
                ebp = self.m.r32(esi.wrapping_add(0x2E4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                eax = ebp;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x2EC)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a != fl_b { pc = 0x51E95E; continue; }
                pc = 0x51E94A;
                continue;
            }
            0x51E94A => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x21;
                eax = 0x73;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51E963; continue; }
                pc = 0x51E95E;
                continue;
            }
            0x51E95E => {
                eax = 0x70;
                pc = 0x51E963;
                continue;
            }
            0x51E963 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E977);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x51E977); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E920, 0x51E977);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51E9BB; continue; }
                pc = 0x51E97B;
                continue;
            }
            0x51E97B => {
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
                edx = eax.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x1FC8);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)), (0));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7F18), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7F1C), (ebp));
                pc = 0x51E9BB;
                continue;
            }
            0x51E9BB => {
                fl_a = self.m.r32(esi.wrapping_add(0x2EC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51EA55; continue; }
                pc = 0x51E9C8;
                continue;
            }
            0x51E9C8 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(esi.wrapping_add(0x2EC));
                ebp = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x3D0));
                edx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x384));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                eax = self.m.r32(esp.wrapping_add(0x10));
                ebx = self.m.r32(ecx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51E9F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51E9F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51E920, 0x51E9F1);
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
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x590);
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                esi = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                esi = esi.wrapping_add(0x4628);
                fl_a = esi; fl_b = addo;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                let addo = 0xA;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594)).wrapping_add(0xA)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594)); fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594);
                pc = 0x51EA55;
                continue;
            }
            0x51EA55 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51ea60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51ea60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51EA60, 0);
        let mut pc = 0x51EA60u32;
        loop {
            match pc {
            0x51EA60 => {
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                eax = self.m.r32(esi.wrapping_add(0x170));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0xC), (0x64));
                self.m.w32(esp.wrapping_add(0x10), (0xA6));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EA96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51EA96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EA60, 0x51EA96);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51EAB0; continue; }
                pc = 0x51EA9A;
                continue;
            }
            0x51EA9A => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EAB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51EAB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EA60, 0x51EAB0);
                pc = 0x51EAB0;
                continue;
            }
            0x51EAB0 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x50;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51EAC5; continue; }
                pc = 0x51EABF;
                continue;
            }
            0x51EABF => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x69;
                if fl_a != fl_b { pc = 0x51EAEF; continue; }
                pc = 0x51EAC5;
                continue;
            }
            0x51EAC5 => {
                ecx = eax;
                eax = self.m.r32(ecx.wrapping_add(0x77C4));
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
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EAEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547e70(&mut r) { self.gen_bt.push(0x51EAEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EA60, 0x51EAEF);
                pc = 0x51EAEF;
                continue;
            }
            0x51EAEF => {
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

    /// WA 0x51eb00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51eb00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51EB00, 0);
        let mut pc = 0x51EB00u32;
        loop {
            match pc {
            0x51EB00 => {
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                eax = self.m.r32(esi.wrapping_add(0x36C));
                ecx = self.m.r32(eax.wrapping_add(0x38));
                self.m.w32(esp, (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(8), (8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EB25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51EB25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EB00, 0x51EB25);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51EB3E; continue; }
                pc = 0x51EB29;
                continue;
            }
            0x51EB29 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x59; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EB3E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51EB3E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EB00, 0x51EB3E);
                pc = 0x51EB3E;
                continue;
            }
            0x51EB3E => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(4), (8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EB51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51EB51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EB00, 0x51EB51);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51EB6A; continue; }
                pc = 0x51EB55;
                continue;
            }
            0x51EB55 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EB6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51EB6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EB00, 0x51EB6A);
                pc = 0x51EB6A;
                continue;
            }
            0x51EB6A => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EB7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x51EB7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EB00, 0x51EB7F);
                eax = self.m.r32(esi.wrapping_add(0x36C));
                ecx = self.m.r32(eax.wrapping_add(0x3C));
                edx = self.m.r32(esi.wrapping_add(0xFC));
                self.m.w32(esp, (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(8), (edx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(8), (2));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EBA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51EBA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EB00, 0x51EBA8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51EBC1; continue; }
                pc = 0x51EBAC;
                continue;
            }
            0x51EBAC => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x51; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EBC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51EBC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EB00, 0x51EBC1);
                pc = 0x51EBC1;
                continue;
            }
            0x51EBC1 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EBD6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x51EBD6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EB00, 0x51EBD6);
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51ebe0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51ebe0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51EBE0, 0);
        let mut pc = 0x51EBE0u32;
        loop {
            match pc {
            0x51EBE0 => {
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(4), (8));
                self.m.w32(esp.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EC03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51EC03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EBE0, 0x51EC03);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51EC1C; continue; }
                pc = 0x51EC07;
                continue;
            }
            0x51EC07 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EC1C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51EC1C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EBE0, 0x51EC1C);
                pc = 0x51EC1C;
                continue;
            }
            0x51EC1C => {
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51ec30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51ec30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51EC30, 0);
        let mut pc = 0x51EC30u32;
        loop {
            match pc {
            0x51EC30 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EC3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51EC3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EC30, 0x51EC3C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51EC50; continue; }
                pc = 0x51EC40;
                continue;
            }
            0x51EC40 => {
                edx = self.m.r32(eax);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EC50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51EC50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EC30, 0x51EC50);
                pc = 0x51EC50;
                continue;
            }
            0x51EC50 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6CB;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EC61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x51EC61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EC30, 0x51EC61);
                edx = esi.wrapping_add(0x2F0);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0xFFFFFFEB;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EC76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5480f0(&mut r) { self.gen_bt.push(0x51EC76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EC30, 0x51EC76);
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

    /// WA 0x51ec80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51ec80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51EC80, 0);
        let mut pc = 0x51EC80u32;
        loop {
            match pc {
            0x51EC80 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x34;
                esp = esp.wrapping_sub(0x34);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x4C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edx;
                fl_a = self.m.r32(edi.wrapping_add(0x3B0)); fl_b = 0;
                esi = ecx;
                if fl_a != fl_b { pc = 0x51ECCA; continue; }
                pc = 0x51ECAD;
                continue;
            }
            0x51ECAD => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ECBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x51ECBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EC80, 0x51ECBB);
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10017; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ECCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5150d0(&mut r) { self.gen_bt.push(0x51ECCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EC80, 0x51ECCA);
                pc = 0x51ECCA;
                continue;
            }
            0x51ECCA => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x17);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ECD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51ECD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EC80, 0x51ECD5);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                eax = self.m.r32(edi.wrapping_add(0xFC));
                self.m.w32(esp.wrapping_add(0x34), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x38), (edx));
                edx = self.m.r32(esi.wrapping_add(0x14));
                { let v = 0xD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (0));
                self.m.w32(esp.wrapping_add(0x28), (4));
                self.m.w32(esp.wrapping_add(0x2C), (1));
                self.m.w32(esp.wrapping_add(0x40), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ED3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x51ED3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EC80, 0x51ED3B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0xB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ED4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x51ED4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EC80, 0x51ED4D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x54), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x4C), (0));
                if fl_a == 0 { pc = 0x51ED70; continue; }
                pc = 0x51ED60;
                continue;
            }
            0x51ED60 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ED6E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f4c0(&mut r) { self.gen_bt.push(0x51ED6E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EC80, 0x51ED6E);
                pc = 0x51ED72;
                continue;
            }
            0x51ED70 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x51ED72;
                continue;
            }
            0x51ED72 => {
                ecx = self.m.r32(esp.wrapping_add(0x44));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(eax.wrapping_add(0xB4), (1) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51ed90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51ed90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51ED90, 0);
        let mut pc = 0x51ED90u32;
        loop {
            match pc {
            0x51ED90 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x72A4));
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x2BC;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51EDFC; continue; }
                pc = 0x51EDC0;
                continue;
            }
            0x51EDC0 => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x3C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51EE49; continue; }
                pc = 0x51EDCC;
                continue;
            }
            0x51EDCC => {
                { let v = 0x70F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x4624), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EDE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x51EDE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51ED90, 0x51EDE0);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x7EF4), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51EDFC => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EE07);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51EE07); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51ED90, 0x51EE07);
                { let v = 0x168; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EE13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x51EE13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51ED90, 0x51EE13);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x148; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EE25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x51EE25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51ED90, 0x51EE25);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0));
                if fl_a == 0 { pc = 0x51EE49; continue; }
                pc = 0x51EE38;
                continue;
            }
            0x51EE38 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EE49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe130(&mut r) { self.gen_bt.push(0x51EE49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51ED90, 0x51EE49);
                pc = 0x51EE49;
                continue;
            }
            0x51EE49 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x51ee60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51ee60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51EE60, 0);
        let mut pc = 0x51EE60u32;
        loop {
            match pc {
            0x51EE60 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x3C), (0));
                edx = self.m.r32(eax.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 3;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x51F125; continue; }
                pc = 0x51EE7C;
                continue;
            }
            0x51EE7C => {
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x51F134));
                continue;
            }
            0x51EE83 => {
                edx = self.m.r32(eax.wrapping_add(0x38));
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 3;
                if fl_a > fl_b { pc = 0x51F125; continue; }
                pc = 0x51EE92;
                continue;
            }
            0x51EE92 => {
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x51F144));
                continue;
            }
            0x51EE99 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x3C;
                eax = eax.wrapping_add(0x3C);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EEA4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51dfb0(&mut r) { self.gen_bt.push(0x51EEA4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51EEA4);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51EEB0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x3C;
                eax = eax.wrapping_add(0x3C);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EEBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51e0f0(&mut r) { self.gen_bt.push(0x51EEBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51EEBC);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51EEC8 => {
                let addo = 0x3C;
                eax = eax.wrapping_add(0x3C);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EED3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51ec80(&mut r) { self.gen_bt.push(0x51EED3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51EED3);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51EEDF => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x3C;
                eax = eax.wrapping_add(0x3C);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EEEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51ed90(&mut r) { self.gen_bt.push(0x51EEEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51EEEB);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51EEF7 => {
                edx = self.m.r32(eax.wrapping_add(0x38));
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x51EF24; continue; }
                pc = 0x51EEFF;
                continue;
            }
            0x51EEFF => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x51EEB0; continue; }
                pc = 0x51EF04;
                continue;
            }
            0x51EF04 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x51F125; continue; }
                pc = 0x51EF0D;
                continue;
            }
            0x51EF0D => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x3C;
                eax = eax.wrapping_add(0x3C);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EF18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51e240(&mut r) { self.gen_bt.push(0x51EF18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51EF18);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51EF24 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x3C;
                eax = eax.wrapping_add(0x3C);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EF2F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51e1c0(&mut r) { self.gen_bt.push(0x51EF2F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51EF2F);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51EF3B => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x34;
                eax = eax.wrapping_add(0x34);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EF46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51e2c0(&mut r) { self.gen_bt.push(0x51EF46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51EF46);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51EF52 => {
                edx = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x51F125; continue; }
                pc = 0x51EF61;
                continue;
            }
            0x51EF61 => {
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x51F154));
                continue;
            }
            0x51EF68 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x38;
                eax = eax.wrapping_add(0x38);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EF73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51e350(&mut r) { self.gen_bt.push(0x51EF73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51EF73);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51EF7F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EF84);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51e3e0(&mut r) { self.gen_bt.push(0x51EF84); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51EF84);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51EF90 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EF98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51e480(&mut r) { self.gen_bt.push(0x51EF98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51EF98);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51EFA4 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x70; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EFAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51EFAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51EFAF);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51EFBB => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x6C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EFC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51EFC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51EFC6);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51EFD2 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x75; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EFDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51EFDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51EFDD);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51EFE9 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x6D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51EFF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51EFF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51EFF4);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F000 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x6E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F00B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51F00B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F00B);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F017 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F01E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51e710(&mut r) { self.gen_bt.push(0x51F01E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F01E);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F02A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F02F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51e5c0(&mut r) { self.gen_bt.push(0x51F02F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F02F);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F03B => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F042);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51e670(&mut r) { self.gen_bt.push(0x51F042); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F042);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F04E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F053);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51ea60(&mut r) { self.gen_bt.push(0x51F053); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F053);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F05F => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F06A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51F06A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F06A);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F076 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F07D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51e920(&mut r) { self.gen_bt.push(0x51F07D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F07D);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F089 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F091);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516930(&mut r) { self.gen_bt.push(0x51F091); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F091);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51F0A6; continue; }
                pc = 0x51F095;
                continue;
            }
            0x51F095 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F09A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51eb00(&mut r) { self.gen_bt.push(0x51F09A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F09A);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F0A6 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x74; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F0B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51F0B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F0B1);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F0BD => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x71; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F0C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51F0C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F0C8);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F0D4 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x72; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F0DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51F0DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F0DF);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F0EB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F0F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51e8c0(&mut r) { self.gen_bt.push(0x51F0F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F0F0);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F0FC => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F103);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51e600(&mut r) { self.gen_bt.push(0x51F103); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F103);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F10F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F114);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51ebe0(&mut r) { self.gen_bt.push(0x51F114); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F114);
                self.m.w32(esi.wrapping_add(0x3C), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F120 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F125);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51ec30(&mut r) { self.gen_bt.push(0x51F125); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51EE60, 0x51F125);
                pc = 0x51F125;
                continue;
            }
            0x51F125 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x3C), (1));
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

    /// WA 0x51f1c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51f1c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51F1C0, 0);
        let mut pc = 0x51F1C0u32;
        loop {
            match pc {
            0x51F1C0 => {
                edx = self.m.r32(eax.wrapping_add(0x170));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x51F236; continue; }
                pc = 0x51F1CA;
                continue;
            }
            0x51F1CA => {
                ecx = self.m.r32(eax.wrapping_add(0x36C));
                fl_a = self.m.r32(ecx.wrapping_add(0x30)); fl_b = 2;
                if fl_a != fl_b { pc = 0x51F236; continue; }
                pc = 0x51F1D6;
                continue;
            }
            0x51F1D6 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x34)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51F236; continue; }
                pc = 0x51F1DC;
                continue;
            }
            0x51F1DC => {
                ecx = self.m.r32(eax.wrapping_add(0x2C4));
                self.m.w32(eax.wrapping_add(0x2CC), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x2C8), (2));
                self.m.w32(eax.wrapping_add(0x2D0), (0x1F4));
                self.m.w32(eax.wrapping_add(0x2D4), (edx));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x15;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F236; continue; }
                pc = 0x51F211;
                continue;
            }
            0x51F211 => {
                edx = self.m.r32(eax.wrapping_add(0xFC));
                eax = self.m.r32(eax.wrapping_add(0x100));
                edx = edx.wrapping_mul(0x51C);
                eax = eax.wrapping_mul(0x9C);
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4128), (1));
                pc = 0x51F236;
                continue;
            }
            0x51F236 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51f240 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51f240(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51F240, 0);
        let mut pc = 0x51F240u32;
        loop {
            match pc {
            0x51F240 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x2CC));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x51F342; continue; }
                pc = 0x51F253;
                continue;
            }
            0x51F253 => {
                let addo = 0xFFFFFFEC;
                { let v = (self.m.r32(esi.wrapping_add(0x2D0)).wrapping_add(0xFFFFFFEC)); self.m.w32(esi.wrapping_add(0x2D0), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x2D0)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x2D0)); fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x51F342; continue; }
                pc = 0x51F266;
                continue;
            }
            0x51F266 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C8));
                fl_a = ecx; fl_b = eax;
                self.m.w32(esi.wrapping_add(0x2D0), (0x1F4));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51F28D; continue; }
                pc = 0x51F27A;
                continue;
            }
            0x51F27A => {
                self.m.w32(esi.wrapping_add(0x2C8), (edx));
                self.m.w32(esi.wrapping_add(0x2CC), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F28B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e710(&mut r) { self.gen_bt.push(0x51F28B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F240, 0x51F28B);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F28D => {
                self.m.w32(esi.wrapping_add(0x294), (eax));
                eax = self.m.r32(esi.wrapping_add(0x36C));
                fl_a = eax; fl_b = edx;
                self.m.w32(esi.wrapping_add(0x248), (edx));
                self.m.w32(esi.wrapping_add(0x290), (ecx));
                if fl_a != fl_b { pc = 0x51F2EC; continue; }
                pc = 0x51F2A9;
                continue;
            }
            0x51F2A9 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(edx.wrapping_add(0xD778));
                fl_a = edx; fl_b = 0x2A;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51F2D9; continue; }
                pc = 0x51F2BA;
                continue;
            }
            0x51F2BA => {
                { let v = 0x711; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x4624), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F2CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x51F2CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F240, 0x51F2CE);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x7EF4), (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F2D9 => {
                fl_a = edx; fl_b = 0x82;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F342; continue; }
                pc = 0x51F2E1;
                continue;
            }
            0x51F2E1 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x2C8), (ecx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F2EC => {
                ecx = self.m.r32(eax.wrapping_add(0x30));
                fl_a = ecx; fl_b = 2;
                ecx = ecx.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x51F336; continue; }
                pc = 0x51F2F4;
                continue;
            }
            0x51F2F4 => {
                ecx = self.m.r32(eax.wrapping_add(0x38));
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x51F32C; continue; }
                pc = 0x51F2FC;
                continue;
            }
            0x51F2FC => {
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x51F336; continue; }
                pc = 0x51F301;
                continue;
            }
            0x51F301 => {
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
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F323);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c390(&mut r) { self.gen_bt.push(0x51F323); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F240, 0x51F323);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x2C8)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x2C8), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x2C8)); fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F32C => {
                self.m.w32(esi.wrapping_add(0x248), (0xCCC));
                pc = 0x51F336;
                continue;
            }
            0x51F336 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F33B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c390(&mut r) { self.gen_bt.push(0x51F33B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F240, 0x51F33B);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x2C8)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x2C8), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x2C8)); fl_b = addo;
                pc = 0x51F342;
                continue;
            }
            0x51F342 => {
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

    /// WA 0x51f350 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51f350(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51F350, 0);
        let mut pc = 0x51F350u32;
        loop {
            match pc {
            0x51F350 => {
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x384));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                esi = self.m.r32(eax.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax;
                eax = self.m.r32(esp.wrapping_add(0x34));
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                self.m.w32(esp.wrapping_add(0x20), (esi));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) < 0 { pc = 0x51F4FD; continue; }
                pc = 0x51F39F;
                continue;
            }
            0x51F39F => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x51F4FD; continue; }
                pc = 0x51F3A7;
                continue;
            }
            0x51F3A7 => {
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x77C0));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x51F4FD; continue; }
                pc = 0x51F3B5;
                continue;
            }
            0x51F3B5 => {
                ecx = eax.wrapping_add(esi.wrapping_mul(1));
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x77C4));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x51F4FD; continue; }
                pc = 0x51F3C4;
                continue;
            }
            0x51F3C4 => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                edx = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = edx; fl_b = 0xFC;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F3E5; continue; }
                pc = 0x51F3D9;
                continue;
            }
            0x51F3D9 => {
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x5E0));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x51F4FD; continue; }
                pc = 0x51F3E5;
                continue;
            }
            0x51F3E5 => {
                eax = (self.m.r16(eax.wrapping_add(0xD950)) as u32);
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_add(0x84));
                esi = self.m.r32(ebp.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a == 0 { pc = 0x51F444; continue; }
                pc = 0x51F401;
                continue;
            }
            0x51F401 => {
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_a = edx; fl_b = 0x1F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F41B; continue; }
                pc = 0x51F40C;
                continue;
            }
            0x51F40C => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x51F426;
                continue;
            }
            0x51F41B => {
                eax = ebx;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x2C));
                pc = 0x51F426;
                continue;
            }
            0x51F426 => {
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = (self.m.r16(esp.wrapping_add(0x14)) as u32);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x51F4FD; continue; }
                pc = 0x51F440;
                continue;
            }
            0x51F440 => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x51F444;
                continue;
            }
            0x51F444 => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD99E)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x51F45F; continue; }
                pc = 0x51F450;
                continue;
            }
            0x51F450 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F45F => {
                edi = self.m.r32(edi.wrapping_add(0x380));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = 0x1E4;
                eax = (eax & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xFFFFE000;
                fl_a = eax; fl_b = 0;
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F482);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f65c0(&mut r) { self.gen_bt.push(0x51F482); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F350, 0x51F482);
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x380));
                eax = self.m.r32(eax.wrapping_add(0x528));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                ecx = ecx & 2;
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F4A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb7b0(&mut r) { self.gen_bt.push(0x51F4A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F350, 0x51F4A2);
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x380));
                edx = self.m.r32(eax.wrapping_add(0x528));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esi & 0xFFFFFFFD;
                fl_a = esi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F4C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb7b0(&mut r) { self.gen_bt.push(0x51F4C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F350, 0x51F4C0);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                esi = self.m.r32(edx.wrapping_add(0x380));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 5;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F4EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5ce0(&mut r) { self.gen_bt.push(0x51F4EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F350, 0x51F4EC);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F4FD => {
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
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51f510 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51f510(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51F510, 0);
        let mut pc = 0x51F510u32;
        loop {
            match pc {
            0x51F510 => {
                edx = (edx & !0xFF) | (((self.m.r8(esp.wrapping_add(0xC)) as u32)) & 0xFF);
                fl_a = esp; fl_b = 0x3A0;
                esp = esp.wrapping_sub(0x3A0);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a < fl_b { pc = 0x51F6C1; continue; }
                pc = 0x51F526;
                continue;
            }
            0x51F526 => {
                eax = self.m.r32(esp.wrapping_add(0x3B4));
                ecx = (((self.m.r16(eax.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = ecx; fl_b = self.m.r32(edx.wrapping_add(0x5E4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51F932; continue; }
                pc = 0x51F540;
                continue;
            }
            0x51F540 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x3BC)); fl_b = ebp;
                self.m.w32(esp.wrapping_add(0xC), (0xFFFFFFFF));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51F932; continue; }
                pc = 0x51F556;
                continue;
            }
            0x51F556 => {
                pc = 0x51F560;
                continue;
            }
            0x51F560 => {
                eax = self.m.r32(esi.wrapping_add(0x3C0));
                edx = self.m.r32(esp.wrapping_add(0x3B0));
                ecx = eax.wrapping_add(ebp.wrapping_mul(2));
                eax = (((self.m.r16(edx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                edx = (((self.m.r8(ecx) as u32) as u8 as i8 as i32) as u32);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x3B4));
                edx = (((self.m.r16(edx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                ecx = (((self.m.r8(ecx.wrapping_add(1)) as u32) as u8 as i8 as i32) as u32);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                fl_a = self.m.r32(edx.wrapping_add(0x777C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51F5A7; continue; }
                pc = 0x51F59E;
                continue;
            }
            0x51F59E => {
                fl_a = ecx; fl_b = 8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F67C; continue; }
                pc = 0x51F5A7;
                continue;
            }
            0x51F5A7 => {
                edi = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edi.wrapping_add(0xD94B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x51F5DE; continue; }
                pc = 0x51F5B3;
                continue;
            }
            0x51F5B3 => {
                fl_a = eax; fl_b = 8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F67C; continue; }
                pc = 0x51F5BC;
                continue;
            }
            0x51F5BC => {
                edi = self.m.r32(edx.wrapping_add(0x77C0));
                fl_a = edi; fl_b = 8;
                edi = edi.wrapping_sub(8);
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51F67C; continue; }
                pc = 0x51F5CD;
                continue;
            }
            0x51F5CD => {
                eax = self.m.r32(edx.wrapping_add(0x5E0));
                fl_a = eax; fl_b = 8;
                eax = eax.wrapping_sub(8);
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51F67C; continue; }
                pc = 0x51F5DE;
                continue;
            }
            0x51F5DE => {
                ecx = self.m.r32(esi.wrapping_add(0x3C0));
                eax = (((self.m.r8(ecx.wrapping_add(ebp.wrapping_mul(2)).wrapping_add(1)) as u32) as u8 as i8 as i32) as u32);
                ecx = ecx.wrapping_add(ebp.wrapping_mul(2));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = eax;
                eax = (((self.m.r8(ecx) as u32) as u8 as i8 as i32) as u32);
                edi = edi ^ edx;
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0xC));
                if fl_a >= fl_b { pc = 0x51F68B; continue; }
                pc = 0x51F607;
                continue;
            }
            0x51F607 => {
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F61F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51F61F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F510, 0x51F61F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51F67C; continue; }
                pc = 0x51F623;
                continue;
            }
            0x51F623 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x51F65C; continue; }
                pc = 0x51F629;
                continue;
            }
            0x51F629 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = addo;
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                ebx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F648);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51F648); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F510, 0x51F648);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51F64F; continue; }
                pc = 0x51F64C;
                continue;
            }
            0x51F64C => {
                ebx = edi.wrapping_add(4);
                pc = 0x51F64F;
                continue;
            }
            0x51F64F => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                pc = 0x51F660;
                continue;
            }
            0x51F65C => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x51F660;
                continue;
            }
            0x51F660 => {
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0xC));
                if fl_a >= fl_b { pc = 0x51F67C; continue; }
                pc = 0x51F666;
                continue;
            }
            0x51F666 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x51F67C;
                continue;
            }
            0x51F67C => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esi.wrapping_add(0x3BC));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F560; continue; }
                pc = 0x51F68B;
                continue;
            }
            0x51F68B => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x51F932; continue; }
                pc = 0x51F696;
                continue;
            }
            0x51F696 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x3B0));
                edx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ecx, (eax));
                eax = self.m.r32(esp.wrapping_add(0x3B4));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (edx));
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A0;
                esp = esp.wrapping_add(0x3A0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F6C1 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = eax; fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F82D; continue; }
                pc = 0x51F6D6;
                continue;
            }
            0x51F6D6 => {
                edi = self.m.r32(esp.wrapping_add(0x3B4));
                edi = (((self.m.r16(edi.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(0x5E4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51F932; continue; }
                pc = 0x51F6ED;
                continue;
            }
            0x51F6ED => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 0x16C;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                let addo = 0x7D1;
                ecx = ecx.wrapping_add(0x7D1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if fl_a == 0 { pc = 0x51F711; continue; }
                pc = 0x51F705;
                continue;
            }
            0x51F705 => {
                edx = self.m.r32(esi.wrapping_add(0x3BC));
                self.m.w32(esp.wrapping_add(0xC), (edx));
                pc = 0x51F719;
                continue;
            }
            0x51F711 => {
                self.m.w32(esp.wrapping_add(0xC), (1));
                pc = 0x51F719;
                continue;
            }
            0x51F719 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51F932; continue; }
                pc = 0x51F725;
                continue;
            }
            0x51F725 => {
                eax = self.m.r32(esi.wrapping_add(0x3C0));
                edx = (((self.m.r8(eax.wrapping_add(ebx.wrapping_mul(2))) as u32) as u8 as i8 as i32) as u32);
                ecx = self.m.r32(esp.wrapping_add(0x3B0));
                ecx = (((self.m.r16(ecx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                edi = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_add(ebx.wrapping_mul(2));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x3B4));
                edx = (((self.m.r16(edx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                eax = (((self.m.r8(eax.wrapping_add(1)) as u32) as u8 as i8 as i32) as u32);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                fl_a = self.m.r32(edi.wrapping_add(0x777C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51F77B; continue; }
                pc = 0x51F764;
                continue;
            }
            0x51F764 => {
                fl_a = eax; fl_b = 8;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51F77B; continue; }
                pc = 0x51F769;
                continue;
            }
            0x51F769 => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F932; continue; }
                pc = 0x51F779;
                continue;
            }
            0x51F779 => {
                pc = 0x51F7E1;
                continue;
            }
            0x51F77B => {
                edx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD94B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x51F7C5; continue; }
                pc = 0x51F787;
                continue;
            }
            0x51F787 => {
                ebp = self.m.r32(edx.wrapping_add(0xD778));
                fl_a = ebp; fl_b = 0x35;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F79C; continue; }
                pc = 0x51F792;
                continue;
            }
            0x51F792 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x3B8)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x51F7C5; continue; }
                pc = 0x51F79C;
                continue;
            }
            0x51F79C => {
                fl_a = ebp; fl_b = 0x1A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F7B3; continue; }
                pc = 0x51F7A1;
                continue;
            }
            0x51F7A1 => {
                fl_a = ecx; fl_b = 8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F7E1; continue; }
                pc = 0x51F7A6;
                continue;
            }
            0x51F7A6 => {
                edx = self.m.r32(edi.wrapping_add(0x77C0));
                fl_a = edx; fl_b = 8;
                edx = edx.wrapping_sub(8);
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51F7E1; continue; }
                pc = 0x51F7B3;
                continue;
            }
            0x51F7B3 => {
                fl_a = ebp; fl_b = 0x1F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F7C5; continue; }
                pc = 0x51F7B8;
                continue;
            }
            0x51F7B8 => {
                ecx = self.m.r32(edi.wrapping_add(0x5E0));
                fl_a = ecx; fl_b = 8;
                ecx = ecx.wrapping_sub(8);
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51F7E1; continue; }
                pc = 0x51F7C5;
                continue;
            }
            0x51F7C5 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F7DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51F7DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F510, 0x51F7DD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51F7FC; continue; }
                pc = 0x51F7E1;
                continue;
            }
            0x51F7E1 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0xC));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F725; continue; }
                pc = 0x51F7EE;
                continue;
            }
            0x51F7EE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A0;
                esp = esp.wrapping_add(0x3A0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F7FC => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x3B0));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx, (eax));
                eax = self.m.r32(esp.wrapping_add(0x3B4));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (edx));
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A0;
                esp = esp.wrapping_add(0x3A0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F82D => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                ebx = self.m.r32(esp.wrapping_add(0x3B4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F84D; continue; }
                pc = 0x51F839;
                continue;
            }
            0x51F839 => {
                ecx = self.m.r32(ebx);
                ecx = ecx & 0xFFFF0000;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x3800000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51F932; continue; }
                pc = 0x51F84D;
                continue;
            }
            0x51F84D => {
                eax = (((self.m.r16(ebx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                ebp = self.m.r32(esp.wrapping_add(0x3B0));
                edx = (((self.m.r16(ebp.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F87C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51F87C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F510, 0x51F87C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51F8B9; continue; }
                pc = 0x51F880;
                continue;
            }
            0x51F880 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x777C)); fl_b = 0;
                eax = self.m.r32(esp.wrapping_add(0x1C));
                if fl_a == fl_b { pc = 0x51F899; continue; }
                pc = 0x51F890;
                continue;
            }
            0x51F890 => {
                fl_a = eax; fl_b = 8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F932; continue; }
                pc = 0x51F899;
                continue;
            }
            0x51F899 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp, (ecx));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx, (eax));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A0;
                esp = esp.wrapping_add(0x3A0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F8B9 => {
                edi = 1;
                pc = 0x51F8C0;
                continue;
            }
            0x51F8C0 => {
                eax = (((self.m.r16(ebx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                fl_a = self.m.r32(edx.wrapping_add(0x777C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51F8DB; continue; }
                pc = 0x51F8D6;
                continue;
            }
            0x51F8D6 => {
                fl_a = eax; fl_b = 8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F8FF; continue; }
                pc = 0x51F8DB;
                continue;
            }
            0x51F8DB => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F8F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51F8F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F510, 0x51F8F3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51F940; continue; }
                pc = 0x51F8F7;
                continue;
            }
            0x51F8F7 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x20;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F8C0; continue; }
                pc = 0x51F8FF;
                continue;
            }
            0x51F8FF => {
                edi = 1;
                pc = 0x51F904;
                continue;
            }
            0x51F904 => {
                edx = (((self.m.r16(ebx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                eax = self.m.r32(esi);
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (edx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0x7D1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F926);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51F926); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F510, 0x51F926);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51F940; continue; }
                pc = 0x51F92A;
                continue;
            }
            0x51F92A => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x20;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51F904; continue; }
                pc = 0x51F932;
                continue;
            }
            0x51F932 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A0;
                esp = esp.wrapping_add(0x3A0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51F940 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp, (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx, (ecx));
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A0;
                esp = esp.wrapping_add(0x3A0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51f970 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51f970(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51F970, 0);
        let mut pc = 0x51F970u32;
        loop {
            match pc {
            0x51F970 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xEF38)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51FD2D; continue; }
                pc = 0x51F990;
                continue;
            }
            0x51F990 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F995);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x51F995); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51F995);
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F9AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51F9AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51F9AD);
                eax = self.m.r32(ebp.wrapping_add(0xFC));
                edi = self.m.r32(ebp.wrapping_add(0x2C));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51F9BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f190(&mut r) { self.gen_bt.push(0x51F9BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51F9BE);
                eax = self.m.r32(0x7A0EE0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51F9DE; continue; }
                pc = 0x51F9C7;
                continue;
            }
            0x51F9C7 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x1BF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51F9DE; continue; }
                pc = 0x51F9D3;
                continue;
            }
            0x51F9D3 => {
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = self.m.r32(ecx.wrapping_add(0x1BF8));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x1BF8)));
                fl_a = eax; fl_b = addo;
                pc = 0x51FA03;
                continue;
            }
            0x51F9DE => {
                eax = self.m.r32(0x7A0EDC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51F9FE; continue; }
                pc = 0x51F9E7;
                continue;
            }
            0x51F9E7 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x1BF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51F9FE; continue; }
                pc = 0x51F9F3;
                continue;
            }
            0x51F9F3 => {
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = self.m.r32(ecx.wrapping_add(0x1BF8));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x1BF8)));
                fl_a = eax; fl_b = addo;
                pc = 0x51FA03;
                continue;
            }
            0x51F9FE => {
                eax = self.m.r32(0x699300);
                pc = 0x51FA03;
                continue;
            }
            0x51FA03 => {
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = self.m.r32(ebx);
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x24));
                esi = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664520; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x51FA2D; continue; }
                pc = 0x51FA21;
                continue;
            }
            0x51FA21 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FA28);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51FA28); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FA28);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x51FA93;
                continue;
            }
            0x51FA2D => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FA3E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x51FA3E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FA3E);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51FA5A; continue; }
                pc = 0x51FA4A;
                continue;
            }
            0x51FA4A => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FA50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51FA50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FA50);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FA55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x51FA55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FA55);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x51FA5A;
                continue;
            }
            0x51FA5A => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x51FA84; continue; }
                pc = 0x51FA68;
                continue;
            }
            0x51FA68 => {
                pc = 0x51FA70;
                continue;
            }
            0x51FA70 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51FA70; continue; }
                pc = 0x51FA84;
                continue;
            }
            0x51FA84 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FA90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51FA90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FA90);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x51FA93;
                continue;
            }
            0x51FA93 => {
                eax = self.m.r32(ebx.wrapping_add(0x30));
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x51FB59; continue; }
                pc = 0x51FA9F;
                continue;
            }
            0x51FA9F => {
                fl_a = self.m.r32(ebx.wrapping_add(0x34)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51FB59; continue; }
                pc = 0x51FAA9;
                continue;
            }
            0x51FAA9 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C4));
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x24));
                edi = self.m.r32(edx.wrapping_add(0xEF38));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x700;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x51FAEB; continue; }
                pc = 0x51FACE;
                continue;
            }
            0x51FACE => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FAD3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x51FAD3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FAD3);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x652664; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FAE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51FAE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FAE3);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x51FD15;
                continue;
            }
            0x51FAEB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FAF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x51FAF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FAF0);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x652664; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FB0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x51FB0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FB0A);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51FB26; continue; }
                pc = 0x51FB16;
                continue;
            }
            0x51FB16 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FB1C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51FB1C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FB1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FB21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x51FB21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FB21);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x51FB26;
                continue;
            }
            0x51FB26 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x51FB48; continue; }
                pc = 0x51FB34;
                continue;
            }
            0x51FB34 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51FB34; continue; }
                pc = 0x51FB48;
                continue;
            }
            0x51FB48 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FB54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51FB54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FB54);
                pc = 0x51FD12;
                continue;
            }
            0x51FB59 => {
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x51FD15; continue; }
                pc = 0x51FB62;
                continue;
            }
            0x51FB62 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x38)); fl_b = 3;
                if fl_a != fl_b { pc = 0x51FD15; continue; }
                pc = 0x51FB6C;
                continue;
            }
            0x51FB6C => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x8C)); fl_b = edi;
                if fl_a != fl_b { pc = 0x51FC38; continue; }
                pc = 0x51FB7A;
                continue;
            }
            0x51FB7A => {
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_add(0x2BC)) as u32)) & 0xFF);
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x24));
                let addo = ((1) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = (eax & 0xFF);
                ecx = edi.wrapping_add(1);
                edi = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x701;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x51FBBF; continue; }
                pc = 0x51FBA5;
                continue;
            }
            0x51FBA5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FBAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x51FBAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FBAA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664528; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FBBA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51FBBA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FBBA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x51FC33;
                continue;
            }
            0x51FBBF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FBC4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x51FBC4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FBC4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664528; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FBDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x51FBDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FBDE);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51FBFA; continue; }
                pc = 0x51FBEA;
                continue;
            }
            0x51FBEA => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FBF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51FBF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FBF0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FBF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x51FBF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FBF5);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x51FBFA;
                continue;
            }
            0x51FBFA => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x51FC24; continue; }
                pc = 0x51FC08;
                continue;
            }
            0x51FC08 => {
                pc = 0x51FC10;
                continue;
            }
            0x51FC10 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51FC10; continue; }
                pc = 0x51FC24;
                continue;
            }
            0x51FC24 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FC30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51FC30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FC30);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x51FC33;
                continue;
            }
            0x51FC33 => {
                edi = 1;
                pc = 0x51FC38;
                continue;
            }
            0x51FC38 => {
                eax = self.m.r32(ebx.wrapping_add(0xA4));
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x51FC4C; continue; }
                pc = 0x51FC43;
                continue;
            }
            0x51FC43 => {
                fl_a = eax; fl_b = 5;
                if fl_a != fl_b { pc = 0x51FCF9; continue; }
                pc = 0x51FC4C;
                continue;
            }
            0x51FC4C => {
                fl_a = self.m.r32(ebx.wrapping_add(0xAC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51FCF9; continue; }
                pc = 0x51FC59;
                continue;
            }
            0x51FC59 => {
                fl_a = edi & edi; fl_b = 0;
                eax = 0x650DF8;
                if fl_a != 0 { pc = 0x51FC67; continue; }
                pc = 0x51FC62;
                continue;
            }
            0x51FC62 => {
                eax = 0x65A48C;
                pc = 0x51FC67;
                continue;
            }
            0x51FC67 => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FC7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51FC7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FC7B);
                ecx = self.m.r32(ebp.wrapping_add(0x2C0));
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                esi = self.m.r32(eax.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 0x703;
                ecx = ecx.wrapping_add(0x703);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FCA0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x51FCA0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FCA0);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51FCAD; continue; }
                pc = 0x51FCA9;
                continue;
            }
            0x51FCA9 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51FCED;
                continue;
            }
            0x51FCAD => {
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FCBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x51FCBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FCBD);
                ecx = self.m.r32(0x7A0ED8);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x51FCDD; continue; }
                pc = 0x51FCCA;
                continue;
            }
            0x51FCCA => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FCD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51FCD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FCD0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FCD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x51FCD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FCD5);
                ecx = eax;
                self.m.w32(0x7A0ED8, (ecx));
                pc = 0x51FCDD;
                continue;
            }
            0x51FCDD => {
                eax = 0x779428;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FCE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_439400(&mut r) { self.gen_bt.push(0x51FCE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FCE7);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51FCED;
                continue;
            }
            0x51FCED => {
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FCF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51FCF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FCF3);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x51FCF9;
                continue;
            }
            0x51FCF9 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x51FD15; continue; }
                pc = 0x51FCFD;
                continue;
            }
            0x51FCFD => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xEF38));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x29; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FD12);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51FD12); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FD12);
                pc = 0x51FD12;
                continue;
            }
            0x51FD12 => {
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x51FD15;
                continue;
            }
            0x51FD15 => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xEF38));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FD2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51FD2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51F970, 0x51FD2A);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x51FD2D;
                continue;
            }
            0x51FD2D => {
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

    /// WA 0x51fd40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51fd40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51FD40, 0);
        let mut pc = 0x51FD40u32;
        loop {
            match pc {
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

    /// WA 0x51fd90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51fd90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51FD90, 0);
        let mut pc = 0x51FD90u32;
        loop {
            match pc {
            0x51FD90 => {
                edx = self.m.r32(ecx.wrapping_add(0x36C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edx.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                esi = esi.wrapping_add(0xFFFFFFFF);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 3;
                if fl_a > fl_b { pc = 0x51FE5B; continue; }
                pc = 0x51FDB0;
                continue;
            }
            0x51FDB0 => {
                pc = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x51FE64));
                continue;
            }
            0x51FDB7 => {
                edx = self.m.r32(edx.wrapping_add(0x38));
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 3;
                if fl_a > fl_b { pc = 0x51FE5B; continue; }
                pc = 0x51FDC6;
                continue;
            }
            0x51FDC6 => {
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x51FE74));
                continue;
            }
            0x51FDCD => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FDDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51cb60(&mut r) { self.gen_bt.push(0x51FDDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51FD90, 0x51FDDF);
                pc = 0x51FE43;
                continue;
            }
            0x51FDE1 => {
                edx = self.m.r32(edx.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x10;
                if fl_a > fl_b { pc = 0x51FE5B; continue; }
                pc = 0x51FDEC;
                continue;
            }
            0x51FDEC => {
                edx = (self.m.r8(edx.wrapping_add(0x51FE90)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x51FE84));
                continue;
            }
            0x51FDFA => {
                fl_a = self.m.r32(ecx.wrapping_add(0x1A8)); fl_b = 0;
                edx = self.m.r32(ecx.wrapping_add(0x84));
                self.m.w32(eax, (edx));
                eax = self.m.r32(ecx.wrapping_add(0x88));
                self.m.w32(edi, (eax));
                eax = self.m.r32(ecx.wrapping_add(0x270));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51FE22; continue; }
                pc = 0x51FE19;
                continue;
            }
            0x51FE19 => {
                ecx = 0x20000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = ecx;
                pc = 0x51FE22;
                continue;
            }
            0x51FE22 => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                esi = eax;
                fl_c = (((esi as i32) >> (1 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (1 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FE30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575640(&mut r) { self.gen_bt.push(0x51FE30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51FD90, 0x51FE30);
                edx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(edx, (eax));
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FE3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575670(&mut r) { self.gen_bt.push(0x51FE3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51FD90, 0x51FE3D);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ecx, (eax));
                pc = 0x51FE43;
                continue;
            }
            0x51FE43 => {
                self.m.w32(ebp, (0));
                self.m.w32(ebx, (0));
                eax = 1;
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
            0x51FE5B => {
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

    /// WA 0x51feb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51feb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51FEB0, 0);
        let mut pc = 0x51FEB0u32;
        loop {
            match pc {
            0x51FEB0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x60B728; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FEE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fed50(&mut r) { self.gen_bt.push(0x51FEE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51FEB0, 0x51FEE0);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(esi.wrapping_add(0xFC), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x100), (edx));
                self.m.w32(esi, (0x664530));
                self.m.w32(esi.wrapping_add(0x20), (0x13));
                self.m.w32(esi.wrapping_add(0x108), (ebx));
                self.m.w32(esi.wrapping_add(0x10C), (1));
                self.m.w32(esi.wrapping_add(0x11C), (ebx));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                self.m.w32(esi.wrapping_add(0x114), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x77C0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = ebp;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = eax;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                self.m.w32(esi.wrapping_add(0x138), (ebx));
                self.m.w32(esi.wrapping_add(0x13C), (ebx));
                self.m.w32(esi.wrapping_add(0x140), (ebx));
                self.m.w32(esi.wrapping_add(0x124), (ebx));
                self.m.w32(esi.wrapping_add(0x128), (ebx));
                self.m.w32(esi.wrapping_add(0x12C), (ebx));
                ecx = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esi.wrapping_add(0x118), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x130), (ebx));
                self.m.w32(esi.wrapping_add(0x134), (ebx));
                self.m.w32(esi.wrapping_add(0x120), (ebx));
                self.m.w32(esi.wrapping_add(0x148), (ebx));
                self.m.w32(esi.wrapping_add(0x14C), (ebx));
                eax = self.m.r32(ecx.wrapping_add(0x3600));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x51FFA1; continue; }
                pc = 0x51FF9C;
                continue;
            }
            0x51FF9C => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x51FFD2;
                continue;
            }
            0x51FFA1 => {
                edx = self.m.r32(ecx.wrapping_add(0x3604));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x3600), (eax));
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x600));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2600), (edx));
                edx = self.m.r32(ecx.wrapping_add(0x3604));
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x1600), (eax));
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(0x3604)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(0x3604), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x3604)); fl_b = addo;
                pc = 0x51FFD2;
                continue;
            }
            0x51FFD2 => {
                self.m.w32(esi.wrapping_add(0x104), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51FFE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x51FFE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51FEB0, 0x51FFE6);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0x7E40)) as u32)) & 0xFF);
                edi = self.m.r32(esp.wrapping_add(0x34));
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
                ecx = ecx | 0x420C06;
                fl_a = ecx; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x144), (ecx));
                self.m.w32(esi.wrapping_add(0x34), (2));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520026);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x520026); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51FEB0, 0x520026);
                eax = self.m.r32(esp.wrapping_add(0x38));
                edx = self.m.r32(esi.wrapping_add(0x144));
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                self.m.w32(esi.wrapping_add(0x90), (eax));
                self.m.w32(esi.wrapping_add(0x34), (edx));
                eax = edi.wrapping_add(ebp.wrapping_mul(1));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x94), (ecx));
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
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xC000);
                eax = 1;
                { let v = 0x184; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x54), (ecx));
                self.m.w32(esi.wrapping_add(0x6C), (0x9999));
                self.m.w32(esi.wrapping_add(0x70), (0x6666));
                self.m.w32(esi.wrapping_add(0xA8), (0x20000));
                self.m.w32(esi.wrapping_add(0x40), (eax));
                self.m.w32(esi.wrapping_add(0x3C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5200A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5200A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51FEB0, 0x5200A0);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x164; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5200B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5200B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51FEB0, 0x5200B1);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5200DD; continue; }
                pc = 0x5200B8;
                continue;
            }
            0x5200B8 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(edi, (0x6640CC));
                self.m.w32(edi.wrapping_add(4), (eax));
                self.m.w32(edi.wrapping_add(0xC), (ebx));
                self.m.w32(edi.wrapping_add(0x10), (ebx));
                self.m.w32(edi.wrapping_add(0x14), (ebx));
                self.m.w32(edi.wrapping_add(0x18), (ebx));
                self.m.w32(edi.wrapping_add(8), (ebx));
                self.m.w32(edi.wrapping_add(0x1C), (ebx));
                self.m.w32(edi.wrapping_add(0x20), (ebx));
                ecx = edi;
                pc = 0x5200DF;
                continue;
            }
            0x5200DD => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5200DF;
                continue;
            }
            0x5200DF => {
                eax = esp.wrapping_add(0x30);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x150), (ecx));
                self.m.w32(esi.wrapping_add(0x158), (ebx));
                self.m.w32(esi.wrapping_add(0x154), (ebx));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520102);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520102); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51FEB0, 0x520102);
                ecx = self.m.r32(esi.wrapping_add(0x150));
                self.m.w32(esi.wrapping_add(0x138), (ebx));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520115);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520115); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51FEB0, 0x520115);
                ecx = self.m.r32(esi.wrapping_add(0x150));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x94; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520127);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520127); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51FEB0, 0x520127);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x8C), (ebx));
                self.m.w32(esi.wrapping_add(0x44), (0x80));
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
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
