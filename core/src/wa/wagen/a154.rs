//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x550100 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_550100(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x550100, 0);
        let mut pc = 0x550100u32;
        loop {
            match pc {
            0x550100 => {
                edx = self.m.r32(ecx.wrapping_add(0x34));
                eax = 0x66666667;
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
                let addo = eax;
                { let v = (self.m.r32(ecx.wrapping_add(0x5C)).wrapping_add(eax)); self.m.w32(ecx.wrapping_add(0x5C), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x5C)); fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x5C));
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x550133; continue; }
                pc = 0x550126;
                continue;
            }
            0x550126 => {
                self.m.w16(ecx.wrapping_add(0x5E), (0) as u16);
                eax = ecx;
                pc = 0x550140;
                continue;
            }
            0x550133 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x550140 => {
                fl_a = self.m.r32(eax.wrapping_add(0x6C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x550191; continue; }
                pc = 0x550146;
                continue;
            }
            0x550146 => {
                ecx = self.m.r32(eax.wrapping_add(0x34));
                fl_a = ecx; fl_b = 0xC000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x550158; continue; }
                pc = 0x550151;
                continue;
            }
            0x550151 => {
                edx = 0xC;
                pc = 0x550175;
                continue;
            }
            0x550158 => {
                fl_a = ecx; fl_b = 0x8000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x550167; continue; }
                pc = 0x550160;
                continue;
            }
            0x550160 => {
                edx = 0xD;
                pc = 0x550175;
                continue;
            }
            0x550167 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 0x4000;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                let addo = 0xE;
                edx = edx.wrapping_add(0xE);
                fl_a = edx; fl_b = addo;
                pc = 0x550175;
                continue;
            }
            0x550175 => {
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (((self.m.r16(eax.wrapping_add(0x46)) as u32) as u16 as i16 as i32) as u32);
                eax = (((self.m.r16(eax.wrapping_add(0x42)) as u32) as u16 as i16 as i32) as u32);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0xC));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55018F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55018F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550100, 0x55018F);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x550191;
                continue;
            }
            0x550191 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x550140 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_550140(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x550140, 0);
        let mut pc = 0x550140u32;
        loop {
            match pc {
            0x550140 => {
                fl_a = self.m.r32(eax.wrapping_add(0x6C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x550191; continue; }
                pc = 0x550146;
                continue;
            }
            0x550146 => {
                ecx = self.m.r32(eax.wrapping_add(0x34));
                fl_a = ecx; fl_b = 0xC000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x550158; continue; }
                pc = 0x550151;
                continue;
            }
            0x550151 => {
                edx = 0xC;
                pc = 0x550175;
                continue;
            }
            0x550158 => {
                fl_a = ecx; fl_b = 0x8000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x550167; continue; }
                pc = 0x550160;
                continue;
            }
            0x550160 => {
                edx = 0xD;
                pc = 0x550175;
                continue;
            }
            0x550167 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 0x4000;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                let addo = 0xE;
                edx = edx.wrapping_add(0xE);
                fl_a = edx; fl_b = addo;
                pc = 0x550175;
                continue;
            }
            0x550175 => {
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (((self.m.r16(eax.wrapping_add(0x46)) as u32) as u16 as i16 as i32) as u32);
                eax = (((self.m.r16(eax.wrapping_add(0x42)) as u32) as u16 as i16 as i32) as u32);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0xC));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55018F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55018F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550140, 0x55018F);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x550191;
                continue;
            }
            0x550191 => {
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
    pub(in crate::wa) fn f_5501a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5501A0, 0);
        let mut pc = 0x5501A0u32;
        loop {
            match pc {
            0x5501A0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x44;
                esp = esp.wrapping_sub(0x44);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x1A;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                if fl_a > fl_b { pc = 0x5506AE; continue; }
                pc = 0x5501BD;
                continue;
            }
            0x5501BD => {
                eax = (self.m.r8(eax.wrapping_add(0x5506D0)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5506B8));
                continue;
            }
            0x5501CB => {
                self.m.w32(ebx.wrapping_add(0x6C), (0));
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
            0x5501DB => {
                fl_a = self.m.r32(ebx.wrapping_add(0xA0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5506AE; continue; }
                pc = 0x5501E8;
                continue;
            }
            0x5501E8 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xD998));
                fl_a = self.m.r32(ebx.wrapping_add(0x34)); fl_b = eax;
                { let v = (self.m.r32(ebx.wrapping_add(0x34)).wrapping_sub(eax)); self.m.w32(ebx.wrapping_add(0x34), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x34)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5506AE; continue; }
                pc = 0x550204;
                continue;
            }
            0x550204 => {
                self.m.w32(ebx.wrapping_add(0x34), (0xFFFF));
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
            0x550214 => {
                eax = (eax & !0xFF) | (((self.m.r8(ebx.wrapping_add(0xB1)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) < 0 { pc = 0x55022A; continue; }
                pc = 0x55021E;
                continue;
            }
            0x55021E => {
                ecx = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x550381;
                continue;
            }
            0x55022A => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0xA0)); fl_b = edi;
                if fl_a == fl_b { pc = 0x55023C; continue; }
                pc = 0x550234;
                continue;
            }
            0x550234 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x9C)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x550248; continue; }
                pc = 0x55023C;
                continue;
            }
            0x55023C => {
                edx = 0xC;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550248);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x550248); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x550248);
                pc = 0x550248;
                continue;
            }
            0x550248 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55024F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54fe20(&mut r) { self.gen_bt.push(0x55024F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x55024F);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                ecx = 0x10000;
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x34));
                ecx = ecx.wrapping_sub(self.m.r32(ebx.wrapping_add(0x34)));
                eax = 0x2AAAAAAB;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x51E);
                let addo = ecx;
                { let v = (self.m.r32(ebx.wrapping_add(0x50)).wrapping_add(ecx)); self.m.w32(ebx.wrapping_add(0x50), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x50)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x50));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x550287; continue; }
                pc = 0x55027C;
                continue;
            }
            0x55027C => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x267; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550287);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54fd40(&mut r) { self.gen_bt.push(0x550287); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x550287);
                pc = 0x550287;
                continue;
            }
            0x550287 => {
                eax = self.m.r32(ebx.wrapping_add(0x60));
                fl_a = eax; fl_b = edi;
                self.m.w16(ebx.wrapping_add(0x52), ((edi & 0xFFFF)) as u16);
                if fl_a == fl_b { pc = 0x55029F; continue; }
                pc = 0x550292;
                continue;
            }
            0x550292 => {
                let addo = 0xFFFFFFEC;
                eax = eax.wrapping_add(0xFFFFFFEC);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edi;
                self.m.w32(ebx.wrapping_add(0x60), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55029F; continue; }
                pc = 0x55029C;
                continue;
            }
            0x55029C => {
                self.m.w32(ebx.wrapping_add(0x60), (edi));
                pc = 0x55029F;
                continue;
            }
            0x55029F => {
                fl_a = self.m.r32(ebx.wrapping_add(0x60)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5502BE; continue; }
                pc = 0x5502A4;
                continue;
            }
            0x5502A4 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x5CC));
                let addo = self.m.r32(ebx.wrapping_add(0x9C));
                eax = eax.wrapping_add(self.m.r32(ebx.wrapping_add(0x9C)));
                fl_a = eax; fl_b = addo;
                fl_a = (((eax & 0xFF) & 0xF) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5502BE; continue; }
                pc = 0x5502B7;
                continue;
            }
            0x5502B7 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5502BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54fad0(&mut r) { self.gen_bt.push(0x5502BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x5502BE);
                pc = 0x5502BE;
                continue;
            }
            0x5502BE => {
                eax = self.m.r32(ebx.wrapping_add(0x30));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55039B; continue; }
                pc = 0x5502C9;
                continue;
            }
            0x5502C9 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x34)); fl_b = 0x1999;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55039B; continue; }
                pc = 0x5502D6;
                continue;
            }
            0x5502D6 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x9C)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55039B; continue; }
                pc = 0x5502E2;
                continue;
            }
            0x5502E2 => {
                let addo = 0x14;
                eax = eax.wrapping_add(0x14);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x98));
                self.m.w32(ebx.wrapping_add(0x30), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55039B; continue; }
                pc = 0x5502F4;
                continue;
            }
            0x5502F4 => {
                edx = self.m.r32(ebx.wrapping_add(0x44));
                eax = self.m.r32(ebx.wrapping_add(0x48));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                esi = ebx.wrapping_add(0x78);
                ecx = 0xC;
                edi = esp.wrapping_add(0x20);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                fl_a = self.m.r32(esp.wrapping_add(0x44)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x44)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x44), v); }
                ecx = self.m.r32(ebx.wrapping_add(0x40));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x4C));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x88)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                self.m.w8(ebx.wrapping_add(0xB0), (0) as u8);
                edi = esp.wrapping_add(0x20);
                esi = ebx;
                if fl_a != fl_b { pc = 0x550372; continue; }
                pc = 0x550351;
                continue;
            }
            0x550351 => {
                self.m.w32(esp.wrapping_add(0x30), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55035E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f940(&mut r) { self.gen_bt.push(0x55035E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x55035E);
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0x10)) as u32)) & 0xFF);
                self.m.w8(ebx.wrapping_add(0xB1), ((eax & 0xFF)) as u8);
                self.m.w32(esp.wrapping_add(0x30), (1));
                pc = 0x55037C;
                continue;
            }
            0x550372 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x10)) as u32)) & 0xFF);
                self.m.w8(ebx.wrapping_add(0xB1), ((ecx & 0xFF)) as u8);
                pc = 0x55037C;
                continue;
            }
            0x55037C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550381);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f940(&mut r) { self.gen_bt.push(0x550381); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x550381);
                pc = 0x550381;
                continue;
            }
            0x550381 => {
                self.m.w8(ebx.wrapping_add(0xB1), (0xFF) as u8);
                self.m.w32(ebx.wrapping_add(0x30), (0xFFFFFFFF));
                self.m.w32(ebx.wrapping_add(0x9C), (0));
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55039B;
                continue;
            }
            0x55039B => {
                eax = self.m.r32(ebx.wrapping_add(0xA0));
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5503B1; continue; }
                pc = 0x5503A5;
                continue;
            }
            0x5503A5 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5503B1; continue; }
                pc = 0x5503AB;
                continue;
            }
            0x5503AB => {
                edx = self.m.r32(ebx.wrapping_add(0x3C));
                fl_a = self.m.r32(ebx.wrapping_add(0x34)); fl_b = edx;
                { let v = (self.m.r32(ebx.wrapping_add(0x34)).wrapping_sub(edx)); self.m.w32(ebx.wrapping_add(0x34), v); }
                pc = 0x5503B1;
                continue;
            }
            0x5503B1 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x34)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x550414; continue; }
                pc = 0x5503B6;
                continue;
            }
            0x5503B6 => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0xB0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x550414; continue; }
                pc = 0x5503BF;
                continue;
            }
            0x5503BF => {
                edx = self.m.r32(ebx.wrapping_add(0x44));
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = edx;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x5E0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x550428; continue; }
                pc = 0x5503D2;
                continue;
            }
            0x5503D2 => {
                edx = self.m.r32(ebx.wrapping_add(0x9C));
                eax = edx.wrapping_mul(4).wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x262; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5503EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54fd40(&mut r) { self.gen_bt.push(0x5503EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x5503EC);
                esi = self.m.r32(ebx.wrapping_add(0x44));
                edi = self.m.r32(ebx.wrapping_add(0x40));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x37; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550407);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x550407); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x550407);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x550414; continue; }
                pc = 0x55040B;
                continue;
            }
            0x55040B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550414);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546eb0(&mut r) { self.gen_bt.push(0x550414); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x550414);
                pc = 0x550414;
                continue;
            }
            0x550414 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55041F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55041F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x55041F);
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
            0x550428 => {
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                let addo = 0x5E3;
                ecx = ecx.wrapping_add(0x5E3);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = edi;
                self.m.w32(ebx.wrapping_add(0x38), (ecx));
                if fl_a != fl_b { pc = 0x550449; continue; }
                pc = 0x55043E;
                continue;
            }
            0x55043E => {
                ecx = self.m.r32(ebx.wrapping_add(0x40));
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550449);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x550449); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x550449);
                pc = 0x550449;
                continue;
            }
            0x550449 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550451);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507ce0(&mut r) { self.gen_bt.push(0x550451); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x550451);
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x54), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550464);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507ce0(&mut r) { self.gen_bt.push(0x550464); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x550464);
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                fl_a = self.m.r32(ebx.wrapping_add(0xA0)); fl_b = edi;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w32(ebx.wrapping_add(0x58), (eax));
                if fl_a != fl_b { pc = 0x550494; continue; }
                pc = 0x550477;
                continue;
            }
            0x550477 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x68)); fl_b = edi;
                if fl_a == fl_b { pc = 0x55048D; continue; }
                pc = 0x55047C;
                continue;
            }
            0x55047C => {
                fl_a = self.m.r32(ebx.wrapping_add(0x64)); fl_b = edi;
                if fl_a == fl_b { pc = 0x55048D; continue; }
                pc = 0x550481;
                continue;
            }
            0x550481 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550488);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_550140(&mut r) { self.gen_bt.push(0x550488); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x550488);
                self.m.w32(ebx.wrapping_add(0x64), (edi));
                pc = 0x550494;
                continue;
            }
            0x55048D => {
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550494);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_550100(&mut r) { self.gen_bt.push(0x550494); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x550494);
                pc = 0x550494;
                continue;
            }
            0x550494 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x64)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5506AE; continue; }
                pc = 0x55049D;
                continue;
            }
            0x55049D => {
                eax = self.m.r32(ebx.wrapping_add(0x4C));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(ebx.wrapping_add(0x48));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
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
                fl_a = ecx; fl_b = 0x50000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5506AE; continue; }
                pc = 0x5504BD;
                continue;
            }
            0x5504BD => {
                self.m.w32(ebx.wrapping_add(0x64), (edi));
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
            0x5504C9 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edi = self.m.r32(eax.wrapping_add(0x528));
                esi = self.m.r32(eax.wrapping_add(0x8150));
                eax = self.m.r32(edi.wrapping_add(0x230));
                ecx = self.m.r32(ebx.wrapping_add(0x48));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = 0xE666;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = 0xFFDC;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(ebx.wrapping_add(0x40));
                eax = eax.wrapping_add(self.m.r32(ebx.wrapping_add(0x40)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(edi.wrapping_add(0x22C));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x4C));
                eax = eax.wrapping_add(edx.wrapping_mul(2));
                edx = 0xE666;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = 0xFFDC;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                let addo = self.m.r32(ebx.wrapping_add(0x44));
                edi = edi.wrapping_add(self.m.r32(ebx.wrapping_add(0x44)));
                fl_a = edi; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x64)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (edi));
                if fl_a == fl_b { pc = 0x5505DF; continue; }
                pc = 0x550553;
                continue;
            }
            0x550553 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x55055C; continue; }
                pc = 0x550557;
                continue;
            }
            0x550557 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x4C)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x550572; continue; }
                pc = 0x55055C;
                continue;
            }
            0x55055C => {
                edi = self.m.r32(ebx.wrapping_add(0x4C));
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550568);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x550568); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x550568);
                edi = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ebx.wrapping_add(0xAC), (eax));
                pc = 0x550572;
                continue;
            }
            0x550572 => {
                eax = self.m.r32(ebx.wrapping_add(0x4C));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(ebx.wrapping_add(0x48));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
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
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x55059A; continue; }
                pc = 0x550596;
                continue;
            }
            0x550596 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5505A8;
                continue;
            }
            0x55059A => {
                fl_a = eax; fl_b = 0x30000;
                edx = 0x30000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5505A8; continue; }
                pc = 0x5505A6;
                continue;
            }
            0x5505A6 => {
                edx = eax;
                pc = 0x5505A8;
                continue;
            }
            0x5505A8 => {
                eax = self.m.r32(ebx.wrapping_add(0xAC));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = 0x7B;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0xA8));
                let addo = 0x110000;
                edx = edx.wrapping_add(0x110000);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5505D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f30(&mut r) { self.gen_bt.push(0x5505D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x5505D6);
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
            0x5505DF => {
                ecx = self.m.r32(ebx.wrapping_add(0x34));
                eax = self.m.r32(ebx.wrapping_add(0x58));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                edi = self.m.r32(ebx.wrapping_add(0x54));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                edx = ecx;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = 0x81;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = self.m.r32(esp.wrapping_add(0x10));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                let addo = self.m.r32(esp.wrapping_add(0x18));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = edi; fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0xA8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x110000;
                eax = eax.wrapping_add(0x110000);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x38));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55063F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f30(&mut r) { self.gen_bt.push(0x55063F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x55063F);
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
            0x550648 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                esi = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(esi.wrapping_add(0xD778)); fl_b = 0x134;
                edi = self.m.r32(ebp.wrapping_add(0x14));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55069C; continue; }
                pc = 0x55065D;
                continue;
            }
            0x55065D => {
                ecx = self.m.r32(edi.wrapping_add(0x18));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55069C; continue; }
                pc = 0x550664;
                continue;
            }
            0x550664 => {
                eax = self.m.r32(ebx.wrapping_add(0xA4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55069C; continue; }
                pc = 0x55066E;
                continue;
            }
            0x55066E => {
                fl_a = (((self.m.r8(esi.wrapping_add(0xD95D)) as u32)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a < fl_b { pc = 0x55069C; continue; }
                pc = 0x550677;
                continue;
            }
            0x550677 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0xD95C)) as u32)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a >= fl_b { pc = 0x55069C; continue; }
                pc = 0x550680;
                continue;
            }
            0x550680 => {
                ecx = ecx.wrapping_mul(0x51C);
                eax = eax.wrapping_mul(0x51C);
                ecx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                if fl_a != fl_b { pc = 0x5506AE; continue; }
                pc = 0x55069C;
                continue;
            }
            0x55069C => {
                edx = self.m.r32(edi.wrapping_add(8));
                eax = self.m.r32(edi.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5506AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5506f0(&mut r) { self.gen_bt.push(0x5506AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5501A0, 0x5506AE);
                pc = 0x5506AE;
                continue;
            }
            0x5506AE => {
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

    /// WA 0x5506f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5506f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5506F0, 0);
        let mut pc = 0x5506F0u32;
        loop {
            match pc {
            0x5506F0 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x20));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x5F0));
                edi = edi.wrapping_mul(self.m.r32(esp.wrapping_add(0x20)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_c = ((edi as u64) >> (32 - 18)) as u32 & 1;
                edi = edi.wrapping_shl(0x12 & 31);
                fl_a = edi; fl_b = 0;
                if fl_a == 0 { pc = 0x55087F; continue; }
                pc = 0x550714;
                continue;
            }
            0x550714 => {
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1AB;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5507CA; continue; }
                pc = 0x550727;
                continue;
            }
            0x550727 => {
                ecx = self.m.r32(esi.wrapping_add(0x40));
                eax = ecx;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x550741; continue; }
                pc = 0x550732;
                continue;
            }
            0x550732 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55074E; continue; }
                pc = 0x550736;
                continue;
            }
            0x550736 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55074E; continue; }
                pc = 0x55073A;
                continue;
            }
            0x55073A => {
                ebx = 0x80000000;
                pc = 0x550750;
                continue;
            }
            0x550741 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x55074E; continue; }
                pc = 0x550745;
                continue;
            }
            0x550745 => {
                fl_a = eax & eax; fl_b = 0;
                ebx = 0x7FFFFFFF;
                if (fl_a as i32) < 0 { pc = 0x550750; continue; }
                pc = 0x55074E;
                continue;
            }
            0x55074E => {
                ebx = eax;
                pc = 0x550750;
                continue;
            }
            0x550750 => {
                ecx = self.m.r32(esi.wrapping_add(0x44));
                eax = ecx;
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                if (fl_a as i32) >= 0 { pc = 0x55076E; continue; }
                pc = 0x55075F;
                continue;
            }
            0x55075F => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55077B; continue; }
                pc = 0x550763;
                continue;
            }
            0x550763 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55077B; continue; }
                pc = 0x550767;
                continue;
            }
            0x550767 => {
                eax = 0x80000000;
                pc = 0x55077B;
                continue;
            }
            0x55076E => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x55077B; continue; }
                pc = 0x550772;
                continue;
            }
            0x550772 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x55077B; continue; }
                pc = 0x550776;
                continue;
            }
            0x550776 => {
                eax = 0x7FFFFFFF;
                pc = 0x55077B;
                continue;
            }
            0x55077B => {
                self.m.w32(esp.wrapping_add(0x14), (eax));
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
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax.wrapping_add(ecx.wrapping_mul(1));
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x5507B3; continue; }
                pc = 0x5507A4;
                continue;
            }
            0x5507A4 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5507B3; continue; }
                pc = 0x5507A8;
                continue;
            }
            0x5507A8 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5507B3; continue; }
                pc = 0x5507AC;
                continue;
            }
            0x5507AC => {
                ecx = 0x80000000;
                pc = 0x5507EC;
                continue;
            }
            0x5507B3 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5507C6; continue; }
                pc = 0x5507B7;
                continue;
            }
            0x5507B7 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5507C6; continue; }
                pc = 0x5507BB;
                continue;
            }
            0x5507BB => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5507C6; continue; }
                pc = 0x5507BF;
                continue;
            }
            0x5507BF => {
                ecx = 0x7FFFFFFF;
                pc = 0x5507EC;
                continue;
            }
            0x5507C6 => {
                ecx = edx;
                pc = 0x5507EC;
                continue;
            }
            0x5507CA => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                ebx = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x14), (eax));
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
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                pc = 0x5507EC;
                continue;
            }
            0x5507EC => {
                fl_a = ecx; fl_b = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x55087F; continue; }
                pc = 0x5507F4;
                continue;
            }
            0x5507F4 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55087F; continue; }
                pc = 0x5507FC;
                continue;
            }
            0x5507FC => {
                if (fl_a as i32) >= 0 { pc = 0x550800; continue; }
                pc = 0x5507FE;
                continue;
            }
            0x5507FE => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x550800;
                continue;
            }
            0x550800 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edi; fl_b = ecx;
                edi = edi.wrapping_sub(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550809);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x550809); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5506F0, 0x550809);
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edi = eax;
                edi = (edi >> 16) | (edx.wrapping_shl(16));
                fl_a = edi; fl_b = 0;
                ecx = edi;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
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
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x34)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x34), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x34)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x34)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x550843; continue; }
                pc = 0x55083C;
                continue;
            }
            0x55083C => {
                self.m.w32(esi.wrapping_add(0x34), (0xFFFF));
                pc = 0x550843;
                continue;
            }
            0x550843 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5C4));
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550853);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x550853); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5506F0, 0x550853);
                eax = self.m.r32(esp.wrapping_add(0x10));
                eax = eax.wrapping_mul(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x48)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x48), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x48)); fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_mul(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x4C)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x4C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x4C)); fl_b = addo;
                self.m.w32(esi.wrapping_add(0x64), (1));
                self.m.w32(esi.wrapping_add(0x68), (0));
                pc = 0x55087F;
                continue;
            }
            0x55087F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x550890 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_550890(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x550890, 0);
        let mut pc = 0x550890u32;
        loop {
            match pc {
            0x550890 => {
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5508A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x5508A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550890, 0x5508A7);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                edx = self.m.r32(ebp.wrapping_add(8));
                edi = ebx.wrapping_add(0x3C);
                ecx = 7;
                esi = esp.wrapping_add(0x18);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                edi = ebx.wrapping_add(0x58);
                ecx = 0xB;
                esi = ebp;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                self.m.w32(ebx.wrapping_add(0x34), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x30), (edx));
                ecx = 0xFFFFFFF4;
                self.m.w32(ebx, (0x669DF4));
                self.m.w32(ebx.wrapping_add(0x20), (0x1A));
                self.m.w32(ebx.wrapping_add(0x38), (0));
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5508FC; continue; }
                pc = 0x5508F6;
                continue;
            }
            0x5508F6 => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x5508FC;
                continue;
            }
            0x5508FC => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55090D; continue; }
                pc = 0x550907;
                continue;
            }
            0x550907 => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x55090D;
                continue;
            }
            0x55090D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x550920 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_550920(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x550920, 0);
        let mut pc = 0x550920u32;
        loop {
            match pc {
            0x550920 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550929);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5469c0(&mut r) { self.gen_bt.push(0x550929); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550920, 0x550929);
                self.m.w32(edi, (0x669DF4));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                eax = self.m.r32(esi.wrapping_add(0xC));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5509B4; continue; }
                pc = 0x550945;
                continue;
            }
            0x550945 => {
                ecx = eax.wrapping_add(3);
                eax = self.m.r32(esi);
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(eax);
                self.m.w32(edi.wrapping_add(0x30), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(edi.wrapping_add(0x34), (edx));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(edi.wrapping_add(0x38), (ecx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(edi.wrapping_add(0x3C), (edx));
                eax = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(edi.wrapping_add(0x40), (eax));
                ecx = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                let addo = 0x17;
                ecx = ecx.wrapping_add(0x17);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55098B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5238e0(&mut r) { self.gen_bt.push(0x55098B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550920, 0x55098B);
                self.m.w32(edi.wrapping_add(0x44), (eax));
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(0x48);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5509AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5509AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550920, 0x5509AA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x3C;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x3C)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = edi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5509B4 => {
                ecx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = 0x54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5509CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5509CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550920, 0x5509CD);
                let addo = 0x54;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x54)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                eax = edi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5509e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5509e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5509E0, 0);
        let mut pc = 0x5509E0u32;
        loop {
            match pc {
            0x5509E0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5509EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562710(&mut r) { self.gen_bt.push(0x5509EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5509E0, 0x5509EF);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (2) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (0x1A) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x550A53; continue; }
                pc = 0x550A1E;
                continue;
            }
            0x550A1E => {
                edx = ebx.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x14;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550A2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x550A2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5509E0, 0x550A2C);
                eax = self.m.r32(ebx.wrapping_add(0x44));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550A34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x550A34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5509E0, 0x550A34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550A3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x550A3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5509E0, 0x550A3C);
                let addo = 0x48;
                ebx = ebx.wrapping_add(0x48);
                fl_a = ebx; fl_b = addo;
                edi = 0x3C;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550A4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x550A4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5509E0, 0x550A4A);
                eax = edi.wrapping_sub(0x3B);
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
            0x550A53 => {
                let addo = 0x30;
                ebx = ebx.wrapping_add(0x30);
                fl_a = ebx; fl_b = addo;
                edi = 0x54;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550A61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x550A61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5509E0, 0x550A61);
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

    /// WA 0x550a70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_550a70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x550A70, 0);
        let mut pc = 0x550A70u32;
        loop {
            match pc {
            0x550A70 => {
                fl_a = esp; fl_b = 0x418;
                esp = esp.wrapping_sub(0x418);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                let addo = 0xD924;
                eax = eax.wrapping_add(0xD924);
                fl_a = eax; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (eax));
                eax = self.m.r32(esi.wrapping_add(0x58));
                fl_a = eax & eax; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x550AA2; continue; }
                pc = 0x550A8F;
                continue;
            }
            0x550A8F => {
                eax = eax.wrapping_mul(0x51C);
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x550AAA;
                continue;
            }
            0x550AA2 => {
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                pc = 0x550AAA;
                continue;
            }
            0x550AAA => {
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0x7E40)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                ebp = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = 0; fl_b = ebp;
                ebp = 0u32.wrapping_sub(ebp);
                ebp = ebp & 0x20;
                fl_a = ebp; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                eax = self.m.r32(ecx.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                edx = edx & 0x10;
                fl_a = edx; fl_b = 0;
                ebp = ebp | edx;
                fl_a = ebp; fl_b = 0;
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                ebp = ebp | 0x21C0C;
                fl_a = ebp; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x550AE0;
                continue;
            }
            0x550AE0 => {
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x550AF3; continue; }
                pc = 0x550AE4;
                continue;
            }
            0x550AE4 => {
                edx = self.m.r32(eax.wrapping_add(0xC));
                edi = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(4)));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x550AE0; continue; }
                pc = 0x550AF1;
                continue;
            }
            0x550AF1 => {
                pc = 0x550B00;
                continue;
            }
            0x550AF3 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x550BA5; continue; }
                pc = 0x550AFB;
                continue;
            }
            0x550AFB => {
                pc = 0x550B00;
                continue;
            }
            0x550B00 => {
                ecx = self.m.r32(edi.wrapping_add(0x30));
                eax = 1;
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                fl_a = ebp & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x550B76; continue; }
                pc = 0x550B0E;
                continue;
            }
            0x550B0E => {
                eax = self.m.r32(esi.wrapping_add(0x30));
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x84));
                eax = eax.wrapping_sub(self.m.r32(edi.wrapping_add(0x84)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x40000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x550B76; continue; }
                pc = 0x550B23;
                continue;
            }
            0x550B23 => {
                eax = self.m.r32(esi.wrapping_add(0x34));
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x88));
                eax = eax.wrapping_sub(self.m.r32(edi.wrapping_add(0x88)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x140000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x550B76; continue; }
                pc = 0x550B38;
                continue;
            }
            0x550B38 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x550BB1; continue; }
                pc = 0x550B3F;
                continue;
            }
            0x550B3F => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x48));
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550B48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x550B48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550A70, 0x550B48);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x550BB1; continue; }
                pc = 0x550B4C;
                continue;
            }
            0x550B4C => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C)); fl_b = edx;
                if fl_a != fl_b { pc = 0x550B6B; continue; }
                pc = 0x550B62;
                continue;
            }
            0x550B62 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0x38)) as u32)) & 0xFF);
                pc = 0x550B72;
                continue;
            }
            0x550B6B => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0x39)) as u32)) & 0xFF);
                pc = 0x550B72;
                continue;
            }
            0x550B72 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a < fl_b { pc = 0x550BB1; continue; }
                pc = 0x550B76;
                continue;
            }
            0x550B76 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x550B87;
                continue;
            }
            0x550B87 => {
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x550B9D; continue; }
                pc = 0x550B8B;
                continue;
            }
            0x550B8B => {
                edx = self.m.r32(eax.wrapping_add(0xC));
                edi = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(4)));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x550B87; continue; }
                pc = 0x550B98;
                continue;
            }
            0x550B98 => {
                pc = 0x550B00;
                continue;
            }
            0x550B9D => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x550B00; continue; }
                pc = 0x550BA5;
                continue;
            }
            0x550BA5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x418;
                esp = esp.wrapping_add(0x418);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x550BB1 => {
                ecx = self.m.r32(esi.wrapping_add(0x34));
                eax = self.m.r32(esi.wrapping_add(0x30));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x4C));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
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
                ebx = self.m.r32(esi.wrapping_add(0x50));
                eax = ecx;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                ebp = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1864));
                edx = ecx;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x68)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (5));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x550C25; continue; }
                pc = 0x550C14;
                continue;
            }
            0x550C14 => {
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                eax = 0x99999999;
                pc = 0x550C34;
                continue;
            }
            0x550C25 => {
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                eax = 0x66666667;
                pc = 0x550C34;
                continue;
            }
            0x550C34 => {
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_mul(ebx);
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
                edx = ecx;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                ebp = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                let addo = 0x100;
                ecx = ecx.wrapping_add(0x100);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(ebx);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0x99999999;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = self.m.r32(esi.wrapping_add(0x58));
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                self.m.w32(esp.wrapping_add(0x30), (eax));
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x48));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                self.m.w32(esp.wrapping_add(0x34), (edx));
                edx = self.m.r32(edi);
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = 0x4B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550CB9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x550CB9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550A70, 0x550CB9);
                eax = self.m.r32(esi.wrapping_add(0x40));
                edi = self.m.r32(esi.wrapping_add(0x34));
                ebx = self.m.r32(esi.wrapping_add(0x30));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550CD6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x550CD6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550A70, 0x550CD6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x550CE3; continue; }
                pc = 0x550CDA;
                continue;
            }
            0x550CDA => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550CE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546eb0(&mut r) { self.gen_bt.push(0x550CE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550A70, 0x550CE3);
                pc = 0x550CE3;
                continue;
            }
            0x550CE3 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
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

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_550d00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x550D00, 0);
        let mut pc = 0x550D00u32;
        loop {
            match pc {
            0x550D00 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a == fl_b { pc = 0x550DA1; continue; }
                pc = 0x550D18;
                continue;
            }
            0x550D18 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x550E66; continue; }
                pc = 0x550D21;
                continue;
            }
            0x550D21 => {
                edi = self.m.r32(esi.wrapping_add(0x68));
                ebx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ebx.wrapping_add(0x8150));
                eax = edi.wrapping_add(edi.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                let addo = self.m.r32(esi.wrapping_add(0x30));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(0x30)));
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0x1999;
                { let p = (eax as i32 as i64) * (self.m.r32(ebx.wrapping_add(0x8150)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x38));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x38)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= 0 { pc = 0x550D80; continue; }
                pc = 0x550D5A;
                continue;
            }
            0x550D5A => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                eax = eax | 0x40000;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x34));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x524));
                { let v = 0x40000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550D77);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x550D77); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550D00, 0x550D77);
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
            0x550D80 => {
                edx = self.m.r32(esi.wrapping_add(0x44));
                eax = self.m.r32(esi.wrapping_add(0x34));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x524));
                { let v = 0x40000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550D98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x550D98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550D00, 0x550D98);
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
            0x550DA1 => {
                eax = self.m.r32(esi.wrapping_add(0x68));
                let addo = 0x1999;
                { let v = (self.m.r32(esi.wrapping_add(0x38)).wrapping_add(0x1999)); self.m.w32(esi.wrapping_add(0x38), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = addo;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x30)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x30), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x54));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x550DCB; continue; }
                pc = 0x550DBA;
                continue;
            }
            0x550DBA => {
                let addo = 0xFFFFFFEC;
                eax = eax.wrapping_add(0xFFFFFFEC);
                fl_a = eax; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x54), (eax));
                if (fl_a as i32) > 0 { pc = 0x550DCB; continue; }
                pc = 0x550DC4;
                continue;
            }
            0x550DC4 => {
                self.m.w32(esi.wrapping_add(0x54), (0));
                pc = 0x550DCB;
                continue;
            }
            0x550DCB => {
                fl_a = self.m.r32(esi.wrapping_add(0x54)); fl_b = 0;
                if fl_a == fl_b { pc = 0x550E38; continue; }
                pc = 0x550DD1;
                continue;
            }
            0x550DD1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550DD6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_550a70(&mut r) { self.gen_bt.push(0x550DD6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550D00, 0x550DD6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x550E38; continue; }
                pc = 0x550DDA;
                continue;
            }
            0x550DDA => {
                eax = (((self.m.r16(esi.wrapping_add(0x36)) as u32) as u16 as i16 as i32) as u32);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((self.m.r16(esi.wrapping_add(0x32)) as u32) as u16 as i16 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550DF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x550DF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550D00, 0x550DF1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x550E38; continue; }
                pc = 0x550DF5;
                continue;
            }
            0x550DF5 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x779C));
                ecx = self.m.r32(esi.wrapping_add(0x30));
                fl_a = edx; fl_b = 0x200000;
                edx = edx.wrapping_sub(0x200000);
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x550E5B; continue; }
                pc = 0x550E0B;
                continue;
            }
            0x550E0B => {
                eax = self.m.r32(eax.wrapping_add(0x77A0));
                let addo = 0x200000;
                eax = eax.wrapping_add(0x200000);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x550E5B; continue; }
                pc = 0x550E1A;
                continue;
            }
            0x550E1A => {
                edx = self.m.r32(esi.wrapping_add(0x34));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550E25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x550E25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550D00, 0x550E25);
                edx = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550E2F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x550E2F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550D00, 0x550E2F);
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
            0x550E38 => {
                ecx = self.m.r32(esi.wrapping_add(0x34));
                { let v = 0x1999; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x30));
                eax = 0x80000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550E5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x550E5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550D00, 0x550E5B);
                pc = 0x550E5B;
                continue;
            }
            0x550E5B => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550E66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x550E66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550D00, 0x550E66);
                pc = 0x550E66;
                continue;
            }
            0x550E66 => {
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

    /// WA 0x550e70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_550e70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x550E70, 0);
        let mut pc = 0x550E70u32;
        loop {
            match pc {
            0x550E70 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60ABD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x20));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550E9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x550E9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550E70, 0x550E9C);
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                self.m.w32(esi.wrapping_add(0x30), (0x669E20));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(esi, (0x669E34));
                self.m.w32(esi.wrapping_add(0x30), (0x669C44));
                self.m.w32(esi.wrapping_add(0x20), (5));
                self.m.w32(ebx.wrapping_add(0x7640), (1));
                self.m.w32(esi.wrapping_add(0x38), (ebp));
                self.m.w32(esi.wrapping_add(0x3C), (ebp));
                self.m.w32(esi.wrapping_add(0x70), (ebp));
                self.m.w32(esi.wrapping_add(0x74), (ebp));
                self.m.w32(esi.wrapping_add(0x78), (ebp));
                eax = self.m.r32(ebx.wrapping_add(0x5E0));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x40), (eax));
                ecx = self.m.r32(ebx.wrapping_add(0x5E0));
                self.m.w32(esi.wrapping_add(0x4C), (ebp));
                self.m.w32(esi.wrapping_add(0x5C), (ebp));
                self.m.w32(esi.wrapping_add(0x50), (ebp));
                self.m.w32(esi.wrapping_add(0x54), (ebp));
                self.m.w32(esi.wrapping_add(0x6C), (ebp));
                self.m.w32(esi.wrapping_add(0x60), (ebp));
                self.m.w32(esi.wrapping_add(0x64), (ebp));
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x48), (eax));
                self.m.w32(esi.wrapping_add(0x58), (eax));
                self.m.w32(esi.wrapping_add(0x68), (eax));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x44), (ecx));
                eax = (self.m.r8(edx.wrapping_add(0x44C)) as u32);
                self.m.w32(esi.wrapping_add(0x7C), (eax));
                self.m.w32(ebx.wrapping_add(0x8168), (ebp));
                self.m.w32(ebx.wrapping_add(0x816C), (ebp));
                self.m.w32(ebx.wrapping_add(0x8170), (ebp));
                self.m.w32(ebx.wrapping_add(0x8174), (ebp));
                self.m.w32(ebx.wrapping_add(0x8178), (ebp));
                self.m.w32(esi.wrapping_add(0x80), (ebp));
                self.m.w32(esi.wrapping_add(0x84), (ebp));
                self.m.w32(esi.wrapping_add(0x88), (ebp));
                self.m.w32(esi.wrapping_add(0x8C), (ebp));
                self.m.w32(esi.wrapping_add(0x90), (ebp));
                self.m.w32(esi.wrapping_add(0x94), (ebp));
                ecx = self.m.r32(ebx.wrapping_add(0x24));
                eax = self.m.r32(ecx.wrapping_add(0xD9A8));
                edx = self.m.r32(ebx.wrapping_add(0x528));
                self.m.w32(edx.wrapping_add(0x22C), (eax));
                ecx = self.m.r32(ebx.wrapping_add(0x528));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550F7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb680(&mut r) { self.gen_bt.push(0x550F7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550E70, 0x550F7D);
                ecx = self.m.r32(ebx.wrapping_add(0x528));
                edx = self.m.r32(ebx.wrapping_add(0x5E0));
                self.m.w32(ecx.wrapping_add(0x228), (edx));
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550F96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_540190(&mut r) { self.gen_bt.push(0x550F96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550E70, 0x550F96);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550F9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_552360(&mut r) { self.gen_bt.push(0x550F9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550E70, 0x550F9C);
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550FA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_552190(&mut r) { self.gen_bt.push(0x550FA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550E70, 0x550FA3);
                edi = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550FAE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5523c0(&mut r) { self.gen_bt.push(0x550FAE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550E70, 0x550FAE);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550FB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5528c0(&mut r) { self.gen_bt.push(0x550FB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550E70, 0x550FB5);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550FBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_552030(&mut r) { self.gen_bt.push(0x550FBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550E70, 0x550FBB);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550FC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5520d0(&mut r) { self.gen_bt.push(0x550FC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550E70, 0x550FC1);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x777C)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x550FD2; continue; }
                pc = 0x550FCC;
                continue;
            }
            0x550FCC => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550FD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_552960(&mut r) { self.gen_bt.push(0x550FD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550E70, 0x550FD2);
                pc = 0x550FD2;
                continue;
            }
            0x550FD2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550FD7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5514d0(&mut r) { self.gen_bt.push(0x550FD7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550E70, 0x550FD7);
                eax = 1;
                fl_a = self.m.r32(esi.wrapping_add(0x7C)); fl_b = eax;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x551035; continue; }
                pc = 0x550FE5;
                continue;
            }
            0x550FE5 => {
                edi = 0x51C;
                pc = 0x550FF0;
                continue;
            }
            0x550FF0 => {
                edx = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x4624));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x551011; continue; }
                pc = 0x550FFD;
                continue;
            }
            0x550FFD => {
                ecx = edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x4188);
                pc = 0x551004;
                continue;
            }
            0x551004 => {
                let addo = self.m.r32(ecx);
                eax = eax.wrapping_add(self.m.r32(ecx));
                fl_a = eax; fl_b = addo;
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x551004; continue; }
                pc = 0x551011;
                continue;
            }
            0x551011 => {
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x5F8));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55101F; continue; }
                pc = 0x551019;
                continue;
            }
            0x551019 => {
                self.m.w32(ebx.wrapping_add(0x5F8), (eax));
                pc = 0x55101F;
                continue;
            }
            0x55101F => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x51C;
                edi = edi.wrapping_add(0x51C);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x7C));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x550FF0; continue; }
                pc = 0x551035;
                continue;
            }
            0x551035 => {
                edi = self.m.r32(esi.wrapping_add(0x24));
                ebx = 0x14;
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1C), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55104A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x55104A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x550E70, 0x55104A);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                ecx = self.m.r32(edi.wrapping_add(0x50));
                self.m.w32(eax, (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(eax.wrapping_add(4), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebp));
                self.m.w32(eax.wrapping_add(0xC), (esi));
                self.m.w32(edi.wrapping_add(0x50), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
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

    /// WA 0x551090 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_551090(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x551090, 0);
        let mut pc = 0x551090u32;
        loop {
            match pc {
            0x551090 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551098);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_551210(&mut r) { self.gen_bt.push(0x551098); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551090, 0x551098);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5510A8; continue; }
                pc = 0x55109F;
                continue;
            }
            0x55109F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5510A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5510A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551090, 0x5510A5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5510A8;
                continue;
            }
            0x5510A8 => {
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

    /// WA 0x5510b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5510b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5510B0, 0);
        let mut pc = 0x5510B0u32;
        loop {
            match pc {
            0x5510B0 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60ABD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5510D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5469c0(&mut r) { self.gen_bt.push(0x5510D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5510B0, 0x5510D4);
                self.m.w32(esp.wrapping_add(0xC), (0));
                self.m.w32(esi.wrapping_add(0x30), (0x669E20));
                self.m.w32(esi, (0x669E34));
                self.m.w32(esi.wrapping_add(0x30), (0x669C44));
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
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x65;
                edx = esi.wrapping_add(0x38);
                self.m.w32(edi.wrapping_add(0xC), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x551164; continue; }
                pc = 0x551116;
                continue;
            }
            0x551116 => {
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55111F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x55111F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5510B0, 0x55111F);
                ecx = self.m.r32(edi.wrapping_add(0xC));
                eax = self.m.r32(edi);
                let addo = 0x4B;
                ecx = ecx.wrapping_add(0x4B);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(edi.wrapping_add(0xC), (ecx));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(eax);
                self.m.w32(esi.wrapping_add(0x84), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(esi.wrapping_add(0x88), (edx));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x8C), (ecx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0x90), (edx));
                eax = self.m.r32(eax.wrapping_add(0x10));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x94), (eax));
                let addo = 0x14;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x14)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x551174;
                continue;
            }
            0x551164 => {
                { let v = 0x60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55116D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x55116D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5510B0, 0x55116D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x60;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x60)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x551174;
                continue;
            }
            0x551174 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551179);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5514d0(&mut r) { self.gen_bt.push(0x551179); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5510B0, 0x551179);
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

    /// WA 0x551190 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_551190(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x551190, 0);
        let mut pc = 0x551190u32;
        loop {
            match pc {
            0x551190 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55119F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562710(&mut r) { self.gen_bt.push(0x55119F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551190, 0x55119F);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (2) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (5) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x65;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5511F6; continue; }
                pc = 0x5511CE;
                continue;
            }
            0x5511CE => {
                edx = ebx.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x48;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5511DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5511DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551190, 0x5511DC);
                let addo = 0x84;
                ebx = ebx.wrapping_add(0x84);
                fl_a = ebx; fl_b = addo;
                edi = 0x14;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5511ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5511ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551190, 0x5511ED);
                eax = edi.wrapping_sub(0x13);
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
            0x5511F6 => {
                let addo = 0x38;
                ebx = ebx.wrapping_add(0x38);
                fl_a = ebx; fl_b = addo;
                edi = 0x60;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551204);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x551204); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551190, 0x551204);
                eax = edi.wrapping_sub(0x5F);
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

    /// WA 0x551210 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_551210(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x551210, 0);
        let mut pc = 0x551210u32;
        loop {
            match pc {
            0x551210 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60ABB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (esi));
                self.m.w32(esi, (0x669E34));
                self.m.w32(esi.wrapping_add(0x30), (0x669C44));
                self.m.w32(esp.wrapping_add(0x14), (0));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5512B5; continue; }
                pc = 0x55124F;
                continue;
            }
            0x55124F => {
                edi = self.m.r32(esi.wrapping_add(0xD4));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x551282; continue; }
                pc = 0x551259;
                continue;
            }
            0x551259 => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x551269; continue; }
                pc = 0x551260;
                continue;
            }
            0x551260 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551269);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x551269); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x551269);
                pc = 0x551269;
                continue;
            }
            0x551269 => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x551279; continue; }
                pc = 0x551270;
                continue;
            }
            0x551270 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551279);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x551279); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x551279);
                pc = 0x551279;
                continue;
            }
            0x551279 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55127F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x55127F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x55127F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x551282;
                continue;
            }
            0x551282 => {
                edi = self.m.r32(esi.wrapping_add(0xD8));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5512B5; continue; }
                pc = 0x55128C;
                continue;
            }
            0x55128C => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55129C; continue; }
                pc = 0x551293;
                continue;
            }
            0x551293 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55129C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55129C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x55129C);
                pc = 0x55129C;
                continue;
            }
            0x55129C => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5512AC; continue; }
                pc = 0x5512A3;
                continue;
            }
            0x5512A3 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5512AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5512AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x5512AC);
                pc = 0x5512AC;
                continue;
            }
            0x5512AC => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5512B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5512B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x5512B2);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5512B5;
                continue;
            }
            0x5512B5 => {
                edx = self.m.r32(esi.wrapping_add(0xB0));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5512F1; continue; }
                pc = 0x5512BF;
                continue;
            }
            0x5512BF => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5512F1; continue; }
                pc = 0x5512C8;
                continue;
            }
            0x5512C8 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5512F1; continue; }
                pc = 0x5512CC;
                continue;
            }
            0x5512CC => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5512E4; continue; }
                pc = 0x5512D4;
                continue;
            }
            0x5512D4 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5512E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x5512E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x5512E2);
                pc = 0x5512F1;
                continue;
            }
            0x5512E4 => {
                eax = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x28));
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5512F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5512F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x5512F1);
                pc = 0x5512F1;
                continue;
            }
            0x5512F1 => {
                edx = self.m.r32(esi.wrapping_add(0xB4));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x55132D; continue; }
                pc = 0x5512FB;
                continue;
            }
            0x5512FB => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55132D; continue; }
                pc = 0x551304;
                continue;
            }
            0x551304 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x55132D; continue; }
                pc = 0x551308;
                continue;
            }
            0x551308 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x551320; continue; }
                pc = 0x551310;
                continue;
            }
            0x551310 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55131E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x55131E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x55131E);
                pc = 0x55132D;
                continue;
            }
            0x551320 => {
                eax = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55132D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55132D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x55132D);
                pc = 0x55132D;
                continue;
            }
            0x55132D => {
                edx = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x551369; continue; }
                pc = 0x551337;
                continue;
            }
            0x551337 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x551369; continue; }
                pc = 0x551340;
                continue;
            }
            0x551340 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x551369; continue; }
                pc = 0x551344;
                continue;
            }
            0x551344 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x55135C; continue; }
                pc = 0x55134C;
                continue;
            }
            0x55134C => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55135A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x55135A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x55135A);
                pc = 0x551369;
                continue;
            }
            0x55135C => {
                eax = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x28));
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551369);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x551369); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x551369);
                pc = 0x551369;
                continue;
            }
            0x551369 => {
                edx = self.m.r32(esi.wrapping_add(0xCC));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5513A5; continue; }
                pc = 0x551373;
                continue;
            }
            0x551373 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5513A5; continue; }
                pc = 0x55137C;
                continue;
            }
            0x55137C => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5513A5; continue; }
                pc = 0x551380;
                continue;
            }
            0x551380 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x551398; continue; }
                pc = 0x551388;
                continue;
            }
            0x551388 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551396);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x551396); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x551396);
                pc = 0x5513A5;
                continue;
            }
            0x551398 => {
                eax = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5513A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5513A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x5513A5);
                pc = 0x5513A5;
                continue;
            }
            0x5513A5 => {
                edx = self.m.r32(esi.wrapping_add(0xC0));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5513E1; continue; }
                pc = 0x5513AF;
                continue;
            }
            0x5513AF => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5513E1; continue; }
                pc = 0x5513B8;
                continue;
            }
            0x5513B8 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5513E1; continue; }
                pc = 0x5513BC;
                continue;
            }
            0x5513BC => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5513D4; continue; }
                pc = 0x5513C4;
                continue;
            }
            0x5513C4 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5513D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x5513D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x5513D2);
                pc = 0x5513E1;
                continue;
            }
            0x5513D4 => {
                eax = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x28));
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5513E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5513E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x5513E1);
                pc = 0x5513E1;
                continue;
            }
            0x5513E1 => {
                edx = self.m.r32(esi.wrapping_add(0xC4));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x55141D; continue; }
                pc = 0x5513EB;
                continue;
            }
            0x5513EB => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55141D; continue; }
                pc = 0x5513F4;
                continue;
            }
            0x5513F4 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x55141D; continue; }
                pc = 0x5513F8;
                continue;
            }
            0x5513F8 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x551410; continue; }
                pc = 0x551400;
                continue;
            }
            0x551400 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55140E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x55140E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x55140E);
                pc = 0x55141D;
                continue;
            }
            0x551410 => {
                eax = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55141D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55141D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x55141D);
                pc = 0x55141D;
                continue;
            }
            0x55141D => {
                edx = self.m.r32(esi.wrapping_add(0xB8));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x551459; continue; }
                pc = 0x551427;
                continue;
            }
            0x551427 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x551459; continue; }
                pc = 0x551430;
                continue;
            }
            0x551430 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x551459; continue; }
                pc = 0x551434;
                continue;
            }
            0x551434 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x55144C; continue; }
                pc = 0x55143C;
                continue;
            }
            0x55143C => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55144A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x55144A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x55144A);
                pc = 0x551459;
                continue;
            }
            0x55144C => {
                eax = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x28));
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551459);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x551459); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x551459);
                pc = 0x551459;
                continue;
            }
            0x551459 => {
                edx = self.m.r32(esi.wrapping_add(0xBC));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x551495; continue; }
                pc = 0x551463;
                continue;
            }
            0x551463 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x551495; continue; }
                pc = 0x55146C;
                continue;
            }
            0x55146C => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x551495; continue; }
                pc = 0x551470;
                continue;
            }
            0x551470 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x551488; continue; }
                pc = 0x551478;
                continue;
            }
            0x551478 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551486);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x551486); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x551486);
                pc = 0x551495;
                continue;
            }
            0x551488 => {
                eax = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551495);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x551495); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x551495);
                pc = 0x551495;
                continue;
            }
            0x551495 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edi = esi.wrapping_add(0xD0);
                let addo = 0x7650;
                eax = eax.wrapping_add(0x7650);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5514A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x5514A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x5514A8);
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                ecx = esi;
                self.m.w32(esi, (0x669D1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5514BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562820(&mut r) { self.gen_bt.push(0x5514BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551210, 0x5514BD);
                ecx = self.m.r32(esp.wrapping_add(0xC));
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

    /// WA 0x5514d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5514d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5514D0, 0);
        let mut pc = 0x5514D0u32;
        loop {
            match pc {
            0x5514D0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5514ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5522a0(&mut r) { self.gen_bt.push(0x5514ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5514D0, 0x5514ED);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5514F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_552300(&mut r) { self.gen_bt.push(0x5514F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5514D0, 0x5514F3);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x551597; continue; }
                pc = 0x551504;
                continue;
            }
            0x551504 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55150F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x55150F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5514D0, 0x55150F);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55151D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x55151D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5514D0, 0x55151D);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(8), (edi));
                fl_a = edi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if fl_a == fl_b { pc = 0x551541; continue; }
                pc = 0x55152C;
                continue;
            }
            0x55152C => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(4));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFB00; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55153F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x55153F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5514D0, 0x55153F);
                pc = 0x551543;
                continue;
            }
            0x551541 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x551543;
                continue;
            }
            0x551543 => {
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xD4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55155B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x55155B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5514D0, 0x55155B);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551569);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x551569); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5514D0, 0x551569);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(8), (edi));
                fl_a = edi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x14), (1));
                if fl_a == fl_b { pc = 0x55158E; continue; }
                pc = 0x55157C;
                continue;
            }
            0x55157C => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(4));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55158C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x55158C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5514D0, 0x55158C);
                pc = 0x551590;
                continue;
            }
            0x55158E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x551590;
                continue;
            }
            0x551590 => {
                self.m.w32(esi.wrapping_add(0xD8), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x551597;
                continue;
            }
            0x551597 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x7650;
                ecx = ecx.wrapping_add(0x7650);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x98), (ebx));
                self.m.w32(esi.wrapping_add(0x9C), (ebx));
                self.m.w32(esi.wrapping_add(0xA0), (ebx));
                self.m.w32(esi.wrapping_add(0xA4), (ebx));
                self.m.w32(esi.wrapping_add(0xA8), (ebx));
                self.m.w32(esi.wrapping_add(0xAC), (ebx));
                self.m.w32(esi.wrapping_add(0xB4), (ebx));
                self.m.w32(esi.wrapping_add(0xB8), (ebx));
                self.m.w32(esi.wrapping_add(0xBC), (ebx));
                self.m.w32(esi.wrapping_add(0xC8), (ebx));
                self.m.w32(esi.wrapping_add(0xCC), (ebx));
                self.m.w32(esi.wrapping_add(0xC0), (ebx));
                self.m.w32(esi.wrapping_add(0xC4), (ebx));
                self.m.w32(esi.wrapping_add(0xB0), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5515FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525f50(&mut r) { self.gen_bt.push(0x5515FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5514D0, 0x5515FA);
                ecx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x34), (ebx));
                self.m.w32(esi.wrapping_add(0xD0), (eax));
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

    /// WA 0x551620 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_551620(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x551620, 0);
        let mut pc = 0x551620u32;
        loop {
            match pc {
            0x551620 => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x551655; continue; }
                pc = 0x55162C;
                continue;
            }
            0x55162C => {
                eax = self.m.r32(ecx.wrapping_add(0xAC));
                let addo = self.m.r32(esp.wrapping_add(4));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(4)));
                fl_a = eax; fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x551643; continue; }
                pc = 0x551638;
                continue;
            }
            0x551638 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0xAC), (eax));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x551643 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55164F; continue; }
                pc = 0x55164A;
                continue;
            }
            0x55164A => {
                eax = 0x10000;
                pc = 0x55164F;
                continue;
            }
            0x55164F => {
                self.m.w32(ecx.wrapping_add(0xAC), (eax));
                pc = 0x551655;
                continue;
            }
            0x551655 => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x551660 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_551660(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x551660, 0);
        let mut pc = 0x551660u32;
        loop {
            match pc {
            0x551660 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x60D308; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x38;
                esp = esp.wrapping_sub(0x38);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x7794;
                eax = eax.wrapping_add(0x7794);
                fl_a = eax; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x7AE;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551694);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546a90(&mut r) { self.gen_bt.push(0x551694); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551660, 0x551694);
                fl_a = self.m.r32(esi.wrapping_add(0x84)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x55191F; continue; }
                pc = 0x5516A0;
                continue;
            }
            0x5516A0 => {
                let addo = 0xFFFFFFEC;
                { let v = (self.m.r32(esi.wrapping_add(0x88)).wrapping_add(0xFFFFFFEC)); self.m.w32(esi.wrapping_add(0x88), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x88)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x88)); fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x55191F; continue; }
                pc = 0x5516B3;
                continue;
            }
            0x5516B3 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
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
                eax = (ecx & 0xFFFF);
                ecx = 0x64;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x5516DE)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edi = self.m.r32(esi.wrapping_add(0x2C));
                let addo = self.m.r32(esi.wrapping_add(0x8C));
                edx = edx.wrapping_add(self.m.r32(esi.wrapping_add(0x8C)));
                fl_a = edx; fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(esi.wrapping_add(0x88)).wrapping_add(edx)); self.m.w32(esi.wrapping_add(0x88), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x88)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0x72A4));
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x2BC;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55173F; continue; }
                pc = 0x5516FF;
                continue;
            }
            0x5516FF => {
                edx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x3C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55191F; continue; }
                pc = 0x55170F;
                continue;
            }
            0x55170F => {
                { let v = 0x70F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x4624), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551723);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x551723); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551660, 0x551723);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x7EF4), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x48));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x44;
                esp = esp.wrapping_add(0x44);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55173F => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55174A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x55174A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551660, 0x55174A);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(esi.wrapping_add(0x90));
                eax = eax.wrapping_mul(0x1D0);
                let addo = self.m.r32(edi.wrapping_add(0x510));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x510)));
                fl_a = eax; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(edi.wrapping_add(0x5CC));
                let addo = self.m.r32(edi.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x45EC), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edi = self.m.r32(ecx.wrapping_add(0x77C0));
                eax = (eax & 0xFFFF);
                { let n = ((edx as u64) << 32) | eax as u64; let d = edi as u64; if d == 0 { return Err(Gap::Insn(0x55178F)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ebp = edx;
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x65;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5517AB; continue; }
                pc = 0x55179F;
                continue;
            }
            0x55179F => {
                eax = self.m.r32(esi.wrapping_add(0x80));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                pc = 0x5517AF;
                continue;
            }
            0x5517AB => {
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                pc = 0x5517AF;
                continue;
            }
            0x5517AF => {
                eax = edi;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x34), (eax));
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
                self.m.w32(esp.wrapping_add(0x38), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                eax = (eax & 0xFFFF);
                ecx = 0x191;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x5517F6)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edi = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                self.m.w32(esp.wrapping_add(0x3C), (ebx));
                self.m.w32(esp.wrapping_add(0x40), (ebx));
                self.m.w32(esp.wrapping_add(0x44), (ebx));
                ebx = self.m.r32(edi.wrapping_add(0x77D0));
                eax = 0x51EB851F;
                self.m.w32(esp.wrapping_add(0x30), (0x140000));
                ecx = edx;
                fl_a = ecx; fl_b = 0xC8;
                ecx = ecx.wrapping_sub(0xC8);
                edx = ebx;
                ebx = ebx.wrapping_mul(0xFFFF0000);
                edx = edx.wrapping_mul(ecx);
                ecx = ecx.wrapping_mul(0xA0000);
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
                fl_a = ebp; fl_b = eax;
                ebp = ebp.wrapping_sub(eax);
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = self.m.r32(edi.wrapping_add(0x5CC));
                let addo = self.m.r32(edi.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = eax.wrapping_mul(0x19660D);
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                fl_c = ((ebp as u64) >> (32 - 16)) as u32 & 1;
                ebp = ebp.wrapping_shl(0x10 & 31);
                fl_a = ebp; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                self.m.w32(edi.wrapping_add(0x45EC), (eax));
                if (fl_a as i32) < 0 { pc = 0x5518A8; continue; }
                pc = 0x551886;
                continue;
            }
            0x551886 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55189B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x55189B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551660, 0x55189B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5518A8; continue; }
                pc = 0x55189F;
                continue;
            }
            0x55189F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5518A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546eb0(&mut r) { self.gen_bt.push(0x5518A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551660, 0x5518A8);
                pc = 0x5518A8;
                continue;
            }
            0x5518A8 => {
                { let v = 0x40C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5518B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5518B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551660, 0x5518B2);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x3EC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5518C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5518C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551660, 0x5518C4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x50), (0));
                if fl_a == 0 { pc = 0x5518F0; continue; }
                pc = 0x5518D7;
                continue;
            }
            0x5518D7 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x38;
                eax = eax.wrapping_add(0x38);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5518F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507d10(&mut r) { self.gen_bt.push(0x5518F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551660, 0x5518F0);
                pc = 0x5518F0;
                continue;
            }
            0x5518F0 => {
                { let v = 0x1999; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x258; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                eax = 0x10000;
                self.m.w32(esp.wrapping_add(0x6C), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551919);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x551919); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551660, 0x551919);
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x84)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x84), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x84)); fl_b = addo;
                pc = 0x55191F;
                continue;
            }
            0x55191F => {
                ecx = self.m.r32(esp.wrapping_add(0x48));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x44;
                esp = esp.wrapping_add(0x44);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x551940 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_551940(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x551940, 0);
        let mut pc = 0x551940u32;
        loop {
            match pc {
            0x551940 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x68)); fl_b = ebx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5519B7; continue; }
                pc = 0x551949;
                continue;
            }
            0x551949 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = ebx.wrapping_add(0xC);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x551962; continue; }
                pc = 0x55195C;
                continue;
            }
            0x55195C => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x551962;
                continue;
            }
            0x551962 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x551973; continue; }
                pc = 0x55196D;
                continue;
            }
            0x55196D => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x551973;
                continue;
            }
            0x551973 => {
                ecx = self.m.r32(edi.wrapping_add(0x68));
                fl_a = ecx; fl_b = 0x8000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x551983; continue; }
                pc = 0x55197E;
                continue;
            }
            0x55197E => {
                eax = ecx.wrapping_add(ecx.wrapping_mul(1));
                pc = 0x55198C;
                continue;
            }
            0x551983 => {
                eax = 0x10000;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                pc = 0x55198C;
                continue;
            }
            0x55198C => {
                esi = self.m.r32(edi.wrapping_add(0x6C));
                let addo = 0x3333;
                eax = eax.wrapping_add(0x3333);
                fl_a = eax; fl_b = addo;
                esi = esi.wrapping_mul(0x32);
                self.m.w32(edi.wrapping_add(0x64), (eax));
                eax = 0x10000;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = esi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5519A0)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x10000;
                self.m.w32(edi.wrapping_add(0x68), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5519BA; continue; }
                pc = 0x5519AE;
                continue;
            }
            0x5519AE => {
                self.m.w32(edi.wrapping_add(0x68), (0xFFFFFFFF));
                pc = 0x5519BA;
                continue;
            }
            0x5519B7 => {
                self.m.w32(edi.wrapping_add(0x64), (ebx));
                pc = 0x5519BA;
                continue;
            }
            0x5519BA => {
                eax = self.m.r32(edi.wrapping_add(0x60));
                ecx = self.m.r32(edi.wrapping_add(0x64));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5519CC; continue; }
                pc = 0x5519C4;
                continue;
            }
            0x5519C4 => {
                let addo = 0xCCC;
                eax = eax.wrapping_add(0xCCC);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x60), (eax));
                pc = 0x5519CC;
                continue;
            }
            0x5519CC => {
                eax = self.m.r32(edi.wrapping_add(0x60));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5519E8; continue; }
                pc = 0x5519D3;
                continue;
            }
            0x5519D3 => {
                let addo = 0xFFFFF334;
                eax = eax.wrapping_add(0xFFFFF334);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                self.m.w32(edi.wrapping_add(0x60), (eax));
                if fl_a != fl_b { pc = 0x5519E8; continue; }
                pc = 0x5519DF;
                continue;
            }
            0x5519DF => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x7794), (ebx));
                pc = 0x5519E8;
                continue;
            }
            0x5519E8 => {
                esi = self.m.r32(edi.wrapping_add(0x60));
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5519F3; continue; }
                pc = 0x5519EF;
                continue;
            }
            0x5519EF => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x551A00;
                continue;
            }
            0x5519F3 => {
                fl_a = esi; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x551A00; continue; }
                pc = 0x5519FB;
                continue;
            }
            0x5519FB => {
                esi = 0x10000;
                pc = 0x551A00;
                continue;
            }
            0x551A00 => {
                fl_a = esi; fl_b = ebx;
                self.m.w32(edi.wrapping_add(0x60), (esi));
                if fl_a == fl_b { pc = 0x551A74; continue; }
                pc = 0x551A07;
                continue;
            }
            0x551A07 => {
                eax = self.m.r32(edi.wrapping_add(0xB8));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x551A28; continue; }
                pc = 0x551A11;
                continue;
            }
            0x551A11 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10004; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551A20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546b50(&mut r) { self.gen_bt.push(0x551A20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551940, 0x551A20);
                self.m.w32(edi.wrapping_add(0xB8), (eax));
                pc = 0x551A2F;
                continue;
            }
            0x551A28 => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551A2F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c80(&mut r) { self.gen_bt.push(0x551A2F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551940, 0x551A2F);
                pc = 0x551A2F;
                continue;
            }
            0x551A2F => {
                eax = self.m.r32(edi.wrapping_add(0xBC));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x551A53; continue; }
                pc = 0x551A39;
                continue;
            }
            0x551A39 => {
                ecx = self.m.r32(edi.wrapping_add(0x60));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10005; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551A4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546b50(&mut r) { self.gen_bt.push(0x551A4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551940, 0x551A4B);
                self.m.w32(edi.wrapping_add(0xBC), (eax));
                pc = 0x551A5D;
                continue;
            }
            0x551A53 => {
                esi = self.m.r32(edi.wrapping_add(0x60));
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551A5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c80(&mut r) { self.gen_bt.push(0x551A5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551940, 0x551A5D);
                pc = 0x551A5D;
                continue;
            }
            0x551A5D => {
                edx = self.m.r32(edi.wrapping_add(0x60));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x7794), (edx));
                pc = 0x551AF6;
                continue;
            }
            0x551A74 => {
                edx = self.m.r32(edi.wrapping_add(0xB8));
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x551AAF; continue; }
                pc = 0x551A7E;
                continue;
            }
            0x551A7E => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x551AAF; continue; }
                pc = 0x551A86;
                continue;
            }
            0x551A86 => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x551AAF; continue; }
                pc = 0x551A8A;
                continue;
            }
            0x551A8A => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x551AA2; continue; }
                pc = 0x551A92;
                continue;
            }
            0x551A92 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551AA0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x551AA0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551940, 0x551AA0);
                pc = 0x551AAF;
                continue;
            }
            0x551AA2 => {
                eax = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x28));
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551AAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x551AAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551940, 0x551AAF);
                pc = 0x551AAF;
                continue;
            }
            0x551AAF => {
                edx = self.m.r32(edi.wrapping_add(0xBC));
                fl_a = edx; fl_b = ebx;
                self.m.w32(edi.wrapping_add(0xB8), (ebx));
                if fl_a == fl_b { pc = 0x551AF0; continue; }
                pc = 0x551ABF;
                continue;
            }
            0x551ABF => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x551AF0; continue; }
                pc = 0x551AC7;
                continue;
            }
            0x551AC7 => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x551AF0; continue; }
                pc = 0x551ACB;
                continue;
            }
            0x551ACB => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x551AE3; continue; }
                pc = 0x551AD3;
                continue;
            }
            0x551AD3 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551AE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x551AE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551940, 0x551AE1);
                pc = 0x551AF0;
                continue;
            }
            0x551AE3 => {
                eax = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551AF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x551AF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551940, 0x551AF0);
                pc = 0x551AF0;
                continue;
            }
            0x551AF0 => {
                self.m.w32(edi.wrapping_add(0xBC), (ebx));
                pc = 0x551AF6;
                continue;
            }
            0x551AF6 => {
                ecx = self.m.r32(edi.wrapping_add(0x60));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edx.wrapping_add(0x45E0), (ecx));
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

    /// WA 0x551b10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_551b10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x551B10, 0);
        let mut pc = 0x551B10u32;
        loop {
            match pc {
            0x551B10 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x58)); fl_b = ebx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) < (fl_b as i32) { pc = 0x551BC5; continue; }
                pc = 0x551B1D;
                continue;
            }
            0x551B1D => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = ebx.wrapping_add(0xC);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x551B36; continue; }
                pc = 0x551B30;
                continue;
            }
            0x551B30 => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x551B36;
                continue;
            }
            0x551B36 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x551B47; continue; }
                pc = 0x551B41;
                continue;
            }
            0x551B41 => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x551B47;
                continue;
            }
            0x551B47 => {
                ecx = self.m.r32(edi.wrapping_add(0x58));
                fl_a = ecx; fl_b = 0x8000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x551B57; continue; }
                pc = 0x551B52;
                continue;
            }
            0x551B52 => {
                eax = ecx.wrapping_add(ecx.wrapping_mul(1));
                pc = 0x551B60;
                continue;
            }
            0x551B57 => {
                eax = 0x10000;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                pc = 0x551B60;
                continue;
            }
            0x551B60 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x7390), (eax));
                let addo = 0x3333;
                eax = eax.wrapping_add(0x3333);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x54), (eax));
                eax = self.m.r32(edi.wrapping_add(0x58));
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = 0x10000;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x551B84; continue; }
                pc = 0x551B80;
                continue;
            }
            0x551B80 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x551B90;
                continue;
            }
            0x551B84 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x551B90; continue; }
                pc = 0x551B8B;
                continue;
            }
            0x551B8B => {
                eax = 0x10000;
                pc = 0x551B90;
                continue;
            }
            0x551B90 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x7398), (eax));
                ecx = self.m.r32(edi.wrapping_add(0x5C));
                ecx = ecx.wrapping_mul(0x32);
                eax = 0x10000;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x551BA5)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = eax;
                { let v = (self.m.r32(edi.wrapping_add(0x58)).wrapping_add(eax)); self.m.w32(edi.wrapping_add(0x58), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x58)); fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(0x58)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x551BC8; continue; }
                pc = 0x551BB3;
                continue;
            }
            0x551BB3 => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(edi.wrapping_add(0x58), (0xFFFFFFFF));
                self.m.w32(edx.wrapping_add(0x7398), (ebx));
                pc = 0x551BC8;
                continue;
            }
            0x551BC5 => {
                self.m.w32(edi.wrapping_add(0x54), (ebx));
                pc = 0x551BC8;
                continue;
            }
            0x551BC8 => {
                eax = self.m.r32(edi.wrapping_add(0x50));
                ecx = self.m.r32(edi.wrapping_add(0x54));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x551BDA; continue; }
                pc = 0x551BD2;
                continue;
            }
            0x551BD2 => {
                let addo = 0xCCC;
                eax = eax.wrapping_add(0xCCC);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x50), (eax));
                pc = 0x551BDA;
                continue;
            }
            0x551BDA => {
                eax = self.m.r32(edi.wrapping_add(0x50));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x551BF6; continue; }
                pc = 0x551BE1;
                continue;
            }
            0x551BE1 => {
                let addo = 0xFFFFF334;
                eax = eax.wrapping_add(0xFFFFF334);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                self.m.w32(edi.wrapping_add(0x50), (eax));
                if fl_a != fl_b { pc = 0x551BF6; continue; }
                pc = 0x551BED;
                continue;
            }
            0x551BED => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x7794), (ebx));
                pc = 0x551BF6;
                continue;
            }
            0x551BF6 => {
                esi = self.m.r32(edi.wrapping_add(0x50));
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x551C01; continue; }
                pc = 0x551BFD;
                continue;
            }
            0x551BFD => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x551C0E;
                continue;
            }
            0x551C01 => {
                fl_a = esi; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x551C0E; continue; }
                pc = 0x551C09;
                continue;
            }
            0x551C09 => {
                esi = 0x10000;
                pc = 0x551C0E;
                continue;
            }
            0x551C0E => {
                fl_a = esi; fl_b = ebx;
                self.m.w32(edi.wrapping_add(0x50), (esi));
                if fl_a == fl_b { pc = 0x551C80; continue; }
                pc = 0x551C15;
                continue;
            }
            0x551C15 => {
                eax = self.m.r32(edi.wrapping_add(0xC0));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x551C36; continue; }
                pc = 0x551C1F;
                continue;
            }
            0x551C1F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10004; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551C2E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546b50(&mut r) { self.gen_bt.push(0x551C2E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551B10, 0x551C2E);
                self.m.w32(edi.wrapping_add(0xC0), (eax));
                pc = 0x551C3D;
                continue;
            }
            0x551C36 => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551C3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c80(&mut r) { self.gen_bt.push(0x551C3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551B10, 0x551C3D);
                pc = 0x551C3D;
                continue;
            }
            0x551C3D => {
                eax = self.m.r32(edi.wrapping_add(0xC4));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x551C61; continue; }
                pc = 0x551C47;
                continue;
            }
            0x551C47 => {
                ecx = self.m.r32(edi.wrapping_add(0x50));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10005; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551C59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546b50(&mut r) { self.gen_bt.push(0x551C59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551B10, 0x551C59);
                self.m.w32(edi.wrapping_add(0xC4), (eax));
                pc = 0x551C6B;
                continue;
            }
            0x551C61 => {
                esi = self.m.r32(edi.wrapping_add(0x50));
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551C6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c80(&mut r) { self.gen_bt.push(0x551C6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551B10, 0x551C6B);
                pc = 0x551C6B;
                continue;
            }
            0x551C6B => {
                edx = self.m.r32(edi.wrapping_add(0x50));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x7794), (edx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x551C80 => {
                edx = self.m.r32(edi.wrapping_add(0xC0));
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x551CBB; continue; }
                pc = 0x551C8A;
                continue;
            }
            0x551C8A => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x551CBB; continue; }
                pc = 0x551C92;
                continue;
            }
            0x551C92 => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x551CBB; continue; }
                pc = 0x551C96;
                continue;
            }
            0x551C96 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x551CAE; continue; }
                pc = 0x551C9E;
                continue;
            }
            0x551C9E => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551CAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x551CAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551B10, 0x551CAC);
                pc = 0x551CBB;
                continue;
            }
            0x551CAE => {
                eax = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x28));
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551CBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x551CBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551B10, 0x551CBB);
                pc = 0x551CBB;
                continue;
            }
            0x551CBB => {
                edx = self.m.r32(edi.wrapping_add(0xC4));
                fl_a = edx; fl_b = ebx;
                self.m.w32(edi.wrapping_add(0xC0), (ebx));
                if fl_a == fl_b { pc = 0x551D03; continue; }
                pc = 0x551CCB;
                continue;
            }
            0x551CCB => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x551D03; continue; }
                pc = 0x551CD3;
                continue;
            }
            0x551CD3 => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x551D03; continue; }
                pc = 0x551CD7;
                continue;
            }
            0x551CD7 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x551CF6; continue; }
                pc = 0x551CDF;
                continue;
            }
            0x551CDF => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551CED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x551CED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551B10, 0x551CED);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0xC4), (ebx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x551CF6 => {
                eax = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551D03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x551D03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551B10, 0x551D03);
                pc = 0x551D03;
                continue;
            }
            0x551D03 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0xC4), (ebx));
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

    /// WA 0x551d10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_551d10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x551D10, 0);
        let mut pc = 0x551D10u32;
        loop {
            match pc {
            0x551D10 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(ebx.wrapping_add(0x98AC)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x551D27; continue; }
                pc = 0x551D1E;
                continue;
            }
            0x551D1E => {
                fl_a = self.m.r32(ebx.wrapping_add(0x98B0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x551D2D; continue; }
                pc = 0x551D27;
                continue;
            }
            0x551D27 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x551D76; continue; }
                pc = 0x551D2D;
                continue;
            }
            0x551D2D => {
                eax = self.m.r32(edi.wrapping_add(0xAC));
                fl_a = eax; fl_b = 0x7333;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x551D41; continue; }
                pc = 0x551D3A;
                continue;
            }
            0x551D3A => {
                let addo = 0x666;
                eax = eax.wrapping_add(0x666);
                fl_a = eax; fl_b = addo;
                pc = 0x551D48;
                continue;
            }
            0x551D41 => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x551D4E; continue; }
                pc = 0x551D43;
                continue;
            }
            0x551D43 => {
                let addo = 0xFFFFFF3C;
                eax = eax.wrapping_add(0xFFFFFF3C);
                fl_a = eax; fl_b = addo;
                pc = 0x551D48;
                continue;
            }
            0x551D48 => {
                self.m.w32(edi.wrapping_add(0xAC), (eax));
                pc = 0x551D4E;
                continue;
            }
            0x551D4E => {
                eax = self.m.r32(edi.wrapping_add(0xAC));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x551D62; continue; }
                pc = 0x551D58;
                continue;
            }
            0x551D58 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi.wrapping_add(0xAC), (eax));
                pc = 0x551D80;
                continue;
            }
            0x551D62 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x551D6E; continue; }
                pc = 0x551D69;
                continue;
            }
            0x551D69 => {
                eax = 0x10000;
                pc = 0x551D6E;
                continue;
            }
            0x551D6E => {
                self.m.w32(edi.wrapping_add(0xAC), (eax));
                pc = 0x551D80;
                continue;
            }
            0x551D76 => {
                self.m.w32(edi.wrapping_add(0xAC), (0));
                pc = 0x551D80;
                continue;
            }
            0x551D80 => {
                eax = self.m.r32(edi.wrapping_add(0xA8));
                ecx = self.m.r32(edi.wrapping_add(0xAC));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x551D97; continue; }
                pc = 0x551D90;
                continue;
            }
            0x551D90 => {
                let addo = 0x28F;
                eax = eax.wrapping_add(0x28F);
                fl_a = eax; fl_b = addo;
                pc = 0x551D9E;
                continue;
            }
            0x551D97 => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x551DA4; continue; }
                pc = 0x551D99;
                continue;
            }
            0x551D99 => {
                let addo = 0xFFFFFF3C;
                eax = eax.wrapping_add(0xFFFFFF3C);
                fl_a = eax; fl_b = addo;
                pc = 0x551D9E;
                continue;
            }
            0x551D9E => {
                self.m.w32(edi.wrapping_add(0xA8), (eax));
                pc = 0x551DA4;
                continue;
            }
            0x551DA4 => {
                esi = self.m.r32(edi.wrapping_add(0xA8));
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x551DB2; continue; }
                pc = 0x551DAE;
                continue;
            }
            0x551DAE => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x551DBF;
                continue;
            }
            0x551DB2 => {
                fl_a = esi; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x551DBF; continue; }
                pc = 0x551DBA;
                continue;
            }
            0x551DBA => {
                esi = 0x10000;
                pc = 0x551DBF;
                continue;
            }
            0x551DBF => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(edi.wrapping_add(0xA8), (esi));
                if fl_a == 0 { pc = 0x551E29; continue; }
                pc = 0x551DC9;
                continue;
            }
            0x551DC9 => {
                eax = self.m.r32(edi.wrapping_add(0xC8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x551DEA; continue; }
                pc = 0x551DD3;
                continue;
            }
            0x551DD3 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10002; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551DE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546b50(&mut r) { self.gen_bt.push(0x551DE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551D10, 0x551DE2);
                self.m.w32(edi.wrapping_add(0xC8), (eax));
                pc = 0x551DF1;
                continue;
            }
            0x551DEA => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551DF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c80(&mut r) { self.gen_bt.push(0x551DF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551D10, 0x551DF1);
                pc = 0x551DF1;
                continue;
            }
            0x551DF1 => {
                eax = self.m.r32(edi.wrapping_add(0xCC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x551E19; continue; }
                pc = 0x551DFB;
                continue;
            }
            0x551DFB => {
                eax = self.m.r32(edi.wrapping_add(0xA8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10003; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551E10);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546b50(&mut r) { self.gen_bt.push(0x551E10); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551D10, 0x551E10);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0xCC), (eax));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x551E19 => {
                esi = self.m.r32(edi.wrapping_add(0xA8));
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551E26);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c80(&mut r) { self.gen_bt.push(0x551E26); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551D10, 0x551E26);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x551E29 => {
                edx = self.m.r32(edi.wrapping_add(0xC8));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x551E60; continue; }
                pc = 0x551E33;
                continue;
            }
            0x551E33 => {
                fl_a = self.m.r32(ebx.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x551E60; continue; }
                pc = 0x551E39;
                continue;
            }
            0x551E39 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x551E60; continue; }
                pc = 0x551E3D;
                continue;
            }
            0x551E3D => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x551E55; continue; }
                pc = 0x551E45;
                continue;
            }
            0x551E45 => {
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551E53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x551E53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551D10, 0x551E53);
                pc = 0x551E60;
                continue;
            }
            0x551E55 => {
                ecx = self.m.r32(ebx.wrapping_add(8));
                eax = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x28));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551E60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x551E60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551D10, 0x551E60);
                pc = 0x551E60;
                continue;
            }
            0x551E60 => {
                edx = self.m.r32(edi.wrapping_add(0xCC));
                fl_a = edx & edx; fl_b = 0;
                self.m.w32(edi.wrapping_add(0xC8), (0));
                if fl_a == 0 { pc = 0x551EB1; continue; }
                pc = 0x551E74;
                continue;
            }
            0x551E74 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x551EB1; continue; }
                pc = 0x551E7D;
                continue;
            }
            0x551E7D => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x551EB1; continue; }
                pc = 0x551E81;
                continue;
            }
            0x551E81 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x551EA4; continue; }
                pc = 0x551E89;
                continue;
            }
            0x551E89 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551E97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x551E97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551D10, 0x551E97);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0xCC), (0));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x551EA4 => {
                eax = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551EB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x551EB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551D10, 0x551EB1);
                pc = 0x551EB1;
                continue;
            }
            0x551EB1 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0xCC), (0));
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

    /// WA 0x551ec0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_551ec0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x551EC0, 0);
        let mut pc = 0x551EC0u32;
        loop {
            match pc {
            0x551EC0 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x7374));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x7378;
                ecx = ecx.wrapping_add(0x7378);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x83;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551EE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546a90(&mut r) { self.gen_bt.push(0x551EE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551EC0, 0x551EE8);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                esi = self.m.r32(eax.wrapping_add(0x7378));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x551F1F; continue; }
                pc = 0x551EF5;
                continue;
            }
            0x551EF5 => {
                eax = self.m.r32(edi.wrapping_add(0xB4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x551F16; continue; }
                pc = 0x551EFF;
                continue;
            }
            0x551EFF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10020; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551F0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546b50(&mut r) { self.gen_bt.push(0x551F0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551EC0, 0x551F0E);
                self.m.w32(edi.wrapping_add(0xB4), (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x551F16 => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551F1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c80(&mut r) { self.gen_bt.push(0x551F1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551EC0, 0x551F1D);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x551F1F => {
                edx = self.m.r32(edi.wrapping_add(0xB4));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x551F62; continue; }
                pc = 0x551F29;
                continue;
            }
            0x551F29 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x551F62; continue; }
                pc = 0x551F2F;
                continue;
            }
            0x551F2F => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x551F62; continue; }
                pc = 0x551F33;
                continue;
            }
            0x551F33 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x551F55; continue; }
                pc = 0x551F3B;
                continue;
            }
            0x551F3B => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551F49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x551F49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551EC0, 0x551F49);
                self.m.w32(edi.wrapping_add(0xB4), (0));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x551F55 => {
                eax = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551F62);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x551F62); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551EC0, 0x551F62);
                pc = 0x551F62;
                continue;
            }
            0x551F62 => {
                self.m.w32(edi.wrapping_add(0xB4), (0));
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

    /// WA 0x551f70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_551f70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x551F70, 0);
        let mut pc = 0x551F70u32;
        loop {
            match pc {
            0x551F70 => {
                eax = self.m.r32(edi.wrapping_add(0x94));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 0x10000;
                fl_a = eax; fl_b = 0;
                let addo = 0x737C;
                ecx = ecx.wrapping_add(0x737C);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx); fl_b = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x551F91; continue; }
                pc = 0x551F8D;
                continue;
            }
            0x551F8D => {
                self.m.w32(ecx, (eax));
                pc = 0x551F9D;
                continue;
            }
            0x551F91 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x1CA;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551F9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546a90(&mut r) { self.gen_bt.push(0x551F9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551F70, 0x551F9D);
                pc = 0x551F9D;
                continue;
            }
            0x551F9D => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                esi = self.m.r32(eax.wrapping_add(0x737C));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x551FD4; continue; }
                pc = 0x551FAA;
                continue;
            }
            0x551FAA => {
                eax = self.m.r32(edi.wrapping_add(0xB0));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x551FCB; continue; }
                pc = 0x551FB4;
                continue;
            }
            0x551FB4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10001; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551FC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546b50(&mut r) { self.gen_bt.push(0x551FC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551F70, 0x551FC3);
                self.m.w32(edi.wrapping_add(0xB0), (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x551FCB => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551FD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c80(&mut r) { self.gen_bt.push(0x551FD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551F70, 0x551FD2);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x551FD4 => {
                edx = self.m.r32(edi.wrapping_add(0xB0));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x552017; continue; }
                pc = 0x551FDE;
                continue;
            }
            0x551FDE => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x552017; continue; }
                pc = 0x551FE4;
                continue;
            }
            0x551FE4 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x552017; continue; }
                pc = 0x551FE8;
                continue;
            }
            0x551FE8 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x55200A; continue; }
                pc = 0x551FF0;
                continue;
            }
            0x551FF0 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x551FFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x551FFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551F70, 0x551FFE);
                self.m.w32(edi.wrapping_add(0xB0), (0));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55200A => {
                eax = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552017);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552017); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x551F70, 0x552017);
                pc = 0x552017;
                continue;
            }
            0x552017 => {
                self.m.w32(edi.wrapping_add(0xB0), (0));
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

    /// WA 0x552030 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_552030(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x552030, 0);
        let mut pc = 0x552030u32;
        loop {
            match pc {
            0x552030 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xB4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552051);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x552051); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552030, 0x552051);
                { let v = 0x94; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552060);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x552060); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552030, 0x552060);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(4), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a == 0 { pc = 0x552087; continue; }
                pc = 0x552073;
                continue;
            }
            0x552073 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x18;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552083);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f3d0(&mut r) { self.gen_bt.push(0x552083); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552030, 0x552083);
                esi = eax;
                pc = 0x552089;
                continue;
            }
            0x552087 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x552089;
                continue;
            }
            0x552089 => {
                self.m.w32(esp.wrapping_add(0x10), (0xFFFFFFFF));
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55209C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55209C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552030, 0x55209C);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5520A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5520A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552030, 0x5520A7);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5520B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5520B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552030, 0x5520B2);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5520BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5520BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552030, 0x5520BD);
                ecx = self.m.r32(esp.wrapping_add(8));
                esi = self.m.r32(esp);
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

    /// WA 0x5520d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5520d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5520D0, 0);
        let mut pc = 0x5520D0u32;
        loop {
            match pc {
            0x5520D0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xB4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5520F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5520F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5520D0, 0x5520F1);
                { let v = 0x94; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552100);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x552100); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5520D0, 0x552100);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(4), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a == 0 { pc = 0x552127; continue; }
                pc = 0x552113;
                continue;
            }
            0x552113 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x17;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552123);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f3d0(&mut r) { self.gen_bt.push(0x552123); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5520D0, 0x552123);
                esi = eax;
                pc = 0x552129;
                continue;
            }
            0x552127 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x552129;
                continue;
            }
            0x552129 => {
                self.m.w32(esp.wrapping_add(0x10), (0xFFFFFFFF));
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = 0x1C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55213C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55213C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5520D0, 0x55213C);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552147);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552147); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5520D0, 0x552147);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552152);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552152); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5520D0, 0x552152);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55215D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55215D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5520D0, 0x55215D);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552168);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552168); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5520D0, 0x552168);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = 0x15; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552173);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552173); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5520D0, 0x552173);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55217E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55217E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5520D0, 0x55217E);
                ecx = self.m.r32(esp.wrapping_add(8));
                esi = self.m.r32(esp);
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

    /// WA 0x552190 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_552190(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x552190, 0);
        let mut pc = 0x552190u32;
        loop {
            match pc {
            0x552190 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xB4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5521B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5521B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x5521B1);
                { let v = 0x94; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5521C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5521C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x5521C0);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(4), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a == 0 { pc = 0x5521E3; continue; }
                pc = 0x5521D3;
                continue;
            }
            0x5521D3 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x19;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5521DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f3d0(&mut r) { self.gen_bt.push(0x5521DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x5521DF);
                esi = eax;
                pc = 0x5521E5;
                continue;
            }
            0x5521E3 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5521E5;
                continue;
            }
            0x5521E5 => {
                self.m.w32(esp.wrapping_add(0x10), (0xFFFFFFFF));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                { let v = 0x4B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5521F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5521F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x5521F8);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                { let v = 0x1C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552203);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552203); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x552203);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55220E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55220E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x55220E);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552219);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552219); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x552219);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552224);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552224); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x552224);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55222F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55222F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x55222F);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55223A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55223A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x55223A);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                { let v = 0x2D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552245);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552245); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x552245);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                { let v = 0x2E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552250);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552250); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x552250);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55225B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55225B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x55225B);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x552275; continue; }
                pc = 0x55226A;
                continue;
            }
            0x55226A => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = 0xE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552275);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552275); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x552275);
                pc = 0x552275;
                continue;
            }
            0x552275 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = 0x15; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552280);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552280); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x552280);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55228B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55228B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552190, 0x55228B);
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

    /// WA 0x5522a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5522a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5522A0, 0);
        let mut pc = 0x5522A0u32;
        loop {
            match pc {
            0x5522A0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xB54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5522C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5522C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5522A0, 0x5522C1);
                { let v = 0xB34; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5522D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5522D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5522A0, 0x5522D0);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(4), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a == 0 { pc = 0x5522EE; continue; }
                pc = 0x5522E3;
                continue;
            }
            0x5522E3 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5522EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5466c0(&mut r) { self.gen_bt.push(0x5522EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5522A0, 0x5522EE);
                pc = 0x5522EE;
                continue;
            }
            0x5522EE => {
                ecx = self.m.r32(esp.wrapping_add(8));
                esi = self.m.r32(esp);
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

    /// WA 0x552300 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_552300(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x552300, 0);
        let mut pc = 0x552300u32;
        loop {
            match pc {
            0x552300 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x654; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552321);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x552321); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552300, 0x552321);
                { let v = 0x634; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552330);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x552330); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552300, 0x552330);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(4), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a == 0 { pc = 0x55234E; continue; }
                pc = 0x552343;
                continue;
            }
            0x552343 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55234E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54edc0(&mut r) { self.gen_bt.push(0x55234E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552300, 0x55234E);
                pc = 0x55234E;
                continue;
            }
            0x55234E => {
                ecx = self.m.r32(esp.wrapping_add(8));
                esi = self.m.r32(esp);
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

    /// WA 0x552360 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_552360(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x552360, 0);
        let mut pc = 0x552360u32;
        loop {
            match pc {
            0x552360 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x177C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552381);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x552381); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552360, 0x552381);
                { let v = 0x175C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552390);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x552390); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552360, 0x552390);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(4), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a == 0 { pc = 0x5523AE; continue; }
                pc = 0x5523A3;
                continue;
            }
            0x5523A3 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5523AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_505440(&mut r) { self.gen_bt.push(0x5523AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552360, 0x5523AE);
                pc = 0x5523AE;
                continue;
            }
            0x5523AE => {
                ecx = self.m.r32(esp.wrapping_add(8));
                esi = self.m.r32(esp);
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

    /// WA 0x5523c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5523c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5523C0, 0);
        let mut pc = 0x5523C0u32;
        loop {
            match pc {
            0x5523C0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B690; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x60;
                esp = esp.wrapping_sub(0x60);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x7C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5523EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5523EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x5523EB);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (eax));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                eax = esp.wrapping_add(0x48);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5523FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5523FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x5523FE);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = (self.m.r8(eax.wrapping_add(0x44C)) as u32);
                edi = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ecx; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x552433; continue; }
                pc = 0x552418;
                continue;
            }
            0x552418 => {
                let addo = 0x1004;
                eax = eax.wrapping_add(0x1004);
                fl_a = eax; fl_b = addo;
                pc = 0x552420;
                continue;
            }
            0x552420 => {
                esi = (self.m.r8(eax) as u32);
                let addo = esi;
                edi = edi.wrapping_add(esi);
                fl_a = edi; fl_b = addo;
                let addo = 0xBB8;
                eax = eax.wrapping_add(0xBB8);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x552420; continue; }
                pc = 0x55242F;
                continue;
            }
            0x55242F => {
                self.m.w32(esp.wrapping_add(0x18), (edi));
                pc = 0x552433;
                continue;
            }
            0x552433 => {
                eax = self.m.r32(edx.wrapping_add(0x50C));
                fl_a = self.m.r32(eax); fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x552468; continue; }
                pc = 0x55243D;
                continue;
            }
            0x55243D => {
                fl_a = self.m.r32(edx.wrapping_add(0x7370)); fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5528A9; continue; }
                pc = 0x552449;
                continue;
            }
            0x552449 => {
                self.m.w32(edx.wrapping_add(0x7370), (1));
                ecx = self.m.r32(esp.wrapping_add(0x70));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x6C;
                esp = esp.wrapping_add(0x6C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x552468 => {
                ecx = self.m.r32(esp.wrapping_add(0x84));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD935)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                if fl_a <= fl_b { pc = 0x5527A2; continue; }
                pc = 0x55247F;
                continue;
            }
            0x55247F => {
                pc = 0x552485;
                continue;
            }
            0x552481 => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x552485;
                continue;
            }
            0x552485 => {
                edx = self.m.r32(esp.wrapping_add(0x80));
                ecx = self.m.r32(edx.wrapping_add(0x2C));
                esi = self.m.r32(ecx.wrapping_add(0x50C));
                fl_a = self.m.r32(esi); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5527A2; continue; }
                pc = 0x55249D;
                continue;
            }
            0x55249D => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD937)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x552534; continue; }
                pc = 0x5524AC;
                continue;
            }
            0x5524AC => {
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x10)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x55251D; continue; }
                pc = 0x5524C9;
                continue;
            }
            0x5524C9 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x55250A; continue; }
                pc = 0x5524CE;
                continue;
            }
            0x5524CE => {
                eax = self.m.r32(ecx.wrapping_add(0x72F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x72F0), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x80));
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                esi = self.m.r32(edx.wrapping_add(0x50C));
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552504);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5419c0(&mut r) { self.gen_bt.push(0x552504); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x552504);
                edi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x552563;
                continue;
            }
            0x55250A => {
                fl_a = self.m.r32(esi); fl_b = ebx;
                if fl_a == fl_b { pc = 0x55279E; continue; }
                pc = 0x552512;
                continue;
            }
            0x552512 => {
                edx = self.m.r32(esi.wrapping_add(8));
                edi = self.m.r32(edx);
                self.m.w32(esp.wrapping_add(0x14), (edi));
                pc = 0x55256F;
                continue;
            }
            0x55251D => {
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x55279E; continue; }
                pc = 0x552527;
                continue;
            }
            0x552527 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                edi = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(8)).wrapping_sub(8));
                self.m.w32(esp.wrapping_add(0x14), (edi));
                pc = 0x55256F;
                continue;
            }
            0x552534 => {
                eax = self.m.r32(ecx.wrapping_add(0x72F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x72F0), (eax));
                edx = self.m.r32(edx.wrapping_add(0x2C));
                esi = self.m.r32(edx.wrapping_add(0x50C));
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552563);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5419c0(&mut r) { self.gen_bt.push(0x552563); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x552563);
                pc = 0x552563;
                continue;
            }
            0x552563 => {
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5527A2; continue; }
                pc = 0x55256B;
                continue;
            }
            0x55256B => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x55256F;
                continue;
            }
            0x55256F => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552576);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541a70(&mut r) { self.gen_bt.push(0x552576); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x552576);
                edx = self.m.r32(esp.wrapping_add(0x84));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0xD934)) as u32)) & 0xFF);
                ecx = edi;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                edi = edi & 0xFFFF;
                fl_a = edi; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x24), (0x30));
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                self.m.w32(esp.wrapping_add(0x2C), (0x3C));
                if (fl_a as u8 as i8) >= (fl_b as u8 as i8) { pc = 0x5525FE; continue; }
                pc = 0x5525A6;
                continue;
            }
            0x5525A6 => {
                eax = self.m.r32(esp.wrapping_add(0x80));
                eax = self.m.r32(eax.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9A1)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5525CE; continue; }
                pc = 0x5525BB;
                continue;
            }
            0x5525BB => {
                fl_a = self.m.r32(edx.wrapping_add(0xD9D4)); fl_b = 1;
                if fl_a != fl_b { pc = 0x5525CE; continue; }
                pc = 0x5525C4;
                continue;
            }
            0x5525C4 => {
                self.m.w32(esp.wrapping_add(0x30), (0xFFFFFFFF));
                pc = 0x55260B;
                continue;
            }
            0x5525CE => {
                esi = self.m.r32(eax.wrapping_add(0x72F0));
                esi = esi.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                esi = esi.wrapping_add(0x3C6EF35F);
                fl_a = esi; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x72F0), (esi));
                eax = 0x57619F1;
                { let p = (eax as u64) * (esi as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (6 - 1)) & 1;
                edx = (edx >> (6 & 31));
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_mul(0xBB8);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x30), (esi));
                pc = 0x55260B;
                continue;
            }
            0x5525FE => {
                edx = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                edx = edx.wrapping_mul(0x3E8);
                self.m.w32(esp.wrapping_add(0x30), (edx));
                pc = 0x55260B;
                continue;
            }
            0x55260B => {
                eax = self.m.r32(esp.wrapping_add(0x80));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                ebp = ecx;
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0xD936)) as u32)) & 0xFF);
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x34), (ebx));
                self.m.w32(esp.wrapping_add(0x38), (0x64));
                self.m.w32(esp.wrapping_add(0x3C), (0x32));
                self.m.w32(esp.wrapping_add(0x40), (ebx));
                self.m.w32(esp.wrapping_add(0x44), (ebx));
                self.m.w32(esp.wrapping_add(0x48), (ebx));
                self.m.w32(esp.wrapping_add(0x4C), (ebp));
                self.m.w32(esp.wrapping_add(0x50), (edi));
                self.m.w32(esp.wrapping_add(0x54), (ebx));
                self.m.w32(esp.wrapping_add(0x58), (ebx));
                if fl_a != fl_b { pc = 0x5526A5; continue; }
                pc = 0x55265A;
                continue;
            }
            0x55265A => {
                { let v = 0x1BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552664);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x552664); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x552664);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x19C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552675);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x552675); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x552675);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x78), (ebx));
                if fl_a == fl_b { pc = 0x552775; continue; }
                pc = 0x552688;
                continue;
            }
            0x552688 => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x4C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5526A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_506660(&mut r) { self.gen_bt.push(0x5526A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x5526A0);
                pc = 0x552775;
                continue;
            }
            0x5526A5 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                if fl_a != fl_b { pc = 0x5526E8; continue; }
                pc = 0x5526A9;
                continue;
            }
            0x5526A9 => {
                { let v = 0x134; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5526B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5526B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x5526B3);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x114; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5526C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5526C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x5526C4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x78), (1));
                if fl_a == fl_b { pc = 0x552775; continue; }
                pc = 0x5526DB;
                continue;
            }
            0x5526DB => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55276D;
                continue;
            }
            0x5526E8 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x10)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x552737; continue; }
                pc = 0x5526EF;
                continue;
            }
            0x5526EF => {
                { let v = 0x1BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5526F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5526F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x5526F9);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x19C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55270A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x55270A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x55270A);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x78), (2));
                if fl_a == fl_b { pc = 0x552775; continue; }
                pc = 0x55271D;
                continue;
            }
            0x55271D => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x4C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552735);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_506660(&mut r) { self.gen_bt.push(0x552735); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x552735);
                pc = 0x552775;
                continue;
            }
            0x552737 => {
                { let v = 0x134; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552741);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x552741); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x552741);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x114; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552752);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x552752); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x552752);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x78), (3));
                if fl_a == fl_b { pc = 0x552775; continue; }
                pc = 0x552765;
                continue;
            }
            0x552765 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55276D;
                continue;
            }
            0x55276D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552775);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_504af0(&mut r) { self.gen_bt.push(0x552775); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x552775);
                pc = 0x552775;
                continue;
            }
            0x552775 => {
                edx = self.m.r32(esp.wrapping_add(0x84));
                eax = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x78), (0xFFFFFFFF));
                ecx = (self.m.r8(edx.wrapping_add(0xD935)) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x552481; continue; }
                pc = 0x55279E;
                continue;
            }
            0x55279E => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x5527A2;
                continue;
            }
            0x5527A2 => {
                edx = self.m.r32(esp.wrapping_add(0x80));
                ecx = self.m.r32(edx.wrapping_add(0x2C));
                esi = self.m.r32(ecx.wrapping_add(0x50C));
                fl_a = self.m.r32(esi); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5528A9; continue; }
                pc = 0x5527BA;
                continue;
            }
            0x5527BA => {
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x10)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                edx = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x55284F; continue; }
                pc = 0x5527DB;
                continue;
            }
            0x5527DB => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x552840; continue; }
                pc = 0x5527E0;
                continue;
            }
            0x5527E0 => {
                eax = self.m.r32(ecx.wrapping_add(0x72F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x72F0), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x80));
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                esi = self.m.r32(edx.wrapping_add(0x50C));
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552816);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5419c0(&mut r) { self.gen_bt.push(0x552816); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5523C0, 0x552816);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5528A9; continue; }
                pc = 0x55281E;
                continue;
            }
            0x55281E => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x552822;
                continue;
            }
            0x552822 => {
                edx = self.m.r32(esi);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x552888; continue; }
                pc = 0x55282A;
                continue;
            }
            0x55282A => {
                ecx = self.m.r32(esi.wrapping_add(8));
                pc = 0x552830;
                continue;
            }
            0x552830 => {
                fl_a = self.m.r32(ecx); fl_b = edi;
                if fl_a == fl_b { pc = 0x552862; continue; }
                pc = 0x552834;
                continue;
            }
            0x552834 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 8;
                ecx = ecx.wrapping_add(8);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x552830; continue; }
                pc = 0x55283E;
                continue;
            }
            0x55283E => {
                pc = 0x552888;
                continue;
            }
            0x552840 => {
                fl_a = self.m.r32(esi); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5528A9; continue; }
                pc = 0x552844;
                continue;
            }
            0x552844 => {
                edx = self.m.r32(esi.wrapping_add(8));
                edi = self.m.r32(edx);
                self.m.w32(esp.wrapping_add(0x14), (edi));
                pc = 0x552822;
                continue;
            }
            0x55284F => {
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5528A9; continue; }
                pc = 0x552855;
                continue;
            }
            0x552855 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                edi = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(8)).wrapping_sub(8));
                self.m.w32(esp.wrapping_add(0x14), (edi));
                pc = 0x552822;
                continue;
            }
            0x552862 => {
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                self.m.w32(esi, (edx));
                ecx = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x552888; continue; }
                pc = 0x55286D;
                continue;
            }
            0x55286D => {
                pc = 0x552870;
                continue;
            }
            0x552870 => {
                edx = self.m.r32(esi.wrapping_add(8));
                eax = edx.wrapping_add(ecx.wrapping_mul(8));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(eax, (edx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(4), (edx));
                fl_a = ecx; fl_b = self.m.r32(esi);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x552870; continue; }
                pc = 0x552888;
                continue;
            }
            0x552888 => {
                eax = self.m.r32(esp.wrapping_add(0x80));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                esi = self.m.r32(ecx.wrapping_add(0x50C));
                edx = self.m.r32(esp.wrapping_add(0x18));
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                fl_a = self.m.r32(esi); fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5527BA; continue; }
                pc = 0x5528A9;
                continue;
            }
            0x5528A9 => {
                ecx = self.m.r32(esp.wrapping_add(0x70));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x6C;
                esp = esp.wrapping_add(0x6C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5528c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5528c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5528C0, 0);
        let mut pc = 0x5528C0u32;
        loop {
            match pc {
            0x5528C0 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x611898; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = (((self.m.r8(ebp.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = ((1) & 0xFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 1;
                if fl_a < fl_b { pc = 0x552949; continue; }
                pc = 0x5528EB;
                continue;
            }
            0x5528EB => {
                ebx = ebp.wrapping_add(0x450);
                pc = 0x5528F1;
                continue;
            }
            0x5528F1 => {
                { let v = 0x460; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5528FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5528FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5528C0, 0x5528FB);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x440; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55290D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x55290D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5528C0, 0x55290D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0));
                if fl_a == 0 { pc = 0x55292D; continue; }
                pc = 0x552920;
                continue;
            }
            0x552920 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55292D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_555bb0(&mut r) { self.gen_bt.push(0x55292D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5528C0, 0x55292D);
                pc = 0x55292D;
                continue;
            }
            0x55292D => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                ecx = (self.m.r8(ebp.wrapping_add(0x44C)) as u32);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0xBB8;
                ebx = ebx.wrapping_add(0xBB8);
                fl_a = ebx; fl_b = addo;
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5528F1; continue; }
                pc = 0x552949;
                continue;
            }
            0x552949 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x552960 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_552960(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x552960, 0);
        let mut pc = 0x552960u32;
        loop {
            match pc {
            0x552960 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xB4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (0x20));
                ebx = 0x12345678;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552993);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x552993); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552960, 0x552993);
                { let v = 0x94; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5529A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5529A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552960, 0x5529A3);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x2C), (esi));
                fl_a = esi; fl_b = ebp;
                edi = self.m.r32(esp.wrapping_add(0x40));
                self.m.w32(esp.wrapping_add(0x38), (ebp));
                if fl_a == fl_b { pc = 0x5529C8; continue; }
                pc = 0x5529B6;
                continue;
            }
            0x5529B6 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0x1B);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5529C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f3d0(&mut r) { self.gen_bt.push(0x5529C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552960, 0x5529C0);
                esi = eax;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x5529CE;
                continue;
            }
            0x5529C8 => {
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                esi = ebp;
                pc = 0x5529CE;
                continue;
            }
            0x5529CE => {
                self.m.w32(esp.wrapping_add(0x38), (0xFFFFFFFF));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5529E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5529E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552960, 0x5529E1);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5529EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5529EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552960, 0x5529EC);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5529F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5529F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552960, 0x5529F7);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                { let v = 0x54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552A02);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552A02); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552960, 0x552A02);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x77A0));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x779C));
                ecx = ecx.wrapping_sub(self.m.r32(eax.wrapping_add(0x779C)));
                esi = self.m.r32(eax.wrapping_add(0x777C));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = 0; fl_b = esi;
                esi = 0u32.wrapping_sub(esi);
                esi = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                esi = esi & 0x100;
                fl_a = esi; fl_b = 0;
                let addo = 0xFFFFFF00;
                esi = esi.wrapping_add(0xFFFFFF00);
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x777C)); fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (esi));
                if fl_a == fl_b { pc = 0x552A42; continue; }
                pc = 0x552A3A;
                continue;
            }
            0x552A3A => {
                self.m.w32(esp.wrapping_add(0x10), (0xA));
                pc = 0x552A42;
                continue;
            }
            0x552A42 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x552B74; continue; }
                pc = 0x552A50;
                continue;
            }
            0x552A50 => {
                self.m.w32(esp.wrapping_add(0x20), (ebp));
                self.m.w32(esp.wrapping_add(0x1C), (0x190000));
                pc = 0x552A6C;
                continue;
            }
            0x552A60 => {
                edi = self.m.r32(esp.wrapping_add(0x40));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x552A6C;
                continue;
            }
            0x552A6C => {
                eax = ebx;
                ebx = ebx.wrapping_mul(0x19660D);
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x552A7A)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edi = self.m.r32(edi.wrapping_add(0x2C));
                ecx = (((self.m.r16(edi.wrapping_add(0x779E)) as u32) as u16 as i16 as i32) as u32);
                edi = self.m.r32(edi.wrapping_add(0x77C4));
                eax = 0x66666667;
                let addo = 0x3C6EF35F;
                ebx = ebx.wrapping_add(0x3C6EF35F);
                fl_a = ebx; fl_b = addo;
                ebp = edx;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x18)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esp.wrapping_add(0x10)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x552AAB)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = ecx;
                ebp = ebp.wrapping_add(ecx);
                fl_a = ebp; fl_b = addo;
                ecx = ebx;
                ebx = eax;
                let addo = esi;
                ebx = ebx.wrapping_add(esi);
                fl_a = ebx; fl_b = addo;
                eax = edi;
                esi = ecx;
                ecx = ecx.wrapping_mul(0x19660D);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edi = eax;
                fl_c = (((edi as i32) >> (4 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (4 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                esi = esi & 0xFFFF;
                fl_a = esi; fl_b = 0;
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                let addo = 0x8000;
                esi = esi.wrapping_add(0x8000);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & 0x10000; fl_b = 0;
                if fl_a == 0 { pc = 0x552AEA; continue; }
                pc = 0x552AE8;
                continue;
            }
            0x552AE8 => {
                fl_a = 0; fl_b = esi;
                esi = 0u32.wrapping_sub(esi);
                pc = 0x552AEA;
                continue;
            }
            0x552AEA => {
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                { let v = 0x74; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552AFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x552AFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552960, 0x552AFF);
                { let v = 0x54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552B0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x552B0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552960, 0x552B0D);
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x38), (1));
                if fl_a == 0 { pc = 0x552B4D; continue; }
                pc = 0x552B24;
                continue;
            }
            0x552B24 => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ebp as u64) >> (32 - 16)) as u32 & 1;
                ebp = ebp.wrapping_shl(0x10 & 31);
                fl_a = ebp; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esp.wrapping_add(0x1C)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x552B33)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edx = 2;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                esi = ecx;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552B4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5482e0(&mut r) { self.gen_bt.push(0x552B4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552960, 0x552B4D);
                pc = 0x552B4D;
                continue;
            }
            0x552B4D => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x1C), v); }
                let addo = 3;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_add(3)); self.m.w32(esp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x38), (0xFFFFFFFF));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x552A60; continue; }
                pc = 0x552B74;
                continue;
            }
            0x552B74 => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x552b90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_552b90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x552B90, 0);
        let mut pc = 0x552B90u32;
        loop {
            match pc {
            0x552B90 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(0x7C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 1;
                fl_a = ebx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x552BE8; continue; }
                pc = 0x552B9F;
                continue;
            }
            0x552B9F => {
                esi = self.m.r32(eax.wrapping_add(0x2C));
                let addo = 0x4648;
                esi = esi.wrapping_add(0x4648);
                fl_a = esi; fl_b = addo;
                pc = 0x552BB0;
                continue;
            }
            0x552BB0 => {
                edx = self.m.r32(esi.wrapping_add(0x4F8));
                ecx = 1;
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x552BDB; continue; }
                pc = 0x552BBF;
                continue;
            }
            0x552BBF => {
                eax = esi;
                pc = 0x552BC1;
                continue;
            }
            0x552BC1 => {
                fl_a = self.m.r32(eax.wrapping_add(0x5C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x552BCF; continue; }
                pc = 0x552BC7;
                continue;
            }
            0x552BC7 => {
                fl_a = self.m.r32(eax); fl_b = 0x87;
                if fl_a != fl_b { pc = 0x552BEE; continue; }
                pc = 0x552BCF;
                continue;
            }
            0x552BCF => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x552BC1; continue; }
                pc = 0x552BDB;
                continue;
            }
            0x552BDB => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0x51C;
                esi = esi.wrapping_add(0x51C);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x552BB0; continue; }
                pc = 0x552BE8;
                continue;
            }
            0x552BE8 => {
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
            0x552BEE => {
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

    /// WA 0x552c00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_552c00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x552C00, 0);
        let mut pc = 0x552C00u32;
        loop {
            match pc {
            0x552C00 => {
                fl_a = esp; fl_b = 0x7C0;
                esp = esp.wrapping_sub(0x7C0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebp = 1;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x7C)); fl_b = ebp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x552DA8; continue; }
                pc = 0x552C27;
                continue;
            }
            0x552C27 => {
                self.m.w32(esp.wrapping_add(0x14), (0x10));
                self.m.w32(esp.wrapping_add(0xC), (0x51C));
                pc = 0x552C40;
                continue;
            }
            0x552C40 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4624));
                esi = 1;
                fl_a = eax; fl_b = esi;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x552D1E; continue; }
                pc = 0x552C5F;
                continue;
            }
            0x552C5F => {
                self.m.w32(esp.wrapping_add(0x10), (0x9C));
                pc = 0x552C67;
                continue;
            }
            0x552C67 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x40EC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x552D05; continue; }
                pc = 0x552C83;
                continue;
            }
            0x552C83 => {
                fl_a = self.m.r32(eax.wrapping_add(0x4090)); fl_b = 0x87;
                if fl_a == fl_b { pc = 0x552D05; continue; }
                pc = 0x552C8F;
                continue;
            }
            0x552C8F => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = eax.wrapping_add(esi.wrapping_mul(1));
                edx = ecx;
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                eax = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2);
                eax = eax & 0x800000FF;
                fl_a = eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x552CAD; continue; }
                pc = 0x552CA6;
                continue;
            }
            0x552CA6 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax | 0xFFFFFF00;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x552CAD;
                continue;
            }
            0x552CAD => {
                edx = self.m.r32(edi.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4)));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x552CCC; continue; }
                pc = 0x552CB7;
                continue;
            }
            0x552CB7 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 2;
                if fl_a != fl_b { pc = 0x552CC6; continue; }
                pc = 0x552CBD;
                continue;
            }
            0x552CBD => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x552D80; continue; }
                pc = 0x552CC6;
                continue;
            }
            0x552CC6 => {
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x552CB7; continue; }
                pc = 0x552CCC;
                continue;
            }
            0x552CCC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x552CCE;
                continue;
            }
            0x552CCE => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552CE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552CE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552C00, 0x552CE6);
                fl_a = ebx & ebx; fl_b = 0;
                eax = self.m.r32(esp.wrapping_add(0x28));
                if fl_a == 0 { pc = 0x552CF4; continue; }
                pc = 0x552CEE;
                continue;
            }
            0x552CEE => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x552D05; continue; }
                pc = 0x552CF4;
                continue;
            }
            0x552CF4 => {
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                self.m.w32(esp.wrapping_add(0x20), (esi));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                ebx = 1;
                pc = 0x552D05;
                continue;
            }
            0x552D05 => {
                let addo = 0x9C;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(0x9C)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x24));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x552C67; continue; }
                pc = 0x552D1A;
                continue;
            }
            0x552D1A => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x552D1E;
                continue;
            }
            0x552D1E => {
                let addo = 0x51C;
                { let v = (self.m.r32(esp.wrapping_add(0xC)).wrapping_add(0x51C)); self.m.w32(esp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = addo;
                let addo = 0x10;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(0x10)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(edi.wrapping_add(0x7C));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x552C40; continue; }
                pc = 0x552D37;
                continue;
            }
            0x552D37 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x552DA8; continue; }
                pc = 0x552D3B;
                continue;
            }
            0x552D3B => {
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x20));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = ecx; fl_b = addo;
                eax = ecx;
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2);
                edx = edx & 0x800000FF;
                fl_a = edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x552D5B; continue; }
                pc = 0x552D53;
                continue;
            }
            0x552D53 => {
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                edx = edx | 0xFFFFFF00;
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                pc = 0x552D5B;
                continue;
            }
            0x552D5B => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x552DA8; continue; }
                pc = 0x552D65;
                continue;
            }
            0x552D65 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 2;
                if fl_a != fl_b { pc = 0x552D70; continue; }
                pc = 0x552D6B;
                continue;
            }
            0x552D6B => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x552D88; continue; }
                pc = 0x552D70;
                continue;
            }
            0x552D70 => {
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x552D65; continue; }
                pc = 0x552D76;
                continue;
            }
            0x552D76 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7C0;
                esp = esp.wrapping_add(0x7C0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x552D80 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                pc = 0x552CCE;
                continue;
            }
            0x552D88 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x552DA8; continue; }
                pc = 0x552D8F;
                continue;
            }
            0x552D8F => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x3C0);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552DA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552DA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552C00, 0x552DA8);
                pc = 0x552DA8;
                continue;
            }
            0x552DA8 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7C0;
                esp = esp.wrapping_add(0x7C0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x552dc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_552dc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x552DC0, 0);
        let mut pc = 0x552DC0u32;
        loop {
            match pc {
            0x552DC0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(0x7C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 1;
                fl_a = ebx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x552E10; continue; }
                pc = 0x552DCF;
                continue;
            }
            0x552DCF => {
                esi = self.m.r32(eax.wrapping_add(0x2C));
                let addo = 0x469C;
                esi = esi.wrapping_add(0x469C);
                fl_a = esi; fl_b = addo;
                pc = 0x552DE0;
                continue;
            }
            0x552DE0 => {
                edx = self.m.r32(esi.wrapping_add(0x4A4));
                eax = 1;
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x552E03; continue; }
                pc = 0x552DEF;
                continue;
            }
            0x552DEF => {
                ecx = esi;
                pc = 0x552DF1;
                continue;
            }
            0x552DF1 => {
                fl_a = self.m.r32(ecx); fl_b = 0;
                if fl_a != fl_b { pc = 0x552E16; continue; }
                pc = 0x552DF6;
                continue;
            }
            0x552DF6 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x552DF1; continue; }
                pc = 0x552E03;
                continue;
            }
            0x552E03 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0x51C;
                esi = esi.wrapping_add(0x51C);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x552DE0; continue; }
                pc = 0x552E10;
                continue;
            }
            0x552E10 => {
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
            0x552E16 => {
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

    /// WA 0x552e20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_552e20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x552E20, 0);
        let mut pc = 0x552E20u32;
        loop {
            match pc {
            0x552E20 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x44; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552E32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552E32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552E20, 0x552E32);
                ebx = 1;
                fl_a = self.m.r32(esi.wrapping_add(0x7C)); fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x552E93; continue; }
                pc = 0x552E3C;
                continue;
            }
            0x552E3C => {
                edx = 0x51C;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x552E42;
                continue;
            }
            0x552E42 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4624));
                fl_a = eax; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x552E84; continue; }
                pc = 0x552E51;
                continue;
            }
            0x552E51 => {
                ecx = 0x9C;
                edi = eax;
                pc = 0x552E58;
                continue;
            }
            0x552E58 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x40E4)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x552E79; continue; }
                pc = 0x552E67;
                continue;
            }
            0x552E67 => {
                fl_a = self.m.r32(eax.wrapping_add(0x4090)); fl_b = 0x87;
                if fl_a != fl_b { pc = 0x552E79; continue; }
                pc = 0x552E73;
                continue;
            }
            0x552E73 => {
                self.m.w32(eax.wrapping_add(0x40E4), (ebp));
                pc = 0x552E79;
                continue;
            }
            0x552E79 => {
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x552E58; continue; }
                pc = 0x552E84;
                continue;
            }
            0x552E84 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 0x51C;
                edx = edx.wrapping_add(0x51C);
                fl_a = edx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x7C));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x552E42; continue; }
                pc = 0x552E92;
                continue;
            }
            0x552E92 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x552E93;
                continue;
            }
            0x552E93 => {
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

    /// WA 0x552ea0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_552ea0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x552EA0, 0);
        let mut pc = 0x552EA0u32;
        loop {
            match pc {
            0x552EA0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esi = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x7788));
                ebx = self.m.r32(esi.wrapping_add(0x7784));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = ecx & 0x10000;
                fl_a = ecx; fl_b = 0;
                eax = ecx;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x552EEF; continue; }
                pc = 0x552ED0;
                continue;
            }
            0x552ED0 => {
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x552EDC; continue; }
                pc = 0x552ED4;
                continue;
            }
            0x552ED4 => {
                eax = esi;
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x7784)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x7784), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7784)); fl_b = addo;
                pc = 0x552EDC;
                continue;
            }
            0x552EDC => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7784)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x552EF5; continue; }
                pc = 0x552EE7;
                continue;
            }
            0x552EE7 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7784)); fl_b = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x7784)).wrapping_sub(ebp)); self.m.w32(eax.wrapping_add(0x7784), v); }
                pc = 0x552EF5;
                continue;
            }
            0x552EEF => {
                self.m.w32(esi.wrapping_add(0x7784), (ecx));
                pc = 0x552EF5;
                continue;
            }
            0x552EF5 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x552F1C; continue; }
                pc = 0x552F01;
                continue;
            }
            0x552F01 => {
                edx = ecx;
                ecx = self.m.r32(edx);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0x28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x552F0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x552F0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552EA0, 0x552F0E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x552F1C; continue; }
                pc = 0x552F12;
                continue;
            }
            0x552F12 => {
                edi = self.m.r32(edi.wrapping_add(0x2C));
                { let v = (self.m.r32(edi.wrapping_add(0x7788)) ^ 1); self.m.w32(edi.wrapping_add(0x7788), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x7788)); fl_b = 0;
                pc = 0x552F1C;
                continue;
            }
            0x552F1C => {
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

    /// WA 0x552f30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_552f30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x552F30, 0);
        let mut pc = 0x552F30u32;
        loop {
            match pc {
            0x552F30 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esi = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x7790));
                ebx = self.m.r32(esi.wrapping_add(0x778C));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = ecx & 0xFFFF0000;
                fl_a = ecx; fl_b = 0;
                let addo = 0x10000;
                ecx = ecx.wrapping_add(0x10000);
                fl_a = ecx; fl_b = addo;
                eax = ecx;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0xCCC;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x552F8B; continue; }
                pc = 0x552F64;
                continue;
            }
            0x552F64 => {
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x552F74; continue; }
                pc = 0x552F68;
                continue;
            }
            0x552F68 => {
                eax = esi;
                let addo = 0xCCC;
                { let v = (self.m.r32(eax.wrapping_add(0x778C)).wrapping_add(0xCCC)); self.m.w32(eax.wrapping_add(0x778C), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x778C)); fl_b = addo;
                pc = 0x552F74;
                continue;
            }
            0x552F74 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x778C)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x552F91; continue; }
                pc = 0x552F7F;
                continue;
            }
            0x552F7F => {
                let addo = 0xFFFFF334;
                { let v = (self.m.r32(eax.wrapping_add(0x778C)).wrapping_add(0xFFFFF334)); self.m.w32(eax.wrapping_add(0x778C), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x778C)); fl_b = addo;
                pc = 0x552F91;
                continue;
            }
            0x552F8B => {
                self.m.w32(esi.wrapping_add(0x778C), (ecx));
                pc = 0x552F91;
                continue;
            }
            0x552F91 => {
                edi = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(edi.wrapping_add(0x7790)); fl_b = 0;
                if fl_a == fl_b { pc = 0x552FA7; continue; }
                pc = 0x552F9D;
                continue;
            }
            0x552F9D => {
                self.m.w32(edi.wrapping_add(0x7790), (0));
                pc = 0x552FA7;
                continue;
            }
            0x552FA7 => {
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

    /// WA 0x552fb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_552fb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x552FB0, 0);
        let mut pc = 0x552FB0u32;
        loop {
            match pc {
            0x552FB0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(ebx.wrapping_add(0x78));
                fl_a = eax & eax; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x552FCE; continue; }
                pc = 0x552FBF;
                continue;
            }
            0x552FBF => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x78), (eax));
                if fl_a != 0 { pc = 0x552FCE; continue; }
                pc = 0x552FC7;
                continue;
            }
            0x552FC7 => {
                self.m.w32(ebx.wrapping_add(0x74), (0));
                pc = 0x552FCE;
                continue;
            }
            0x552FCE => {
                eax = 1;
                fl_a = self.m.r32(ebx.wrapping_add(0x7C)); fl_b = eax;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5530A5; continue; }
                pc = 0x552FE0;
                continue;
            }
            0x552FE0 => {
                esi = 0x51C;
                pc = 0x552FE5;
                continue;
            }
            0x552FE5 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xE0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x553051; continue; }
                pc = 0x552FF7;
                continue;
            }
            0x552FF7 => {
                edx = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4624));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55301D; continue; }
                pc = 0x553004;
                continue;
            }
            0x553004 => {
                ecx = esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4188);
                pc = 0x553010;
                continue;
            }
            0x553010 => {
                let addo = self.m.r32(ecx);
                ebp = ebp.wrapping_add(self.m.r32(ecx));
                fl_a = ebp; fl_b = addo;
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x553010; continue; }
                pc = 0x55301D;
                continue;
            }
            0x55301D => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = edx;
                if fl_a == fl_b { pc = 0x55302C; continue; }
                pc = 0x553028;
                continue;
            }
            0x553028 => {
                edx = ebp;
                pc = 0x55307D;
                continue;
            }
            0x55302C => {
                edi = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4624));
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55304D; continue; }
                pc = 0x553037;
                continue;
            }
            0x553037 => {
                ecx = esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4180);
                pc = 0x553040;
                continue;
            }
            0x553040 => {
                let addo = self.m.r32(ecx);
                edx = edx.wrapping_add(self.m.r32(ecx));
                fl_a = edx; fl_b = addo;
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x553040; continue; }
                pc = 0x55304D;
                continue;
            }
            0x55304D => {
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                pc = 0x55307D;
                continue;
            }
            0x553051 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = edx;
                if fl_a != fl_b { pc = 0x55307D; continue; }
                pc = 0x55305C;
                continue;
            }
            0x55305C => {
                edi = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4624));
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55307D; continue; }
                pc = 0x553067;
                continue;
            }
            0x553067 => {
                ecx = esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4188);
                pc = 0x553070;
                continue;
            }
            0x553070 => {
                let addo = self.m.r32(ecx);
                edx = edx.wrapping_add(self.m.r32(ecx));
                fl_a = edx; fl_b = addo;
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x553070; continue; }
                pc = 0x55307D;
                continue;
            }
            0x55307D => {
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x5F8));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55308B; continue; }
                pc = 0x553085;
                continue;
            }
            0x553085 => {
                self.m.w32(eax.wrapping_add(0x5F8), (edx));
                pc = 0x55308B;
                continue;
            }
            0x55308B => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x51C;
                esi = esi.wrapping_add(0x51C);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x7C));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x552FE5; continue; }
                pc = 0x5530A5;
                continue;
            }
            0x5530A5 => {
                ecx = self.m.r32(ebx.wrapping_add(0x74));
                esi = self.m.r32(ebx.wrapping_add(0x70));
                eax = ecx;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x1999;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5530D9; continue; }
                pc = 0x5530BB;
                continue;
            }
            0x5530BB => {
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5530C8; continue; }
                pc = 0x5530BF;
                continue;
            }
            0x5530BF => {
                let addo = 0xCCC;
                esi = esi.wrapping_add(0xCCC);
                fl_a = esi; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x70), (esi));
                pc = 0x5530C8;
                continue;
            }
            0x5530C8 => {
                eax = self.m.r32(ebx.wrapping_add(0x70));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5530DC; continue; }
                pc = 0x5530CF;
                continue;
            }
            0x5530CF => {
                let addo = 0xFFFFF334;
                eax = eax.wrapping_add(0xFFFFF334);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x70), (eax));
                pc = 0x5530DC;
                continue;
            }
            0x5530D9 => {
                self.m.w32(ebx.wrapping_add(0x70), (ecx));
                pc = 0x5530DC;
                continue;
            }
            0x5530DC => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x530));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5530EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5530EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552FB0, 0x5530EC);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x7E50));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x553115; continue; }
                pc = 0x5530FB;
                continue;
            }
            0x5530FB => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55310C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x55310C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552FB0, 0x55310C);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x7E50), (esi));
                pc = 0x553115;
                continue;
            }
            0x553115 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x7E54));
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x55313C; continue; }
                pc = 0x553122;
                continue;
            }
            0x553122 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553133);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x553133); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552FB0, 0x553133);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x7E54), (esi));
                pc = 0x55313C;
                continue;
            }
            0x55313C => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x7E58));
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x5531B1; continue; }
                pc = 0x553149;
                continue;
            }
            0x553149 => {
                esi = self.m.r32(ecx.wrapping_add(0x24));
                edx = eax;
                edx = edx.wrapping_mul(0xBB8);
                fl_a = (((self.m.r8(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5531B1; continue; }
                pc = 0x55315E;
                continue;
            }
            0x55315E => {
                eax = eax.wrapping_mul(0x51C);
                esi = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4114);
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6A0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553179);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x553179); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552FB0, 0x553179);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x7E58));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                edx = edx.wrapping_mul(0xBB8);
                ecx = (self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x11;
                ecx = ecx.wrapping_add(0x11);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0xFFFFFFFC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5531A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5480f0(&mut r) { self.gen_bt.push(0x5531A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x552FB0, 0x5531A4);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x7E58), (0));
                pc = 0x5531B1;
                continue;
            }
            0x5531B1 => {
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

    /// WA 0x5531c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5531c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5531C0, 0);
        let mut pc = 0x5531C0u32;
        loop {
            match pc {
            0x5531C0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0x2C));
                esi = self.m.r32(edi.wrapping_add(0x70));
                self.m.w32(esp.wrapping_add(0xC), (0));
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_add(0x7784));
                ebx = self.m.r32(eax.wrapping_add(0x77B4));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5531E8; continue; }
                pc = 0x5531E2;
                continue;
            }
            0x5531E2 => {
                esi = self.m.r32(eax.wrapping_add(0x7784));
                pc = 0x5531E8;
                continue;
            }
            0x5531E8 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x778C));
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5531F7; continue; }
                pc = 0x5531F5;
                continue;
            }
            0x5531F5 => {
                esi = eax;
                pc = 0x5531F7;
                continue;
            }
            0x5531F7 => {
                edx = ecx;
                ecx = self.m.r32(edx.wrapping_add(0x530));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(8));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553206);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x553206); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5531C0, 0x553206);
                ecx = eax;
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(esi);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(edi.wrapping_add(0x2C));
                esi = eax;
                fl_c = (((esi as i32) >> (1 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (1 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_c = ((esi as u64) >> (32 - 16)) as u32 & 1;
                esi = esi.wrapping_shl(0x10 & 31);
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                ecx = self.m.r32(edx.wrapping_add(0x530));
                eax = edx;
                edi = self.m.r32(eax.wrapping_add(0x530));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                ebx = self.m.r32(edi);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553239);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x553239); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5531C0, 0x553239);
                edx = self.m.r32(ebx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x80000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55324C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55324C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5531C0, 0x55324C);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x553260 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_553260(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x553260, 0);
        let mut pc = 0x553260u32;
        loop {
            match pc {
            0x553260 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                if fl_a == fl_b { pc = 0x553288; continue; }
                pc = 0x55326C;
                continue;
            }
            0x55326C => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x816C));
                self.m.w32(eax.wrapping_add(0x8168), (ecx));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x8170), (0));
                pc = 0x553288;
                continue;
            }
            0x553288 => {
                ebx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ebx.wrapping_add(0x8168));
                eax = ecx.wrapping_add(1);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebp = 0x14;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x55329A)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ebp = edx;
                fl_a = ebp; fl_b = self.m.r32(ebx.wrapping_add(0x816C));
                if fl_a == fl_b { pc = 0x553317; continue; }
                pc = 0x5532A6;
                continue;
            }
            0x5532A6 => {
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A9160));
                ecx = ecx.wrapping_add(ecx.wrapping_mul(8));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                edx = ebx;
                self.m.w32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x8188), (eax));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x817C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                { let v = 0x7F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x8180), (edx));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x8184), (eax));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x14));
                edi = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x818C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553307);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x553307); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553260, 0x553307);
                self.m.w8(edi.wrapping_add(0x7F), (0) as u8);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x8168), (ebp));
                pc = 0x553317;
                continue;
            }
            0x553317 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x553320 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_553320(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x553320, 0);
        let mut pc = 0x553320u32;
        loop {
            match pc {
            0x553320 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x98AC));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = ecx & 0x10000;
                fl_a = ecx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0xA0));
                eax = ecx;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x1999;
                self.m.w32(edi.wrapping_add(0xA4), (ecx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x553362; continue; }
                pc = 0x553350;
                continue;
            }
            0x553350 => {
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x553362; continue; }
                pc = 0x553354;
                continue;
            }
            0x553354 => {
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(8));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(8)));
                self.m.w32(edi.wrapping_add(0xA0), (esi));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x553362 => {
                self.m.w32(edi.wrapping_add(0xA0), (ecx));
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

    /// WA 0x553370 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_553370(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x553370, 0);
        let mut pc = 0x553370u32;
        loop {
            match pc {
            0x553370 => {
                fl_a = esp; fl_b = 0x110;
                esp = esp.wrapping_sub(0x110);
                fl_a = self.m.r32(esi.wrapping_add(0xA0)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5534F0; continue; }
                pc = 0x553386;
                continue;
            }
            0x553386 => {
                ebx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0xA0));
                eax = 0x6E;
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x77AC));
                eax = eax.wrapping_sub(self.m.r32(ebx.wrapping_add(0x77AC)));
                fl_a = ecx; fl_b = 0x10000;
                ecx = ecx.wrapping_sub(0x10000);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                ecx = ecx.wrapping_mul(0x6E);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = eax;
                eax = 0x6E;
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x77B0));
                eax = eax.wrapping_sub(self.m.r32(ebx.wrapping_add(0x77B0)));
                fl_c = (((edi as i32) >> (1 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (1 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ebx = eax;
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                fl_c = (((ebx as i32) >> (1 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (1 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                let addo = ecx;
                ebx = ebx.wrapping_add(ecx);
                fl_a = ebx; fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x77D8));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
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
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x252; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5533F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541fe0(&mut r) { self.gen_bt.push(0x5533F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553370, 0x5533F6);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x989C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x553429; continue; }
                pc = 0x553409;
                continue;
            }
            0x553409 => {
                ecx = self.m.r32(eax.wrapping_add(0x989C));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x5CC));
                ecx = ecx.wrapping_sub(self.m.r32(eax.wrapping_add(0x5CC)));
                eax = 0x51EB851F;
                ecx = ecx.wrapping_mul(0x64);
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
                pc = 0x553429;
                continue;
            }
            0x553429 => {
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
                edx = eax;
                edx = edx.wrapping_mul(0x64);
                ebp = ecx;
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0x3C;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x55344A)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = 0x57619F1;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (7 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (7 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = 0x669E10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55346E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x55346E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553370, 0x55346E);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = (ecx & !0xFF) | ((0x3B) & 0xFF);
                pc = 0x553475;
                continue;
            }
            0x553475 => {
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x553483; continue; }
                pc = 0x55347A;
                continue;
            }
            0x55347A => {
                self.m.w8(esp.wrapping_add(0x1A), ((ecx & 0xFF)) as u8);
                eax = 3;
                pc = 0x553483;
                continue;
            }
            0x553483 => {
                fl_a = (((self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x18)) as u32)) & 0xFF); fl_b = ((0x30) & 0xFF);
                if fl_a != fl_b { pc = 0x553497; continue; }
                pc = 0x55348A;
                continue;
            }
            0x55348A => {
                self.m.w8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x18), (0x2D) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a < fl_b { pc = 0x553475; continue; }
                pc = 0x553497;
                continue;
            }
            0x553497 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x730C));
                eax = self.m.r32(eax.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0xD8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x30);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5534CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x5534CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553370, 0x5534CA);
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x524));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(0x300000);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5534F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x5534F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553370, 0x5534F0);
                pc = 0x5534F0;
                continue;
            }
            0x5534F0 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x110;
                esp = esp.wrapping_add(0x110);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x553500 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_553500(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x553500, 0);
        let mut pc = 0x553500u32;
        loop {
            match pc {
            0x553500 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x8170)); fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(0x816C));
                if fl_a == fl_b { pc = 0x5535D2; continue; }
                pc = 0x55351F;
                continue;
            }
            0x55351F => {
                eax = self.m.r32(eax.wrapping_add(0x77B0));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                esi = ecx.wrapping_add(ecx.wrapping_mul(8));
                ebx = 0x38000;
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x8178));
                edx = self.m.r32(eax.wrapping_add(0x7324));
                ebp = self.m.r32(eax.wrapping_add(0x7328));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0xD4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((esi as u64) >> (32 - 4)) as u32 & 1;
                esi = esi.wrapping_shl(4 & 31);
                fl_a = esi; fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x8188));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x818C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553578);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x553578); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553500, 0x553578);
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0xA0));
                ebp = eax.wrapping_add(eax.wrapping_mul(4));
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                edx = eax.wrapping_add(ebp.wrapping_mul(2));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x8184)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5535B4; continue; }
                pc = 0x5535A1;
                continue;
            }
            0x5535A1 => {
                edi = eax;
                esi = self.m.r32(edi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x817C));
                fl_a = self.m.r32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x7E6C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5535D2; continue; }
                pc = 0x5535B4;
                continue;
            }
            0x5535B4 => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x524));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5535D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x5535D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553500, 0x5535D2);
                pc = 0x5535D2;
                continue;
            }
            0x5535D2 => {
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

    /// 0x5535E0 (ESI = root): the message banner
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5535e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5535E0, 0);
        let mut pc = 0x5535E0u32;
        loop {
            match pc {
            0x5535E0 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x8168));
                edx = self.m.r32(ecx.wrapping_add(0x816C));
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x553737; continue; }
                pc = 0x5535F7;
                continue;
            }
            0x5535F7 => {
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x553600; continue; }
                pc = 0x5535F9;
                continue;
            }
            0x5535F9 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = 0x14;
                eax = eax.wrapping_add(0x14);
                fl_a = eax; fl_b = addo;
                pc = 0x553602;
                continue;
            }
            0x553600 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                pc = 0x553602;
                continue;
            }
            0x553602 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x55361B; continue; }
                pc = 0x553608;
                continue;
            }
            0x553608 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x553614; continue; }
                pc = 0x55360D;
                continue;
            }
            0x55360D => {
                edi = 0x2EE;
                pc = 0x553620;
                continue;
            }
            0x553614 => {
                edi = 0x36B;
                pc = 0x553620;
                continue;
            }
            0x55361B => {
                edi = 0x3E8;
                pc = 0x553620;
                continue;
            }
            0x553620 => {
                eax = self.m.r32(ecx.wrapping_add(0x8170));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x55363F; continue; }
                pc = 0x55362D;
                continue;
            }
            0x55362D => {
                edx = edx.wrapping_add(edx.wrapping_mul(8));
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x8180)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x55363F; continue; }
                pc = 0x55363C;
                continue;
            }
            0x55363C => {
                edi = edi.wrapping_add(edi.wrapping_mul(2));
                pc = 0x55363F;
                continue;
            }
            0x55363F => {
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x553708; continue; }
                pc = 0x553648;
                continue;
            }
            0x553648 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x553738));
                continue;
            }
            0x55364F => {
                fl_a = self.m.r32(ecx.wrapping_add(0x7EF8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x553662; continue; }
                pc = 0x553657;
                continue;
            }
            0x553657 => {
                eax = self.m.r32(esi.wrapping_add(0xD4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553662);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb030(&mut r) { self.gen_bt.push(0x553662); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5535E0, 0x553662);
                pc = 0x553662;
                continue;
            }
            0x553662 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x8170), (1));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x8178), (ebx));
                pc = 0x553708;
                continue;
            }
            0x55367D => {
                let addo = 0x4CCC;
                { let v = (self.m.r32(ecx.wrapping_add(0x8178)).wrapping_add(0x4CCC)); self.m.w32(ecx.wrapping_add(0x8178), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x8178)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = 0x10000;
                fl_a = self.m.r32(eax.wrapping_add(0x8178)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x553708; continue; }
                pc = 0x553697;
                continue;
            }
            0x553697 => {
                self.m.w32(eax.wrapping_add(0x8170), (2));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x8178), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x8174), (ebx));
                pc = 0x553708;
                continue;
            }
            0x5536B5 => {
                let addo = 0x14;
                { let v = (self.m.r32(ecx.wrapping_add(0x8174)).wrapping_add(0x14)); self.m.w32(ecx.wrapping_add(0x8174), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x8174)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x8174)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x553735; continue; }
                pc = 0x5536C7;
                continue;
            }
            0x5536C7 => {
                self.m.w32(eax.wrapping_add(0x8170), (3));
                pc = 0x553708;
                continue;
            }
            0x5536D3 => {
                let addo = 0xFFFFB334;
                { let v = (self.m.r32(ecx.wrapping_add(0x8178)).wrapping_add(0xFFFFB334)); self.m.w32(ecx.wrapping_add(0x8178), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x8178)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x8178)); fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x553708; continue; }
                pc = 0x5536E8;
                continue;
            }
            0x5536E8 => {
                self.m.w32(eax.wrapping_add(0x8170), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x816C));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = 0x14;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x553700)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(ecx.wrapping_add(0x816C), (edx));
                pc = 0x553708;
                continue;
            }
            0x553708 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x8170)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x55372F; continue; }
                pc = 0x553713;
                continue;
            }
            0x553713 => {
                ecx = self.m.r32(eax.wrapping_add(0x816C));
                ecx = ecx.wrapping_add(ecx.wrapping_mul(8));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x8180));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x94), (edx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55372F => {
                self.m.w32(esi.wrapping_add(0x94), (ebx));
                pc = 0x553735;
                continue;
            }
            0x553735 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x553737;
                continue;
            }
            0x553737 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x553750 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_553750(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x553750, 0);
        let mut pc = 0x553750u32;
        loop {
            match pc {
            0x553750 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                edx = self.m.r32(esi.wrapping_add(0x48));
                fl_a = edx & edx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) < 0 { pc = 0x553828; continue; }
                pc = 0x55375F;
                continue;
            }
            0x55375F => {
                ecx = self.m.r32(esi.wrapping_add(0x40));
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x5E0)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5537AB; continue; }
                pc = 0x553782;
                continue;
            }
            0x553782 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x5E0)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x5E0), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x5E0)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x5E0));
                edx = self.m.r32(edx.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5537A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5537A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553750, 0x5537A0);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x5E0)); fl_b = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x553782; continue; }
                pc = 0x5537AB;
                continue;
            }
            0x5537AB => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x528));
                edx = self.m.r32(eax.wrapping_add(0x5E0));
                self.m.w32(ecx.wrapping_add(0x228), (edx));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5537C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_540190(&mut r) { self.gen_bt.push(0x5537C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553750, 0x5537C8);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = (((self.m.r16(eax.wrapping_add(0x77AA)) as u32) as u16 as i16 as i32) as u32);
                let addo = 0x28;
                ecx = ecx.wrapping_add(0x28);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x5E4), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x4C));
                ecx = ecx.wrapping_mul(0x32);
                eax = 0x10000;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5537E7)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x48)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x48), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x48)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x48)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5537FC; continue; }
                pc = 0x5537F5;
                continue;
            }
            0x5537F5 => {
                self.m.w32(esi.wrapping_add(0x48), (0xFFFFFFFF));
                pc = 0x5537FC;
                continue;
            }
            0x5537FC => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x553817; continue; }
                pc = 0x553811;
                continue;
            }
            0x553811 => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x553817;
                continue;
            }
            0x553817 => {
                esi = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(esi.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x553828; continue; }
                pc = 0x553822;
                continue;
            }
            0x553822 => {
                self.m.w32(esi.wrapping_add(0x7E48), (edx));
                pc = 0x553828;
                continue;
            }
            0x553828 => {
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

    /// WA 0x553830 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_553830(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x553830, 0);
        let mut pc = 0x553830u32;
        loop {
            match pc {
            0x553830 => {
                fl_a = esp; fl_b = 0x458;
                esp = esp.wrapping_sub(0x458);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x464));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                ecx = (self.m.r8(eax.wrapping_add(0xD0BC)) as u32);
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (self.m.r8(eax.wrapping_add(0x44C)) as u32);
                fl_a = edi; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x20), (edi));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                self.m.w32(esp.wrapping_add(0x48), (edx));
                self.m.w32(esp.wrapping_add(0x4C), (edx));
                self.m.w32(esp.wrapping_add(0x50), (edx));
                self.m.w32(esp.wrapping_add(0x54), (edx));
                self.m.w32(esp.wrapping_add(0x58), (edx));
                self.m.w32(esp.wrapping_add(0x5C), (edx));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55394E; continue; }
                pc = 0x553887;
                continue;
            }
            0x553887 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0x51C;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                pc = 0x5538A0;
                continue;
            }
            0x5538A0 => {
                fl_a = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = edx;
                if fl_a != fl_b { pc = 0x553933; continue; }
                pc = 0x5538AD;
                continue;
            }
            0x5538AD => {
                edi = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4624));
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x553931; continue; }
                pc = 0x5538B8;
                continue;
            }
            0x5538B8 => {
                ecx = esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4188);
                pc = 0x5538C0;
                continue;
            }
            0x5538C0 => {
                let addo = self.m.r32(ecx);
                edx = edx.wrapping_add(self.m.r32(ecx));
                fl_a = edx; fl_b = addo;
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5538C0; continue; }
                pc = 0x5538CD;
                continue;
            }
            0x5538CD => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x553931; continue; }
                pc = 0x5538D1;
                continue;
            }
            0x5538D1 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (((self.m.r8(edx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x453)) as u32) as u8 as i8 as i32) as u32);
                fl_a = self.m.r32(esp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x48)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5538E7; continue; }
                pc = 0x5538E2;
                continue;
            }
            0x5538E2 => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                pc = 0x5538E7;
                continue;
            }
            0x5538E7 => {
                ecx = eax;
                edx = self.m.r32(ecx.wrapping_add(0x24));
                edx = (((self.m.r8(edx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x453)) as u32) as u8 as i8 as i32) as u32);
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x48)).wrapping_add(1)); self.m.w32(esp.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x48), v); }
                fl_a = self.m.r32(esp.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x48)); fl_b = addo;
                edx = esp.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x48);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = edx;
                if fl_a != fl_b { pc = 0x55392D; continue; }
                pc = 0x553908;
                continue;
            }
            0x553908 => {
                edi = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4624));
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55392D; continue; }
                pc = 0x553913;
                continue;
            }
            0x553913 => {
                ecx = esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4188);
                pc = 0x553920;
                continue;
            }
            0x553920 => {
                let addo = self.m.r32(ecx);
                edx = edx.wrapping_add(self.m.r32(ecx));
                fl_a = edx; fl_b = addo;
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x553920; continue; }
                pc = 0x55392D;
                continue;
            }
            0x55392D => {
                let addo = edx;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(edx)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                pc = 0x553931;
                continue;
            }
            0x553931 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x553933;
                continue;
            }
            0x553933 => {
                let addo = 0x51C;
                esi = esi.wrapping_add(0x51C);
                fl_a = esi; fl_b = addo;
                let addo = 0xBB8;
                ebx = ebx.wrapping_add(0xBB8);
                fl_a = ebx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x18), v); }
                if fl_a != fl_b { pc = 0x5538A0; continue; }
                pc = 0x55394A;
                continue;
            }
            0x55394A => {
                edi = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x55394E;
                continue;
            }
            0x55394E => {
                esi = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xD778));
                fl_a = edx; fl_b = 0x2C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55396A; continue; }
                pc = 0x55395F;
                continue;
            }
            0x55395F => {
                eax = (self.m.r8(ecx.wrapping_add(0xD0BC)) as u32);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x55396A;
                continue;
            }
            0x55396A => {
                fl_a = edx; fl_b = 0x39;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x553977; continue; }
                pc = 0x55396F;
                continue;
            }
            0x55396F => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                pc = 0x553977;
                continue;
            }
            0x553977 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esp.wrapping_add(0x10)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x55397C)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(esp.wrapping_add(0x38), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x553BBE; continue; }
                pc = 0x553996;
                continue;
            }
            0x553996 => {
                pc = 0x5539A4;
                continue;
            }
            0x5539A0 => {
                edi = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x5539A4;
                continue;
            }
            0x5539A4 => {
                ecx = self.m.r32(esp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x48));
                fl_a = ecx; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x40), (ecx));
                if fl_a == fl_b { pc = 0x553BAD; continue; }
                pc = 0x5539B4;
                continue;
            }
            0x5539B4 => {
                eax = self.m.r32(esp.wrapping_add(0x38));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5539B9)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                self.m.w32(esp.wrapping_add(0x44), (edx));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x553BAD; continue; }
                pc = 0x5539D3;
                continue;
            }
            0x5539D3 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (edi));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                pc = 0x5539E0;
                continue;
            }
            0x5539E0 => {
                edx = self.m.r32(esi.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x453)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x553B80; continue; }
                pc = 0x5539F7;
                continue;
            }
            0x5539F7 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4B34)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x553B80; continue; }
                pc = 0x553A06;
                continue;
            }
            0x553A06 => {
                edx = self.m.r32(edi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4B40));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x553B80; continue; }
                pc = 0x553A15;
                continue;
            }
            0x553A15 => {
                eax = edi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x46A4);
                pc = 0x553A20;
                continue;
            }
            0x553A20 => {
                let addo = self.m.r32(eax);
                ecx = ecx.wrapping_add(self.m.r32(eax));
                fl_a = ecx; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x553A20; continue; }
                pc = 0x553A2C;
                continue;
            }
            0x553A2C => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x553B80; continue; }
                pc = 0x553A34;
                continue;
            }
            0x553A34 => {
                ebx = self.m.r32(esi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4B40));
                ecx = esi.wrapping_add(edi.wrapping_mul(1));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                if (fl_a as i32) <= 0 { pc = 0x553A66; continue; }
                pc = 0x553A48;
                continue;
            }
            0x553A48 => {
                eax = ecx.wrapping_add(0x46A4);
                edx = ebx;
                pc = 0x553A50;
                continue;
            }
            0x553A50 => {
                fl_a = self.m.r32(eax); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x553A58; continue; }
                pc = 0x553A55;
                continue;
            }
            0x553A55 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                pc = 0x553A58;
                continue;
            }
            0x553A58 => {
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x553A50; continue; }
                pc = 0x553A62;
                continue;
            }
            0x553A62 => {
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                pc = 0x553A66;
                continue;
            }
            0x553A66 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = self.m.r32(esp.wrapping_add(0x44));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x44)));
                fl_a = eax; fl_b = addo;
                ebp = self.m.r32(esp.wrapping_add(0x40));
                fl_a = eax; fl_b = ebp;
                edi = self.m.r32(esp.wrapping_add(0x30));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x553A88; continue; }
                pc = 0x553A7E;
                continue;
            }
            0x553A7E => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x553A82)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esp.wrapping_add(0x14), (edx));
                pc = 0x553A88;
                continue;
            }
            0x553A88 => {
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esp.wrapping_add(0x24)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x553A8B)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x3C), (edx));
                self.m.w32(esp.wrapping_add(0x34), (eax));
                if (fl_a as i32) <= 0 { pc = 0x553B7C; continue; }
                pc = 0x553AA3;
                continue;
            }
            0x553AA3 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x553AB4;
                continue;
            }
            0x553AB0 => {
                eax = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x553AB4;
                continue;
            }
            0x553AB4 => {
                fl_a = self.m.r32(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x46A4)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x553B56; continue; }
                pc = 0x553AC2;
                continue;
            }
            0x553AC2 => {
                let addo = self.m.r32(esp.wrapping_add(0x3C));
                ebp = ebp.wrapping_add(self.m.r32(esp.wrapping_add(0x3C)));
                fl_a = ebp; fl_b = addo;
                esi = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ebp; fl_b = esi;
                ecx = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x553ADA; continue; }
                pc = 0x553AD0;
                continue;
            }
            0x553AD0 => {
                ecx = eax.wrapping_add(1);
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = esi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x553AD6)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ebp = edx;
                pc = 0x553ADA;
                continue;
            }
            0x553ADA => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                esi = self.m.r32(esp.wrapping_add(0x46C));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x46A4);
                eax = self.m.r32(edx);
                fl_a = ecx; fl_b = eax;
                self.m.w32(edx, (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x553B5D; continue; }
                pc = 0x553AF9;
                continue;
            }
            0x553AF9 => {
                edx = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                self.m.w32(esp.wrapping_add(0x60), (edx));
                self.m.w32(esp.wrapping_add(0x68), (eax));
                eax = self.m.r32(esi.wrapping_add(0x24));
                edx = edi.wrapping_add(1);
                self.m.w32(esp.wrapping_add(0x64), (edx));
                self.m.w32(esp.wrapping_add(0x6C), (1));
                eax = self.m.r32(eax.wrapping_add(0x50));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x553B5D; continue; }
                pc = 0x553B23;
                continue;
            }
            0x553B23 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0x14;
                if fl_a != fl_b { pc = 0x553B2F; continue; }
                pc = 0x553B29;
                continue;
            }
            0x553B29 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x553B37; continue; }
                pc = 0x553B2F;
                continue;
            }
            0x553B2F => {
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x553B23; continue; }
                pc = 0x553B35;
                continue;
            }
            0x553B35 => {
                pc = 0x553B5D;
                continue;
            }
            0x553B37 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x553B5D; continue; }
                pc = 0x553B3E;
                continue;
            }
            0x553B3E => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x60);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553B54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x553B54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553830, 0x553B54);
                pc = 0x553B5D;
                continue;
            }
            0x553B56 => {
                esi = self.m.r32(esp.wrapping_add(0x46C));
                pc = 0x553B5D;
                continue;
            }
            0x553B5D => {
                esi = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                ecx = esi.wrapping_add(eax.wrapping_mul(1));
                let addo = 0x9C;
                ebx = ebx.wrapping_add(0x9C);
                fl_a = ebx; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(0x4B40));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x553AB0; continue; }
                pc = 0x553B7C;
                continue;
            }
            0x553B7C => {
                edi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x553B80;
                continue;
            }
            0x553B80 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 0xBB8;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_add(0xBB8)); self.m.w32(esp.wrapping_add(0x28), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = addo;
                ebx = self.m.r32(esp.wrapping_add(0x18));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x51C;
                edi = edi.wrapping_add(0x51C);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                self.m.w32(esp.wrapping_add(0x10), (edi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5539E0; continue; }
                pc = 0x553BAB;
                continue;
            }
            0x553BAB => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x553BAD;
                continue;
            }
            0x553BAD => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5539A0; continue; }
                pc = 0x553BBE;
                continue;
            }
            0x553BBE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x458;
                esp = esp.wrapping_add(0x458);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x553bd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_553bd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x553BD0, 0);
        let mut pc = 0x553BD0u32;
        loop {
            match pc {
            0x553BD0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0xC));
                eax = esi.wrapping_sub(1);
                fl_a = eax; fl_b = 0x83;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                if fl_a > fl_b { pc = 0x5541B8; continue; }
                pc = 0x553BEF;
                continue;
            }
            0x553BEF => {
                eax = (self.m.r8(eax.wrapping_add(0x554230)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5541D8));
                continue;
            }
            0x553BFD => {
                fl_a = self.m.r32(ebx.wrapping_add(0x84)); fl_b = 0;
                if fl_a == fl_b { pc = 0x553C2C; continue; }
                pc = 0x553C06;
                continue;
            }
            0x553C06 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x7794));
                let addo = 0x80000;
                eax = eax.wrapping_add(0x80000);
                fl_a = eax; fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x553C1A; continue; }
                pc = 0x553C16;
                continue;
            }
            0x553C16 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x553C26;
                continue;
            }
            0x553C1A => {
                fl_a = eax; fl_b = 0x200000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x553C26; continue; }
                pc = 0x553C21;
                continue;
            }
            0x553C21 => {
                eax = 0x200000;
                pc = 0x553C26;
                continue;
            }
            0x553C26 => {
                self.m.w32(ecx.wrapping_add(0x7794), (eax));
                pc = 0x553C2C;
                continue;
            }
            0x553C2C => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553C40);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x553C40); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553C40);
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
            0x553C49 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5541CC; continue; }
                pc = 0x553C5C;
                continue;
            }
            0x553C5C => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(edx);
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x5541BB; continue; }
                pc = 0x553C6D;
                continue;
            }
            0x553C6D => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5542B4));
                continue;
            }
            0x553C74 => {
                self.m.w32(ecx.wrapping_add(0x45DC), (1));
                pc = 0x5541BB;
                continue;
            }
            0x553C83 => {
                self.m.w32(ecx.wrapping_add(0x45D4), (1));
                pc = 0x5541BB;
                continue;
            }
            0x553C92 => {
                self.m.w32(ecx.wrapping_add(0x45D8), (1));
                pc = 0x5541BB;
                continue;
            }
            0x553CA1 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x553CC9; continue; }
                pc = 0x553CB0;
                continue;
            }
            0x553CB0 => {
                self.m.w8(eax.wrapping_add(0xF348), (0) as u8);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w32(ecx.wrapping_add(0xF34C), (edx));
                pc = 0x553CC9;
                continue;
            }
            0x553CC9 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(ebx.wrapping_add(0x98), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553CE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x553CE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553CE7);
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
            0x553CF0 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                self.m.w32(ebx.wrapping_add(0x98), (ecx));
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
            0x553D06 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553D1A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x553D1A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553D1A);
                self.m.w32(ebx.wrapping_add(0x3C), (1));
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
            0x553D2A => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x45E8), (1));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E26)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x553D53; continue; }
                pc = 0x553D43;
                continue;
            }
            0x553D43 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6A6F80;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553D53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f60(&mut r) { self.gen_bt.push(0x553D53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553D53);
                pc = 0x553D53;
                continue;
            }
            0x553D53 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(ebx.wrapping_add(0x80), (ecx));
                edx = self.m.r32(eax);
                self.m.w32(ebx.wrapping_add(0x84), (edx));
                self.m.w32(ebx.wrapping_add(0x88), (0));
                ecx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ebx.wrapping_add(0x8C), (ecx));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(ebx.wrapping_add(0x90), (edx));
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
            0x553D8C => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6CA;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553D9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x553D9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553D9D);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553DAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f60(&mut r) { self.gen_bt.push(0x553DAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553DAA);
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                self.m.w32(ebx.wrapping_add(0x5C), (edx));
                self.m.w32(ebx.wrapping_add(0x58), (0));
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
            0x553DC2 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553DC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553830(&mut r) { self.gen_bt.push(0x553DC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553DC8);
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553DDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x553DDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553DDC);
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553DF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x553DF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553DF1);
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
            0x553DFA => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x45E8), (1));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x6C), (ecx));
                self.m.w32(ebx.wrapping_add(0x68), (0));
                eax = self.m.r32(eax.wrapping_add(4));
                self.m.w32(edx.wrapping_add(0x45E4), (eax));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7E26)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5541CC; continue; }
                pc = 0x553E32;
                continue;
            }
            0x553E32 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6A6F80;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553E42);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f60(&mut r) { self.gen_bt.push(0x553E42); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553E42);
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
            0x553E4B => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ecx.wrapping_add(4));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x4C), (edx));
                edx = self.m.r32(eax.wrapping_add(0x5E0));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x40), (edx));
                eax = self.m.r32(eax.wrapping_add(0x5E0));
                fl_a = eax; fl_b = self.m.r32(ecx);
                eax = eax.wrapping_sub(self.m.r32(ecx));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x44), (eax));
                if (fl_a as i32) >= 0 { pc = 0x553E7A; continue; }
                pc = 0x553E73;
                continue;
            }
            0x553E73 => {
                self.m.w32(ebx.wrapping_add(0x44), (0));
                pc = 0x553E7A;
                continue;
            }
            0x553E7A => {
                edx = 0xC;
                esi = ebx;
                self.m.w32(ebx.wrapping_add(0x48), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553E8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x553E8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553E8D);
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
            0x553E96 => {
                edi = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(edi.wrapping_add(8));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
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
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553EBA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_551620(&mut r) { self.gen_bt.push(0x553EBA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553EBA);
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553ECB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x553ECB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553ECB);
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
            0x553ED4 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0xC));
                eax = self.m.r32(eax.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553EF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553260(&mut r) { self.gen_bt.push(0x553EF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553EF0);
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
            0x553EF9 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(ebx.wrapping_add(0x38), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553F14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x553F14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553F14);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edi = self.m.r32(eax.wrapping_add(0x528));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553F22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fd230(&mut r) { self.gen_bt.push(0x553F22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553F22);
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
            0x553F2B => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553F3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x553F3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553F3F);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553F46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_552f30(&mut r) { self.gen_bt.push(0x553F46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553F46);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553F4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_552fb0(&mut r) { self.gen_bt.push(0x553F4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553F4C);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553F53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553750(&mut r) { self.gen_bt.push(0x553F53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553F53);
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553F5A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_551660(&mut r) { self.gen_bt.push(0x553F5A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553F5A);
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553F61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_551940(&mut r) { self.gen_bt.push(0x553F61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553F61);
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553F68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5535e0(&mut r) { self.gen_bt.push(0x553F68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553F68);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553F6D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_551b10(&mut r) { self.gen_bt.push(0x553F6D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553F6D);
                self.m.w32(ebx.wrapping_add(0x38), (0));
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
            0x553F7D => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x534)); fl_b = 0;
                if fl_a == fl_b { pc = 0x553F9A; continue; }
                pc = 0x553F89;
                continue;
            }
            0x553F89 => {
                ecx = self.m.r32(eax.wrapping_add(0x534));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553F9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x553F9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553F9A);
                pc = 0x553F9A;
                continue;
            }
            0x553F9A => {
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553FA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_551ec0(&mut r) { self.gen_bt.push(0x553FA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553FA1);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553FA7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_554520(&mut r) { self.gen_bt.push(0x553FA7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553FA7);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553FAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_551d10(&mut r) { self.gen_bt.push(0x553FAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553FAC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553FB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_551f70(&mut r) { self.gen_bt.push(0x553FB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553FB1);
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553FC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x553FC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553FC5);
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
            0x553FCE => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x553FD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5542d0(&mut r) { self.gen_bt.push(0x553FD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x553FD4);
                eax = self.m.r32(ebp.wrapping_add(0x14));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x98)); fl_b = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x553FEB; continue; }
                pc = 0x553FE1;
                continue;
            }
            0x553FE1 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x10)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5541CC; continue; }
                pc = 0x553FEB;
                continue;
            }
            0x553FEB => {
                edx = self.m.r32(eax);
                ecx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = ecx;
                ecx = ecx & 0x7FFFFFFF;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                { let v = ({ let a = esp.wrapping_add(0x10); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0x80000000;
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                self.m.w32(esp.wrapping_add(0x10), (edi));
                { let v = ({ let a = esp.wrapping_add(0x10); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = eax;
                eax = eax & 0x7FFFFFFF;
                fl_a = eax; fl_b = 0;
                { let n = self.fpu.len(); let v = self.fpu[n - 1]; self.fpu[n - 1] = -v; }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                { let v = self.fpu[self.fpu.len() - 1 - 1] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                ecx = ecx & 0x80000000;
                fl_a = ecx; fl_b = 0;
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x6797D8; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = ({ let a = esp.wrapping_add(0x10); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x10), (edi));
                { let v = ({ let a = esp.wrapping_add(0x10); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                { let n = self.fpu.len(); let v = self.fpu[n - 1]; self.fpu[n - 1] = -v; }
                { let v = self.fpu[self.fpu.len() - 1 - 1] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554059);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_60681c(&mut r) { self.gen_bt.push(0x554059); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x554059);
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x6797C8; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554064);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db560(&mut r) { self.gen_bt.push(0x554064); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x554064);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x8CBC);
                let addo = 0x8CEC;
                esi = esi.wrapping_add(0x8CEC);
                fl_a = esi; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554076);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542e60(&mut r) { self.gen_bt.push(0x554076); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x554076);
                ebx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ebx.wrapping_add(0x8CF0));
                edx = self.m.r32(ebx.wrapping_add(0x8CEC));
                self.m.w32(ebx.wrapping_add(0x8CCC), (edx));
                self.m.w32(ebx.wrapping_add(0x8CD0), (eax));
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
            0x55409A => {
                edi = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5540AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x5540AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x5540AE);
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5540B7; continue; }
                pc = 0x5540B2;
                continue;
            }
            0x5540B2 => {
                eax = ebx.wrapping_add(0x30);
                pc = 0x5540B9;
                continue;
            }
            0x5540B7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5540B9;
                continue;
            }
            0x5540B9 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x548));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5540C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569870(&mut r) { self.gen_bt.push(0x5540C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x5540C8);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edi);
                ecx = self.m.r32(ecx.wrapping_add(0x548));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5540D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5697b0(&mut r) { self.gen_bt.push(0x5540D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x5540D8);
                eax = self.m.r32(edi);
                edx = 0xAAAA;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                esi = eax;
                esi = (esi >> 16) | (edx.wrapping_shl(16));
                fl_a = esi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5540F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_552ea0(&mut r) { self.gen_bt.push(0x5540F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x5540F2);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5540FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553320(&mut r) { self.gen_bt.push(0x5540FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x5540FA);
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
            0x554103 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x98)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x55415E; continue; }
                pc = 0x55410C;
                continue;
            }
            0x55410C => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x8CD0));
                edx = self.m.r32(eax.wrapping_add(0x8CCC));
                self.m.w32(eax.wrapping_add(0x8CEC), (edx));
                self.m.w32(eax.wrapping_add(0x8CF0), (ecx));
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = (self.m.r32(esi.wrapping_add(0x8154)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x6797D0; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x679780; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554141);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_60681c(&mut r) { self.gen_bt.push(0x554141); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x554141);
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x6797C8; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55414C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db560(&mut r) { self.gen_bt.push(0x55414C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x55414C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x8CBC);
                let addo = 0x8CEC;
                esi = esi.wrapping_add(0x8CEC);
                fl_a = esi; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55415E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542e60(&mut r) { self.gen_bt.push(0x55415E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x55415E);
                pc = 0x55415E;
                continue;
            }
            0x55415E => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554165);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553500(&mut r) { self.gen_bt.push(0x554165); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x554165);
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55416C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553370(&mut r) { self.gen_bt.push(0x55416C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x55416C);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554173);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5531c0(&mut r) { self.gen_bt.push(0x554173); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x554173);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                esi = self.m.r32(eax.wrapping_add(0x548));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554181);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569580(&mut r) { self.gen_bt.push(0x554181); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x554181);
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554198);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x554198); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x554198);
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
            0x5541A1 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(edx.wrapping_add(0x528));
                edx = self.m.r32(eax);
                self.m.w32(ecx.wrapping_add(0x230), (edx));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5541BC;
                continue;
            }
            0x5541B8 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                pc = 0x5541BB;
                continue;
            }
            0x5541BB => {
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5541BC;
                continue;
            }
            0x5541BC => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5541CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x5541CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x553BD0, 0x5541CC);
                pc = 0x5541CC;
                continue;
            }
            0x5541CC => {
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

}
