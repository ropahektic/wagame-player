//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x444f50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_444f50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x444F50, 0);
        let mut pc = 0x444F50u32;
        loop {
            match pc {
            0x444F50 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x444F66; continue; }
                pc = 0x444F59;
                continue;
            }
            0x444F59 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x444F62);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_41ae40(&mut r) { self.gen_bt.push(0x444F62); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x444F50, 0x444F62);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x444F66 => {
                eax = esi;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax.wrapping_add(1);
                pc = 0x444F70;
                continue;
            }
            0x444F70 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x444F70; continue; }
                pc = 0x444F79;
                continue;
            }
            0x444F79 => {
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x444F83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_41ae40(&mut r) { self.gen_bt.push(0x444F83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x444F50, 0x444F83);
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

    /// WA 0x446030 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_446030(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x446030, 0);
        let mut pc = 0x446030u32;
        loop {
            match pc {
            0x446030 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61138E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446052);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_425ff0(&mut r) { self.gen_bt.push(0x446052); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446030, 0x446052);
                self.m.w32(esp.wrapping_add(0x14), (0));
                self.m.w32(esi, (0x64F380));
                self.m.w32(esi.wrapping_add(0x54), (0x64F4B4));
                edi = esi.wrapping_add(0x108);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446072);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c73d1(&mut r) { self.gen_bt.push(0x446072); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446030, 0x446072);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x446087; continue; }
                pc = 0x44607D;
                continue;
            }
            0x44607D => {
                { let v = 0x80004005; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446087);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x446087); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446030, 0x446087);
                pc = 0x446087;
                continue;
            }
            0x446087 => {
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446090);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x446090); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446030, 0x446090);
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi, (eax));
                self.m.w8(esp.wrapping_add(0x14), (1) as u8);
                { let v = 0x643F2B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0xC);
                self.m.w32(esi.wrapping_add(0x104), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4460B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4019f0(&mut r) { self.gen_bt.push(0x4460B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446030, 0x4460B2);
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                self.m.w8(esp.wrapping_add(0x18), (2) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4460C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401d20(&mut r) { self.gen_bt.push(0x4460C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446030, 0x4460C3);
                self.m.w8(esp.wrapping_add(0x14), (1) as u8);
                eax = self.m.r32(esp.wrapping_add(8));
                let addo = 0xFFFFFFF0;
                eax = eax.wrapping_add(0xFFFFFFF0);
                fl_a = eax; fl_b = addo;
                edx = eax.wrapping_add(0xC);
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                { let t = self.m.r32(edx); let n = t.wrapping_add(ecx);
                self.m.w32(edx, (n));
                ecx = t;
                fl_a = n; fl_b = 0; }
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x4460E8; continue; }
                pc = 0x4460DE;
                continue;
            }
            0x4460DE => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4460E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4460E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446030, 0x4460E8);
                pc = 0x4460E8;
                continue;
            }
            0x4460E8 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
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

    /// WA 0x446210 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_446210(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x446210, 0);
        let mut pc = 0x446210u32;
        loop {
            match pc {
            0x446210 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(0x54));
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp.wrapping_add(0x54);
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446226);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x446226); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446210, 0x446226);
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44622D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x44622D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446210, 0x44622D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x446245; continue; }
                pc = 0x446234;
                continue;
            }
            0x446234 => {
                self.m.w32(eax, (0x643F64));
                self.m.w32(eax.wrapping_add(4), (0));
                ebx = eax;
                pc = 0x446247;
                continue;
            }
            0x446245 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x446247;
                continue;
            }
            0x446247 => {
                fl_a = self.m.r32(ebx.wrapping_add(4)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                if fl_a != fl_b { pc = 0x446261; continue; }
                pc = 0x446251;
                continue;
            }
            0x446251 => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44625E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x44625E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446210, 0x44625E);
                self.m.w32(ebx.wrapping_add(4), (eax));
                pc = 0x446261;
                continue;
            }
            0x446261 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(ebx.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x20);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446273);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a1970(&mut r) { self.gen_bt.push(0x446273); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446210, 0x446273);
                edx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = edx; fl_b = self.m.r32(0x7BE558);
                if fl_a != fl_b { pc = 0x44638A; continue; }
                pc = 0x446283;
                continue;
            }
            0x446283 => {
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp.wrapping_add(0xC0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446293);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_402e90(&mut r) { self.gen_bt.push(0x446293); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446210, 0x446293);
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(4)); fl_b = esi;
                if fl_a != fl_b { pc = 0x4462AA; continue; }
                pc = 0x44629A;
                continue;
            }
            0x44629A => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4462A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4462A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446210, 0x4462A7);
                self.m.w32(ebx.wrapping_add(4), (eax));
                pc = 0x4462AA;
                continue;
            }
            0x4462AA => {
                ecx = self.m.r32(ebx.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4462BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4462BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446210, 0x4462BB);
                self.m.w32(edi.wrapping_add(0x7C), (esi));
                self.m.w32(edi.wrapping_add(0x8C), (esi));
                self.m.w32(ebp.wrapping_add(0xE4), (1));
                eax = self.m.r32(edi.wrapping_add(0x70));
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x4462F7; continue; }
                pc = 0x4462D5;
                continue;
            }
            0x4462D5 => {
                ecx = self.m.r32(edi.wrapping_add(0x74));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4462F7; continue; }
                pc = 0x4462DF;
                continue;
            }
            0x4462DF => {
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x4462ED; continue; }
                pc = 0x4462E3;
                continue;
            }
            0x4462E3 => {
                edx = self.m.r32(edi.wrapping_add(0x74));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x4462F2; continue; }
                pc = 0x4462ED;
                continue;
            }
            0x4462ED => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4462F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4462F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446210, 0x4462F2);
                pc = 0x4462F2;
                continue;
            }
            0x4462F2 => {
                eax = self.m.r32(edi.wrapping_add(0x70));
                esi = self.m.r32(eax);
                pc = 0x4462F7;
                continue;
            }
            0x4462F7 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x44630D; continue; }
                pc = 0x4462FD;
                continue;
            }
            0x4462FD => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44630A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x44630A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446210, 0x44630A);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x44630D;
                continue;
            }
            0x44630D => {
                eax = self.m.r32(edi.wrapping_add(0x70));
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(4));
                ebx = self.m.r32(ecx.wrapping_add(8));
                if fl_a == 0 { pc = 0x44633E; continue; }
                pc = 0x44631A;
                continue;
            }
            0x44631A => {
                edx = self.m.r32(edi.wrapping_add(0x74));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                if fl_a == 0 { pc = 0x44633E; continue; }
                pc = 0x446324;
                continue;
            }
            0x446324 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x446332; continue; }
                pc = 0x446328;
                continue;
            }
            0x446328 => {
                ecx = self.m.r32(edi.wrapping_add(0x74));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x446337; continue; }
                pc = 0x446332;
                continue;
            }
            0x446332 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446337);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x446337); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446210, 0x446337);
                pc = 0x446337;
                continue;
            }
            0x446337 => {
                edx = self.m.r32(edi.wrapping_add(0x70));
                esi = self.m.r32(edx);
                pc = 0x446340;
                continue;
            }
            0x44633E => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x446340;
                continue;
            }
            0x446340 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x446356; continue; }
                pc = 0x446346;
                continue;
            }
            0x446346 => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446353);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x446353); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446210, 0x446353);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x446356;
                continue;
            }
            0x446356 => {
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(4));
                { let v = 0xE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44636D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c64e1(&mut r) { self.gen_bt.push(0x44636D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446210, 0x44636D);
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x20));
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446376);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x446376); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446210, 0x446376);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(ebp.wrapping_add(0xDC), (1));
                self.m.w32(ebp.wrapping_add(0x104), (ecx));
                pc = 0x44638A;
                continue;
            }
            0x44638A => {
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

    /// WA 0x446ba0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_446ba0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x446BA0, 0);
        let mut pc = 0x446BA0u32;
        loop {
            match pc {
            0x446BA0 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x612E28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x131; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446BCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40fa40(&mut r) { self.gen_bt.push(0x446BCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446BCD);
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                ebp = esi.wrapping_add(0x13C);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (0x64F7D0));
                self.m.w32(esi.wrapping_add(0x74), (0x64F938));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446BEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404ae0(&mut r) { self.gen_bt.push(0x446BEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446BEC);
                ebx = 0x65FAC4;
                self.m.w32(ebp, (0x65F978));
                self.m.w32(ebp.wrapping_add(0x54), (ebx));
                self.m.w32(ebp.wrapping_add(0x140), (edi));
                ebp = esi.wrapping_add(0x284);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (1) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446C12);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404ae0(&mut r) { self.gen_bt.push(0x446C12); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446C12);
                self.m.w32(ebp, (0x65F978));
                self.m.w32(ebp.wrapping_add(0x54), (ebx));
                self.m.w32(ebp.wrapping_add(0x140), (edi));
                ebp = esi.wrapping_add(0x3CC);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (2) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446C33);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404ae0(&mut r) { self.gen_bt.push(0x446C33); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446C33);
                self.m.w32(ebp, (0x65F978));
                self.m.w32(ebp.wrapping_add(0x54), (ebx));
                self.m.w32(ebp.wrapping_add(0x140), (edi));
                ebp = esi.wrapping_add(0x514);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (3) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446C54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404ae0(&mut r) { self.gen_bt.push(0x446C54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446C54);
                self.m.w32(ebp, (0x65F978));
                self.m.w32(ebp.wrapping_add(0x54), (ebx));
                self.m.w32(ebp.wrapping_add(0x140), (edi));
                ebp = esi.wrapping_add(0x65C);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (4) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446C75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404ae0(&mut r) { self.gen_bt.push(0x446C75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446C75);
                self.m.w32(ebp, (0x65F978));
                self.m.w32(ebp.wrapping_add(0x54), (ebx));
                self.m.w32(ebp.wrapping_add(0x140), (edi));
                ebp = esi.wrapping_add(0x7A4);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (5) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446C96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404ae0(&mut r) { self.gen_bt.push(0x446C96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446C96);
                self.m.w32(ebp, (0x65F978));
                self.m.w32(ebp.wrapping_add(0x54), (ebx));
                self.m.w32(ebp.wrapping_add(0x140), (edi));
                ebp = esi.wrapping_add(0x8EC);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (6) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446CB7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404ae0(&mut r) { self.gen_bt.push(0x446CB7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446CB7);
                self.m.w32(ebp, (0x65F978));
                self.m.w32(ebp.wrapping_add(0x54), (ebx));
                self.m.w32(ebp.wrapping_add(0x140), (edi));
                ebp = esi.wrapping_add(0xA34);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (7) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446CD8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404ae0(&mut r) { self.gen_bt.push(0x446CD8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446CD8);
                self.m.w32(ebp, (0x65F978));
                self.m.w32(ebp.wrapping_add(0x54), (ebx));
                self.m.w32(ebp.wrapping_add(0x140), (edi));
                ebp = esi.wrapping_add(0xB7C);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (8) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446CF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404ae0(&mut r) { self.gen_bt.push(0x446CF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446CF9);
                self.m.w32(ebp, (0x65F978));
                self.m.w32(ebp.wrapping_add(0x54), (ebx));
                self.m.w32(ebp.wrapping_add(0x140), (edi));
                ebp = esi.wrapping_add(0xCC4);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (9) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446D1A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404ae0(&mut r) { self.gen_bt.push(0x446D1A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446D1A);
                self.m.w32(ebp, (0x65F978));
                self.m.w32(ebp.wrapping_add(0x54), (ebx));
                self.m.w32(ebp.wrapping_add(0x140), (edi));
                ebp = esi.wrapping_add(0xE0C);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (0xA) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446D3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404ae0(&mut r) { self.gen_bt.push(0x446D3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446D3B);
                self.m.w32(ebp, (0x65F978));
                self.m.w32(ebp.wrapping_add(0x54), (ebx));
                self.m.w32(ebp.wrapping_add(0x140), (edi));
                ebp = esi.wrapping_add(0xF54);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (0xB) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446D5C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404ae0(&mut r) { self.gen_bt.push(0x446D5C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446D5C);
                self.m.w32(ebp, (0x65F978));
                self.m.w32(ebp.wrapping_add(0x54), (ebx));
                self.m.w32(ebp.wrapping_add(0x140), (edi));
                ebp = esi.wrapping_add(0x109C);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (0xC) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446D7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404ae0(&mut r) { self.gen_bt.push(0x446D7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446D7D);
                self.m.w32(ebp, (0x65F978));
                self.m.w32(ebp.wrapping_add(0x54), (ebx));
                self.m.w32(ebp.wrapping_add(0x140), (edi));
                ecx = esi.wrapping_add(0x11E4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (0xD) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446D9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_425630(&mut r) { self.gen_bt.push(0x446D9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446D9E);
                edx = esi.wrapping_add(0x12F0);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (0xE) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446DAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404ae0(&mut r) { self.gen_bt.push(0x446DAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446DAF);
                eax = esi.wrapping_add(0x1430);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (0xF) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446DC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_425630(&mut r) { self.gen_bt.push(0x446DC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446DC0);
                ecx = esi.wrapping_add(0x153C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (0x10) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x446DD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_446030(&mut r) { self.gen_bt.push(0x446DD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x446BA0, 0x446DD1);
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x128), (edx));
                edx = self.m.r32(esp.wrapping_add(0x30));
                self.m.w32(esi.wrapping_add(0x12C), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x130), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0x134), (edx));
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
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x447a20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_447a20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x447A20, 0);
        let mut pc = 0x447A20u32;
        loop {
            match pc {
            0x447A20 => {
                fl_a = self.m.r32(0x6B3908); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                if fl_a != fl_b { pc = 0x447A42; continue; }
                pc = 0x447A2E;
                continue;
            }
            0x447A2E => {
                eax = self.m.r32(esi.wrapping_add(0x3C));
                fl_a = (((eax & 0xFF) & 0x18) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x447A8E; continue; }
                pc = 0x447A35;
                continue;
            }
            0x447A35 => {
                eax = eax & 0xFFFFFFEF;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x44), (ebx));
                self.m.w32(esi.wrapping_add(0x3C), (eax));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x447A42 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x447A4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c647a(&mut r) { self.gen_bt.push(0x447A4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x447A20, 0x447A4B);
                eax = self.m.r32(esi.wrapping_add(0x134));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x12C));
                { let v = 0x7BE560; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x447A62);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_422180(&mut r) { self.gen_bt.push(0x447A62); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x447A20, 0x447A62);
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x447A65;
                continue;
            }
            0x447A65 => {
                edx = self.m.r32(esi);
                edi = eax.wrapping_add(1);
                eax = self.m.r32(edx.wrapping_add(0x15C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x447A75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x447A75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x447A20, 0x447A75);
                eax = edi;
                fl_a = eax; fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x447A65; continue; }
                pc = 0x447A7C;
                continue;
            }
            0x447A7C => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x447A85);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c647a(&mut r) { self.gen_bt.push(0x447A85); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x447A20, 0x447A85);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x447A8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cab72(&mut r) { self.gen_bt.push(0x447A8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x447A20, 0x447A8D);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x447A8E;
                continue;
            }
            0x447A8E => {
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

    /// WA 0x447b20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_447b20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x447B20, 0);
        let mut pc = 0x447B20u32;
        loop {
            match pc {
            0x447B20 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x7BE560;
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x447B34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_422700(&mut r) { self.gen_bt.push(0x447B34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x447B20, 0x447B34);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x447B4B; continue; }
                pc = 0x447B38;
                continue;
            }
            0x447B38 => {
                fl_a = self.m.r32(esi.wrapping_add(0x138)); fl_b = 0;
                if fl_a != fl_b { pc = 0x447B4B; continue; }
                pc = 0x447B41;
                continue;
            }
            0x447B41 => {
                self.m.w32(esi.wrapping_add(0x138), (1));
                pc = 0x447B4B;
                continue;
            }
            0x447B4B => {
                eax = self.m.r32(0x6B2DA8);
                fl_a = self.m.r32(eax.wrapping_add(0x150)); fl_b = 0;
                if fl_a == fl_b { pc = 0x447B7B; continue; }
                pc = 0x447B59;
                continue;
            }
            0x447B59 => {
                esi = eax;
                let addo = 0x164;
                eax = eax.wrapping_add(0x164);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x447B66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40d250(&mut r) { self.gen_bt.push(0x447B66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x447B20, 0x447B66);
                let addo = 0xA4;
                esi = esi.wrapping_add(0xA4);
                fl_a = esi; fl_b = addo;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x447B73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40c240(&mut r) { self.gen_bt.push(0x447B73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x447B20, 0x447B73);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x447B7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40bf60(&mut r) { self.gen_bt.push(0x447B7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x447B20, 0x447B7B);
                pc = 0x447B7B;
                continue;
            }
            0x447B7B => {
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                esi = self.m.r32(esp);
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

}
