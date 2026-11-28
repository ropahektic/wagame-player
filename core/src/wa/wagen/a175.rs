//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5d454c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d454c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D454C, 0);
        let mut pc = 0x5D454Cu32;
        loop {
            match pc {
            0x5D454C => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = ebx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5D4635; continue; }
                pc = 0x5D4560;
                continue;
            }
            0x5D4560 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D456B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5D456B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D454C, 0x5D456B);
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D459E; continue; }
                pc = 0x5D4570;
                continue;
            }
            0x5D4570 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D4575);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D4575); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D454C, 0x5D4575);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D4585);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D4585); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D454C, 0x5D4585);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D4594; continue; }
                pc = 0x5D458D;
                continue;
            }
            0x5D458D => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D4594;
                continue;
            }
            0x5D4594 => {
                eax = 0x7FFFFFFF;
                pc = 0x5D4637;
                continue;
            }
            0x5D459E => {
                edi = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5D4570; continue; }
                pc = 0x5D45A5;
                continue;
            }
            0x5D45A5 => {
                esi = 0x7FFFFFFF;
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = esi;
                if fl_a <= fl_b { pc = 0x5D45D7; continue; }
                pc = 0x5D45AF;
                continue;
            }
            0x5D45AF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D45B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D45B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D454C, 0x5D45B4);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D45C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D45C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D454C, 0x5D45C4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D45D3; continue; }
                pc = 0x5D45CC;
                continue;
            }
            0x5D45CC => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D45D3;
                continue;
            }
            0x5D45D3 => {
                eax = esi;
                pc = 0x5D4637;
                continue;
            }
            0x5D45D7 => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D45FC; continue; }
                pc = 0x5D45DF;
                continue;
            }
            0x5D45DF => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D45EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e5160(&mut r) { self.gen_bt.push(0x5D45EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D454C, 0x5D45EB);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5D45EE;
                continue;
            }
            0x5D45EE => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D4637; continue; }
                pc = 0x5D45F3;
                continue;
            }
            0x5D45F3 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D4637;
                continue;
            }
            0x5D45FC => {
                eax = self.m.r32(ebp.wrapping_add(8));
                eax = (self.m.r8(eax) as u32);
                ecx = ebp.wrapping_sub(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D460C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8129(&mut r) { self.gen_bt.push(0x5D460C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D454C, 0x5D460C);
                { let v = (self.m.r32(ebp.wrapping_add(8)).wrapping_add(1)); self.m.w32(ebp.wrapping_add(8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                esi = eax;
                eax = (self.m.r8(edi) as u32);
                ecx = ebp.wrapping_sub(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D461E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8129(&mut r) { self.gen_bt.push(0x5D461E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D454C, 0x5D461E);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == 0 { pc = 0x5D462F; continue; }
                pc = 0x5D4627;
                continue;
            }
            0x5D4627 => {
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5D462F; continue; }
                pc = 0x5D462B;
                continue;
            }
            0x5D462B => {
                fl_a = esi; fl_b = eax;
                if fl_a == fl_b { pc = 0x5D45FC; continue; }
                pc = 0x5D462F;
                continue;
            }
            0x5D462F => {
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                eax = esi;
                pc = 0x5D45EE;
                continue;
            }
            0x5D4635 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D4637;
                continue;
            }
            0x5D4637 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x5d463c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d463c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D463C, 0);
        let mut pc = 0x5D463Cu32;
        loop {
            match pc {
            0x5D463C => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6B24E8); fl_b = esi;
                if fl_a != fl_b { pc = 0x5D4683; continue; }
                pc = 0x5D464A;
                continue;
            }
            0x5D464A => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = esi;
                if fl_a != fl_b { pc = 0x5D466E; continue; }
                pc = 0x5D464F;
                continue;
            }
            0x5D464F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D4654);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D4654); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D463C, 0x5D4654);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D4664);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D4664); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D463C, 0x5D4664);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = 0x7FFFFFFF;
                pc = 0x5D4695;
                continue;
            }
            0x5D466E => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = esi;
                if fl_a == fl_b { pc = 0x5D464F; continue; }
                pc = 0x5D4673;
                continue;
            }
            0x5D4673 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0x7FFFFFFF;
                if fl_a > fl_b { pc = 0x5D464F; continue; }
                pc = 0x5D467C;
                continue;
            }
            0x5D467C => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E5160;
                continue;
            }
            0x5D4683 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D4692);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d454c(&mut r) { self.gen_bt.push(0x5D4692); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D463C, 0x5D4692);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x5D4695;
                continue;
            }
            0x5D4695 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E5160 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                ecx = ecx | ecx;
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5E51BA; continue; }
                pc = 0x5E516D;
                continue;
            }
            0x5E516D => {
                esi = self.m.r32(ebp.wrapping_add(8));
                edi = self.m.r32(ebp.wrapping_add(0xC));
                ebx = (ebx & !0xFF00) | (((0x41) & 0xFF) << 8);
                ebx = (ebx & !0xFF) | ((0x5A) & 0xFF);
                edx = (edx & !0xFF00) | (((0x20) & 0xFF) << 8);
                pc = 0x5E517C;
                continue;
            }
            0x5E517C => {
                eax = (eax & !0xFF00) | ((((self.m.r8(esi) as u32)) & 0xFF) << 8);
                eax = (eax & !0xFF00) | (((((eax >> 8) & 0xFF) | ((eax >> 8) & 0xFF)) & 0xFF) << 8);
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = 0;
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                if fl_a == 0 { pc = 0x5E51AB; continue; }
                pc = 0x5E5184;
                continue;
            }
            0x5E5184 => {
                eax = (eax & !0xFF) | (((eax & 0xFF) | (eax & 0xFF)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E51AB; continue; }
                pc = 0x5E5188;
                continue;
            }
            0x5E5188 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = ((((ebx >> 8) & 0xFF)) & 0xFF);
                if fl_a < fl_b { pc = 0x5E5198; continue; }
                pc = 0x5E5192;
                continue;
            }
            0x5E5192 => {
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a > fl_b { pc = 0x5E5198; continue; }
                pc = 0x5E5196;
                continue;
            }
            0x5E5196 => {
                let addo = ((((edx >> 8) & 0xFF)) & 0xFF);
                eax = (eax & !0xFF00) | (((((eax >> 8) & 0xFF).wrapping_add(((edx >> 8) & 0xFF))) & 0xFF) << 8);
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = addo;
                pc = 0x5E5198;
                continue;
            }
            0x5E5198 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((((ebx >> 8) & 0xFF)) & 0xFF);
                if fl_a < fl_b { pc = 0x5E51A2; continue; }
                pc = 0x5E519C;
                continue;
            }
            0x5E519C => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a > fl_b { pc = 0x5E51A2; continue; }
                pc = 0x5E51A0;
                continue;
            }
            0x5E51A0 => {
                let addo = ((((edx >> 8) & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add(((edx >> 8) & 0xFF))) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                pc = 0x5E51A2;
                continue;
            }
            0x5E51A2 => {
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5E51B1; continue; }
                pc = 0x5E51A6;
                continue;
            }
            0x5E51A6 => {
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5E517C; continue; }
                pc = 0x5E51AB;
                continue;
            }
            0x5E51AB => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5E51BA; continue; }
                pc = 0x5E51B1;
                continue;
            }
            0x5E51B1 => {
                ecx = 0xFFFFFFFF;
                if fl_a < fl_b { pc = 0x5E51BA; continue; }
                pc = 0x5E51B8;
                continue;
            }
            0x5E51B8 => {
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                pc = 0x5E51BA;
                continue;
            }
            0x5E51BA => {
                eax = ecx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5d47b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d47b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D47B0, 0);
        let mut pc = 0x5D47B0u32;
        loop {
            match pc {
            0x5D47A0 => {
                eax = edx.wrapping_sub(1);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D47B0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(8)) as u32)) & 0xFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(8));
                fl_a = edx & 3; fl_b = 0;
                if fl_a == 0 { pc = 0x5D47DD; continue; }
                pc = 0x5D47C8;
                continue;
            }
            0x5D47C8 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D47A0; continue; }
                pc = 0x5D47D1;
                continue;
            }
            0x5D47D1 => {
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D4826; continue; }
                pc = 0x5D47D5;
                continue;
            }
            0x5D47D5 => {
                fl_a = edx & 3; fl_b = 0;
                if fl_a != 0 { pc = 0x5D47C8; continue; }
                pc = 0x5D47DD;
                continue;
            }
            0x5D47DD => {
                ebx = ebx | eax;
                fl_a = ebx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ebx | eax;
                fl_a = ebx; fl_b = 0;
                pc = 0x5D47E8;
                continue;
            }
            0x5D47E8 => {
                ecx = self.m.r32(edx);
                edi = 0x7EFEFEFF;
                eax = ecx;
                esi = edi;
                ecx = ecx ^ ebx;
                fl_a = ecx; fl_b = 0;
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                ecx = ecx ^ 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                eax = eax ^ 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ecx = ecx ^ edi;
                fl_a = ecx; fl_b = 0;
                eax = eax ^ esi;
                fl_a = eax; fl_b = 0;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                ecx = ecx & 0x81010100;
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5D482A; continue; }
                pc = 0x5D480E;
                continue;
            }
            0x5D480E => {
                eax = eax & 0x81010100;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D47E8; continue; }
                pc = 0x5D4815;
                continue;
            }
            0x5D4815 => {
                eax = eax & 0x1010100;
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D4824; continue; }
                pc = 0x5D481C;
                continue;
            }
            0x5D481C => {
                esi = esi & 0x80000000;
                fl_a = esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D47E8; continue; }
                pc = 0x5D4824;
                continue;
            }
            0x5D4824 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D4826;
                continue;
            }
            0x5D4826 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D482A => {
                eax = self.m.r32(edx.wrapping_sub(4));
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D4867; continue; }
                pc = 0x5D4831;
                continue;
            }
            0x5D4831 => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D4824; continue; }
                pc = 0x5D4835;
                continue;
            }
            0x5D4835 => {
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D4860; continue; }
                pc = 0x5D4839;
                continue;
            }
            0x5D4839 => {
                fl_a = ((((eax >> 8) & 0xFF) & ((eax >> 8) & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D4824; continue; }
                pc = 0x5D483D;
                continue;
            }
            0x5D483D => {
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D4859; continue; }
                pc = 0x5D4844;
                continue;
            }
            0x5D4844 => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D4824; continue; }
                pc = 0x5D4848;
                continue;
            }
            0x5D4848 => {
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D4852; continue; }
                pc = 0x5D484C;
                continue;
            }
            0x5D484C => {
                fl_a = ((((eax >> 8) & 0xFF) & ((eax >> 8) & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D4824; continue; }
                pc = 0x5D4850;
                continue;
            }
            0x5D4850 => {
                pc = 0x5D47E8;
                continue;
            }
            0x5D4852 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edx.wrapping_sub(1);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D4859 => {
                eax = edx.wrapping_sub(2);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D4860 => {
                eax = edx.wrapping_sub(3);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D4867 => {
                eax = edx.wrapping_sub(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5d486e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d486e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D486E, 0);
        let mut pc = 0x5D486Eu32;
        loop {
            match pc {
            0x5D486E => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5D4883; continue; }
                pc = 0x5D487B;
                continue;
            }
            0x5D487B => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edi; fl_b = ebx;
                if fl_a > fl_b { pc = 0x5D489E; continue; }
                pc = 0x5D4883;
                continue;
            }
            0x5D4883 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D4888);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D4888); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D486E, 0x5D4888);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (esi));
                pc = 0x5D488D;
                continue;
            }
            0x5D488D => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D4897);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D4897); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D486E, 0x5D4897);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = esi;
                pc = 0x5D48DB;
                continue;
            }
            0x5D489E => {
                esi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D48AA; continue; }
                pc = 0x5D48A6;
                continue;
            }
            0x5D48A6 => {
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                pc = 0x5D4883;
                continue;
            }
            0x5D48AA => {
                edx = eax;
                pc = 0x5D48AC;
                continue;
            }
            0x5D48AC => {
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D48B4; continue; }
                pc = 0x5D48B0;
                continue;
            }
            0x5D48B0 => {
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                edi = edi.wrapping_sub(1);
                fl_a = edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D48AC; continue; }
                pc = 0x5D48B4;
                continue;
            }
            0x5D48B4 => {
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5D48A6; continue; }
                pc = 0x5D48B8;
                continue;
            }
            0x5D48B8 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                self.m.w8(edx, ((ecx & 0xFF)) as u8);
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D48C5; continue; }
                pc = 0x5D48C2;
                continue;
            }
            0x5D48C2 => {
                edi = edi.wrapping_sub(1);
                fl_a = edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D48B8; continue; }
                pc = 0x5D48C5;
                continue;
            }
            0x5D48C5 => {
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D48D9; continue; }
                pc = 0x5D48C9;
                continue;
            }
            0x5D48C9 => {
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D48D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D48D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D486E, 0x5D48D0);
                { let v = 0x22; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (ecx));
                esi = ecx;
                pc = 0x5D488D;
                continue;
            }
            0x5D48D9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D48DB;
                continue;
            }
            0x5D48DB => {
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

    /// WA 0x5d4e40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d4e40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D4E40, 0);
        let mut pc = 0x5D4E40u32;
        loop {
            match pc {
            0x5D4E40 => {
                eax = 0x695E40;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d4f53 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d4f53(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D4F53, 0);
        let mut pc = 0x5D4F53u32;
        loop {
            match pc {
            0x5D4F53 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = 0x14;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5D4F72; continue; }
                pc = 0x5D4F5C;
                continue;
            }
            0x5D4F5C => {
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D4F65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5D4F65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D4F53, 0x5D4F65);
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = (self.m.r32(eax.wrapping_add(0xC)) | 0x8000); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D4F72 => {
                eax = self.m.r32(esp.wrapping_add(8));
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D4F80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D4F80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D4F53, 0x5D4F80);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d4f81 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d4f81(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D4F81, 0);
        let mut pc = 0x5D4F81u32;
        loop {
            match pc {
            0x5D4F81 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = 0x695E40;
                fl_a = eax; fl_b = ecx;
                if fl_a < fl_b { pc = 0x5D4FAC; continue; }
                pc = 0x5D4F8E;
                continue;
            }
            0x5D4F8E => {
                fl_a = eax; fl_b = 0x6960A0;
                if fl_a > fl_b { pc = 0x5D4FAC; continue; }
                pc = 0x5D4F95;
                continue;
            }
            0x5D4F95 => {
                { let v = (self.m.r32(eax.wrapping_add(0xC)) & 0xFFFF7FFF); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D4FAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5D4FAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D4F81, 0x5D4FAA);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D4FAC => {
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D4FB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D4FB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D4F81, 0x5D4FB6);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d4fb7 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d4fb7(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D4FB7, 0);
        let mut pc = 0x5D4FB7u32;
        loop {
            match pc {
            0x5D4FB7 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                fl_a = ecx; fl_b = 0x14;
                eax = self.m.r32(esp.wrapping_add(8));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5D4FD6; continue; }
                pc = 0x5D4FC4;
                continue;
            }
            0x5D4FC4 => {
                { let v = (self.m.r32(eax.wrapping_add(0xC)) & 0xFFFF7FFF); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = 0;
                let addo = 0x10;
                ecx = ecx.wrapping_add(0x10);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D4FD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5D4FD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D4FB7, 0x5D4FD4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D4FD6 => {
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D4FE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D4FE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D4FB7, 0x5D4FE0);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d5126 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d5126(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D5126, 0);
        let mut pc = 0x5D5126u32;
        loop {
            match pc {
            0x5D5126 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x5D514D; continue; }
                pc = 0x5D5131;
                continue;
            }
            0x5D5131 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5136);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D5136); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5126, 0x5D5136);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5146);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D5146); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5126, 0x5D5146);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D514D => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                eax = eax & 0x20;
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

    /// WA 0x5d5155 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d5155(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D5155, 0);
        let mut pc = 0x5D5155u32;
        loop {
            match pc {
            0x5D5155 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x5D517D; continue; }
                pc = 0x5D5160;
                continue;
            }
            0x5D5160 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5165);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D5165); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5155, 0x5D5165);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5175);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D5175); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5155, 0x5D5175);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D517D => {
                eax = self.m.r32(eax.wrapping_add(0x10));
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

    /// WA 0x5d5182 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d5182(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D5182, 0);
        let mut pc = 0x5D5182u32;
        loop {
            match pc {
            0x5D5182 => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D518F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7770(&mut r) { self.gen_bt.push(0x5D518F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5182, 0x5D518F);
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

    /// WA 0x5d5193 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d5193(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D5193, 0);
        let mut pc = 0x5D5193u32;
        loop {
            match pc {
            0x5D5182 => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D518F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7770(&mut r) { self.gen_bt.push(0x5D518F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5193, 0x5D518F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D5193 => {
                pc = 0x5D5182;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d51a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d51a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D51A0, 0);
        let mut pc = 0x5D51A0u32;
        loop {
            match pc {
            0x5D47A0 => {
                eax = edx.wrapping_sub(1);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D47B6 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(8));
                fl_a = edx & 3; fl_b = 0;
                if fl_a == 0 { pc = 0x5D47DD; continue; }
                pc = 0x5D47C8;
                continue;
            }
            0x5D47C8 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D47A0; continue; }
                pc = 0x5D47D1;
                continue;
            }
            0x5D47D1 => {
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D4826; continue; }
                pc = 0x5D47D5;
                continue;
            }
            0x5D47D5 => {
                fl_a = edx & 3; fl_b = 0;
                if fl_a != 0 { pc = 0x5D47C8; continue; }
                pc = 0x5D47DD;
                continue;
            }
            0x5D47DD => {
                ebx = ebx | eax;
                fl_a = ebx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ebx | eax;
                fl_a = ebx; fl_b = 0;
                pc = 0x5D47E8;
                continue;
            }
            0x5D47E8 => {
                ecx = self.m.r32(edx);
                edi = 0x7EFEFEFF;
                eax = ecx;
                esi = edi;
                ecx = ecx ^ ebx;
                fl_a = ecx; fl_b = 0;
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                ecx = ecx ^ 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                eax = eax ^ 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ecx = ecx ^ edi;
                fl_a = ecx; fl_b = 0;
                eax = eax ^ esi;
                fl_a = eax; fl_b = 0;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                ecx = ecx & 0x81010100;
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5D482A; continue; }
                pc = 0x5D480E;
                continue;
            }
            0x5D480E => {
                eax = eax & 0x81010100;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D47E8; continue; }
                pc = 0x5D4815;
                continue;
            }
            0x5D4815 => {
                eax = eax & 0x1010100;
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D4824; continue; }
                pc = 0x5D481C;
                continue;
            }
            0x5D481C => {
                esi = esi & 0x80000000;
                fl_a = esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D47E8; continue; }
                pc = 0x5D4824;
                continue;
            }
            0x5D4824 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D4826;
                continue;
            }
            0x5D4826 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D482A => {
                eax = self.m.r32(edx.wrapping_sub(4));
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D4867; continue; }
                pc = 0x5D4831;
                continue;
            }
            0x5D4831 => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D4824; continue; }
                pc = 0x5D4835;
                continue;
            }
            0x5D4835 => {
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D4860; continue; }
                pc = 0x5D4839;
                continue;
            }
            0x5D4839 => {
                fl_a = ((((eax >> 8) & 0xFF) & ((eax >> 8) & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D4824; continue; }
                pc = 0x5D483D;
                continue;
            }
            0x5D483D => {
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D4859; continue; }
                pc = 0x5D4844;
                continue;
            }
            0x5D4844 => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D4824; continue; }
                pc = 0x5D4848;
                continue;
            }
            0x5D4848 => {
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D4852; continue; }
                pc = 0x5D484C;
                continue;
            }
            0x5D484C => {
                fl_a = ((((eax >> 8) & 0xFF) & ((eax >> 8) & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D4824; continue; }
                pc = 0x5D4850;
                continue;
            }
            0x5D4850 => {
                pc = 0x5D47E8;
                continue;
            }
            0x5D4852 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edx.wrapping_sub(1);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D4859 => {
                eax = edx.wrapping_sub(2);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D4860 => {
                eax = edx.wrapping_sub(3);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D4867 => {
                eax = edx.wrapping_sub(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D51A0 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                edi = self.m.r32(esp.wrapping_add(0x10));
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D5220; continue; }
                pc = 0x5D51B1;
                continue;
            }
            0x5D51B1 => {
                edx = (edx & !0xFF00) | ((((self.m.r8(ecx.wrapping_add(1)) as u32)) & 0xFF) << 8);
                fl_a = ((((edx >> 8) & 0xFF) & ((edx >> 8) & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D520D; continue; }
                pc = 0x5D51B8;
                continue;
            }
            0x5D51B8 => {
                esi = edi;
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D51DE; continue; }
                pc = 0x5D51C7;
                continue;
            }
            0x5D51C7 => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D51D8; continue; }
                pc = 0x5D51CB;
                continue;
            }
            0x5D51CB => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x5D51D0;
                continue;
            }
            0x5D51D0 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D51DE; continue; }
                pc = 0x5D51D4;
                continue;
            }
            0x5D51D4 => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5D51CB; continue; }
                pc = 0x5D51D8;
                continue;
            }
            0x5D51D8 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D51DE => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((((edx >> 8) & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5D51D0; continue; }
                pc = 0x5D51E7;
                continue;
            }
            0x5D51E7 => {
                edi = esi.wrapping_sub(1);
                pc = 0x5D51EA;
                continue;
            }
            0x5D51EA => {
                eax = (eax & !0xFF00) | ((((self.m.r8(ecx.wrapping_add(2)) as u32)) & 0xFF) << 8);
                fl_a = ((((eax >> 8) & 0xFF) & ((eax >> 8) & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D5219; continue; }
                pc = 0x5D51F1;
                continue;
            }
            0x5D51F1 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                let addo = 2;
                esi = esi.wrapping_add(2);
                fl_a = esi; fl_b = addo;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((((eax >> 8) & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5D51B8; continue; }
                pc = 0x5D51FA;
                continue;
            }
            0x5D51FA => {
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(3)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D5219; continue; }
                pc = 0x5D5201;
                continue;
            }
            0x5D5201 => {
                eax = (eax & !0xFF00) | ((((self.m.r8(esi.wrapping_sub(1)) as u32)) & 0xFF) << 8);
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((((eax >> 8) & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D51EA; continue; }
                pc = 0x5D520B;
                continue;
            }
            0x5D520B => {
                pc = 0x5D51B8;
                continue;
            }
            0x5D520D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((edx & 0xFF)) & 0xFF);
                pc = 0x5D47B6;
                continue;
            }
            0x5D5219 => {
                eax = edi.wrapping_sub(1);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D5220 => {
                eax = edi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5d5a8a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d5a8a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D5A8A, 0);
        let mut pc = 0x5D5A8Au32;
        loop {
            match pc {
            0x5D5A8A => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D5AA4; continue; }
                pc = 0x5D5A92;
                continue;
            }
            0x5D5A92 => {
                fl_a = eax; fl_b = 8;
                eax = eax.wrapping_sub(8);
                fl_a = self.m.r32(eax); fl_b = 0xDDDD;
                if fl_a != fl_b { pc = 0x5D5AA4; continue; }
                pc = 0x5D5A9D;
                continue;
            }
            0x5D5A9D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5AA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5D5AA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5A8A, 0x5D5AA3);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D5AA4;
                continue;
            }
            0x5D5AA4 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d5aa5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d5aa5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D5AA5, 0);
        let mut pc = 0x5D5AA5u32;
        loop {
            match pc {
            0x5D5AA5 => {
                fl_a = self.m.r32(eax); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edx;
                if fl_a == fl_b { pc = 0x5D5AC3; continue; }
                pc = 0x5D5AAD;
                continue;
            }
            0x5D5AAD => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D5AAE;
                continue;
            }
            0x5D5AAE => {
                edx = (edx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D5AC2; continue; }
                pc = 0x5D5AB4;
                continue;
            }
            0x5D5AB4 => {
                edi = self.m.r32(ecx);
                self.m.w8(edi, ((edx & 0xFF)) as u8);
                { let v = (self.m.r32(ecx).wrapping_add(1)); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                { let v = (self.m.r32(eax).wrapping_sub(1)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                fl_a = self.m.r32(eax); fl_b = 0;
                if fl_a != fl_b { pc = 0x5D5AAE; continue; }
                pc = 0x5D5AC2;
                continue;
            }
            0x5D5AC2 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D5AC3;
                continue;
            }
            0x5D5AC3 => {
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

    /// WA 0x5d5ac5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d5ac5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D5AC5, 0);
        let mut pc = 0x5D5AC5u32;
        loop {
            match pc {
            0x5D5AC5 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edx;
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = edx;
                self.m.w32(ebp.wrapping_sub(4), (edx));
                if fl_a == fl_b { pc = 0x5D5B0C; continue; }
                pc = 0x5D5AD7;
                continue;
            }
            0x5D5AD7 => {
                fl_a = self.m.r32(ecx); fl_b = 1;
                esi = self.m.r32(edi);
                if fl_a <= fl_b { pc = 0x5D5AF7; continue; }
                pc = 0x5D5ADE;
                continue;
            }
            0x5D5ADE => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D5AE2)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = ((0x30) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_add(0x30)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w8(esi, ((edx & 0xFF)) as u8);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                { let v = (self.m.r32(ecx).wrapping_sub(1)); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = self.m.r32(ecx);
                if (fl_a as i32) <= 0 { pc = 0x5D5AF7; continue; }
                pc = 0x5D5AF2;
                continue;
            }
            0x5D5AF2 => {
                fl_a = edx; fl_b = 1;
                if fl_a > fl_b { pc = 0x5D5ADE; continue; }
                pc = 0x5D5AF7;
                continue;
            }
            0x5D5AF7 => {
                eax = self.m.r32(edi);
                self.m.w32(edi, (esi));
                esi = esi.wrapping_sub(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5D5AFC;
                continue;
            }
            0x5D5AFC => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                ecx = (ecx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                self.m.w8(esi, ((edx & 0xFF)) as u8);
                esi = esi.wrapping_sub(1);
                fl_a = esi; fl_b = 0;
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = esi;
                if fl_a < fl_b { pc = 0x5D5AFC; continue; }
                pc = 0x5D5B0A;
                continue;
            }
            0x5D5B0A => {
                pc = 0x5D5B3A;
                continue;
            }
            0x5D5B0C => {
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a >= fl_b { pc = 0x5D5B38; continue; }
                pc = 0x5D5B10;
                continue;
            }
            0x5D5B10 => {
                esi = esi.wrapping_sub(1);
                fl_a = esi; fl_b = 0;
                edx = esi.wrapping_add(1);
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5D5B2F; continue; }
                pc = 0x5D5B18;
                continue;
            }
            0x5D5B18 => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D5B1C)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ebx = self.m.r32(edi);
                let addo = ((0x30) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_add(0x30)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = addo;
                { let v = (self.m.r32(ebp.wrapping_sub(4)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                self.m.w8(esi.wrapping_add(ebx.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                esi = esi.wrapping_sub(1);
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5D5B18; continue; }
                pc = 0x5D5B2F;
                continue;
            }
            0x5D5B2F => {
                eax = self.m.r32(ebp.wrapping_sub(4));
                let addo = eax;
                { let v = (self.m.r32(edi).wrapping_add(eax)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                fl_a = self.m.r32(ecx); fl_b = eax;
                { let v = (self.m.r32(ecx).wrapping_sub(eax)); self.m.w32(ecx, v); }
                pc = 0x5D5B3A;
                continue;
            }
            0x5D5B38 => {
                self.m.w32(ecx, (edx));
                pc = 0x5D5B3A;
                continue;
            }
            0x5D5B3A => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x5d5b3e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d5b3e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D5B3E, 0);
        let mut pc = 0x5D5B3Eu32;
        loop {
            match pc {
            0x5D5B3E => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                fl_a = eax; fl_b = 0x59;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                esi = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5D12; continue; }
                pc = 0x5D5B55;
                continue;
            }
            0x5D5B55 => {
                if fl_a == fl_b { pc = 0x5D5CE0; continue; }
                pc = 0x5D5B5B;
                continue;
            }
            0x5D5B5B => {
                fl_a = eax; fl_b = 0x49;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5C2F; continue; }
                pc = 0x5D5B64;
                continue;
            }
            0x5D5B64 => {
                if fl_a == fl_b { pc = 0x5D5C02; continue; }
                pc = 0x5D5B6A;
                continue;
            }
            0x5D5B6A => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                if fl_a == fl_b { pc = 0x5D5F1C; continue; }
                pc = 0x5D5B73;
                continue;
            }
            0x5D5B73 => {
                fl_a = eax; fl_b = 9;
                eax = eax.wrapping_sub(9);
                if fl_a == fl_b { pc = 0x5D5F1C; continue; }
                pc = 0x5D5B7C;
                continue;
            }
            0x5D5B7C => {
                fl_a = eax; fl_b = 0x18;
                eax = eax.wrapping_sub(0x18);
                if fl_a == fl_b { pc = 0x5D5BF1; continue; }
                pc = 0x5D5B81;
                continue;
            }
            0x5D5B81 => {
                fl_a = eax; fl_b = 0x1C;
                eax = eax.wrapping_sub(0x1C);
                if fl_a == fl_b { pc = 0x5D5BCF; continue; }
                pc = 0x5D5B86;
                continue;
            }
            0x5D5B86 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D5BAD; continue; }
                pc = 0x5D5B89;
                continue;
            }
            0x5D5B89 => {
                fl_a = eax; fl_b = 6;
                eax = eax.wrapping_sub(6);
                if fl_a != fl_b { pc = 0x5D5E2C; continue; }
                pc = 0x5D5B92;
                continue;
            }
            0x5D5B92 => {
                eax = self.m.r32(esi.wrapping_add(8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5B9F;
                continue;
            }
            0x5D5B9F => {
                fl_a = eax; fl_b = 0x17;
                pc = 0x5D5BA2;
                continue;
            }
            0x5D5BA2 => {
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5BA8;
                continue;
            }
            0x5D5BA8 => {
                pc = 0x5D5D83;
                continue;
            }
            0x5D5BAD => {
                esi = self.m.r32(esi.wrapping_add(0x10));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5BBA;
                continue;
            }
            0x5D5BBA => {
                fl_a = esi; fl_b = 0xB;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5BC3;
                continue;
            }
            0x5D5BC3 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(edx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x68));
                pc = 0x5D5F14;
                continue;
            }
            0x5D5BCF => {
                esi = self.m.r32(esi.wrapping_add(0x18));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5BDC;
                continue;
            }
            0x5D5BDC => {
                fl_a = esi; fl_b = 6;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5BE5;
                continue;
            }
            0x5D5BE5 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(edx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x1C));
                pc = 0x5D5F14;
                continue;
            }
            0x5D5BF1 => {
                eax = self.m.r32(ebx);
                self.m.w8(eax, (0x25) as u8);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = (self.m.r32(ebx).wrapping_add(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = 0;
                { let v = (self.m.r32(eax).wrapping_sub(1)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                pc = 0x5D5F1C;
                continue;
            }
            0x5D5C02 => {
                eax = self.m.r32(esi.wrapping_add(8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5C0F;
                continue;
            }
            0x5D5C0F => {
                fl_a = eax; fl_b = 0x17;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5C18;
                continue;
            }
            0x5D5C18 => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D5C1C)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = edx;
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5D5D83; continue; }
                pc = 0x5D5C28;
                continue;
            }
            0x5D5C28 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D5D83;
                continue;
            }
            0x5D5C2F => {
                fl_a = eax; fl_b = 0x4D;
                eax = eax.wrapping_sub(0x4D);
                if fl_a == fl_b { pc = 0x5D5CDB; continue; }
                pc = 0x5D5C38;
                continue;
            }
            0x5D5C38 => {
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x5D5CC7; continue; }
                pc = 0x5D5C43;
                continue;
            }
            0x5D5C43 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D5C7B; continue; }
                pc = 0x5D5C47;
                continue;
            }
            0x5D5C47 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D5C5D; continue; }
                pc = 0x5D5C4B;
                continue;
            }
            0x5D5C4B => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D5E2C; continue; }
                pc = 0x5D5C52;
                continue;
            }
            0x5D5C52 => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D5DD0;
                continue;
            }
            0x5D5C5D => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5C6A;
                continue;
            }
            0x5D5C6A => {
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5C72;
                continue;
            }
            0x5D5C72 => {
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5D5C92; continue; }
                pc = 0x5D5C76;
                continue;
            }
            0x5D5C76 => {
                ecx = eax.wrapping_sub(1);
                pc = 0x5D5C92;
                continue;
            }
            0x5D5C7B => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5C88;
                continue;
            }
            0x5D5C88 => {
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5C90;
                continue;
            }
            0x5D5C90 => {
                ecx = eax;
                pc = 0x5D5C92;
                continue;
            }
            0x5D5C92 => {
                eax = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5C9D;
                continue;
            }
            0x5D5C9D => {
                fl_a = eax; fl_b = 0x16D;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5CA8;
                continue;
            }
            0x5D5CA8 => {
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5D5CB3; continue; }
                pc = 0x5D5CAC;
                continue;
            }
            0x5D5CAC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D5D83;
                continue;
            }
            0x5D5CB3 => {
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = esi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D5CB7)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5D83; continue; }
                pc = 0x5D5CC1;
                continue;
            }
            0x5D5CC1 => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5D5D83;
                continue;
            }
            0x5D5CC7 => {
                eax = self.m.r32(esi);
                pc = 0x5D5CC9;
                continue;
            }
            0x5D5CC9 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5CD3;
                continue;
            }
            0x5D5CD3 => {
                fl_a = eax; fl_b = 0x3B;
                pc = 0x5D5BA2;
                continue;
            }
            0x5D5CDB => {
                eax = self.m.r32(esi.wrapping_add(4));
                pc = 0x5D5CC9;
                continue;
            }
            0x5D5CE0 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = 0xFFFFF894;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5CF1; continue; }
                pc = 0x5D5CEA;
                continue;
            }
            0x5D5CEA => {
                fl_a = eax; fl_b = 0x1FA3;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5D5CFD; continue; }
                pc = 0x5D5CF1;
                continue;
            }
            0x5D5CF1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5CF6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D5CF6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5B3E, 0x5D5CF6);
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D5E19;
                continue;
            }
            0x5D5CFD => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D5D01)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x13;
                eax = eax.wrapping_add(0x13);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x64);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                pc = 0x5D5D88;
                continue;
            }
            0x5D5D12 => {
                fl_a = eax; fl_b = 0x6D;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5E54; continue; }
                pc = 0x5D5D1B;
                continue;
            }
            0x5D5D1B => {
                if fl_a == fl_b { pc = 0x5D5E3E; continue; }
                pc = 0x5D5D21;
                continue;
            }
            0x5D5D21 => {
                fl_a = eax; fl_b = 0x5A;
                eax = eax.wrapping_sub(0x5A);
                if fl_a == fl_b { pc = 0x5D5E6B; continue; }
                pc = 0x5D5D2A;
                continue;
            }
            0x5D5D2A => {
                fl_a = eax; fl_b = 7;
                eax = eax.wrapping_sub(7);
                if fl_a == fl_b { pc = 0x5D5E06; continue; }
                pc = 0x5D5D33;
                continue;
            }
            0x5D5D33 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D5DEC; continue; }
                pc = 0x5D5D3A;
                continue;
            }
            0x5D5D3A => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D5D99; continue; }
                pc = 0x5D5D3D;
                continue;
            }
            0x5D5D3D => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D5D6C; continue; }
                pc = 0x5D5D40;
                continue;
            }
            0x5D5D40 => {
                fl_a = eax; fl_b = 6;
                eax = eax.wrapping_sub(6);
                if fl_a != fl_b { pc = 0x5D5E2C; continue; }
                pc = 0x5D5D49;
                continue;
            }
            0x5D5D49 => {
                esi = self.m.r32(esi.wrapping_add(0x1C));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5D56;
                continue;
            }
            0x5D5D56 => {
                fl_a = esi; fl_b = 0x16D;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5D62;
                continue;
            }
            0x5D5D62 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(1);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D5D88;
                continue;
            }
            0x5D5D6C => {
                esi = self.m.r32(esi.wrapping_add(0xC));
                fl_a = esi; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5CF1; continue; }
                pc = 0x5D5D78;
                continue;
            }
            0x5D5D78 => {
                fl_a = esi; fl_b = 0x1F;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5CF1; continue; }
                pc = 0x5D5D81;
                continue;
            }
            0x5D5D81 => {
                eax = esi;
                pc = 0x5D5D83;
                continue;
            }
            0x5D5D83 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D5D86;
                continue;
            }
            0x5D5D86 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D5D88;
                continue;
            }
            0x5D5D88 => {
                edx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D5D89;
                continue;
            }
            0x5D5D89 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5D93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5ac5(&mut r) { self.gen_bt.push(0x5D5D93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5B3E, 0x5D5D93);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D5F1C;
                continue;
            }
            0x5D5D99 => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = edi;
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5D5DE9; continue; }
                pc = 0x5D5DA8;
                continue;
            }
            0x5D5DA8 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D5DAA;
                continue;
            }
            0x5D5DAA => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5DB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5f24(&mut r) { self.gen_bt.push(0x5D5DB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5B3E, 0x5D5DB2);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D5E2C; continue; }
                pc = 0x5D5DB9;
                continue;
            }
            0x5D5DB9 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = self.m.r32(eax); fl_b = edi;
                if fl_a == fl_b { pc = 0x5D5E2C; continue; }
                pc = 0x5D5DC0;
                continue;
            }
            0x5D5DC0 => {
                eax = self.m.r32(ebx);
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(eax, (0x20) as u8);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = (self.m.r32(ebx).wrapping_add(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = 0;
                { let v = (self.m.r32(eax).wrapping_sub(1)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D5DD0;
                continue;
            }
            0x5D5DD0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D5DD4;
                continue;
            }
            0x5D5DD4 => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5DDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5f24(&mut r) { self.gen_bt.push(0x5D5DDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5B3E, 0x5D5DDC);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D5F1C; continue; }
                pc = 0x5D5DE7;
                continue;
            }
            0x5D5DE7 => {
                pc = 0x5D5E2C;
                continue;
            }
            0x5D5DE9 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D5DAA;
                continue;
            }
            0x5D5DEC => {
                esi = self.m.r32(esi.wrapping_add(0x10));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5DF5;
                continue;
            }
            0x5D5DF5 => {
                fl_a = esi; fl_b = 0xB;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5DFA;
                continue;
            }
            0x5D5DFA => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(edx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x38));
                pc = 0x5D5F14;
                continue;
            }
            0x5D5E06 => {
                esi = self.m.r32(esi.wrapping_add(0x18));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5E0F;
                continue;
            }
            0x5D5E0F => {
                fl_a = esi; fl_b = 6;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5D5E33; continue; }
                pc = 0x5D5E14;
                continue;
            }
            0x5D5E14 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5E19);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D5E19); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5B3E, 0x5D5E19);
                pc = 0x5D5E19;
                continue;
            }
            0x5D5E19 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5E29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D5E29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5B3E, 0x5D5E29);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5D5E2C;
                continue;
            }
            0x5D5E2C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D5F1F;
                continue;
            }
            0x5D5E33 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(edx.wrapping_add(esi.wrapping_mul(4)));
                pc = 0x5D5F14;
                continue;
            }
            0x5D5E3E => {
                esi = self.m.r32(esi.wrapping_add(0x10));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5E47;
                continue;
            }
            0x5D5E47 => {
                fl_a = esi; fl_b = 0xB;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5E4C;
                continue;
            }
            0x5D5E4C => {
                eax = esi.wrapping_add(1);
                pc = 0x5D5D83;
                continue;
            }
            0x5D5E54 => {
                fl_a = eax; fl_b = 0x70;
                eax = eax.wrapping_sub(0x70);
                if fl_a == fl_b { pc = 0x5D5EE8; continue; }
                pc = 0x5D5E5D;
                continue;
            }
            0x5D5E5D => {
                fl_a = eax; fl_b = 7;
                eax = eax.wrapping_sub(7);
                if fl_a == fl_b { pc = 0x5D5EC7; continue; }
                pc = 0x5D5E62;
                continue;
            }
            0x5D5E62 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D5EAB; continue; }
                pc = 0x5D5E65;
                continue;
            }
            0x5D5E65 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D5E8E; continue; }
                pc = 0x5D5E68;
                continue;
            }
            0x5D5E68 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D5E2C; continue; }
                pc = 0x5D5E6B;
                continue;
            }
            0x5D5E6B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5E70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e132c(&mut r) { self.gen_bt.push(0x5D5E70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5B3E, 0x5D5E70);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5E75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e146a(&mut r) { self.gen_bt.push(0x5D5E75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5B3E, 0x5D5E75);
                edx = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = eax;
                ecx = ebx;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebx = eax;
                edx = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(4)));
                self.m.w32(ebp.wrapping_sub(4), (eax));
                pc = 0x5D5F14;
                continue;
            }
            0x5D5E8E => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5E9B;
                continue;
            }
            0x5D5E9B => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D5EA2)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = edx;
                pc = 0x5D5D86;
                continue;
            }
            0x5D5EAB => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = edi;
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5D5EC1; continue; }
                pc = 0x5D5EBA;
                continue;
            }
            0x5D5EBA => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D5DD4;
                continue;
            }
            0x5D5EC1 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D5DD4;
                continue;
            }
            0x5D5EC7 => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5ED4;
                continue;
            }
            0x5D5ED4 => {
                fl_a = eax; fl_b = 6;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5EDD;
                continue;
            }
            0x5D5EDD => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                pc = 0x5D5D89;
                continue;
            }
            0x5D5EE8 => {
                esi = self.m.r32(esi.wrapping_add(8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5EF5;
                continue;
            }
            0x5D5EF5 => {
                fl_a = esi; fl_b = 0x17;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5E14; continue; }
                pc = 0x5D5EFE;
                continue;
            }
            0x5D5EFE => {
                fl_a = esi; fl_b = 0xB;
                edx = self.m.r32(ebp.wrapping_add(0x10));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5F0E; continue; }
                pc = 0x5D5F06;
                continue;
            }
            0x5D5F06 => {
                edx = self.m.r32(edx.wrapping_add(0x98));
                pc = 0x5D5F14;
                continue;
            }
            0x5D5F0E => {
                edx = self.m.r32(edx.wrapping_add(0x9C));
                pc = 0x5D5F14;
                continue;
            }
            0x5D5F14 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5F1C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5aa5(&mut r) { self.gen_bt.push(0x5D5F1C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5B3E, 0x5D5F1C);
                pc = 0x5D5F1C;
                continue;
            }
            0x5D5F1C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5D5F1F;
                continue;
            }
            0x5D5F1F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x5d5f24 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d5f24(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D5F24, 0);
        let mut pc = 0x5D5F24u32;
        loop {
            match pc {
            0x5D5F24 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0x1C));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5D5F56; continue; }
                pc = 0x5D5F43;
                continue;
            }
            0x5D5F43 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D5F4E; continue; }
                pc = 0x5D5F46;
                continue;
            }
            0x5D5F46 => {
                edi = self.m.r32(esi.wrapping_add(0xA8));
                pc = 0x5D5F5C;
                continue;
            }
            0x5D5F4E => {
                edi = self.m.r32(esi.wrapping_add(0xA4));
                pc = 0x5D5F5C;
                continue;
            }
            0x5D5F56 => {
                edi = self.m.r32(esi.wrapping_add(0xA0));
                pc = 0x5D5F5C;
                continue;
            }
            0x5D5F5C => {
                fl_a = self.m.r32(esi.wrapping_add(0xB0)); fl_b = 1;
                eax = self.m.r32(ebp.wrapping_add(0x10));
                if fl_a == fl_b { pc = 0x5D6068; continue; }
                pc = 0x5D5F6C;
                continue;
            }
            0x5D5F6C => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 2;
                ecx = self.m.r32(0x61A238);
                if fl_a != fl_b { pc = 0x5D5F7E; continue; }
                pc = 0x5D5F78;
                continue;
            }
            0x5D5F78 => {
                ecx = self.m.r32(0x61A234);
                pc = 0x5D5F7E;
                continue;
            }
            0x5D5F7E => {
                edx = (edx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(0x14)) as u32)) & 0xFFFF);
                let addo = ((0x76C) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_add(0x76C)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = addo;
                self.m.w16(ebp.wrapping_sub(0x20), ((edx & 0xFFFF)) as u16);
                edx = (edx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(0x10)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_add(1)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                self.m.w16(ebp.wrapping_sub(0x1E), ((edx & 0xFFFF)) as u16);
                edx = (edx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(0xC)) as u32)) & 0xFFFF);
                self.m.w16(ebp.wrapping_sub(0x1A), ((edx & 0xFFFF)) as u16);
                edx = (edx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(8)) as u32)) & 0xFFFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w16(ebp.wrapping_sub(0x18), ((edx & 0xFFFF)) as u16);
                edx = (edx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(4)) as u32)) & 0xFFFF);
                eax = (eax & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w16(ebp.wrapping_sub(0x14), ((eax & 0xFFFF)) as u16);
                eax = ebp.wrapping_sub(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0xAC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0xC), (ecx));
                self.m.w16(ebp.wrapping_sub(0x16), ((edx & 0xFFFF)) as u16);
                self.m.w16(ebp.wrapping_sub(0x12), ((ebx & 0xFFFF)) as u16);
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5FCB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D5FCB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5F24, 0x5D5FCB);
                fl_a = eax; fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                if fl_a == fl_b { pc = 0x5D6068; continue; }
                pc = 0x5D5FD6;
                continue;
            }
            0x5D5FD6 => {
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x400;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D5FF3; continue; }
                pc = 0x5D5FE0;
                continue;
            }
            0x5D5FE0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5FE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9900(&mut r) { self.gen_bt.push(0x5D5FE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5F24, 0x5D5FE5);
                eax = esp;
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5D6007; continue; }
                pc = 0x5D5FEB;
                continue;
            }
            0x5D5FEB => {
                self.m.w32(eax, (0xCCCC));
                pc = 0x5D6004;
                continue;
            }
            0x5D5FF3 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D5FF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5D5FF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5F24, 0x5D5FF9);
                fl_a = eax; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5D6007; continue; }
                pc = 0x5D5FFE;
                continue;
            }
            0x5D5FFE => {
                self.m.w32(eax, (0xDDDD));
                pc = 0x5D6004;
                continue;
            }
            0x5D6004 => {
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                pc = 0x5D6007;
                continue;
            }
            0x5D6007 => {
                fl_a = eax; fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(8), (eax));
                if fl_a == fl_b { pc = 0x5D6068; continue; }
                pc = 0x5D600E;
                continue;
            }
            0x5D600E => {
                { let v = self.m.r32(ebp.wrapping_sub(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0xAC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ebp.wrapping_sub(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6024);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D6024); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5F24, 0x5D6024);
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5D604A; continue; }
                pc = 0x5D6029;
                continue;
            }
            0x5D6029 => {
                esi = self.m.r32(ebp.wrapping_add(0x18));
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                pc = 0x5D602F;
                continue;
            }
            0x5D602F => {
                fl_a = self.m.r32(esi); fl_b = 0;
                if fl_a <= fl_b { pc = 0x5D604A; continue; }
                pc = 0x5D6034;
                continue;
            }
            0x5D6034 => {
                edx = self.m.r32(ecx);
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                eax = (eax & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                self.m.w8(edx, ((eax & 0xFF)) as u8);
                { let v = (self.m.r32(ecx).wrapping_add(1)); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                { let v = (self.m.r32(esi).wrapping_sub(1)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x5D602F; continue; }
                pc = 0x5D604A;
                continue;
            }
            0x5D604A => {
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6052);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5a8a(&mut r) { self.gen_bt.push(0x5D6052); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5F24, 0x5D6052);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D6053;
                continue;
            }
            0x5D6053 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5D6056;
                continue;
            }
            0x5D6056 => {
                esp = ebp.wrapping_sub(0x2C);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6066);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5D6066); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5F24, 0x5D6066);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D6068 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D6053; continue; }
                pc = 0x5D606E;
                continue;
            }
            0x5D606E => {
                ebx = self.m.r32(ebp.wrapping_add(0x18));
                esi = self.m.r32(ebp.wrapping_add(0x14));
                pc = 0x5D6074;
                continue;
            }
            0x5D6074 => {
                fl_a = self.m.r32(ebx); fl_b = 0;
                if fl_a == fl_b { pc = 0x5D6053; continue; }
                pc = 0x5D6079;
                continue;
            }
            0x5D6079 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(8), (edx));
                ecx = edi;
                pc = 0x5D6080;
                continue;
            }
            0x5D6080 => {
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D6080; continue; }
                pc = 0x5D6086;
                continue;
            }
            0x5D6086 => {
                self.m.w32(ebp.wrapping_sub(0xC), (ecx));
                ecx = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                fl_a = ecx; fl_b = 0x64;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D6217; continue; }
                pc = 0x5D6095;
                continue;
            }
            0x5D6095 => {
                if fl_a == fl_b { pc = 0x5D61E9; continue; }
                pc = 0x5D609B;
                continue;
            }
            0x5D609B => {
                fl_a = ecx; fl_b = 0x27;
                if fl_a == fl_b { pc = 0x5D617C; continue; }
                pc = 0x5D60A4;
                continue;
            }
            0x5D60A4 => {
                fl_a = ecx; fl_b = 0x41;
                if fl_a == fl_b { pc = 0x5D6148; continue; }
                pc = 0x5D60AD;
                continue;
            }
            0x5D60AD => {
                fl_a = ecx; fl_b = 0x48;
                if fl_a == fl_b { pc = 0x5D6130; continue; }
                pc = 0x5D60B2;
                continue;
            }
            0x5D60B2 => {
                fl_a = ecx; fl_b = 0x4D;
                if fl_a == fl_b { pc = 0x5D6106; continue; }
                pc = 0x5D60B7;
                continue;
            }
            0x5D60B7 => {
                fl_a = ecx; fl_b = 0x61;
                if fl_a == fl_b { pc = 0x5D6148; continue; }
                pc = 0x5D60C0;
                continue;
            }
            0x5D60C0 => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D60C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e556a(&mut r) { self.gen_bt.push(0x5D60C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5F24, 0x5D60C9);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5D60EC; continue; }
                pc = 0x5D60CF;
                continue;
            }
            0x5D60CF => {
                fl_a = self.m.r32(ebx); fl_b = 1;
                if fl_a <= fl_b { pc = 0x5D60EC; continue; }
                pc = 0x5D60D4;
                continue;
            }
            0x5D60D4 => {
                eax = edi.wrapping_add(1);
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D637A; continue; }
                pc = 0x5D60E0;
                continue;
            }
            0x5D60E0 => {
                edx = (edx & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                ecx = self.m.r32(esi);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                { let v = (self.m.r32(esi).wrapping_add(1)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                { let v = (self.m.r32(ebx).wrapping_sub(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = 0;
                edi = eax;
                pc = 0x5D60EC;
                continue;
            }
            0x5D60EC => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                eax = self.m.r32(esi);
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                { let v = (self.m.r32(esi).wrapping_add(1)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                { let v = (self.m.r32(ebx).wrapping_sub(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = 0;
                pc = 0x5D60F7;
                continue;
            }
            0x5D60F7 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5D6074; continue; }
                pc = 0x5D6101;
                continue;
            }
            0x5D6101 => {
                pc = 0x5D6053;
                continue;
            }
            0x5D6106 => {
                eax = edx;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D6122; continue; }
                pc = 0x5D610B;
                continue;
            }
            0x5D610B => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D6129; continue; }
                pc = 0x5D610E;
                continue;
            }
            0x5D610E => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D611B; continue; }
                pc = 0x5D6111;
                continue;
            }
            0x5D6111 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D60C0; continue; }
                pc = 0x5D6114;
                continue;
            }
            0x5D6114 => {
                eax = (eax & !0xFF) | ((0x42) & 0xFF);
                pc = 0x5D6357;
                continue;
            }
            0x5D611B => {
                eax = (eax & !0xFF) | ((0x62) & 0xFF);
                pc = 0x5D6357;
                continue;
            }
            0x5D6122 => {
                self.m.w32(ebp.wrapping_sub(8), (1));
                pc = 0x5D6129;
                continue;
            }
            0x5D6129 => {
                eax = (eax & !0xFF) | ((0x6D) & 0xFF);
                pc = 0x5D6357;
                continue;
            }
            0x5D6130 => {
                eax = edx;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D613A; continue; }
                pc = 0x5D6135;
                continue;
            }
            0x5D6135 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D6141; continue; }
                pc = 0x5D6138;
                continue;
            }
            0x5D6138 => {
                pc = 0x5D60C0;
                continue;
            }
            0x5D613A => {
                self.m.w32(ebp.wrapping_sub(8), (1));
                pc = 0x5D6141;
                continue;
            }
            0x5D6141 => {
                eax = (eax & !0xFF) | ((0x48) & 0xFF);
                pc = 0x5D6357;
                continue;
            }
            0x5D6148 => {
                { let v = 0x61EC98; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6153);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2e1b(&mut r) { self.gen_bt.push(0x5D6153); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5F24, 0x5D6153);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5D615E; continue; }
                pc = 0x5D6159;
                continue;
            }
            0x5D6159 => {
                let addo = 5;
                edi = edi.wrapping_add(5);
                fl_a = edi; fl_b = addo;
                pc = 0x5D6172;
                continue;
            }
            0x5D615E => {
                { let v = 0x61EC94; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6169);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2e1b(&mut r) { self.gen_bt.push(0x5D6169); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5F24, 0x5D6169);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5D6175; continue; }
                pc = 0x5D616F;
                continue;
            }
            0x5D616F => {
                let addo = 3;
                edi = edi.wrapping_add(3);
                fl_a = edi; fl_b = addo;
                pc = 0x5D6172;
                continue;
            }
            0x5D6172 => {
                self.m.w32(ebp.wrapping_sub(0xC), (edi));
                pc = 0x5D6175;
                continue;
            }
            0x5D6175 => {
                eax = (eax & !0xFF) | ((0x70) & 0xFF);
                pc = 0x5D6357;
                continue;
            }
            0x5D617C => {
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                fl_a = (((edx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D60F7; continue; }
                pc = 0x5D6187;
                continue;
            }
            0x5D6187 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D6053; continue; }
                pc = 0x5D6191;
                continue;
            }
            0x5D6191 => {
                fl_a = self.m.r32(ebx); fl_b = 0;
                if fl_a == fl_b { pc = 0x5D60F7; continue; }
                pc = 0x5D619A;
                continue;
            }
            0x5D619A => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x27) & 0xFF);
                if fl_a == fl_b { pc = 0x5D61E3; continue; }
                pc = 0x5D619E;
                continue;
            }
            0x5D619E => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D61AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e556a(&mut r) { self.gen_bt.push(0x5D61AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5F24, 0x5D61AA);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5D61CD; continue; }
                pc = 0x5D61B0;
                continue;
            }
            0x5D61B0 => {
                fl_a = self.m.r32(ebx); fl_b = 1;
                if fl_a <= fl_b { pc = 0x5D61CD; continue; }
                pc = 0x5D61B5;
                continue;
            }
            0x5D61B5 => {
                eax = edi.wrapping_add(1);
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D637A; continue; }
                pc = 0x5D61C1;
                continue;
            }
            0x5D61C1 => {
                edx = (edx & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                ecx = self.m.r32(esi);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                { let v = (self.m.r32(esi).wrapping_add(1)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                { let v = (self.m.r32(ebx).wrapping_sub(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = 0;
                edi = eax;
                pc = 0x5D61CD;
                continue;
            }
            0x5D61CD => {
                eax = self.m.r32(esi);
                ecx = (ecx & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                { let v = (self.m.r32(esi).wrapping_add(1)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                { let v = (self.m.r32(ebx).wrapping_sub(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = 0;
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5D6191; continue; }
                pc = 0x5D61DE;
                continue;
            }
            0x5D61DE => {
                pc = 0x5D60F7;
                continue;
            }
            0x5D61E3 => {
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                pc = 0x5D60F7;
                continue;
            }
            0x5D61E9 => {
                eax = edx;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D6209; continue; }
                pc = 0x5D61EE;
                continue;
            }
            0x5D61EE => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D6210; continue; }
                pc = 0x5D61F1;
                continue;
            }
            0x5D61F1 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D6202; continue; }
                pc = 0x5D61F4;
                continue;
            }
            0x5D61F4 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D60C0; continue; }
                pc = 0x5D61FB;
                continue;
            }
            0x5D61FB => {
                eax = (eax & !0xFF) | ((0x41) & 0xFF);
                pc = 0x5D6357;
                continue;
            }
            0x5D6202 => {
                eax = (eax & !0xFF) | ((0x61) & 0xFF);
                pc = 0x5D6357;
                continue;
            }
            0x5D6209 => {
                self.m.w32(ebp.wrapping_sub(8), (1));
                pc = 0x5D6210;
                continue;
            }
            0x5D6210 => {
                eax = (eax & !0xFF) | ((0x64) & 0xFF);
                pc = 0x5D6357;
                continue;
            }
            0x5D6217 => {
                eax = ecx;
                fl_a = eax; fl_b = 0x68;
                eax = eax.wrapping_sub(0x68);
                if fl_a == fl_b { pc = 0x5D6341; continue; }
                pc = 0x5D6222;
                continue;
            }
            0x5D6222 => {
                fl_a = eax; fl_b = 5;
                eax = eax.wrapping_sub(5);
                if fl_a == fl_b { pc = 0x5D6329; continue; }
                pc = 0x5D622B;
                continue;
            }
            0x5D622B => {
                fl_a = eax; fl_b = 6;
                eax = eax.wrapping_sub(6);
                if fl_a == fl_b { pc = 0x5D6311; continue; }
                pc = 0x5D6234;
                continue;
            }
            0x5D6234 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D625C; continue; }
                pc = 0x5D6237;
                continue;
            }
            0x5D6237 => {
                fl_a = eax; fl_b = 5;
                eax = eax.wrapping_sub(5);
                if fl_a != fl_b { pc = 0x5D60C0; continue; }
                pc = 0x5D6240;
                continue;
            }
            0x5D6240 => {
                eax = edx;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D6255; continue; }
                pc = 0x5D6246;
                continue;
            }
            0x5D6246 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D60C0; continue; }
                pc = 0x5D624E;
                continue;
            }
            0x5D624E => {
                eax = (eax & !0xFF) | ((0x59) & 0xFF);
                pc = 0x5D6357;
                continue;
            }
            0x5D6255 => {
                eax = (eax & !0xFF) | ((0x79) & 0xFF);
                pc = 0x5D6357;
                continue;
            }
            0x5D625C => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0xB;
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D6270; continue; }
                pc = 0x5D6268;
                continue;
            }
            0x5D6268 => {
                edi = self.m.r32(eax.wrapping_add(0x98));
                pc = 0x5D6276;
                continue;
            }
            0x5D6270 => {
                edi = self.m.r32(eax.wrapping_add(0x9C));
                pc = 0x5D6276;
                continue;
            }
            0x5D6276 => {
                fl_a = edx; fl_b = 1;
                if fl_a != fl_b { pc = 0x5D6309; continue; }
                pc = 0x5D627F;
                continue;
            }
            0x5D627F => {
                fl_a = self.m.r32(ebx); fl_b = 0;
                if fl_a <= fl_b { pc = 0x5D6309; continue; }
                pc = 0x5D6288;
                continue;
            }
            0x5D6288 => {
                eax = (((self.m.r8(edi) as u32) as u8 as i8 as i32) as u32);
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6294);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e556a(&mut r) { self.gen_bt.push(0x5D6294); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5F24, 0x5D6294);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5D62B7; continue; }
                pc = 0x5D629A;
                continue;
            }
            0x5D629A => {
                fl_a = self.m.r32(ebx); fl_b = 1;
                if fl_a <= fl_b { pc = 0x5D62B7; continue; }
                pc = 0x5D629F;
                continue;
            }
            0x5D629F => {
                eax = edi.wrapping_add(1);
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D637A; continue; }
                pc = 0x5D62AB;
                continue;
            }
            0x5D62AB => {
                edx = (edx & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                ecx = self.m.r32(esi);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                { let v = (self.m.r32(esi).wrapping_add(1)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                { let v = (self.m.r32(ebx).wrapping_sub(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = 0;
                edi = eax;
                pc = 0x5D62B7;
                continue;
            }
            0x5D62B7 => {
                eax = self.m.r32(esi);
                ecx = (ecx & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                { let v = (self.m.r32(esi).wrapping_add(1)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                { let v = (self.m.r32(ebx).wrapping_sub(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = 0;
                pc = 0x5D6372;
                continue;
            }
            0x5D62C6 => {
                fl_a = self.m.r32(ebx); fl_b = 0;
                if fl_a <= fl_b { pc = 0x5D6372; continue; }
                pc = 0x5D62CF;
                continue;
            }
            0x5D62CF => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D62DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e556a(&mut r) { self.gen_bt.push(0x5D62DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5F24, 0x5D62DB);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5D62FE; continue; }
                pc = 0x5D62E1;
                continue;
            }
            0x5D62E1 => {
                fl_a = self.m.r32(ebx); fl_b = 1;
                if fl_a <= fl_b { pc = 0x5D62FE; continue; }
                pc = 0x5D62E6;
                continue;
            }
            0x5D62E6 => {
                eax = edi.wrapping_add(1);
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D637A; continue; }
                pc = 0x5D62F2;
                continue;
            }
            0x5D62F2 => {
                edx = (edx & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                ecx = self.m.r32(esi);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                { let v = (self.m.r32(esi).wrapping_add(1)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                { let v = (self.m.r32(ebx).wrapping_sub(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = 0;
                edi = eax;
                pc = 0x5D62FE;
                continue;
            }
            0x5D62FE => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                eax = self.m.r32(esi);
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                { let v = (self.m.r32(esi).wrapping_add(1)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                { let v = (self.m.r32(ebx).wrapping_sub(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = 0;
                pc = 0x5D6309;
                continue;
            }
            0x5D6309 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5D62C6; continue; }
                pc = 0x5D630F;
                continue;
            }
            0x5D630F => {
                pc = 0x5D6372;
                continue;
            }
            0x5D6311 => {
                eax = edx;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D631E; continue; }
                pc = 0x5D6316;
                continue;
            }
            0x5D6316 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D6325; continue; }
                pc = 0x5D6319;
                continue;
            }
            0x5D6319 => {
                pc = 0x5D60C0;
                continue;
            }
            0x5D631E => {
                self.m.w32(ebp.wrapping_sub(8), (1));
                pc = 0x5D6325;
                continue;
            }
            0x5D6325 => {
                eax = (eax & !0xFF) | ((0x53) & 0xFF);
                pc = 0x5D6357;
                continue;
            }
            0x5D6329 => {
                eax = edx;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D6336; continue; }
                pc = 0x5D632E;
                continue;
            }
            0x5D632E => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D633D; continue; }
                pc = 0x5D6331;
                continue;
            }
            0x5D6331 => {
                pc = 0x5D60C0;
                continue;
            }
            0x5D6336 => {
                self.m.w32(ebp.wrapping_sub(8), (1));
                pc = 0x5D633D;
                continue;
            }
            0x5D633D => {
                eax = (eax & !0xFF) | ((0x4D) & 0xFF);
                pc = 0x5D6357;
                continue;
            }
            0x5D6341 => {
                eax = edx;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D634E; continue; }
                pc = 0x5D6346;
                continue;
            }
            0x5D6346 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D6355; continue; }
                pc = 0x5D6349;
                continue;
            }
            0x5D6349 => {
                pc = 0x5D60C0;
                continue;
            }
            0x5D634E => {
                self.m.w32(ebp.wrapping_sub(8), (1));
                pc = 0x5D6355;
                continue;
            }
            0x5D6355 => {
                eax = (eax & !0xFF) | ((0x49) & 0xFF);
                pc = 0x5D6357;
                continue;
            }
            0x5D6357 => {
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D636B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5b3e(&mut r) { self.gen_bt.push(0x5D636B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D5F24, 0x5D636B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D637A; continue; }
                pc = 0x5D6372;
                continue;
            }
            0x5D6372 => {
                edi = self.m.r32(ebp.wrapping_sub(0xC));
                pc = 0x5D60F7;
                continue;
            }
            0x5D637A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D6056;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d6381 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d6381(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D6381, 0);
        let mut pc = 0x5D6381u32;
        loop {
            match pc {
            0x5D6381 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ecx = ebp.wrapping_sub(0x20);
                self.m.w32(ebp.wrapping_sub(8), (ebx));
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D639E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5D639E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6381, 0x5D639E);
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D63D0; continue; }
                pc = 0x5D63A5;
                continue;
            }
            0x5D63A5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D63AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D63AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6381, 0x5D63AA);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D63BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D63BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6381, 0x5D63BA);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x14)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D63C9; continue; }
                pc = 0x5D63C2;
                continue;
            }
            0x5D63C2 => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D63C9;
                continue;
            }
            0x5D63C9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D652D;
                continue;
            }
            0x5D63D0 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D6403; continue; }
                pc = 0x5D63D8;
                continue;
            }
            0x5D63D8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D63DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D63DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6381, 0x5D63DD);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D63ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D63ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6381, 0x5D63ED);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x14)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D63FC; continue; }
                pc = 0x5D63F5;
                continue;
            }
            0x5D63F5 => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D63FC;
                continue;
            }
            0x5D63FC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D652C;
                continue;
            }
            0x5D6403 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = esi; fl_b = ebx;
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                if fl_a == fl_b { pc = 0x5D6505; continue; }
                pc = 0x5D6411;
                continue;
            }
            0x5D6411 => {
                eax = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D6421; continue; }
                pc = 0x5D6418;
                continue;
            }
            0x5D6418 => {
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                eax = self.m.r32(eax.wrapping_add(0xD4));
                pc = 0x5D6421;
                continue;
            }
            0x5D6421 => {
                fl_a = edi; fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                self.m.w32(ebp.wrapping_sub(4), (edi));
                if fl_a <= fl_b { pc = 0x5D64CE; continue; }
                pc = 0x5D642F;
                continue;
            }
            0x5D642F => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D64AE; continue; }
                pc = 0x5D6435;
                continue;
            }
            0x5D6435 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x25) & 0xFF);
                if fl_a == fl_b { pc = 0x5D647A; continue; }
                pc = 0x5D6439;
                continue;
            }
            0x5D6439 => {
                ecx = ebp.wrapping_sub(0x20);
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6446);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e556a(&mut r) { self.gen_bt.push(0x5D6446); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6381, 0x5D6446);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5D646A; continue; }
                pc = 0x5D644C;
                continue;
            }
            0x5D644C => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = ecx;
                if fl_a <= fl_b { pc = 0x5D646A; continue; }
                pc = 0x5D6454;
                continue;
            }
            0x5D6454 => {
                eax = esi.wrapping_add(1);
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D64CB; continue; }
                pc = 0x5D645B;
                continue;
            }
            0x5D645B => {
                ecx = (ecx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                edx = self.m.r32(ebp.wrapping_add(8));
                self.m.w8(edx, ((ecx & 0xFF)) as u8);
                { let v = (self.m.r32(ebp.wrapping_add(8)).wrapping_add(1)); self.m.w32(ebp.wrapping_add(8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(4)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                esi = eax;
                pc = 0x5D646A;
                continue;
            }
            0x5D646A => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                ecx = self.m.r32(ebp.wrapping_add(8));
                self.m.w8(ecx, ((eax & 0xFF)) as u8);
                { let v = (self.m.r32(ebp.wrapping_add(8)).wrapping_add(1)); self.m.w32(ebp.wrapping_add(8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(4)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5D64A9;
                continue;
            }
            0x5D647A => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5D64EA; continue; }
                pc = 0x5D6481;
                continue;
            }
            0x5D6481 => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0x23) & 0xFF);
                if fl_a != fl_b { pc = 0x5D648B; continue; }
                pc = 0x5D6489;
                continue;
            }
            0x5D6489 => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5D648B;
                continue;
            }
            0x5D648B => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                ecx = ebp.wrapping_add(8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D64A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5b3e(&mut r) { self.gen_bt.push(0x5D64A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6381, 0x5D64A1);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D64F7; continue; }
                pc = 0x5D64A8;
                continue;
            }
            0x5D64A8 => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5D64A9;
                continue;
            }
            0x5D64A9 => {
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = ebx;
                if fl_a > fl_b { pc = 0x5D642F; continue; }
                pc = 0x5D64AE;
                continue;
            }
            0x5D64AE => {
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5D64CE; continue; }
                pc = 0x5D64B3;
                continue;
            }
            0x5D64B3 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_sub(4));
                edi = edi.wrapping_sub(self.m.r32(ebp.wrapping_sub(4)));
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x14)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                eax = edi;
                if fl_a == fl_b { pc = 0x5D652B; continue; }
                pc = 0x5D64C2;
                continue;
            }
            0x5D64C2 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x18));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D652B;
                continue;
            }
            0x5D64CB => {
                self.m.w32(ebp.wrapping_sub(8), (ecx));
                pc = 0x5D64CE;
                continue;
            }
            0x5D64CE => {
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = ebx;
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                if fl_a != fl_b { pc = 0x5D6505; continue; }
                pc = 0x5D64D8;
                continue;
            }
            0x5D64D8 => {
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = ebx;
                if fl_a > fl_b { pc = 0x5D6505; continue; }
                pc = 0x5D64DD;
                continue;
            }
            0x5D64DD => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D64E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D64E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6381, 0x5D64E2);
                self.m.w32(eax, (0x22));
                pc = 0x5D651D;
                continue;
            }
            0x5D64EA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D64EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D64EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6381, 0x5D64EF);
                self.m.w32(eax, (0x16));
                pc = 0x5D651D;
                continue;
            }
            0x5D64F7 => {
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5D64CE; continue; }
                pc = 0x5D64FC;
                continue;
            }
            0x5D64FC => {
                self.m.w32(ebp.wrapping_sub(8), (1));
                pc = 0x5D64CE;
                continue;
            }
            0x5D6505 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D650A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D650A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6381, 0x5D650A);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D651A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D651A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6381, 0x5D651A);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5D651D;
                continue;
            }
            0x5D651D => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x14)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D6529; continue; }
                pc = 0x5D6522;
                continue;
            }
            0x5D6522 => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D6529;
                continue;
            }
            0x5D6529 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D652B;
                continue;
            }
            0x5D652B => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D652C;
                continue;
            }
            0x5D652C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D652D;
                continue;
            }
            0x5D652D => {
                ebx = self.m.r32(esp);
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

    /// WA 0x5d6530 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d6530(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D6530, 0);
        let mut pc = 0x5D6530u32;
        loop {
            match pc {
            0x5D6530 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6549);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6381(&mut r) { self.gen_bt.push(0x5D6549); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6530, 0x5D6549);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d654d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d654d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D654D, 0);
        let mut pc = 0x5D654Du32;
        loop {
            match pc {
            0x5D654D => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5D6564; continue; }
                pc = 0x5D655D;
                continue;
            }
            0x5D655D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D65FE;
                continue;
            }
            0x5D6564 => {
                fl_a = ebx; fl_b = 4;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a < fl_b { pc = 0x5D65DF; continue; }
                pc = 0x5D656A;
                continue;
            }
            0x5D656A => {
                edi = ebx.wrapping_sub(4);
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5D65DF; continue; }
                pc = 0x5D6571;
                continue;
            }
            0x5D6571 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(8));
                pc = 0x5D6577;
                continue;
            }
            0x5D6577 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D65D5; continue; }
                pc = 0x5D6583;
                continue;
            }
            0x5D6583 => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx.wrapping_sub(4)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5D65D5; continue; }
                pc = 0x5D6588;
                continue;
            }
            0x5D6588 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_sub(3)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D65CB; continue; }
                pc = 0x5D658F;
                continue;
            }
            0x5D658F => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx.wrapping_sub(3)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5D65CB; continue; }
                pc = 0x5D6594;
                continue;
            }
            0x5D6594 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_sub(2)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D65C1; continue; }
                pc = 0x5D659B;
                continue;
            }
            0x5D659B => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx.wrapping_sub(2)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5D65C1; continue; }
                pc = 0x5D65A0;
                continue;
            }
            0x5D65A0 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_sub(1)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D65B7; continue; }
                pc = 0x5D65A7;
                continue;
            }
            0x5D65A7 => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx.wrapping_sub(1)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5D65B7; continue; }
                pc = 0x5D65AC;
                continue;
            }
            0x5D65AC => {
                let addo = 4;
                { let v = (self.m.r32(ebp.wrapping_sub(4)).wrapping_add(4)); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = edi;
                if fl_a < fl_b { pc = 0x5D6577; continue; }
                pc = 0x5D65B5;
                continue;
            }
            0x5D65B5 => {
                pc = 0x5D65F6;
                continue;
            }
            0x5D65B7 => {
                eax = (self.m.r8(eax.wrapping_sub(1)) as u32);
                ecx = (self.m.r8(ecx.wrapping_sub(1)) as u32);
                pc = 0x5D6607;
                continue;
            }
            0x5D65C1 => {
                eax = (self.m.r8(eax.wrapping_sub(2)) as u32);
                ecx = (self.m.r8(ecx.wrapping_sub(2)) as u32);
                pc = 0x5D6607;
                continue;
            }
            0x5D65CB => {
                eax = (self.m.r8(eax.wrapping_sub(3)) as u32);
                ecx = (self.m.r8(ecx.wrapping_sub(3)) as u32);
                pc = 0x5D6607;
                continue;
            }
            0x5D65D5 => {
                eax = (self.m.r8(eax.wrapping_sub(4)) as u32);
                ecx = (self.m.r8(ecx.wrapping_sub(4)) as u32);
                pc = 0x5D6607;
                continue;
            }
            0x5D65DF => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(8));
                pc = 0x5D65F6;
                continue;
            }
            0x5D65E7 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D6601; continue; }
                pc = 0x5D65ED;
                continue;
            }
            0x5D65ED => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5D6601; continue; }
                pc = 0x5D65F1;
                continue;
            }
            0x5D65F1 => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(4)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5D65F6;
                continue;
            }
            0x5D65F6 => {
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = ebx;
                if fl_a < fl_b { pc = 0x5D65E7; continue; }
                pc = 0x5D65FB;
                continue;
            }
            0x5D65FB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D65FD;
                continue;
            }
            0x5D65FD => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D65FE;
                continue;
            }
            0x5D65FE => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D6601 => {
                eax = (self.m.r8(eax) as u32);
                ecx = (self.m.r8(ecx) as u32);
                pc = 0x5D6607;
                continue;
            }
            0x5D6607 => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                pc = 0x5D65FD;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d687c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d687c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D687C, 0);
        let mut pc = 0x5D687Cu32;
        loop {
            match pc {
            0x5D687C => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x50;
                esp = esp.wrapping_sub(0x50);
                ebx = self.m.r32(esp.wrapping_add(0x58));
                self.m.w32(ebp.wrapping_sub(0x50), (0x80000026));
                self.m.w32(ebp.wrapping_sub(0x4C), (0));
                self.m.w32(ebp.wrapping_sub(0x48), (0));
                self.m.w32(ebp.wrapping_sub(0x44), (0));
                self.m.w32(ebp.wrapping_sub(0x40), (0));
                eax = ebp.wrapping_sub(0x50);
                ebp = self.m.r32(ebx);
                esi = self.m.r32(ebx.wrapping_add(0x18));
                fl_a = esi; fl_b = 0;
                if fl_a == fl_b { pc = 0x5D68CC; continue; }
                pc = 0x5D68BA;
                continue;
            }
            0x5D68BA => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5D68CA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D68CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5effc8(&mut r) { self.gen_bt.push(0x5D68CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D687C, 0x5D68CA);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D68CC;
                continue;
            }
            0x5D68CC => {
                fl_a = esi; fl_b = 0;
                if fl_a == fl_b { pc = 0x5D6901; continue; }
                pc = 0x5D68D1;
                continue;
            }
            0x5D68D1 => {
                eax = ebx.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D68DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e5609(&mut r) { self.gen_bt.push(0x5D68DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D687C, 0x5D68DA);
                eax = eax | eax;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D68F4; continue; }
                pc = 0x5D68DE;
                continue;
            }
            0x5D68DE => {
                eax = self.m.r32(ebx.wrapping_add(0x20));
                fl_a = eax; fl_b = 0x56433230;
                if fl_a != fl_b { pc = 0x5D68F4; continue; }
                pc = 0x5D68E8;
                continue;
            }
            0x5D68E8 => {
                eax = self.m.r32(ebx.wrapping_add(0x24));
                eax = eax | eax;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D6901; continue; }
                pc = 0x5D68EF;
                continue;
            }
            0x5D68EF => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D68F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D68F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D687C, 0x5D68F2);
                pc = 0x5D6901;
                continue;
            }
            0x5D68F4 => {
                eax = self.m.r32(ebx.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D68FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9119(&mut r) { self.gen_bt.push(0x5D68FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D687C, 0x5D68FE);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5D6901;
                continue;
            }
            0x5D6901 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D690B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d91c9(&mut r) { self.gen_bt.push(0x5D690B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D687C, 0x5D690B);
                edx = ebx;
                ebx = self.m.r32(edx.wrapping_add(4));
                edi = self.m.r32(edx.wrapping_add(8));
                esi = self.m.r32(edx.wrapping_add(0xC));
                eax = self.m.r32(esp.wrapping_add(0x5C));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_add(0).wrapping_add((fl_a < fl_b) as u32);
                esp = self.m.r32(edx.wrapping_add(0x10));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = self.m.r32(edx.wrapping_add(0x14));
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d68ca (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d68ca(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D68CA, 0);
        let mut pc = 0x5D68CAu32;
        loop {
            match pc {
            0x5D68CA => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = esi; fl_b = 0;
                if fl_a == fl_b { pc = 0x5D6901; continue; }
                pc = 0x5D68D1;
                continue;
            }
            0x5D68D1 => {
                eax = ebx.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D68DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e5609(&mut r) { self.gen_bt.push(0x5D68DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D68CA, 0x5D68DA);
                eax = eax | eax;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D68F4; continue; }
                pc = 0x5D68DE;
                continue;
            }
            0x5D68DE => {
                eax = self.m.r32(ebx.wrapping_add(0x20));
                fl_a = eax; fl_b = 0x56433230;
                if fl_a != fl_b { pc = 0x5D68F4; continue; }
                pc = 0x5D68E8;
                continue;
            }
            0x5D68E8 => {
                eax = self.m.r32(ebx.wrapping_add(0x24));
                eax = eax | eax;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D6901; continue; }
                pc = 0x5D68EF;
                continue;
            }
            0x5D68EF => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D68F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D68F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D68CA, 0x5D68F2);
                pc = 0x5D6901;
                continue;
            }
            0x5D68F4 => {
                eax = self.m.r32(ebx.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D68FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9119(&mut r) { self.gen_bt.push(0x5D68FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D68CA, 0x5D68FE);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5D6901;
                continue;
            }
            0x5D6901 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D690B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d91c9(&mut r) { self.gen_bt.push(0x5D690B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D68CA, 0x5D690B);
                edx = ebx;
                ebx = self.m.r32(edx.wrapping_add(4));
                edi = self.m.r32(edx.wrapping_add(8));
                esi = self.m.r32(edx.wrapping_add(0xC));
                eax = self.m.r32(esp.wrapping_add(0x5C));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_add(0).wrapping_add((fl_a < fl_b) as u32);
                esp = self.m.r32(edx.wrapping_add(0x10));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = self.m.r32(edx.wrapping_add(0x14));
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d6ae4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d6ae4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D6AE4, 0);
        let mut pc = 0x5D6AE4u32;
        loop {
            match pc {
            0x5D6AE4 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D6AEA;
                continue;
            }
            0x5D6AEA => {
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_mul(8).wrapping_add(0x696180));
                if fl_a == fl_b { pc = 0x5D6B05; continue; }
                pc = 0x5D6AF3;
                continue;
            }
            0x5D6AF3 => {
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x2D;
                if fl_a < fl_b { pc = 0x5D6AEA; continue; }
                pc = 0x5D6AF9;
                continue;
            }
            0x5D6AF9 => {
                ecx = eax.wrapping_sub(0x13);
                fl_a = ecx; fl_b = 0x11;
                if fl_a > fl_b { pc = 0x5D6B0D; continue; }
                pc = 0x5D6B01;
                continue;
            }
            0x5D6B01 => {
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D6B05 => {
                eax = self.m.r32(ecx.wrapping_mul(8).wrapping_add(0x696184));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D6B0D => {
                let addo = 0xFFFFFF44;
                eax = eax.wrapping_add(0xFFFFFF44);
                fl_a = eax; fl_b = addo;
                { let v = 0xE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = ecx; fl_b = eax;
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & ecx;
                fl_a = eax; fl_b = 0;
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d6b1f (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d6b1f(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D6B1F, 0);
        let mut pc = 0x5D6B1Fu32;
        loop {
            match pc {
            0x5D6B1F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6B24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dccfe(&mut r) { self.gen_bt.push(0x5D6B24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6B1F, 0x5D6B24);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D6B2E; continue; }
                pc = 0x5D6B28;
                continue;
            }
            0x5D6B28 => {
                eax = 0x6962E8;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D6B2E => {
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d6b32 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d6b32(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D6B32, 0);
        let mut pc = 0x5D6B32u32;
        loop {
            match pc {
            0x5D6B32 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6B37);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dccfe(&mut r) { self.gen_bt.push(0x5D6B37); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6B32, 0x5D6B37);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D6B41; continue; }
                pc = 0x5D6B3B;
                continue;
            }
            0x5D6B3B => {
                eax = 0x6962EC;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D6B41 => {
                let addo = 0xC;
                eax = eax.wrapping_add(0xC);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d6b45 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d6b45(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D6B45, 0);
        let mut pc = 0x5D6B45u32;
        loop {
            match pc {
            0x5D6B45 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6B4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5D6B4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6B45, 0x5D6B4B);
                ecx = self.m.r32(esp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6B57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6ae4(&mut r) { self.gen_bt.push(0x5D6B57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6B45, 0x5D6B57);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6B5F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D6B5F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6B45, 0x5D6B5F);
                self.m.w32(eax, (esi));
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

    /// WA 0x5d6cb4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d6cb4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D6CB4, 0);
        let mut pc = 0x5D6CB4u32;
        loop {
            match pc {
            0x5D6CB4 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(8));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D6CEC; continue; }
                pc = 0x5D6CD0;
                continue;
            }
            0x5D6CD0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6CD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D6CD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6CB4, 0x5D6CD5);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D6CD7;
                continue;
            }
            0x5D6CD7 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6CE4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D6CE4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6CB4, 0x5D6CE4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5D6E21;
                continue;
            }
            0x5D6CEC => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6CF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e5550(&mut r) { self.gen_bt.push(0x5D6CF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6CB4, 0x5D6CF5);
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a < fl_b { pc = 0x5D6D00; continue; }
                pc = 0x5D6CFC;
                continue;
            }
            0x5D6CFC => {
                self.m.w8(edi, ((ebx & 0xFF)) as u8);
                pc = 0x5D6CD0;
                continue;
            }
            0x5D6D00 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(edx);
                ecx = self.m.r32(eax.wrapping_add(0x14));
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D6D2C; continue; }
                pc = 0x5D6D0C;
                continue;
            }
            0x5D6D0C => {
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = edi;
                if fl_a == fl_b { pc = 0x5D6D25; continue; }
                pc = 0x5D6D12;
                continue;
            }
            0x5D6D12 => {
                eax = (eax & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x41) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x5D6D20; continue; }
                pc = 0x5D6D18;
                continue;
            }
            0x5D6D18 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x5A) & 0xFF);
                if (fl_a as u8 as i8) > (fl_b as u8 as i8) { pc = 0x5D6D20; continue; }
                pc = 0x5D6D1C;
                continue;
            }
            0x5D6D1C => {
                let addo = ((0x20) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add(0x20)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w8(ecx, ((eax & 0xFF)) as u8);
                pc = 0x5D6D20;
                continue;
            }
            0x5D6D20 => {
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5D6D12; continue; }
                pc = 0x5D6D25;
                continue;
            }
            0x5D6D25 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D6E23;
                continue;
            }
            0x5D6D2C => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x100;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6D43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e003c(&mut r) { self.gen_bt.push(0x5D6D43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6CB4, 0x5D6D43);
                ecx = eax;
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                fl_a = ecx; fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(0xC), (ecx));
                if fl_a != fl_b { pc = 0x5D6D66; continue; }
                pc = 0x5D6D4F;
                continue;
            }
            0x5D6D4F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6D54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D6D54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6CB4, 0x5D6D54);
                self.m.w32(eax, (0x2A));
                pc = 0x5D6D5A;
                continue;
            }
            0x5D6D5A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6D5F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D6D5F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6CB4, 0x5D6D5F);
                eax = self.m.r32(eax);
                pc = 0x5D6E23;
                continue;
            }
            0x5D6D66 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = ecx;
                if fl_a >= fl_b { pc = 0x5D6D79; continue; }
                pc = 0x5D6D6B;
                continue;
            }
            0x5D6D6B => {
                self.m.w8(edi, ((ebx & 0xFF)) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6D72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D6D72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6CB4, 0x5D6D72);
                { let v = 0x22; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D6CD7;
                continue;
            }
            0x5D6D79 => {
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5D6DC2; continue; }
                pc = 0x5D6D7D;
                continue;
            }
            0x5D6D7D => {
                { let v = 0xFFFFFFE0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x5D6D82)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax; fl_b = 1;
                if fl_a < fl_b { pc = 0x5D6DC2; continue; }
                pc = 0x5D6D89;
                continue;
            }
            0x5D6D89 => {
                eax = ecx.wrapping_add(8);
                fl_a = eax; fl_b = 0x400;
                if fl_a > fl_b { pc = 0x5D6DA6; continue; }
                pc = 0x5D6D93;
                continue;
            }
            0x5D6D93 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6D98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9900(&mut r) { self.gen_bt.push(0x5D6D98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6CB4, 0x5D6D98);
                eax = esp;
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5D6DBA; continue; }
                pc = 0x5D6D9E;
                continue;
            }
            0x5D6D9E => {
                self.m.w32(eax, (0xCCCC));
                pc = 0x5D6DB7;
                continue;
            }
            0x5D6DA6 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6DAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5D6DAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6CB4, 0x5D6DAC);
                fl_a = eax; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5D6DBA; continue; }
                pc = 0x5D6DB1;
                continue;
            }
            0x5D6DB1 => {
                self.m.w32(eax, (0xDDDD));
                pc = 0x5D6DB7;
                continue;
            }
            0x5D6DB7 => {
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                pc = 0x5D6DBA;
                continue;
            }
            0x5D6DBA => {
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                self.m.w32(ebp.wrapping_sub(8), (eax));
                pc = 0x5D6DC5;
                continue;
            }
            0x5D6DC2 => {
                self.m.w32(ebp.wrapping_sub(8), (ebx));
                pc = 0x5D6DC5;
                continue;
            }
            0x5D6DC5 => {
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D6DD7; continue; }
                pc = 0x5D6DCA;
                continue;
            }
            0x5D6DCA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6DCF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D6DCF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6CB4, 0x5D6DCF);
                self.m.w32(eax, (0xC));
                pc = 0x5D6D5A;
                continue;
            }
            0x5D6DD7 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6DF2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e003c(&mut r) { self.gen_bt.push(0x5D6DF2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6CB4, 0x5D6DF2);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D6E0C; continue; }
                pc = 0x5D6DF9;
                continue;
            }
            0x5D6DF9 => {
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6E05);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d147c(&mut r) { self.gen_bt.push(0x5D6E05); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6CB4, 0x5D6E05);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esi = eax;
                pc = 0x5D6E18;
                continue;
            }
            0x5D6E0C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6E11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D6E11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6CB4, 0x5D6E11);
                { let v = 0x2A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (ecx));
                esi = ecx;
                pc = 0x5D6E18;
                continue;
            }
            0x5D6E18 => {
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6E20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5a8a(&mut r) { self.gen_bt.push(0x5D6E20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6CB4, 0x5D6E20);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D6E21;
                continue;
            }
            0x5D6E21 => {
                eax = esi;
                pc = 0x5D6E23;
                continue;
            }
            0x5D6E23 => {
                esp = ebp.wrapping_sub(0x18);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6E33);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5D6E33); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6CB4, 0x5D6E33);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d6e35 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d6e35(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D6E35, 0);
        let mut pc = 0x5D6E35u32;
        loop {
            match pc {
            0x5D6E35 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6E46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5D6E46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6E35, 0x5D6E46);
                eax = ebp.wrapping_sub(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6E55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6cb4(&mut r) { self.gen_bt.push(0x5D6E55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6E35, 0x5D6E55);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D6E65; continue; }
                pc = 0x5D6E5E;
                continue;
            }
            0x5D6E5E => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D6E65;
                continue;
            }
            0x5D6E65 => {
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d6e67 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d6e67(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D6E67, 0);
        let mut pc = 0x5D6E67u32;
        loop {
            match pc {
            0x5D6E67 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6B24E8); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D6EB4; continue; }
                pc = 0x5D6E72;
                continue;
            }
            0x5D6E72 => {
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D6E96; continue; }
                pc = 0x5D6E7A;
                continue;
            }
            0x5D6E7A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6E7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D6E7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6E67, 0x5D6E7F);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6E8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D6E8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6E67, 0x5D6E8F);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D6E96 => {
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                edx = eax;
                if fl_a == fl_b { pc = 0x5D6EC7; continue; }
                pc = 0x5D6E9C;
                continue;
            }
            0x5D6E9C => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0x41) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x5D6EAD; continue; }
                pc = 0x5D6EA3;
                continue;
            }
            0x5D6EA3 => {
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0x5A) & 0xFF);
                if (fl_a as u8 as i8) > (fl_b as u8 as i8) { pc = 0x5D6EAD; continue; }
                pc = 0x5D6EA8;
                continue;
            }
            0x5D6EA8 => {
                let addo = ((0x20) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add(0x20)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w8(edx, ((ecx & 0xFF)) as u8);
                pc = 0x5D6EAD;
                continue;
            }
            0x5D6EAD => {
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5D6E9C; continue; }
                pc = 0x5D6EB2;
                continue;
            }
            0x5D6EB2 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D6EB4 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D6EC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6e35(&mut r) { self.gen_bt.push(0x5D6EC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D6E67, 0x5D6EC0);
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5D6EC7;
                continue;
            }
            0x5D6EC7 => {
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

    /// WA 0x5d7175 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d7175(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D7175, 0);
        let mut pc = 0x5D7175u32;
        loop {
            match pc {
            0x5D7175 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) < 0 { pc = 0x5D71D9; continue; }
                pc = 0x5D717F;
                continue;
            }
            0x5D717F => {
                fl_a = eax; fl_b = self.m.r32(0x8C2FFC);
                if fl_a >= fl_b { pc = 0x5D71D9; continue; }
                pc = 0x5D7187;
                continue;
            }
            0x5D7187 => {
                esi = eax;
                esi = esi & 0x1F;
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_mul(0x38);
                ecx = eax;
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                edi = ecx.wrapping_mul(4).wrapping_add(0x8C3000);
                ecx = self.m.r32(edi);
                fl_a = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(1))); fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5D71D9; continue; }
                pc = 0x5D71A3;
                continue;
            }
            0x5D71A3 => {
                fl_a = self.m.r32(0x6962F4); fl_b = 1;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                if fl_a != fl_b { pc = 0x5D71CF; continue; }
                pc = 0x5D71B1;
                continue;
            }
            0x5D71B1 => {
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(0);
                if fl_a == fl_b { pc = 0x5D71C6; continue; }
                pc = 0x5D71B6;
                continue;
            }
            0x5D71B6 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D71C1; continue; }
                pc = 0x5D71B9;
                continue;
            }
            0x5D71B9 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D71CF; continue; }
                pc = 0x5D71BC;
                continue;
            }
            0x5D71BC => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFF4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D71C9;
                continue;
            }
            0x5D71C1 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFF5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D71C9;
                continue;
            }
            0x5D71C6 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFF6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D71C9;
                continue;
            }
            0x5D71C9 => {
                let tgt = self.m.r32(0x61A240);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D71CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D71CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7175, 0x5D71CF);
                pc = 0x5D71CF;
                continue;
            }
            0x5D71CF => {
                eax = self.m.r32(edi);
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(1)), (ebx));
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D71EF;
                continue;
            }
            0x5D71D9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D71DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D71DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7175, 0x5D71DE);
                self.m.w32(eax, (9));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D71E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5D71E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7175, 0x5D71E9);
                { let v = (self.m.r32(eax) & 0); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5D71EF;
                continue;
            }
            0x5D71EF => {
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

    /// WA 0x5d71f2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d71f2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D71F2, 0);
        let mut pc = 0x5D71F2u32;
        loop {
            match pc {
            0x5D71F2 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = ebx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D725A; continue; }
                pc = 0x5D71FF;
                continue;
            }
            0x5D71FF => {
                fl_a = ecx; fl_b = self.m.r32(0x8C2FFC);
                if fl_a >= fl_b { pc = 0x5D725A; continue; }
                pc = 0x5D7207;
                continue;
            }
            0x5D7207 => {
                esi = ecx;
                esi = esi & 0x1F;
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_mul(0x38);
                eax = ecx;
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edi = eax.wrapping_mul(4).wrapping_add(0x8C3000);
                eax = self.m.r32(edi);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(eax.wrapping_add(4)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D725A; continue; }
                pc = 0x5D7225;
                continue;
            }
            0x5D7225 => {
                fl_a = self.m.r32(eax); fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5D725A; continue; }
                pc = 0x5D722A;
                continue;
            }
            0x5D722A => {
                fl_a = self.m.r32(0x6962F4); fl_b = 1;
                if fl_a != fl_b { pc = 0x5D7250; continue; }
                pc = 0x5D7233;
                continue;
            }
            0x5D7233 => {
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D7247; continue; }
                pc = 0x5D7237;
                continue;
            }
            0x5D7237 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5D7242; continue; }
                pc = 0x5D723A;
                continue;
            }
            0x5D723A => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5D7250; continue; }
                pc = 0x5D723D;
                continue;
            }
            0x5D723D => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFF4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D724A;
                continue;
            }
            0x5D7242 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFF5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D724A;
                continue;
            }
            0x5D7247 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFF6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D724A;
                continue;
            }
            0x5D724A => {
                let tgt = self.m.r32(0x61A240);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7250);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D7250); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D71F2, 0x5D7250);
                pc = 0x5D7250;
                continue;
            }
            0x5D7250 => {
                eax = self.m.r32(edi);
                { let v = (self.m.r32(esi.wrapping_add(eax.wrapping_mul(1))) | 0xFFFFFFFF); self.m.w32(esi.wrapping_add(eax.wrapping_mul(1)), v); }
                fl_a = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1))); fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D726F;
                continue;
            }
            0x5D725A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D725F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D725F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D71F2, 0x5D725F);
                self.m.w32(eax, (9));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D726A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5D726A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D71F2, 0x5D726A);
                self.m.w32(eax, (ebx));
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5D726F;
                continue;
            }
            0x5D726F => {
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

    /// WA 0x5d72e4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d72e4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D72E4, 0);
        let mut pc = 0x5D72E4u32;
        loop {
            match pc {
            0x5D72E4 => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6814D8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D72F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5D72F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D72E4, 0x5D72F0);
                edi = self.m.r32(ebp.wrapping_add(8));
                eax = edi;
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                esi = edi;
                esi = esi & 0x1F;
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_mul(0x38);
                let addo = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x8C3000));
                esi = esi.wrapping_add(self.m.r32(eax.wrapping_mul(4).wrapping_add(0x8C3000)));
                fl_a = esi; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x1C), (1));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D734B; continue; }
                pc = 0x5D7315;
                continue;
            }
            0x5D7315 => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D731C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5D731C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D72E4, 0x5D731C);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D733F; continue; }
                pc = 0x5D7325;
                continue;
            }
            0x5D7325 => {
                { let v = 0xFA0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7333);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0b7b(&mut r) { self.gen_bt.push(0x5D7333); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D72E4, 0x5D7333);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D733C; continue; }
                pc = 0x5D7339;
                continue;
            }
            0x5D7339 => {
                self.m.w32(ebp.wrapping_sub(0x1C), (ebx));
                pc = 0x5D733C;
                continue;
            }
            0x5D733C => {
                { let v = (self.m.r32(esi.wrapping_add(8)).wrapping_add(1)); self.m.w32(esi.wrapping_add(8), v); }
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                pc = 0x5D733F;
                continue;
            }
            0x5D733F => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D734B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d737b(&mut r) { self.gen_bt.push(0x5D734B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D72E4, 0x5D734B);
                pc = 0x5D734B;
                continue;
            }
            0x5D734B => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5D736D; continue; }
                pc = 0x5D7350;
                continue;
            }
            0x5D7350 => {
                eax = edi;
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edi = edi & 0x1F;
                fl_a = edi; fl_b = 0;
                edi = edi.wrapping_mul(0x38);
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x8C3000));
                eax = eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D736D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D736D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D72E4, 0x5D736D);
                pc = 0x5D736D;
                continue;
            }
            0x5D736D => {
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7375);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5D7375); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D72E4, 0x5D7375);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d737b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d737b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D737B, 0);
        let mut pc = 0x5D737Bu32;
        loop {
            match pc {
            0x5D737B => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7382);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5D7382); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D737B, 0x5D7382);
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

    /// WA 0x5d7384 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d7384(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D7384, 0);
        let mut pc = 0x5D7384u32;
        loop {
            match pc {
            0x5D7384 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = eax;
                eax = eax & 0x1F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0x38);
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x8C3000));
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D73A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D73A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7384, 0x5D73A5);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d73a6 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d73a6(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D73A6, 0);
        let mut pc = 0x5D73A6u32;
        loop {
            match pc {
            0x5D73A6 => {
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6814F8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D73B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5D73B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D73A6, 0x5D73B2);
                { let v = (self.m.r32(ebp.wrapping_sub(0x1C)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x24), (edi));
                { let v = 0xB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D73C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db883(&mut r) { self.gen_bt.push(0x5D73C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D73A6, 0x5D73C2);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D73CF; continue; }
                pc = 0x5D73C7;
                continue;
            }
            0x5D73C7 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5D7536;
                continue;
            }
            0x5D73CF => {
                { let v = 0xB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D73D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5D73D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D73A6, 0x5D73D6);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (edi));
                pc = 0x5D73DA;
                continue;
            }
            0x5D73DA => {
                self.m.w32(ebp.wrapping_sub(0x28), (edi));
                fl_a = edi; fl_b = 0x40;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5D7527; continue; }
                pc = 0x5D73E6;
                continue;
            }
            0x5D73E6 => {
                esi = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x8C3000));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5D74B4; continue; }
                pc = 0x5D73F5;
                continue;
            }
            0x5D73F5 => {
                self.m.w32(ebp.wrapping_sub(0x20), (esi));
                eax = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x8C3000));
                let addo = 0x700;
                eax = eax.wrapping_add(0x700);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = eax;
                if fl_a >= fl_b { pc = 0x5D74A8; continue; }
                pc = 0x5D740C;
                continue;
            }
            0x5D740C => {
                fl_a = (((self.m.r8(esi.wrapping_add(4)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5D746E; continue; }
                pc = 0x5D7412;
                continue;
            }
            0x5D7412 => {
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5D7451; continue; }
                pc = 0x5D7418;
                continue;
            }
            0x5D7418 => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D741F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5D741F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D73A6, 0x5D741F);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5D7448; continue; }
                pc = 0x5D742C;
                continue;
            }
            0x5D742C => {
                { let v = 0xFA0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D743A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0b7b(&mut r) { self.gen_bt.push(0x5D743A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D73A6, 0x5D743A);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D7445; continue; }
                pc = 0x5D7440;
                continue;
            }
            0x5D7440 => {
                self.m.w32(ebp.wrapping_sub(0x24), (ebx));
                pc = 0x5D7448;
                continue;
            }
            0x5D7445 => {
                { let v = (self.m.r32(esi.wrapping_add(8)).wrapping_add(1)); self.m.w32(esi.wrapping_add(8), v); }
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                pc = 0x5D7448;
                continue;
            }
            0x5D7448 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7451);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7479(&mut r) { self.gen_bt.push(0x5D7451); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D73A6, 0x5D7451);
                pc = 0x5D7451;
                continue;
            }
            0x5D7451 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5D746E; continue; }
                pc = 0x5D7457;
                continue;
            }
            0x5D7457 => {
                ebx = esi.wrapping_add(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7461);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D7461); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D73A6, 0x5D7461);
                fl_a = (((self.m.r8(esi.wrapping_add(4)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D7482; continue; }
                pc = 0x5D7467;
                continue;
            }
            0x5D7467 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D746E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D746E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D73A6, 0x5D746E);
                pc = 0x5D746E;
                continue;
            }
            0x5D746E => {
                let addo = 0x38;
                esi = esi.wrapping_add(0x38);
                fl_a = esi; fl_b = addo;
                pc = 0x5D73F5;
                continue;
            }
            0x5D7482 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5D746E; continue; }
                pc = 0x5D7488;
                continue;
            }
            0x5D7488 => {
                self.m.w8(esi.wrapping_add(4), (1) as u8);
                { let v = (self.m.r32(esi) | 0xFFFFFFFF); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                eax = esi;
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x8C3000));
                eax = eax.wrapping_sub(self.m.r32(edi.wrapping_mul(4).wrapping_add(0x8C3000)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D749C)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = edi;
                fl_c = ((ecx as u64) >> (32 - 5)) as u32 & 1;
                ecx = ecx.wrapping_shl(5 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                pc = 0x5D74A8;
                continue;
            }
            0x5D74A8 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5D7527; continue; }
                pc = 0x5D74AE;
                continue;
            }
            0x5D74AE => {
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                pc = 0x5D73DA;
                continue;
            }
            0x5D74B4 => {
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D74BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e036d(&mut r) { self.gen_bt.push(0x5D74BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D73A6, 0x5D74BD);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D7527; continue; }
                pc = 0x5D74C6;
                continue;
            }
            0x5D74C6 => {
                ecx = edi.wrapping_mul(4).wrapping_add(0x8C3000);
                self.m.w32(ecx, (eax));
                let addo = 0x20;
                { let v = (self.m.r32(0x8C2FFC).wrapping_add(0x20)); self.m.w32(0x8C2FFC, v); }
                fl_a = self.m.r32(0x8C2FFC); fl_b = addo;
                pc = 0x5D74D6;
                continue;
            }
            0x5D74D6 => {
                edx = self.m.r32(ecx);
                let addo = 0x700;
                edx = edx.wrapping_add(0x700);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if fl_a >= fl_b { pc = 0x5D74F9; continue; }
                pc = 0x5D74E2;
                continue;
            }
            0x5D74E2 => {
                self.m.w8(eax.wrapping_add(4), (0) as u8);
                { let v = (self.m.r32(eax) | 0xFFFFFFFF); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                self.m.w8(eax.wrapping_add(5), (0xA) as u8);
                { let v = (self.m.r32(eax.wrapping_add(8)) & 0); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                let addo = 0x38;
                eax = eax.wrapping_add(0x38);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                pc = 0x5D74D6;
                continue;
            }
            0x5D74F9 => {
                fl_c = ((edi as u64) >> (32 - 5)) as u32 & 1;
                edi = edi.wrapping_shl(5 & 31);
                fl_a = edi; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x1C), (edi));
                eax = edi;
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = edi;
                ecx = ecx & 0x1F;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_mul(0x38);
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x8C3000));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4), (1) as u8);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D751E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d72e4(&mut r) { self.gen_bt.push(0x5D751E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D73A6, 0x5D751E);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D7527; continue; }
                pc = 0x5D7523;
                continue;
            }
            0x5D7523 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x1C)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = 0;
                pc = 0x5D7527;
                continue;
            }
            0x5D7527 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7533);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d753c(&mut r) { self.gen_bt.push(0x5D7533); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D73A6, 0x5D7533);
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                pc = 0x5D7536;
                continue;
            }
            0x5D7536 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D753B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5D753B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D73A6, 0x5D753B);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d7479 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d7479(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D7479, 0);
        let mut pc = 0x5D7479u32;
        loop {
            match pc {
            0x5D7479 => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7480);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5D7480); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7479, 0x5D7480);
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

    /// WA 0x5d753c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d753c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D753C, 0);
        let mut pc = 0x5D753Cu32;
        loop {
            match pc {
            0x5D753C => {
                { let v = 0xB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7543);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5D7543); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D753C, 0x5D7543);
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

    /// WA 0x5d7545 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d7545(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D7545, 0);
        let mut pc = 0x5D7545u32;
        loop {
            match pc {
            0x5D7545 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7558);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5D7558); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7545, 0x5D7558);
                eax = self.m.r32(ebp.wrapping_add(0x10));
                esi = self.m.r32(ebp.wrapping_add(0xC));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5D7566; continue; }
                pc = 0x5D7564;
                continue;
            }
            0x5D7564 => {
                self.m.w32(eax, (esi));
                pc = 0x5D7566;
                continue;
            }
            0x5D7566 => {
                fl_a = esi; fl_b = edi;
                if fl_a != fl_b { pc = 0x5D7596; continue; }
                pc = 0x5D756A;
                continue;
            }
            0x5D756A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D756F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D756F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7545, 0x5D756F);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D757F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D757F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7545, 0x5D757F);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(8)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D758F; continue; }
                pc = 0x5D7588;
                continue;
            }
            0x5D7588 => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D758F;
                continue;
            }
            0x5D758F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D776C;
                continue;
            }
            0x5D7596 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5D75A7; continue; }
                pc = 0x5D759B;
                continue;
            }
            0x5D759B => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D756A; continue; }
                pc = 0x5D75A1;
                continue;
            }
            0x5D75A1 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0x24;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D756A; continue; }
                pc = 0x5D75A7;
                continue;
            }
            0x5D75A7 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = (ebx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                self.m.w32(ebp.wrapping_sub(4), (edi));
                edi = esi.wrapping_add(1);
                pc = 0x5D75B3;
                continue;
            }
            0x5D75B3 => {
                fl_a = self.m.r32(ecx.wrapping_add(0xAC)); fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5D75D3; continue; }
                pc = 0x5D75BC;
                continue;
            }
            0x5D75BC => {
                eax = ebp.wrapping_sub(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (ebx & 0xFF);
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D75CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e007f(&mut r) { self.gen_bt.push(0x5D75CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7545, 0x5D75CB);
                ecx = self.m.r32(ebp.wrapping_sub(0x14));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5D75E3;
                continue;
            }
            0x5D75D3 => {
                edx = self.m.r32(ecx.wrapping_add(0xC8));
                eax = (ebx & 0xFF);
                eax = (self.m.r8(edx.wrapping_add(eax.wrapping_mul(2))) as u32);
                eax = eax & 8;
                fl_a = eax; fl_b = 0;
                pc = 0x5D75E3;
                continue;
            }
            0x5D75E3 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D75EC; continue; }
                pc = 0x5D75E7;
                continue;
            }
            0x5D75E7 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                pc = 0x5D75B3;
                continue;
            }
            0x5D75EC => {
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((0x2D) & 0xFF);
                if fl_a != fl_b { pc = 0x5D75F7; continue; }
                pc = 0x5D75F1;
                continue;
            }
            0x5D75F1 => {
                { let v = (self.m.r32(ebp.wrapping_add(0x18)) | 2); self.m.w32(ebp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = 0;
                pc = 0x5D75FC;
                continue;
            }
            0x5D75F7 => {
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((0x2B) & 0xFF);
                if fl_a != fl_b { pc = 0x5D75FF; continue; }
                pc = 0x5D75FC;
                continue;
            }
            0x5D75FC => {
                ebx = (ebx & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                pc = 0x5D75FF;
                continue;
            }
            0x5D75FF => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5D7753; continue; }
                pc = 0x5D760A;
                continue;
            }
            0x5D760A => {
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x5D7753; continue; }
                pc = 0x5D7613;
                continue;
            }
            0x5D7613 => {
                fl_a = eax; fl_b = 0x24;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D7753; continue; }
                pc = 0x5D761C;
                continue;
            }
            0x5D761C => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D764A; continue; }
                pc = 0x5D7620;
                continue;
            }
            0x5D7620 => {
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((0x30) & 0xFF);
                if fl_a == fl_b { pc = 0x5D762E; continue; }
                pc = 0x5D7625;
                continue;
            }
            0x5D7625 => {
                self.m.w32(ebp.wrapping_add(0x14), (0xA));
                pc = 0x5D7662;
                continue;
            }
            0x5D762E => {
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x78) & 0xFF);
                if fl_a == fl_b { pc = 0x5D7641; continue; }
                pc = 0x5D7634;
                continue;
            }
            0x5D7634 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x58) & 0xFF);
                if fl_a == fl_b { pc = 0x5D7641; continue; }
                pc = 0x5D7638;
                continue;
            }
            0x5D7638 => {
                self.m.w32(ebp.wrapping_add(0x14), (8));
                pc = 0x5D7662;
                continue;
            }
            0x5D7641 => {
                self.m.w32(ebp.wrapping_add(0x14), (0x10));
                pc = 0x5D7654;
                continue;
            }
            0x5D764A => {
                fl_a = eax; fl_b = 0x10;
                if fl_a != fl_b { pc = 0x5D7662; continue; }
                pc = 0x5D764F;
                continue;
            }
            0x5D764F => {
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((0x30) & 0xFF);
                if fl_a != fl_b { pc = 0x5D7662; continue; }
                pc = 0x5D7654;
                continue;
            }
            0x5D7654 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x78) & 0xFF);
                if fl_a == fl_b { pc = 0x5D765E; continue; }
                pc = 0x5D765A;
                continue;
            }
            0x5D765A => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x58) & 0xFF);
                if fl_a != fl_b { pc = 0x5D7662; continue; }
                pc = 0x5D765E;
                continue;
            }
            0x5D765E => {
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                ebx = (ebx & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                pc = 0x5D7662;
                continue;
            }
            0x5D7662 => {
                esi = self.m.r32(ecx.wrapping_add(0xC8));
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(ebp.wrapping_add(0x14)) as u64; if d == 0 { return Err(Gap::Insn(0x5D766D)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                pc = 0x5D7670;
                continue;
            }
            0x5D7670 => {
                ecx = (ebx & 0xFF);
                ecx = (self.m.r16(esi.wrapping_add(ecx.wrapping_mul(2))) as u32);
                fl_a = (((ecx & 0xFF) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D7684; continue; }
                pc = 0x5D767C;
                continue;
            }
            0x5D767C => {
                ecx = (((ebx & 0xFF) as u8 as i8 as i32) as u32);
                fl_a = ecx; fl_b = 0x30;
                ecx = ecx.wrapping_sub(0x30);
                pc = 0x5D769E;
                continue;
            }
            0x5D7684 => {
                fl_a = (((ecx & 0xFFFF) & 0x103) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D76BC; continue; }
                pc = 0x5D768B;
                continue;
            }
            0x5D768B => {
                ecx = (ecx & !0xFF) | (((ebx & 0xFF)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0x61) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub(0x61)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0x19) & 0xFF);
                ecx = (((ebx & 0xFF) as u8 as i8 as i32) as u32);
                if fl_a > fl_b { pc = 0x5D769B; continue; }
                pc = 0x5D7698;
                continue;
            }
            0x5D7698 => {
                fl_a = ecx; fl_b = 0x20;
                ecx = ecx.wrapping_sub(0x20);
                pc = 0x5D769B;
                continue;
            }
            0x5D769B => {
                let addo = 0xFFFFFFC9;
                ecx = ecx.wrapping_add(0xFFFFFFC9);
                fl_a = ecx; fl_b = addo;
                pc = 0x5D769E;
                continue;
            }
            0x5D769E => {
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0x14));
                if fl_a >= fl_b { pc = 0x5D76BC; continue; }
                pc = 0x5D76A3;
                continue;
            }
            0x5D76A3 => {
                { let v = (self.m.r32(ebp.wrapping_add(0x18)) | 8); self.m.w32(ebp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = eax;
                if fl_a < fl_b { pc = 0x5D76D3; continue; }
                pc = 0x5D76AC;
                continue;
            }
            0x5D76AC => {
                if fl_a != fl_b { pc = 0x5D76B2; continue; }
                pc = 0x5D76AE;
                continue;
            }
            0x5D76AE => {
                fl_a = ecx; fl_b = edx;
                if fl_a <= fl_b { pc = 0x5D76D3; continue; }
                pc = 0x5D76B2;
                continue;
            }
            0x5D76B2 => {
                { let v = (self.m.r32(ebp.wrapping_add(0x18)) | 4); self.m.w32(ebp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5D76DF; continue; }
                pc = 0x5D76BC;
                continue;
            }
            0x5D76BC => {
                eax = self.m.r32(ebp.wrapping_add(0x18));
                edi = edi.wrapping_sub(1);
                fl_a = edi; fl_b = 0;
                fl_a = (((eax & 0xFF) & 8) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5D76E4; continue; }
                pc = 0x5D76C4;
                continue;
            }
            0x5D76C4 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5D76CD; continue; }
                pc = 0x5D76CA;
                continue;
            }
            0x5D76CA => {
                edi = self.m.r32(ebp.wrapping_add(0xC));
                pc = 0x5D76CD;
                continue;
            }
            0x5D76CD => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5D772F;
                continue;
            }
            0x5D76D3 => {
                ebx = self.m.r32(ebp.wrapping_sub(4));
                ebx = ebx.wrapping_mul(self.m.r32(ebp.wrapping_add(0x14)));
                let addo = ecx;
                ebx = ebx.wrapping_add(ecx);
                fl_a = ebx; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                pc = 0x5D76DF;
                continue;
            }
            0x5D76DF => {
                ebx = (ebx & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                pc = 0x5D7670;
                continue;
            }
            0x5D76E4 => {
                fl_a = (((eax & 0xFF) & 4) & 0xFF); fl_b = 0;
                esi = 0x7FFFFFFF;
                if fl_a != 0 { pc = 0x5D7708; continue; }
                pc = 0x5D76ED;
                continue;
            }
            0x5D76ED => {
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5D772F; continue; }
                pc = 0x5D76F1;
                continue;
            }
            0x5D76F1 => {
                eax = eax & 2;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D76FF; continue; }
                pc = 0x5D76F6;
                continue;
            }
            0x5D76F6 => {
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0x80000000;
                if fl_a > fl_b { pc = 0x5D7708; continue; }
                pc = 0x5D76FF;
                continue;
            }
            0x5D76FF => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D772F; continue; }
                pc = 0x5D7703;
                continue;
            }
            0x5D7703 => {
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = esi;
                if fl_a <= fl_b { pc = 0x5D772F; continue; }
                pc = 0x5D7708;
                continue;
            }
            0x5D7708 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D770D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D770D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7545, 0x5D770D);
                fl_a = (((self.m.r8(ebp.wrapping_add(0x18)) as u32) & 1) & 0xFF); fl_b = 0;
                self.m.w32(eax, (0x22));
                if fl_a == 0 { pc = 0x5D771F; continue; }
                pc = 0x5D7719;
                continue;
            }
            0x5D7719 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5D772F;
                continue;
            }
            0x5D771F => {
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_add(0x18)) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & 2) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                pc = 0x5D772F;
                continue;
            }
            0x5D772F => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D7738; continue; }
                pc = 0x5D7736;
                continue;
            }
            0x5D7736 => {
                self.m.w32(eax, (edi));
                pc = 0x5D7738;
                continue;
            }
            0x5D7738 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x18)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D7741; continue; }
                pc = 0x5D773E;
                continue;
            }
            0x5D773E => {
                fl_a = 0; fl_b = self.m.r32(ebp.wrapping_sub(4));
                { let v = (0u32.wrapping_sub(self.m.r32(ebp.wrapping_sub(4)))); self.m.w32(ebp.wrapping_sub(4), v); }
                pc = 0x5D7741;
                continue;
            }
            0x5D7741 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(8)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D774E; continue; }
                pc = 0x5D7747;
                continue;
            }
            0x5D7747 => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D774E;
                continue;
            }
            0x5D774E => {
                eax = self.m.r32(ebp.wrapping_sub(4));
                pc = 0x5D776B;
                continue;
            }
            0x5D7753 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D775C; continue; }
                pc = 0x5D775A;
                continue;
            }
            0x5D775A => {
                self.m.w32(eax, (esi));
                pc = 0x5D775C;
                continue;
            }
            0x5D775C => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(8)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D7769; continue; }
                pc = 0x5D7762;
                continue;
            }
            0x5D7762 => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D7769;
                continue;
            }
            0x5D7769 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D776B;
                continue;
            }
            0x5D776B => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D776C;
                continue;
            }
            0x5D776C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x5d7770 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d7770(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D7770, 0);
        let mut pc = 0x5D7770u32;
        loop {
            match pc {
            0x5D7770 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6B24E8); fl_b = eax;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5D778E; continue; }
                pc = 0x5D7787;
                continue;
            }
            0x5D7787 => {
                { let v = 0x696B50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D778F;
                continue;
            }
            0x5D778E => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D778F;
                continue;
            }
            0x5D778F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7794);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7545(&mut r) { self.gen_bt.push(0x5D7794); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7770, 0x5D7794);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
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

    /// WA 0x5d77d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d77d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D77D0, 0);
        let mut pc = 0x5D77D0u32;
        loop {
            match pc {
            0x5D77D0 => {
                fl_a = eax; fl_b = ecx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edx;
                if fl_a == fl_b { pc = 0x5D77F6; continue; }
                pc = 0x5D77D7;
                continue;
            }
            0x5D77D7 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5D77F6; continue; }
                pc = 0x5D77DB;
                continue;
            }
            0x5D77DB => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D77E0;
                continue;
            }
            0x5D77E0 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D77E0; continue; }
                pc = 0x5D77F5;
                continue;
            }
            0x5D77F5 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D77F6;
                continue;
            }
            0x5D77F6 => {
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

    /// WA 0x5d7800 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d7800(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D7800, 0);
        let mut pc = 0x5D7800u32;
        loop {
            match pc {
            0x5D7800 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                fl_a = ebp; fl_b = ecx;
                if fl_a <= fl_b { pc = 0x5D7885; continue; }
                pc = 0x5D780D;
                continue;
            }
            0x5D780D => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx.wrapping_add(ebx.wrapping_mul(1));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x5D7820;
                continue;
            }
            0x5D7820 => {
                esi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esi; fl_b = ebp;
                edi = ecx;
                if fl_a > fl_b { pc = 0x5D7849; continue; }
                pc = 0x5D782A;
                continue;
            }
            0x5D782A => {
                pc = 0x5D7830;
                continue;
            }
            0x5D7830 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(esp.wrapping_add(0x28));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7836);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D7836); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7800, 0x5D7836);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5D783F; continue; }
                pc = 0x5D783D;
                continue;
            }
            0x5D783D => {
                edi = esi;
                pc = 0x5D783F;
                continue;
            }
            0x5D783F => {
                let addo = ebx;
                esi = esi.wrapping_add(ebx);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if fl_a <= fl_b { pc = 0x5D7830; continue; }
                pc = 0x5D7845;
                continue;
            }
            0x5D7845 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x5D7849;
                continue;
            }
            0x5D7849 => {
                fl_a = edi; fl_b = ebp;
                esi = ebx;
                eax = ebp;
                if fl_a == fl_b { pc = 0x5D787C; continue; }
                pc = 0x5D7851;
                continue;
            }
            0x5D7851 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5D787C; continue; }
                pc = 0x5D7855;
                continue;
            }
            0x5D7855 => {
                ecx = edi;
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                pc = 0x5D7860;
                continue;
            }
            0x5D7860 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(eax.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D7860; continue; }
                pc = 0x5D7874;
                continue;
            }
            0x5D7874 => {
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x5D787C;
                continue;
            }
            0x5D787C => {
                fl_a = ebp; fl_b = ebx;
                ebp = ebp.wrapping_sub(ebx);
                fl_a = ebp; fl_b = ecx;
                if fl_a > fl_b { pc = 0x5D7820; continue; }
                pc = 0x5D7882;
                continue;
            }
            0x5D7882 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D7885;
                continue;
            }
            0x5D7885 => {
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

    /// WA 0x5d7890 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d7890(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D7890, 0);
        let mut pc = 0x5D7890u32;
        loop {
            match pc {
            0x5D7890 => {
                fl_a = esp; fl_b = 0x100;
                esp = esp.wrapping_sub(0x100);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x108));
                fl_a = ebx & ebx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x110));
                if fl_a != 0 { pc = 0x5D78D4; continue; }
                pc = 0x5D78AA;
                continue;
            }
            0x5D78AA => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5D78D4; continue; }
                pc = 0x5D78AE;
                continue;
            }
            0x5D78AE => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D78B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D78B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D78B3);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D78C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D78C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D78C8);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D78D4 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x118));
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5D78EA; continue; }
                pc = 0x5D78E0;
                continue;
            }
            0x5D78E0 => {
                fl_a = self.m.r32(esp.wrapping_add(0x11C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5D7911; continue; }
                pc = 0x5D78EA;
                continue;
            }
            0x5D78EA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D78EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D78EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D78EF);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7904);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D7904); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D7904);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D7911 => {
                fl_a = esi; fl_b = 2;
                if fl_a < fl_b { pc = 0x5D7B2D; continue; }
                pc = 0x5D791A;
                continue;
            }
            0x5D791A => {
                let addo = 0xFFFFFFFF;
                esi = esi.wrapping_add(0xFFFFFFFF);
                fl_a = esi; fl_b = addo;
                esi = esi.wrapping_mul(ebp);
                let addo = ebx;
                esi = esi.wrapping_add(ebx);
                fl_a = esi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (0));
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                self.m.w32(esp.wrapping_add(0x10), (esi));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D7933;
                continue;
            }
            0x5D7933 => {
                eax = esi;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ebp as u64; if d == 0 { return Err(Gap::Insn(0x5D7939)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 8;
                if fl_a > fl_b { pc = 0x5D7980; continue; }
                pc = 0x5D7943;
                continue;
            }
            0x5D7943 => {
                eax = self.m.r32(esp.wrapping_add(0x120));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7953);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7800(&mut r) { self.gen_bt.push(0x5D7953); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D7953);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x5D7956;
                continue;
            }
            0x5D7956 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x5D7B2C; continue; }
                pc = 0x5D7967;
                continue;
            }
            0x5D7967 => {
                edx = self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x20));
                eax = self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x98));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                esi = eax;
                ebx = edx;
                pc = 0x5D7933;
                continue;
            }
            0x5D7980 => {
                fl_c = (eax >> (1 - 1)) & 1;
                eax = (eax >> (1 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(ebp);
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                edi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(esp.wrapping_add(0x128));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7992);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D7992); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D7992);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5D79A4; continue; }
                pc = 0x5D7999;
                continue;
            }
            0x5D7999 => {
                edx = ebp;
                ecx = edi;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D79A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d77d0(&mut r) { self.gen_bt.push(0x5D79A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D79A4);
                pc = 0x5D79A4;
                continue;
            }
            0x5D79A4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(esp.wrapping_add(0x128));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D79AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D79AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D79AD);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5D79BF; continue; }
                pc = 0x5D79B4;
                continue;
            }
            0x5D79B4 => {
                edx = ebp;
                ecx = esi;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D79BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d77d0(&mut r) { self.gen_bt.push(0x5D79BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D79BF);
                pc = 0x5D79BF;
                continue;
            }
            0x5D79BF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(esp.wrapping_add(0x128));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D79C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D79C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D79C8);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5D79E0; continue; }
                pc = 0x5D79CF;
                continue;
            }
            0x5D79CF => {
                edx = ebp;
                ecx = esi;
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D79DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d77d0(&mut r) { self.gen_bt.push(0x5D79DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D79DA);
                pc = 0x5D79E0;
                continue;
            }
            0x5D79E0 => {
                fl_a = edi; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5D7A00; continue; }
                pc = 0x5D79E4;
                continue;
            }
            0x5D79E4 => {
                let addo = ebp;
                ebx = ebx.wrapping_add(ebp);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = edi;
                if fl_a >= fl_b { pc = 0x5D7A00; continue; }
                pc = 0x5D79EA;
                continue;
            }
            0x5D79EA => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(esp.wrapping_add(0x128));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D79F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D79F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D79F3);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5D79E4; continue; }
                pc = 0x5D79FA;
                continue;
            }
            0x5D79FA => {
                fl_a = edi; fl_b = ebx;
                if fl_a > fl_b { pc = 0x5D7A18; continue; }
                pc = 0x5D79FE;
                continue;
            }
            0x5D79FE => {
                pc = 0x5D7A00;
                continue;
            }
            0x5D7A00 => {
                let addo = ebp;
                ebx = ebx.wrapping_add(ebp);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if fl_a > fl_b { pc = 0x5D7A18; continue; }
                pc = 0x5D7A08;
                continue;
            }
            0x5D7A08 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(esp.wrapping_add(0x128));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7A11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D7A11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D7A11);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5D7A00; continue; }
                pc = 0x5D7A18;
                continue;
            }
            0x5D7A18 => {
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                fl_a = esi; fl_b = edi;
                if fl_a <= fl_b { pc = 0x5D7A2E; continue; }
                pc = 0x5D7A1E;
                continue;
            }
            0x5D7A1E => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(esp.wrapping_add(0x128));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7A27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D7A27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D7A27);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x5D7A18; continue; }
                pc = 0x5D7A2E;
                continue;
            }
            0x5D7A2E => {
                fl_a = ebx; fl_b = esi;
                if fl_a > fl_b { pc = 0x5D7A75; continue; }
                pc = 0x5D7A32;
                continue;
            }
            0x5D7A32 => {
                ecx = ebp;
                eax = esi;
                if fl_a == fl_b { pc = 0x5D7A66; continue; }
                pc = 0x5D7A38;
                continue;
            }
            0x5D7A38 => {
                ebp = ebx;
                fl_a = ebp; fl_b = esi;
                ebp = ebp.wrapping_sub(esi);
                pc = 0x5D7A40;
                continue;
            }
            0x5D7A40 => {
                edx = (self.m.r8(eax.wrapping_add(ebp.wrapping_mul(1))) as u32);
                self.m.w8(esp.wrapping_add(0x1B), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(eax) as u32);
                self.m.w8(eax.wrapping_add(ebp.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(esp.wrapping_add(0x1B)) as u32);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5D7A40; continue; }
                pc = 0x5D7A5F;
                continue;
            }
            0x5D7A5F => {
                ebp = self.m.r32(esp.wrapping_add(0x11C));
                pc = 0x5D7A66;
                continue;
            }
            0x5D7A66 => {
                fl_a = edi; fl_b = esi;
                if fl_a != fl_b { pc = 0x5D79E0; continue; }
                pc = 0x5D7A6E;
                continue;
            }
            0x5D7A6E => {
                edi = ebx;
                pc = 0x5D79E0;
                continue;
            }
            0x5D7A75 => {
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = esi;
                if fl_a >= fl_b { pc = 0x5D7AA0; continue; }
                pc = 0x5D7A7B;
                continue;
            }
            0x5D7A7B => {
                pc = 0x5D7A80;
                continue;
            }
            0x5D7A80 => {
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                fl_a = esi; fl_b = edi;
                if fl_a <= fl_b { pc = 0x5D7AA0; continue; }
                pc = 0x5D7A86;
                continue;
            }
            0x5D7A86 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(esp.wrapping_add(0x128));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7A8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D7A8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D7A8F);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D7A80; continue; }
                pc = 0x5D7A96;
                continue;
            }
            0x5D7A96 => {
                fl_a = edi; fl_b = esi;
                if fl_a < fl_b { pc = 0x5D7ABA; continue; }
                pc = 0x5D7A9A;
                continue;
            }
            0x5D7A9A => {
                pc = 0x5D7AA0;
                continue;
            }
            0x5D7AA0 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                fl_a = esi; fl_b = eax;
                if fl_a <= fl_b { pc = 0x5D7ABE; continue; }
                pc = 0x5D7AAA;
                continue;
            }
            0x5D7AAA => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(esp.wrapping_add(0x128));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7AB3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D7AB3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7890, 0x5D7AB3);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D7AA0; continue; }
                pc = 0x5D7ABA;
                continue;
            }
            0x5D7ABA => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x5D7ABE;
                continue;
            }
            0x5D7ABE => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = edx;
                edi = esi;
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D7AFD; continue; }
                pc = 0x5D7ACE;
                continue;
            }
            0x5D7ACE => {
                fl_a = eax; fl_b = esi;
                if fl_a >= fl_b { pc = 0x5D7AE8; continue; }
                pc = 0x5D7AD2;
                continue;
            }
            0x5D7AD2 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x98), (esi));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                pc = 0x5D7AE8;
                continue;
            }
            0x5D7AE8 => {
                fl_a = ebx; fl_b = edx;
                if fl_a >= fl_b { pc = 0x5D7956; continue; }
                pc = 0x5D7AF0;
                continue;
            }
            0x5D7AF0 => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                pc = 0x5D7933;
                continue;
            }
            0x5D7AFD => {
                fl_a = ebx; fl_b = edx;
                if fl_a >= fl_b { pc = 0x5D7B17; continue; }
                pc = 0x5D7B01;
                continue;
            }
            0x5D7B01 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x20), (ebx));
                self.m.w32(esp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x98), (edx));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                pc = 0x5D7B17;
                continue;
            }
            0x5D7B17 => {
                fl_a = eax; fl_b = esi;
                if fl_a >= fl_b { pc = 0x5D7956; continue; }
                pc = 0x5D7B1F;
                continue;
            }
            0x5D7B1F => {
                ebx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x5D7933;
                continue;
            }
            0x5D7B2C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D7B2D;
                continue;
            }
            0x5D7B2D => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d7b37 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d7b37(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D7B37, 0);
        let mut pc = 0x5D7B37u32;
        loop {
            match pc {
            0x5D7B37 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.fpu.push(0.0);
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = ebp.wrapping_sub(8); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                self.m.w32(ebp.wrapping_sub(8), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                eax = eax ^ self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = 0;
                eax = eax & 0x7FFFFFFF;
                fl_a = eax; fl_b = 0;
                eax = eax ^ self.m.r32(ebp.wrapping_add(0x14));
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                { let v = ({ let a = ebp.wrapping_sub(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d7b5d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d7b5d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D7B5D, 0);
        let mut pc = 0x5D7B5Du32;
        loop {
            match pc {
            0x5D7B5D => {
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ({ let a = esp.wrapping_add(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7B6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e67ac(&mut r) { self.gen_bt.push(0x5D7B6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7B5D, 0x5D7B6F);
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

    /// WA 0x5d7e3c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d7e3c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D7E3C, 0);
        let mut pc = 0x5D7E3Cu32;
        loop {
            match pc {
            0x5D7E3C => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7E43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dccfe(&mut r) { self.gen_bt.push(0x5D7E43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7E3C, 0x5D7E43);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D7E58; continue; }
                pc = 0x5D7E49;
                continue;
            }
            0x5D7E49 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7E4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D7E4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7E3C, 0x5D7E4E);
                self.m.w32(eax, (0xC));
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D7E81;
                continue;
            }
            0x5D7E58 => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5D7E7E; continue; }
                pc = 0x5D7E5E;
                continue;
            }
            0x5D7E5E => {
                { let v = 0x24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7E65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e032d(&mut r) { self.gen_bt.push(0x5D7E65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7E3C, 0x5D7E65);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x44), (eax));
                if fl_a != 0 { pc = 0x5D7E7E; continue; }
                pc = 0x5D7E6D;
                continue;
            }
            0x5D7E6D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D7E72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D7E72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D7E3C, 0x5D7E72);
                self.m.w32(eax, (0xC));
                eax = self.m.r32(esp.wrapping_add(4));
                pc = 0x5D7E81;
                continue;
            }
            0x5D7E7E => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                pc = 0x5D7E81;
                continue;
            }
            0x5D7E81 => {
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

    /// WA 0x5d4531: the hand-written shim `sh_fread`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d4531(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_fread(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d50f7: the hand-written shim `sh_feof`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d50f7(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_feof(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d5646: the hand-written shim `sh_strdup`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d5646(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_strdup(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d692d: the hand-written shim `sh_fprintf`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d692d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_fprintf(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d7273: the hand-written shim `sh_get_osfhandle`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d7273(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_get_osfhandle(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d7fe7: the hand-written shim `sh_fputs`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d7fe7(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_fputs(r);
        self.gen_sp = sp_save;
        res
    }

}
