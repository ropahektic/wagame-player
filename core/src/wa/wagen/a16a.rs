//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5a80e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a80e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A80E0, 0);
        let mut pc = 0x5A80E0u32;
        loop {
            match pc {
            0x5A80E0 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x110)) as u32) & 0x20) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5A80F9; continue; }
                pc = 0x5A80E9;
                continue;
            }
            0x5A80E9 => {
                eax = self.m.r32(esi.wrapping_add(0x60));
                eax = eax & 0x300;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x300;
                if fl_a != fl_b { pc = 0x5A8102; continue; }
                pc = 0x5A80F8;
                continue;
            }
            0x5A80F8 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5A80F9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x60)) & 0x800; fl_b = 0;
                if fl_a != 0 { pc = 0x5A8121; continue; }
                pc = 0x5A8102;
                continue;
            }
            0x5A8102 => {
                fl_a = ecx & ecx; fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x104));
                if fl_a != 0 { pc = 0x5A8115; continue; }
                pc = 0x5A810C;
                continue;
            }
            0x5A810C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x104), (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5A8115 => {
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A811B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae2f0(&mut r) { self.gen_bt.push(0x5A811B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A80E0, 0x5A811B);
                self.m.w32(esi.wrapping_add(0x104), (eax));
                pc = 0x5A8121;
                continue;
            }
            0x5A8121 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a8170 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a8170(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A8170, 0);
        let mut pc = 0x5A8170u32;
        loop {
            match pc {
            0x5A8170 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5A8333; continue; }
                pc = 0x5A8180;
                continue;
            }
            0x5A8180 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = esi; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5A8332; continue; }
                pc = 0x5A818D;
                continue;
            }
            0x5A818D => {
                eax = self.m.r32(esi.wrapping_add(0x38));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax & edi;
                fl_a = eax; fl_b = 0;
                fl_a = eax & 0x2000; fl_b = 0;
                if fl_a == 0 { pc = 0x5A81C4; continue; }
                pc = 0x5A819E;
                continue;
            }
            0x5A819E => {
                ecx = self.m.r32(esi.wrapping_add(0x28));
                fl_a = ecx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5A81BD; continue; }
                pc = 0x5A81A5;
                continue;
            }
            0x5A81A5 => {
                eax = self.m.r32(ebx.wrapping_add(0x1A4));
                fl_a = eax; fl_b = ebp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5A81B5; continue; }
                pc = 0x5A81B0;
                continue;
            }
            0x5A81B0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A81B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A81B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8170, 0x5A81B3);
                pc = 0x5A81BD;
                continue;
            }
            0x5A81B5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A81BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A81BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8170, 0x5A81BA);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A81BD;
                continue;
            }
            0x5A81BD => {
                { let v = (self.m.r32(esi.wrapping_add(8)) & 0xFFFFFFEF); self.m.w32(esi.wrapping_add(8), v); }
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x28), (ebp));
                pc = 0x5A81C4;
                continue;
            }
            0x5A81C4 => {
                ecx = self.m.r32(ebx.wrapping_add(0x1C4));
                fl_a = ecx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5A81EC; continue; }
                pc = 0x5A81CE;
                continue;
            }
            0x5A81CE => {
                eax = self.m.r32(ebx.wrapping_add(0x1A4));
                fl_a = eax; fl_b = ebp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5A81DE; continue; }
                pc = 0x5A81D9;
                continue;
            }
            0x5A81D9 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A81DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A81DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8170, 0x5A81DC);
                pc = 0x5A81E6;
                continue;
            }
            0x5A81DE => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A81E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A81E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8170, 0x5A81E3);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A81E6;
                continue;
            }
            0x5A81E6 => {
                self.m.w32(ebx.wrapping_add(0x1C4), (ebp));
                pc = 0x5A81EC;
                continue;
            }
            0x5A81EC => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                ecx = ecx & edi;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx & 0x200; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8276; continue; }
                pc = 0x5A81FD;
                continue;
            }
            0x5A81FD => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5A8228; continue; }
                pc = 0x5A8206;
                continue;
            }
            0x5A8206 => {
                eax = self.m.r32(esi.wrapping_add(0x3C));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5A8276; continue; }
                pc = 0x5A820D;
                continue;
            }
            0x5A820D => {
                edi = ecx.wrapping_add(ecx.wrapping_mul(4));
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                edx = self.m.r32(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(8));
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A821F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab260(&mut r) { self.gen_bt.push(0x5A821F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8170, 0x5A821F);
                edx = self.m.r32(esi.wrapping_add(0x3C));
                self.m.w32(edi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(8), (ebp));
                pc = 0x5A8272;
                continue;
            }
            0x5A8228 => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5A8276; continue; }
                pc = 0x5A822F;
                continue;
            }
            0x5A822F => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A824D; continue; }
                pc = 0x5A8235;
                continue;
            }
            0x5A8235 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x200; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8242);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8170(&mut r) { self.gen_bt.push(0x5A8242); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8170, 0x5A8242);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0x40));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A8235; continue; }
                pc = 0x5A824D;
                continue;
            }
            0x5A824D => {
                ecx = self.m.r32(esi.wrapping_add(0x3C));
                fl_a = ecx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5A826C; continue; }
                pc = 0x5A8254;
                continue;
            }
            0x5A8254 => {
                eax = self.m.r32(ebx.wrapping_add(0x1A4));
                fl_a = eax; fl_b = ebp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5A8264; continue; }
                pc = 0x5A825F;
                continue;
            }
            0x5A825F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8262);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A8262); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8170, 0x5A8262);
                pc = 0x5A826C;
                continue;
            }
            0x5A8264 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8269);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A8269); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8170, 0x5A8269);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A826C;
                continue;
            }
            0x5A826C => {
                self.m.w32(esi.wrapping_add(0x3C), (ebp));
                self.m.w32(esi.wrapping_add(0x40), (ebp));
                pc = 0x5A8272;
                continue;
            }
            0x5A8272 => {
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x5A8276;
                continue;
            }
            0x5A8276 => {
                eax = self.m.r32(esi.wrapping_add(0x38));
                eax = eax & edi;
                fl_a = eax; fl_b = 0;
                fl_a = eax & 0x1000; fl_b = 0;
                if fl_a == 0 { pc = 0x5A82AC; continue; }
                pc = 0x5A8282;
                continue;
            }
            0x5A8282 => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = ecx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5A82A1; continue; }
                pc = 0x5A8289;
                continue;
            }
            0x5A8289 => {
                eax = self.m.r32(ebx.wrapping_add(0x1A4));
                fl_a = eax; fl_b = ebp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5A8299; continue; }
                pc = 0x5A8294;
                continue;
            }
            0x5A8294 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8297);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A8297); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8170, 0x5A8297);
                pc = 0x5A82A1;
                continue;
            }
            0x5A8299 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A829E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A829E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8170, 0x5A829E);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A82A1;
                continue;
            }
            0x5A82A1 => {
                { let v = (self.m.r32(esi.wrapping_add(8)) & 0xFFFFFFF7); self.m.w32(esi.wrapping_add(8), v); }
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x10), (ebp));
                self.m.w16(esi.wrapping_add(0x14), ((ebp & 0xFFFF)) as u16);
                pc = 0x5A82AC;
                continue;
            }
            0x5A82AC => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                ecx = ecx & edi;
                fl_a = ecx; fl_b = 0;
                fl_a = (((ecx & 0xFF) & 0x40) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5A831F; continue; }
                pc = 0x5A82B6;
                continue;
            }
            0x5A82B6 => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x5A8318; continue; }
                pc = 0x5A82BB;
                continue;
            }
            0x5A82BB => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A82F2; continue; }
                pc = 0x5A82C2;
                continue;
            }
            0x5A82C2 => {
                edx = self.m.r32(esi.wrapping_add(0x44));
                eax = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5A82E4; continue; }
                pc = 0x5A82CC;
                continue;
            }
            0x5A82CC => {
                ecx = self.m.r32(ebx.wrapping_add(0x1A4));
                fl_a = ecx; fl_b = ebp;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5A82DC; continue; }
                pc = 0x5A82D7;
                continue;
            }
            0x5A82D7 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A82DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A82DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8170, 0x5A82DA);
                pc = 0x5A82E4;
                continue;
            }
            0x5A82DC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A82E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A82E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8170, 0x5A82E1);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A82E4;
                continue;
            }
            0x5A82E4 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                self.m.w32(eax.wrapping_add(edi.wrapping_mul(4)), (ebp));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A82C2; continue; }
                pc = 0x5A82F2;
                continue;
            }
            0x5A82F2 => {
                ecx = self.m.r32(esi.wrapping_add(0x44));
                fl_a = ecx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5A8311; continue; }
                pc = 0x5A82F9;
                continue;
            }
            0x5A82F9 => {
                eax = self.m.r32(ebx.wrapping_add(0x1A4));
                fl_a = eax; fl_b = ebp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5A8309; continue; }
                pc = 0x5A8304;
                continue;
            }
            0x5A8304 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8307);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A8307); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8170, 0x5A8307);
                pc = 0x5A8311;
                continue;
            }
            0x5A8309 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A830E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A830E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8170, 0x5A830E);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A8311;
                continue;
            }
            0x5A8311 => {
                edi = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esi.wrapping_add(0x44), (ebp));
                pc = 0x5A8318;
                continue;
            }
            0x5A8318 => {
                { let v = (self.m.r32(esi.wrapping_add(8)) & 0xFFFF7FFF); self.m.w32(esi.wrapping_add(8), v); }
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                pc = 0x5A831F;
                continue;
            }
            0x5A831F => {
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5A832C; continue; }
                pc = 0x5A8326;
                continue;
            }
            0x5A8326 => {
                edi = edi & 0xFFFFBDDF;
                fl_a = edi; fl_b = 0;
                pc = 0x5A832C;
                continue;
            }
            0x5A832C => {
                edi = !edi;
                { let v = (self.m.r32(esi.wrapping_add(0x38)) & edi); self.m.w32(esi.wrapping_add(0x38), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5A8332;
                continue;
            }
            0x5A8332 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5A8333;
                continue;
            }
            0x5A8333 => {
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

    /// WA 0x5a83b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a83b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A83B0, 0);
        let mut pc = 0x5A83B0u32;
        loop {
            match pc {
            0x5A83B0 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8499; continue; }
                pc = 0x5A83B8;
                continue;
            }
            0x5A83B8 => {
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5A8499; continue; }
                pc = 0x5A83C3;
                continue;
            }
            0x5A83C3 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x194)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A8499; continue; }
                pc = 0x5A83D0;
                continue;
            }
            0x5A83D0 => {
                eax = self.m.r32(ecx.wrapping_add(0x194));
                ecx = self.m.r32(ecx.wrapping_add(0x198));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                edx = eax.wrapping_add(eax.wrapping_mul(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(5);
                if fl_a == 0 { pc = 0x5A8489; continue; }
                pc = 0x5A83F1;
                continue;
            }
            0x5A83F1 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = 4;
                ecx = edi;
                pc = 0x5A8400;
                continue;
            }
            0x5A8400 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x5A8418; continue; }
                pc = 0x5A8406;
                continue;
            }
            0x5A8406 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x5A8400; continue; }
                pc = 0x5A8414;
                continue;
            }
            0x5A8414 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8475; continue; }
                pc = 0x5A8418;
                continue;
            }
            0x5A8418 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5A8467; continue; }
                pc = 0x5A8422;
                continue;
            }
            0x5A8422 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8475; continue; }
                pc = 0x5A842F;
                continue;
            }
            0x5A842F => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5A8467; continue; }
                pc = 0x5A8439;
                continue;
            }
            0x5A8439 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8475; continue; }
                pc = 0x5A8446;
                continue;
            }
            0x5A8446 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5A8467; continue; }
                pc = 0x5A8450;
                continue;
            }
            0x5A8450 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8475; continue; }
                pc = 0x5A845D;
                continue;
            }
            0x5A845D => {
                esi = (self.m.r8(edx) as u32);
                edx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5A8475; continue; }
                pc = 0x5A8467;
                continue;
            }
            0x5A8467 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x5A8477; continue; }
                pc = 0x5A8470;
                continue;
            }
            0x5A8470 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5A8477;
                continue;
            }
            0x5A8475 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5A8477;
                continue;
            }
            0x5A8477 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8490; continue; }
                pc = 0x5A847B;
                continue;
            }
            0x5A847B => {
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                fl_a = edi; fl_b = 5;
                edi = edi.wrapping_sub(5);
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5A83F1; continue; }
                pc = 0x5A8489;
                continue;
            }
            0x5A8489 => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5A8490 => {
                eax = (self.m.r8(edi.wrapping_add(4)) as u32);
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
            0x5A8499 => {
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

    /// WA 0x5a84a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a84a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A84A0, 0);
        let mut pc = 0x5A84A0u32;
        loop {
            match pc {
            0x5A84A0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                esi = ecx;
                if fl_a != 0 { pc = 0x5A84BD; continue; }
                pc = 0x5A84B6;
                continue;
            }
            0x5A84B6 => {
                edx = 0x6788DC;
                pc = 0x5A84CA;
                continue;
            }
            0x5A84BD => {
                fl_a = edi; fl_b = 0x7FFFFFFF;
                if fl_a <= fl_b { pc = 0x5A84D4; continue; }
                pc = 0x5A84C5;
                continue;
            }
            0x5A84C5 => {
                edx = 0x6788F8;
                pc = 0x5A84CA;
                continue;
            }
            0x5A84CA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A84CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A84CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A84A0, 0x5A84CF);
                eax = 1;
                pc = 0x5A84D4;
                continue;
            }
            0x5A84D4 => {
                ecx = edi.wrapping_add(7);
                ecx = ecx & 0xFFFFFFF8;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x1FFFFFF8;
                if fl_a <= fl_b { pc = 0x5A84F1; continue; }
                pc = 0x5A84E2;
                continue;
            }
            0x5A84E2 => {
                edx = 0x678914;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A84EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A84EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A84A0, 0x5A84EC);
                eax = 1;
                pc = 0x5A84F1;
                continue;
            }
            0x5A84F1 => {
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0x1B0));
                if fl_a > fl_b { pc = 0x5A8501; continue; }
                pc = 0x5A84F9;
                continue;
            }
            0x5A84F9 => {
                fl_a = edi; fl_b = 0xF4240;
                if fl_a <= fl_b { pc = 0x5A8510; continue; }
                pc = 0x5A8501;
                continue;
            }
            0x5A8501 => {
                edx = 0x678944;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A850B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A850B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A84A0, 0x5A850B);
                eax = 1;
                pc = 0x5A8510;
                continue;
            }
            0x5A8510 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5A851B; continue; }
                pc = 0x5A8514;
                continue;
            }
            0x5A8514 => {
                edx = 0x67896C;
                pc = 0x5A8528;
                continue;
            }
            0x5A851B => {
                fl_a = ebx; fl_b = 0x7FFFFFFF;
                if fl_a <= fl_b { pc = 0x5A8532; continue; }
                pc = 0x5A8523;
                continue;
            }
            0x5A8523 => {
                edx = 0x67898C;
                pc = 0x5A8528;
                continue;
            }
            0x5A8528 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A852D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A852D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A84A0, 0x5A852D);
                eax = 1;
                pc = 0x5A8532;
                continue;
            }
            0x5A8532 => {
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x1B4));
                if fl_a > fl_b { pc = 0x5A8542; continue; }
                pc = 0x5A853A;
                continue;
            }
            0x5A853A => {
                fl_a = ebx; fl_b = 0xF4240;
                if fl_a <= fl_b { pc = 0x5A8551; continue; }
                pc = 0x5A8542;
                continue;
            }
            0x5A8542 => {
                edx = 0x6789AC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A854C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A854C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A84A0, 0x5A854C);
                eax = 1;
                pc = 0x5A8551;
                continue;
            }
            0x5A8551 => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = edi; fl_b = 1;
                if fl_a == fl_b { pc = 0x5A857D; continue; }
                pc = 0x5A855A;
                continue;
            }
            0x5A855A => {
                fl_a = edi; fl_b = 2;
                if fl_a == fl_b { pc = 0x5A857D; continue; }
                pc = 0x5A855F;
                continue;
            }
            0x5A855F => {
                fl_a = edi; fl_b = 4;
                if fl_a == fl_b { pc = 0x5A857D; continue; }
                pc = 0x5A8564;
                continue;
            }
            0x5A8564 => {
                fl_a = edi; fl_b = 8;
                if fl_a == fl_b { pc = 0x5A857D; continue; }
                pc = 0x5A8569;
                continue;
            }
            0x5A8569 => {
                fl_a = edi; fl_b = 0x10;
                if fl_a == fl_b { pc = 0x5A857D; continue; }
                pc = 0x5A856E;
                continue;
            }
            0x5A856E => {
                edx = 0x6789D4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8578);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A8578); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A84A0, 0x5A8578);
                eax = 1;
                pc = 0x5A857D;
                continue;
            }
            0x5A857D => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5A8590; continue; }
                pc = 0x5A8581;
                continue;
            }
            0x5A8581 => {
                fl_a = ebp; fl_b = 1;
                if fl_a == fl_b { pc = 0x5A8590; continue; }
                pc = 0x5A8586;
                continue;
            }
            0x5A8586 => {
                fl_a = ebp; fl_b = 5;
                if fl_a == fl_b { pc = 0x5A8590; continue; }
                pc = 0x5A858B;
                continue;
            }
            0x5A858B => {
                fl_a = ebp; fl_b = 6;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A859F; continue; }
                pc = 0x5A8590;
                continue;
            }
            0x5A8590 => {
                edx = 0x6789F0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A859A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A859A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A84A0, 0x5A859A);
                eax = 1;
                pc = 0x5A859F;
                continue;
            }
            0x5A859F => {
                fl_a = ebp; fl_b = 3;
                if fl_a != fl_b { pc = 0x5A85AB; continue; }
                pc = 0x5A85A4;
                continue;
            }
            0x5A85A4 => {
                fl_a = edi; fl_b = 8;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5A85BF; continue; }
                pc = 0x5A85A9;
                continue;
            }
            0x5A85A9 => {
                pc = 0x5A85CE;
                continue;
            }
            0x5A85AB => {
                fl_a = ebp; fl_b = 2;
                if fl_a == fl_b { pc = 0x5A85BA; continue; }
                pc = 0x5A85B0;
                continue;
            }
            0x5A85B0 => {
                fl_a = ebp; fl_b = 4;
                if fl_a == fl_b { pc = 0x5A85BA; continue; }
                pc = 0x5A85B5;
                continue;
            }
            0x5A85B5 => {
                fl_a = ebp; fl_b = 6;
                if fl_a != fl_b { pc = 0x5A85CE; continue; }
                pc = 0x5A85BA;
                continue;
            }
            0x5A85BA => {
                fl_a = edi; fl_b = 8;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5A85CE; continue; }
                pc = 0x5A85BF;
                continue;
            }
            0x5A85BF => {
                edx = 0x678A0C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A85C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A85C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A84A0, 0x5A85C9);
                eax = 1;
                pc = 0x5A85CE;
                continue;
            }
            0x5A85CE => {
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A85E4; continue; }
                pc = 0x5A85D5;
                continue;
            }
            0x5A85D5 => {
                edx = 0x678A40;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A85DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A85DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A84A0, 0x5A85DF);
                eax = 1;
                pc = 0x5A85E4;
                continue;
            }
            0x5A85E4 => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5A85FA; continue; }
                pc = 0x5A85EB;
                continue;
            }
            0x5A85EB => {
                edx = 0x678A64;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A85F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A85F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A84A0, 0x5A85F5);
                eax = 1;
                pc = 0x5A85FA;
                continue;
            }
            0x5A85FA => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5A860D; continue; }
                pc = 0x5A8601;
                continue;
            }
            0x5A8601 => {
                edx = 0x678A88;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A860B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A860B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A84A0, 0x5A860B);
                pc = 0x5A8612;
                continue;
            }
            0x5A860D => {
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x5A8638; continue; }
                pc = 0x5A8612;
                continue;
            }
            0x5A8612 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8624; continue; }
                pc = 0x5A8619;
                continue;
            }
            0x5A8619 => {
                { let v = 0x678AA8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8621);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A8621); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A84A0, 0x5A8621);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5A8624;
                continue;
            }
            0x5A8624 => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8633; continue; }
                pc = 0x5A862B;
                continue;
            }
            0x5A862B => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8630);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A8630); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A84A0, 0x5A8630);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5A8633;
                continue;
            }
            0x5A8633 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8638);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5A8638); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A84A0, 0x5A8638);
                pc = 0x5A8638;
                continue;
            }
            0x5A8638 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5a8640 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a8640(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A8640, 0);
        let mut pc = 0x5A8640u32;
        loop {
            match pc {
            0x5A8640 => {
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0;
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0x1C)) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x18)) as u32)) & 0xFF);
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x14)) as u32)) & 0xFF);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                if fl_a == fl_b { pc = 0x5A86E8; continue; }
                pc = 0x5A865C;
                continue;
            }
            0x5A865C => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5A86E8; continue; }
                pc = 0x5A8664;
                continue;
            }
            0x5A8664 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = (ebx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x14)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(0x1B), ((eax & 0xFF)) as u8);
                eax = (eax & 0xFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esi.wrapping_add(0x1A), ((edx & 0xFF)) as u8);
                edx = (edx & 0xFF);
                eax = (ecx & 0xFF);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (self.m.r8(esp.wrapping_add(0x1C)) as u32);
                self.m.w8(esi.wrapping_add(0x18), ((ebx & 0xFF)) as u8);
                ebx = (ebx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x20)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(0x1C), ((ecx & 0xFF)) as u8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (ebx & 0xFF);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                self.m.w32(esi, (ebp));
                self.m.w32(esi.wrapping_add(4), (edi));
                self.m.w8(esi.wrapping_add(0x19), ((ebx & 0xFF)) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A86A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a84a0(&mut r) { self.gen_bt.push(0x5A86A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8640, 0x5A86A3);
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0x19)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                ecx = (ecx & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5A86B7; continue; }
                pc = 0x5A86AD;
                continue;
            }
            0x5A86AD => {
                fl_a = (((eax & 0xFF) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5A86B7; continue; }
                pc = 0x5A86B1;
                continue;
            }
            0x5A86B1 => {
                self.m.w8(esi.wrapping_add(0x1D), (3) as u8);
                pc = 0x5A86BA;
                continue;
            }
            0x5A86B7 => {
                self.m.w8(esi.wrapping_add(0x1D), ((ecx & 0xFF)) as u8);
                pc = 0x5A86BA;
                continue;
            }
            0x5A86BA => {
                fl_a = (((eax & 0xFF) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5A86C1; continue; }
                pc = 0x5A86BE;
                continue;
            }
            0x5A86BE => {
                let addo = (((ecx & 0xFF)) & 0xFF);
                { let v = ((self.m.r8(esi.wrapping_add(0x1D)) as u32).wrapping_add((ecx & 0xFF))) as u8; self.m.w8(esi.wrapping_add(0x1D), v); }
                fl_a = (((self.m.r8(esi.wrapping_add(0x1D)) as u32)) & 0xFF); fl_b = addo;
                pc = 0x5A86C1;
                continue;
            }
            0x5A86C1 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0x18)) as u32)) & 0xFF);
                { let p = (eax as i32 as i64) * ((self.m.r8(esi.wrapping_add(0x1D)) as u32) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                self.m.w8(esi.wrapping_add(0x1E), ((eax & 0xFF)) as u8);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                eax = (eax & 0xFF);
                if fl_a < fl_b { pc = 0x5A86DC; continue; }
                pc = 0x5A86D1;
                continue;
            }
            0x5A86D1 => {
                fl_c = (eax >> (3 - 1)) & 1;
                eax = (eax >> (3 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(ebp);
                self.m.w32(esi.wrapping_add(0xC), (eax));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5A86DC => {
                eax = eax.wrapping_mul(ebp);
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                fl_c = (eax >> (3 - 1)) & 1;
                eax = (eax >> (3 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x5A86E8;
                continue;
            }
            0x5A86E8 => {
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

    /// WA 0x5a86f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a86f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A86F0, 0);
        let mut pc = 0x5A86F0u32;
        loop {
            match pc {
            0x5A86F0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8796; continue; }
                pc = 0x5A8700;
                continue;
            }
            0x5A8700 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8796; continue; }
                pc = 0x5A8708;
                continue;
            }
            0x5A8708 => {
                edx = (edx & !0xFF) | (((self.m.r8(edi.wrapping_add(0x19)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a != fl_b { pc = 0x5A871C; continue; }
                pc = 0x5A8710;
                continue;
            }
            0x5A8710 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edi.wrapping_add(0x18)) as u32)) & 0xFF);
                eax = 1;
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                pc = 0x5A8721;
                continue;
            }
            0x5A871C => {
                eax = 0x100;
                pc = 0x5A8721;
                continue;
            }
            0x5A8721 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5A8729; continue; }
                pc = 0x5A8725;
                continue;
            }
            0x5A8725 => {
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A8738; continue; }
                pc = 0x5A8729;
                continue;
            }
            0x5A8729 => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a != fl_b { pc = 0x5A878C; continue; }
                pc = 0x5A872E;
                continue;
            }
            0x5A872E => {
                ecx = 0x678ABC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8738);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9440(&mut r) { self.gen_bt.push(0x5A8738); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A86F0, 0x5A8738);
                pc = 0x5A8738;
                continue;
            }
            0x5A8738 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8746);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8170(&mut r) { self.gen_bt.push(0x5A8746); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A86F0, 0x5A8746);
                { let v = 0x300; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8752);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab1b0(&mut r) { self.gen_bt.push(0x5A8752); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A86F0, 0x5A8752);
                edx = self.m.r32(esp.wrapping_add(0x20));
                ecx = ebx.wrapping_add(ebx.wrapping_mul(2));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x108), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8767);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5A8767); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A86F0, 0x5A8767);
                eax = self.m.r32(esi.wrapping_add(0x108));
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x10), (eax));
                self.m.w16(esi.wrapping_add(0x10C), ((ebx & 0xFFFF)) as u16);
                { let v = (self.m.r32(edi.wrapping_add(0x38)) | 0x1000); self.m.w32(edi.wrapping_add(0x38), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x38)); fl_b = 0;
                { let v = (self.m.r32(edi.wrapping_add(8)) | 8); self.m.w32(edi.wrapping_add(8), v); }
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w16(edi.wrapping_add(0x14), ((ebx & 0xFFFF)) as u16);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5A878C => {
                edx = 0x678ABC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8796);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A8796); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A86F0, 0x5A8796);
                pc = 0x5A8796;
                continue;
            }
            0x5A8796 => {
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

    /// WA 0x5a88a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a88a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A88A0, 0);
        let mut pc = 0x5A88A0u32;
        loop {
            match pc {
            0x5A88A0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5A89BD; continue; }
                pc = 0x5A88B8;
                continue;
            }
            0x5A88B8 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5A89BD; continue; }
                pc = 0x5A88C0;
                continue;
            }
            0x5A88C0 => {
                eax = self.m.r32(ebp.wrapping_add(0x40));
                ecx = self.m.r32(esi.wrapping_add(0x60));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                ecx = ecx | 0x100000;
                fl_a = ecx; fl_b = 0;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x60), (ecx));
                ecx = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A88E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab210(&mut r) { self.gen_bt.push(0x5A88E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A88A0, 0x5A88E7);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                eax = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x14), (edi));
                self.m.w32(esi.wrapping_add(0x60), (eax));
                if fl_a != 0 { pc = 0x5A890A; continue; }
                pc = 0x5A88F8;
                continue;
            }
            0x5A88F8 => {
                edx = 0x678B2C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8902);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A8902); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A88A0, 0x5A8902);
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5A890A => {
                eax = self.m.r32(ebp.wrapping_add(0x40));
                edx = self.m.r32(ebp.wrapping_add(0x3C));
                ecx = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A891F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5A891F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A88A0, 0x5A891F);
                edx = self.m.r32(ebp.wrapping_add(0x3C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A892C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab260(&mut r) { self.gen_bt.push(0x5A892C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A88A0, 0x5A892C);
                eax = self.m.r32(ebp.wrapping_add(0x40));
                self.m.w32(ebp.wrapping_add(0x3C), (0));
                ecx = self.m.r32(ebx);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                edi = edi.wrapping_add(eax.wrapping_mul(4));
                self.m.w32(edi, (ecx));
                self.m.w8(edi.wrapping_add(4), (0) as u8);
                eax = self.m.r32(ebx.wrapping_add(0xC));
                self.m.w32(edi.wrapping_add(0xC), (eax));
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(0x5C)) as u32)) & 0xFF);
                self.m.w8(edi.wrapping_add(0x10), ((ecx & 0xFF)) as u8);
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5A895F; continue; }
                pc = 0x5A8956;
                continue;
            }
            0x5A8956 => {
                self.m.w32(edi.wrapping_add(8), (0));
                pc = 0x5A89AA;
                continue;
            }
            0x5A895F => {
                eax = self.m.r32(esi.wrapping_add(0x60));
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = eax | 0x100000;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x60), (eax));
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8978);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab210(&mut r) { self.gen_bt.push(0x5A8978); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A88A0, 0x5A8978);
                fl_a = eax & eax; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esi.wrapping_add(0x60), (edx));
                self.m.w32(edi.wrapping_add(8), (eax));
                if fl_a != 0 { pc = 0x5A8999; continue; }
                pc = 0x5A8986;
                continue;
            }
            0x5A8986 => {
                edx = 0x678B2C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8990);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A8990); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A88A0, 0x5A8990);
                self.m.w32(edi.wrapping_add(0xC), (0));
                pc = 0x5A89AA;
                continue;
            }
            0x5A8999 => {
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                edx = self.m.r32(ebx.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A89A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5A89A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A88A0, 0x5A89A7);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5A89AA;
                continue;
            }
            0x5A89AA => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 1;
                { let v = (self.m.r32(ebp.wrapping_add(0x40)).wrapping_add(1)); self.m.w32(ebp.wrapping_add(0x40), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x40)); fl_b = addo;
                { let v = (self.m.r32(ebp.wrapping_add(0x38)) | 0x200); self.m.w32(ebp.wrapping_add(0x38), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x38)); fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x3C), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5A89BD;
                continue;
            }
            0x5A89BD => {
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

    /// WA 0x5a89d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a89d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A89D0, 0);
        let mut pc = 0x5A89D0u32;
        loop {
            match pc {
            0x5A89D0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8A9F; continue; }
                pc = 0x5A89E0;
                continue;
            }
            0x5A89E0 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8A9F; continue; }
                pc = 0x5A89E8;
                continue;
            }
            0x5A89E8 => {
                fl_a = self.m.r32(esi.wrapping_add(0x5C)) & 0x400; fl_b = 0;
                if fl_a != 0 { pc = 0x5A8A9F; continue; }
                pc = 0x5A89F5;
                continue;
            }
            0x5A89F5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A89FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab400(&mut r) { self.gen_bt.push(0x5A89FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A89D0, 0x5A89FA);
                eax = (self.m.r8(ebp.wrapping_add(0x1B)) as u32);
                ecx = (self.m.r8(ebp.wrapping_add(0x1A)) as u32);
                edx = (self.m.r8(ebp.wrapping_add(0x19)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r8(ebp.wrapping_add(0x18)) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8A1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab660(&mut r) { self.gen_bt.push(0x5A8A1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A89D0, 0x5A8A1D);
                eax = self.m.r32(ebp.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8A98; continue; }
                pc = 0x5A8A24;
                continue;
            }
            0x5A8A24 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x3C));
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                ecx = edi.wrapping_add(eax.wrapping_mul(4));
                fl_a = edi; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x5A8A97; continue; }
                pc = 0x5A8A32;
                continue;
            }
            0x5A8A32 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8A3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a83b0(&mut r) { self.gen_bt.push(0x5A8A3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A89D0, 0x5A8A3A);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x5A8A84; continue; }
                pc = 0x5A8A42;
                continue;
            }
            0x5A8A42 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edi.wrapping_add(0x10)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5A8A84; continue; }
                pc = 0x5A8A49;
                continue;
            }
            0x5A8A49 => {
                fl_a = (((ecx & 0xFF) & 6) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5A8A84; continue; }
                pc = 0x5A8A4E;
                continue;
            }
            0x5A8A4E => {
                fl_a = (((self.m.r8(edi.wrapping_add(3)) as u32) & 0x20) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5A8A62; continue; }
                pc = 0x5A8A54;
                continue;
            }
            0x5A8A54 => {
                fl_a = eax; fl_b = 3;
                if fl_a == fl_b { pc = 0x5A8A62; continue; }
                pc = 0x5A8A59;
                continue;
            }
            0x5A8A59 => {
                fl_a = self.m.r32(esi.wrapping_add(0x60)) & 0x10000; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8A84; continue; }
                pc = 0x5A8A62;
                continue;
            }
            0x5A8A62 => {
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5A8A72; continue; }
                pc = 0x5A8A68;
                continue;
            }
            0x5A8A68 => {
                edx = 0x678B5C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8A72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A8A72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A89D0, 0x5A8A72);
                pc = 0x5A8A72;
                continue;
            }
            0x5A8A72 => {
                edx = self.m.r32(edi.wrapping_add(0xC));
                eax = self.m.r32(edi.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8A81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab4a0(&mut r) { self.gen_bt.push(0x5A8A81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A89D0, 0x5A8A81);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5A8A84;
                continue;
            }
            0x5A8A84 => {
                eax = self.m.r32(ebp.wrapping_add(0x40));
                edx = self.m.r32(ebp.wrapping_add(0x3C));
                ecx = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = 0x14;
                edi = edi.wrapping_add(0x14);
                fl_a = edi; fl_b = addo;
                eax = edx.wrapping_add(ecx.wrapping_mul(4));
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x5A8A32; continue; }
                pc = 0x5A8A97;
                continue;
            }
            0x5A8A97 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5A8A98;
                continue;
            }
            0x5A8A98 => {
                { let v = (self.m.r32(esi.wrapping_add(0x5C)) | 0x400); self.m.w32(esi.wrapping_add(0x5C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x5C)); fl_b = 0;
                pc = 0x5A8A9F;
                continue;
            }
            0x5A8A9F => {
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

    /// WA 0x5a8ab0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a8ab0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A8AB0, 0);
        let mut pc = 0x5A8AB0u32;
        loop {
            match pc {
            0x5A8AB0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8B8B; continue; }
                pc = 0x5A8AC0;
                continue;
            }
            0x5A8AC0 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8B8B; continue; }
                pc = 0x5A8AC8;
                continue;
            }
            0x5A8AC8 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8ACE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a89d0(&mut r) { self.gen_bt.push(0x5A8ACE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8AB0, 0x5A8ACE);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_add(8)) as u32) & 8) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5A8AE9; continue; }
                pc = 0x5A8AD7;
                continue;
            }
            0x5A8AD7 => {
                eax = (self.m.r16(ebp.wrapping_add(0x14)) as u32);
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8AE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5abaa0(&mut r) { self.gen_bt.push(0x5A8AE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8AB0, 0x5A8AE7);
                pc = 0x5A8AF9;
                continue;
            }
            0x5A8AE9 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x19)) as u32)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a != fl_b { pc = 0x5A8AF9; continue; }
                pc = 0x5A8AEF;
                continue;
            }
            0x5A8AEF => {
                ecx = 0x678B80;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8AF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9440(&mut r) { self.gen_bt.push(0x5A8AF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8AB0, 0x5A8AF9);
                pc = 0x5A8AF9;
                continue;
            }
            0x5A8AF9 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(8)) as u32) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5A8B15; continue; }
                pc = 0x5A8AFF;
                continue;
            }
            0x5A8AFF => {
                eax = (self.m.r8(ebp.wrapping_add(0x19)) as u32);
                ecx = (self.m.r16(ebp.wrapping_add(0x16)) as u32);
                edx = ebp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8B15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5abd50(&mut r) { self.gen_bt.push(0x5A8B15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8AB0, 0x5A8B15);
                pc = 0x5A8B15;
                continue;
            }
            0x5A8B15 => {
                eax = self.m.r32(ebp.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8B8B; continue; }
                pc = 0x5A8B1C;
                continue;
            }
            0x5A8B1C => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x3C));
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                ecx = edi.wrapping_add(eax.wrapping_mul(4));
                fl_a = edi; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x5A8B8A; continue; }
                pc = 0x5A8B2A;
                continue;
            }
            0x5A8B2A => {
                pc = 0x5A8B30;
                continue;
            }
            0x5A8B30 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8B38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a83b0(&mut r) { self.gen_bt.push(0x5A8B38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8AB0, 0x5A8B38);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x5A8B77; continue; }
                pc = 0x5A8B40;
                continue;
            }
            0x5A8B40 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edi.wrapping_add(0x10)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5A8B77; continue; }
                pc = 0x5A8B47;
                continue;
            }
            0x5A8B47 => {
                fl_a = (((ecx & 0xFF) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5A8B77; continue; }
                pc = 0x5A8B4C;
                continue;
            }
            0x5A8B4C => {
                fl_a = (((ecx & 0xFF) & 0xC) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5A8B77; continue; }
                pc = 0x5A8B51;
                continue;
            }
            0x5A8B51 => {
                fl_a = (((self.m.r8(edi.wrapping_add(3)) as u32) & 0x20) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5A8B65; continue; }
                pc = 0x5A8B57;
                continue;
            }
            0x5A8B57 => {
                fl_a = eax; fl_b = 3;
                if fl_a == fl_b { pc = 0x5A8B65; continue; }
                pc = 0x5A8B5C;
                continue;
            }
            0x5A8B5C => {
                fl_a = self.m.r32(esi.wrapping_add(0x60)) & 0x10000; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8B77; continue; }
                pc = 0x5A8B65;
                continue;
            }
            0x5A8B65 => {
                edx = self.m.r32(edi.wrapping_add(0xC));
                eax = self.m.r32(edi.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8B74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab4a0(&mut r) { self.gen_bt.push(0x5A8B74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8AB0, 0x5A8B74);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5A8B77;
                continue;
            }
            0x5A8B77 => {
                eax = self.m.r32(ebp.wrapping_add(0x40));
                edx = self.m.r32(ebp.wrapping_add(0x3C));
                ecx = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = 0x14;
                edi = edi.wrapping_add(0x14);
                fl_a = edi; fl_b = addo;
                eax = edx.wrapping_add(ecx.wrapping_mul(4));
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x5A8B30; continue; }
                pc = 0x5A8B8A;
                continue;
            }
            0x5A8B8A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5A8B8B;
                continue;
            }
            0x5A8B8B => {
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

    /// WA 0x5a8b90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a8b90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A8B90, 0);
        let mut pc = 0x5A8B90u32;
        loop {
            match pc {
            0x5A8B90 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8C6F; continue; }
                pc = 0x5A8BA3;
                continue;
            }
            0x5A8BA3 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x5C)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5A8BCF; continue; }
                pc = 0x5A8BA9;
                continue;
            }
            0x5A8BA9 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8BBB; continue; }
                pc = 0x5A8BB0;
                continue;
            }
            0x5A8BB0 => {
                { let v = 0x678BAC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8BB8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A8BB8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8B90, 0x5A8BB8);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5A8BBB;
                continue;
            }
            0x5A8BBB => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8BCA; continue; }
                pc = 0x5A8BC2;
                continue;
            }
            0x5A8BC2 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8BC7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A8BC7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8B90, 0x5A8BC7);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5A8BCA;
                continue;
            }
            0x5A8BCA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8BCF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5A8BCF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8B90, 0x5A8BCF);
                pc = 0x5A8BCF;
                continue;
            }
            0x5A8BCF => {
                fl_a = ebp & ebp; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5A8C3D; continue; }
                pc = 0x5A8BD4;
                continue;
            }
            0x5A8BD4 => {
                eax = self.m.r32(ebp.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8C3D; continue; }
                pc = 0x5A8BDB;
                continue;
            }
            0x5A8BDB => {
                edi = self.m.r32(ebp.wrapping_add(0x3C));
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                ecx = edi.wrapping_add(eax.wrapping_mul(4));
                fl_a = edi; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x5A8C3D; continue; }
                pc = 0x5A8BE8;
                continue;
            }
            0x5A8BE8 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8BF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a83b0(&mut r) { self.gen_bt.push(0x5A8BF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8B90, 0x5A8BF0);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x5A8C2A; continue; }
                pc = 0x5A8BF8;
                continue;
            }
            0x5A8BF8 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edi.wrapping_add(0x10)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5A8C2A; continue; }
                pc = 0x5A8BFF;
                continue;
            }
            0x5A8BFF => {
                fl_a = (((ecx & 0xFF) & 8) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5A8C2A; continue; }
                pc = 0x5A8C04;
                continue;
            }
            0x5A8C04 => {
                fl_a = (((self.m.r8(edi.wrapping_add(3)) as u32) & 0x20) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5A8C18; continue; }
                pc = 0x5A8C0A;
                continue;
            }
            0x5A8C0A => {
                fl_a = eax; fl_b = 3;
                if fl_a == fl_b { pc = 0x5A8C18; continue; }
                pc = 0x5A8C0F;
                continue;
            }
            0x5A8C0F => {
                fl_a = self.m.r32(esi.wrapping_add(0x60)) & 0x10000; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8C2A; continue; }
                pc = 0x5A8C18;
                continue;
            }
            0x5A8C18 => {
                edx = self.m.r32(edi.wrapping_add(0xC));
                eax = self.m.r32(edi.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8C27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab4a0(&mut r) { self.gen_bt.push(0x5A8C27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8B90, 0x5A8C27);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5A8C2A;
                continue;
            }
            0x5A8C2A => {
                eax = self.m.r32(ebp.wrapping_add(0x40));
                edx = self.m.r32(ebp.wrapping_add(0x3C));
                ecx = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = 0x14;
                edi = edi.wrapping_add(0x14);
                fl_a = edi; fl_b = addo;
                eax = edx.wrapping_add(ecx.wrapping_mul(4));
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x5A8BE8; continue; }
                pc = 0x5A8C3D;
                continue;
            }
            0x5A8C3D => {
                { let v = (self.m.r32(esi.wrapping_add(0x5C)) | 8); self.m.w32(esi.wrapping_add(0x5C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x5C)); fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = esp.wrapping_add(0xC);
                self.m.w8(esp.wrapping_add(0xC), (0x49) as u8);
                self.m.w8(esp.wrapping_add(0xD), (0x45) as u8);
                self.m.w8(esp.wrapping_add(0xE), (0x4E) as u8);
                self.m.w8(esp.wrapping_add(0xF), (0x44) as u8);
                self.m.w8(esp.wrapping_add(0x10), (0) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8C65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab500(&mut r) { self.gen_bt.push(0x5A8C65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8B90, 0x5A8C65);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8C6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab5e0(&mut r) { self.gen_bt.push(0x5A8C6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8B90, 0x5A8C6A);
                { let v = (self.m.r32(esi.wrapping_add(0x5C)) | 0x10); self.m.w32(esi.wrapping_add(0x5C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x5C)); fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5A8C6F;
                continue;
            }
            0x5A8C6F => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x5a8c80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a8c80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A8C80, 0);
        let mut pc = 0x5A8C80u32;
        loop {
            match pc {
            0x5A8C80 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x84;
                esp = esp.wrapping_sub(0x84);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x14), (ebx));
                self.m.w32(ebp.wrapping_sub(0x20), (ebx));
                self.m.w32(ebp.wrapping_sub(0x10), (ebx));
                self.m.w32(ebp.wrapping_sub(0x2C), (ebx));
                self.m.w32(ebp.wrapping_sub(0x28), (ebx));
                self.m.w32(ebp.wrapping_sub(0x24), (ebx));
                self.m.w32(ebp.wrapping_sub(0xC), (0x655D24));
                self.m.w32(ebp.wrapping_sub(8), (ebx));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = ebx.wrapping_add(1);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8CB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab100(&mut r) { self.gen_bt.push(0x5A8CB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8C80, 0x5A8CB5);
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = self.m.r32(ebp.wrapping_sub(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8E97; continue; }
                pc = 0x5A8CC3;
                continue;
            }
            0x5A8CC3 => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edx = self.m.r32(ebp.wrapping_sub(4));
                eax = 0xF4240;
                self.m.w32(ecx.wrapping_add(0x1B0), (eax));
                self.m.w32(edx.wrapping_add(0x1B4), (eax));
                eax = self.m.r32(ebp.wrapping_sub(4));
                fl_a = eax; fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(0x18), (eax));
                if fl_a == fl_b { pc = 0x5A8CED; continue; }
                pc = 0x5A8CE4;
                continue;
            }
            0x5A8CE4 => {
                self.m.w32(eax.wrapping_add(0x40), (0x5D687C));
                pc = 0x5A8CEF;
                continue;
            }
            0x5A8CED => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5A8CEF;
                continue;
            }
            0x5A8CEF => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8CF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_6062cc(&mut r) { self.gen_bt.push(0x5A8CF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8C80, 0x5A8CF9);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8D05; continue; }
                pc = 0x5A8D00;
                continue;
            }
            0x5A8D00 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8D05);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5A8D05); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8C80, 0x5A8D05);
                pc = 0x5A8D05;
                continue;
            }
            0x5A8D05 => {
                eax = self.m.r32(ebp.wrapping_sub(4));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5A8D27; continue; }
                pc = 0x5A8D0C;
                continue;
            }
            0x5A8D0C => {
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                edx = self.m.r32(ebp.wrapping_sub(0x20));
                self.m.w32(eax.wrapping_add(0x19C), (ecx));
                ecx = self.m.r32(ebp.wrapping_sub(0x14));
                self.m.w32(eax.wrapping_add(0x1A0), (edx));
                self.m.w32(eax.wrapping_add(0x1A4), (ecx));
                pc = 0x5A8D27;
                continue;
            }
            0x5A8D27 => {
                eax = self.m.r32(ebp.wrapping_sub(4));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5A8D40; continue; }
                pc = 0x5A8D2E;
                continue;
            }
            0x5A8D2E => {
                edx = self.m.r32(ebp.wrapping_sub(0x24));
                ecx = self.m.r32(ebp.wrapping_sub(0x28));
                self.m.w32(eax.wrapping_add(0x4C), (edx));
                edx = self.m.r32(ebp.wrapping_sub(0x2C));
                self.m.w32(eax.wrapping_add(0x44), (ecx));
                self.m.w32(eax.wrapping_add(0x48), (edx));
                pc = 0x5A8D40;
                continue;
            }
            0x5A8D40 => {
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                fl_a = ecx; fl_b = ebx;
                edi = 0x20000;
                if fl_a == fl_b { pc = 0x5A8D81; continue; }
                pc = 0x5A8D4C;
                continue;
            }
            0x5A8D4C => {
                edx = 0x655D24;
                esi = 0;
                fl_a = 0; fl_b = 0;
                eax = ecx.wrapping_sub(1);
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                pc = 0x5A8D58;
                continue;
            }
            0x5A8D58 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(1)) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF);
                if fl_a == fl_b { pc = 0x5A8D69; continue; }
                pc = 0x5A8D63;
                continue;
            }
            0x5A8D63 => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                { let v = (self.m.r32(ecx.wrapping_add(0x60)) | edi); self.m.w32(ecx.wrapping_add(0x60), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x60)); fl_b = 0;
                pc = 0x5A8D69;
                continue;
            }
            0x5A8D69 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0x2E) & 0xFF);
                if fl_a != fl_b { pc = 0x5A8D73; continue; }
                pc = 0x5A8D70;
                continue;
            }
            0x5A8D70 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x5A8D73;
                continue;
            }
            0x5A8D73 => {
                fl_a = esi; fl_b = 2;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5A8D81; continue; }
                pc = 0x5A8D78;
                continue;
            }
            0x5A8D78 => {
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5A8D81; continue; }
                pc = 0x5A8D7C;
                continue;
            }
            0x5A8D7C => {
                fl_a = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5A8D58; continue; }
                pc = 0x5A8D81;
                continue;
            }
            0x5A8D81 => {
                edx = self.m.r32(ebp.wrapping_sub(4));
                fl_a = self.m.r32(edx.wrapping_add(0x60)) & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8DF5; continue; }
                pc = 0x5A8D89;
                continue;
            }
            0x5A8D89 => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5A8DBE; continue; }
                pc = 0x5A8D90;
                continue;
            }
            0x5A8D90 => {
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0x31) & 0xFF);
                if fl_a != fl_b { pc = 0x5A8D9B; continue; }
                pc = 0x5A8D95;
                continue;
            }
            0x5A8D95 => {
                fl_a = (((self.m.r8(eax.wrapping_add(2)) as u32)) & 0xFF); fl_b = ((0x34) & 0xFF);
                if fl_a == fl_b { pc = 0x5A8DF5; continue; }
                pc = 0x5A8D9B;
                continue;
            }
            0x5A8D9B => {
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5A8DBE; continue; }
                pc = 0x5A8D9F;
                continue;
            }
            0x5A8D9F => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x67871C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x80);
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8DB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d85a2(&mut r) { self.gen_bt.push(0x5A8DB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8C80, 0x5A8DB0);
                esi = self.m.r32(ebp.wrapping_sub(4));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                edx = ebp.wrapping_sub(0x80);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8DBE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A8DBE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8C80, 0x5A8DBE);
                pc = 0x5A8DBE;
                continue;
            }
            0x5A8DBE => {
                { let v = 0x655D24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x678754; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x80);
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8DD3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d85a2(&mut r) { self.gen_bt.push(0x5A8DD3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8C80, 0x5A8DD3);
                esi = self.m.r32(ebp.wrapping_sub(4));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                edx = ebp.wrapping_sub(0x80);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8DE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A8DE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8C80, 0x5A8DE1);
                esi = self.m.r32(ebp.wrapping_sub(4));
                edx = 0x67878C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8DEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5A8DEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8C80, 0x5A8DEE);
                self.m.w32(ebp.wrapping_sub(8), (1));
                pc = 0x5A8DF5;
                continue;
            }
            0x5A8DF5 => {
                edx = self.m.r32(ebp.wrapping_sub(4));
                eax = self.m.r32(ebp.wrapping_sub(8));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(edx.wrapping_add(0xA4), (0x3C00));
                if fl_a != 0 { pc = 0x5A8E4C; continue; }
                pc = 0x5A8E09;
                continue;
            }
            0x5A8E09 => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                esi = self.m.r32(ebp.wrapping_sub(4));
                fl_a = esi; fl_b = ebx;
                ecx = self.m.r32(ecx.wrapping_add(0xA4));
                if fl_a == fl_b { pc = 0x5A8E31; continue; }
                pc = 0x5A8E19;
                continue;
            }
            0x5A8E19 => {
                edi = self.m.r32(esi.wrapping_add(0x60));
                edx = edi;
                edx = edx | 0x100000;
                fl_a = edx; fl_b = 0;
                eax = esi;
                self.m.w32(esi.wrapping_add(0x60), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8E2E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab210(&mut r) { self.gen_bt.push(0x5A8E2E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8C80, 0x5A8E2E);
                self.m.w32(esi.wrapping_add(0x60), (edi));
                pc = 0x5A8E31;
                continue;
            }
            0x5A8E31 => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edx = self.m.r32(ebp.wrapping_sub(4));
                self.m.w32(ecx.wrapping_add(0xA0), (eax));
                fl_a = self.m.r32(edx.wrapping_add(0xA0)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5A8E4C; continue; }
                pc = 0x5A8E45;
                continue;
            }
            0x5A8E45 => {
                self.m.w32(ebp.wrapping_sub(8), (1));
                pc = 0x5A8E4C;
                continue;
            }
            0x5A8E4C => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8EA0; continue; }
                pc = 0x5A8E53;
                continue;
            }
            0x5A8E53 => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                eax = self.m.r32(ebp.wrapping_sub(4));
                fl_a = eax; fl_b = ebx;
                edx = self.m.r32(ecx.wrapping_add(0xA0));
                if fl_a == fl_b { pc = 0x5A8E7F; continue; }
                pc = 0x5A8E63;
                continue;
            }
            0x5A8E63 => {
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5A8E7F; continue; }
                pc = 0x5A8E67;
                continue;
            }
            0x5A8E67 => {
                ecx = self.m.r32(eax.wrapping_add(0x1A4));
                fl_a = ecx; fl_b = ebx;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5A8E77; continue; }
                pc = 0x5A8E72;
                continue;
            }
            0x5A8E72 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8E75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A8E75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8C80, 0x5A8E75);
                pc = 0x5A8E7F;
                continue;
            }
            0x5A8E77 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8E7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A8E7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8C80, 0x5A8E7C);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A8E7F;
                continue;
            }
            0x5A8E7F => {
                edx = self.m.r32(ebp.wrapping_sub(4));
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                ecx = self.m.r32(ebp.wrapping_sub(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_sub(4));
                self.m.w32(edx.wrapping_add(0xA0), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8E97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab170(&mut r) { self.gen_bt.push(0x5A8E97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8C80, 0x5A8E97);
                pc = 0x5A8E97;
                continue;
            }
            0x5A8E97 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x5A8EA0 => {
                eax = self.m.r32(ebp.wrapping_sub(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8EA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab3c0(&mut r) { self.gen_bt.push(0x5A8EA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8C80, 0x5A8EA8);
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

    /// WA 0x5a8ec0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a8ec0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A8EC0, 0);
        let mut pc = 0x5A8EC0u32;
        loop {
            match pc {
            0x5A8EC0 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8EF1; continue; }
                pc = 0x5A8EC4;
                continue;
            }
            0x5A8EC4 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0xC0)); fl_b = edi;
                if fl_a <= fl_b { pc = 0x5A8EEF; continue; }
                pc = 0x5A8ED4;
                continue;
            }
            0x5A8ED4 => {
                eax = self.m.r32(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8EDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8f00(&mut r) { self.gen_bt.push(0x5A8EDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8EC0, 0x5A8EDE);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0xC0));
                if fl_a < fl_b { pc = 0x5A8ED4; continue; }
                pc = 0x5A8EEF;
                continue;
            }
            0x5A8EEF => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5A8EF1;
                continue;
            }
            0x5A8EF1 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a8f00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a8f00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A8F00, 0);
        let mut pc = 0x5A8F00u32;
        loop {
            match pc {
            0x5A8F00 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5A8FD1; continue; }
                pc = 0x5A8F0B;
                continue;
            }
            0x5A8F0B => {
                fl_a = self.m.r32(esi.wrapping_add(0xD8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5A8F37; continue; }
                pc = 0x5A8F14;
                continue;
            }
            0x5A8F14 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x118)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5A8F37; continue; }
                pc = 0x5A8F1D;
                continue;
            }
            0x5A8F1D => {
                fl_a = self.m.r32(esi.wrapping_add(0x5C)) & 0x400; fl_b = 0;
                if fl_a != 0 { pc = 0x5A8F30; continue; }
                pc = 0x5A8F26;
                continue;
            }
            0x5A8F26 => {
                ecx = 0x678BC8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8F30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9440(&mut r) { self.gen_bt.push(0x5A8F30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8F00, 0x5A8F30);
                pc = 0x5A8F30;
                continue;
            }
            0x5A8F30 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8F37);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5abef0(&mut r) { self.gen_bt.push(0x5A8F37); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8F00, 0x5A8F37);
                pc = 0x5A8F37;
                continue;
            }
            0x5A8F37 => {
                eax = (self.m.r8(esi.wrapping_add(0x11A)) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(esi.wrapping_add(0x11F)) as u32)) & 0xFF);
                ecx = self.m.r32(esi.wrapping_add(0xC8));
                self.m.w8(esi.wrapping_add(0xFC), ((eax & 0xFF)) as u8);
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0x11C)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(0xFD), ((eax & 0xFF)) as u8);
                { let p = (eax as i32 as i64) * ((edx & 0xFF) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0xF4);
                self.m.w8(esi.wrapping_add(0xFF), ((eax & 0xFF)) as u8);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                self.m.w32(edi, (ecx));
                self.m.w8(esi.wrapping_add(0xFE), ((edx & 0xFF)) as u8);
                eax = (eax & 0xFF);
                if fl_a < fl_b { pc = 0x5A8F82; continue; }
                pc = 0x5A8F7A;
                continue;
            }
            0x5A8F7A => {
                fl_c = (eax >> (3 - 1)) & 1;
                eax = (eax >> (3 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(ecx);
                pc = 0x5A8F8B;
                continue;
            }
            0x5A8F82 => {
                eax = eax.wrapping_mul(ecx);
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                fl_c = (eax >> (3 - 1)) & 1;
                eax = (eax >> (3 & 31));
                fl_a = eax; fl_b = 0;
                pc = 0x5A8F8B;
                continue;
            }
            0x5A8F8B => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esi.wrapping_add(0xE0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xF8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8FA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5A8FA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8F00, 0x5A8FA6);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8FB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ac140(&mut r) { self.gen_bt.push(0x5A8FB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8F00, 0x5A8FB1);
                eax = self.m.r32(esi.wrapping_add(0x144));
                fl_a = eax & eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5A8FD1; continue; }
                pc = 0x5A8FBC;
                continue;
            }
            0x5A8FBC => {
                ecx = (self.m.r8(esi.wrapping_add(0x118)) as u32);
                edx = self.m.r32(esi.wrapping_add(0xD8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A8FCE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A8FCE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A8F00, 0x5A8FCE);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5A8FD1;
                continue;
            }
            0x5A8FD1 => {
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

    /// WA 0x5a90c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a90c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A90C0, 0);
        let mut pc = 0x5A90C0u32;
        loop {
            match pc {
            0x5A90C0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x1E4;
                esp = esp.wrapping_sub(0x1E4);
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (esi));
                if fl_a == 0 { pc = 0x5A90F0; continue; }
                pc = 0x5A90DE;
                continue;
            }
            0x5A90DE => {
                esi = self.m.r32(eax);
                eax = self.m.r32(esi.wrapping_add(0x19C));
                edi = self.m.r32(esi.wrapping_add(0x1A4));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                pc = 0x5A90F0;
                continue;
            }
            0x5A90F0 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A9171; continue; }
                pc = 0x5A90F7;
                continue;
            }
            0x5A90F7 => {
                ebx = self.m.r32(eax);
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A9171; continue; }
                pc = 0x5A90FD;
                continue;
            }
            0x5A90FD => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5A9147; continue; }
                pc = 0x5A9101;
                continue;
            }
            0x5A9101 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A910F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8170(&mut r) { self.gen_bt.push(0x5A910F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A90C0, 0x5A910F);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x194)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5A9147; continue; }
                pc = 0x5A911B;
                continue;
            }
            0x5A911B => {
                ecx = self.m.r32(esi.wrapping_add(0x198));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A913D; continue; }
                pc = 0x5A9125;
                continue;
            }
            0x5A9125 => {
                eax = self.m.r32(esi.wrapping_add(0x1A4));
                fl_a = eax & eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5A9135; continue; }
                pc = 0x5A9130;
                continue;
            }
            0x5A9130 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A9133);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A9133); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A90C0, 0x5A9133);
                pc = 0x5A913D;
                continue;
            }
            0x5A9135 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A913A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A913A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A90C0, 0x5A913A);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A913D;
                continue;
            }
            0x5A913D => {
                self.m.w32(esi.wrapping_add(0x194), (0));
                pc = 0x5A9147;
                continue;
            }
            0x5A9147 => {
                fl_a = edi & edi; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5A9160; continue; }
                pc = 0x5A914C;
                continue;
            }
            0x5A914C => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1B4), (ecx));
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A915E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A915E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A90C0, 0x5A915E);
                pc = 0x5A9168;
                continue;
            }
            0x5A9160 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A9165);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A9165); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A90C0, 0x5A9165);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A9168;
                continue;
            }
            0x5A9168 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(eax, (0));
                pc = 0x5A9171;
                continue;
            }
            0x5A9171 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5A91B3; continue; }
                pc = 0x5A9175;
                continue;
            }
            0x5A9175 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A917B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a91c0(&mut r) { self.gen_bt.push(0x5A917B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A90C0, 0x5A917B);
                fl_a = edi & edi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5A91A2; continue; }
                pc = 0x5A9180;
                continue;
            }
            0x5A9180 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1B4), (ecx));
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A9192);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A9192); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A90C0, 0x5A9192);
                eax = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(eax, (0));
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
            0x5A91A2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A91A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A91A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A90C0, 0x5A91A7);
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax, (0));
                pc = 0x5A91B3;
                continue;
            }
            0x5A91B3 => {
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

    /// WA 0x5a91c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a91c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A91C0, 0);
        let mut pc = 0x5A91C0u32;
        loop {
            match pc {
            0x5A91C0 => {
                fl_a = esp; fl_b = 0x40;
                esp = esp.wrapping_sub(0x40);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x48));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx.wrapping_add(0x68);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A91D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5af120(&mut r) { self.gen_bt.push(0x5A91D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A91D3);
                ecx = self.m.r32(ebx.wrapping_add(0xA0));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A91F5; continue; }
                pc = 0x5A91DD;
                continue;
            }
            0x5A91DD => {
                eax = self.m.r32(ebx.wrapping_add(0x1A4));
                fl_a = eax & eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5A91ED; continue; }
                pc = 0x5A91E8;
                continue;
            }
            0x5A91E8 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A91EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A91EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A91EB);
                pc = 0x5A91F5;
                continue;
            }
            0x5A91ED => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A91F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A91F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A91F2);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A91F5;
                continue;
            }
            0x5A91F5 => {
                ecx = self.m.r32(ebx.wrapping_add(0xE0));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A9217; continue; }
                pc = 0x5A91FF;
                continue;
            }
            0x5A91FF => {
                eax = self.m.r32(ebx.wrapping_add(0x1A4));
                fl_a = eax & eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5A920F; continue; }
                pc = 0x5A920A;
                continue;
            }
            0x5A920A => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A920D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A920D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A920D);
                pc = 0x5A9217;
                continue;
            }
            0x5A920F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A9214);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A9214); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A9214);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A9217;
                continue;
            }
            0x5A9217 => {
                ecx = self.m.r32(ebx.wrapping_add(0xDC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A9239; continue; }
                pc = 0x5A9221;
                continue;
            }
            0x5A9221 => {
                eax = self.m.r32(ebx.wrapping_add(0x1A4));
                fl_a = eax & eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5A9231; continue; }
                pc = 0x5A922C;
                continue;
            }
            0x5A922C => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A922F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A922F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A922F);
                pc = 0x5A9239;
                continue;
            }
            0x5A9231 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A9236);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A9236); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A9236);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A9239;
                continue;
            }
            0x5A9239 => {
                ecx = self.m.r32(ebx.wrapping_add(0xE4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A925B; continue; }
                pc = 0x5A9243;
                continue;
            }
            0x5A9243 => {
                eax = self.m.r32(ebx.wrapping_add(0x1A4));
                fl_a = eax & eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5A9253; continue; }
                pc = 0x5A924E;
                continue;
            }
            0x5A924E => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A9251);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A9251); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A9251);
                pc = 0x5A925B;
                continue;
            }
            0x5A9253 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A9258);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A9258); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A9258);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A925B;
                continue;
            }
            0x5A925B => {
                ecx = self.m.r32(ebx.wrapping_add(0xE8));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A927D; continue; }
                pc = 0x5A9265;
                continue;
            }
            0x5A9265 => {
                eax = self.m.r32(ebx.wrapping_add(0x1A4));
                fl_a = eax & eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5A9275; continue; }
                pc = 0x5A9270;
                continue;
            }
            0x5A9270 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A9273);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A9273); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A9273);
                pc = 0x5A927D;
                continue;
            }
            0x5A9275 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A927A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A927A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A927A);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A927D;
                continue;
            }
            0x5A927D => {
                ecx = self.m.r32(ebx.wrapping_add(0xEC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A929F; continue; }
                pc = 0x5A9287;
                continue;
            }
            0x5A9287 => {
                eax = self.m.r32(ebx.wrapping_add(0x1A4));
                fl_a = eax & eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5A9297; continue; }
                pc = 0x5A9292;
                continue;
            }
            0x5A9292 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A9295);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A9295); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A9295);
                pc = 0x5A929F;
                continue;
            }
            0x5A9297 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A929C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A929C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A929C);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A929F;
                continue;
            }
            0x5A929F => {
                ecx = self.m.r32(ebx.wrapping_add(0xF0));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A92C1; continue; }
                pc = 0x5A92A9;
                continue;
            }
            0x5A92A9 => {
                eax = self.m.r32(ebx.wrapping_add(0x1A4));
                fl_a = eax & eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5A92B9; continue; }
                pc = 0x5A92B4;
                continue;
            }
            0x5A92B4 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A92B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A92B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A92B7);
                pc = 0x5A92C1;
                continue;
            }
            0x5A92B9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A92BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A92BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A92BE);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A92C1;
                continue;
            }
            0x5A92C1 => {
                ecx = self.m.r32(ebx.wrapping_add(0x184));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A92E3; continue; }
                pc = 0x5A92CB;
                continue;
            }
            0x5A92CB => {
                eax = self.m.r32(ebx.wrapping_add(0x1A4));
                fl_a = eax & eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5A92DB; continue; }
                pc = 0x5A92D6;
                continue;
            }
            0x5A92D6 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A92D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A92D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A92D9);
                pc = 0x5A92E3;
                continue;
            }
            0x5A92DB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A92E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5A92E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A92E0);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A92E3;
                continue;
            }
            0x5A92E3 => {
                eax = self.m.r32(ebx.wrapping_add(0x1A4));
                ebp = self.m.r32(ebx.wrapping_add(0x4C));
                { let v = 0x1E0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x10;
                esi = ebx;
                edi = esp.wrapping_add(0x14);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                esi = self.m.r32(ebx.wrapping_add(0x44));
                edi = self.m.r32(ebx.wrapping_add(0x48));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x60), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A9310);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5A9310); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A91C0, 0x5A9310);
                ecx = self.m.r32(esp.wrapping_add(0x60));
                self.m.w32(ebx.wrapping_add(0x44), (esi));
                self.m.w32(ebx.wrapping_add(0x48), (edi));
                self.m.w32(ebx.wrapping_add(0x1A4), (ecx));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edi = ebx;
                ecx = 0x10;
                esi = esp.wrapping_add(0x10);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0x4C), (ebp));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5a9470 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a9470(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A9470, 0);
        let mut pc = 0x5A9470u32;
        loop {
            match pc {
            0x5A9470 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5A94AA; continue; }
                pc = 0x5A9476;
                continue;
            }
            0x5A9476 => {
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = ((0x23) & 0xFF);
                if fl_a != fl_b { pc = 0x5A949A; continue; }
                pc = 0x5A947B;
                continue;
            }
            0x5A947B => {
                eax = 1;
                ecx = (ecx & !0xFF) | ((0x20) & 0xFF);
                pc = 0x5A9482;
                continue;
            }
            0x5A9482 => {
                fl_a = (((self.m.r8(eax.wrapping_add(edx.wrapping_mul(1))) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5A949A; continue; }
                pc = 0x5A9487;
                continue;
            }
            0x5A9487 => {
                fl_a = (((self.m.r8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(1)) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5A9497; continue; }
                pc = 0x5A948D;
                continue;
            }
            0x5A948D => {
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A9482; continue; }
                pc = 0x5A9495;
                continue;
            }
            0x5A9495 => {
                pc = 0x5A949A;
                continue;
            }
            0x5A9497 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x5A949A;
                continue;
            }
            0x5A949A => {
                ecx = self.m.r32(esi.wrapping_add(0x48));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A94AA; continue; }
                pc = 0x5A94A1;
                continue;
            }
            0x5A94A1 => {
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A94A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A94A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A9470, 0x5A94A7);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5A94AA;
                continue;
            }
            0x5A94AA => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ab100 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ab100(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AB100, 0);
        let mut pc = 0x5AB100u32;
        loop {
            match pc {
            0x5AB100 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x1E0;
                esp = esp.wrapping_sub(0x1E0);
                fl_a = ecx; fl_b = 2;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5AB118; continue; }
                pc = 0x5AB113;
                continue;
            }
            0x5AB113 => {
                esi = ecx.wrapping_add(0x46);
                pc = 0x5AB122;
                continue;
            }
            0x5AB118 => {
                fl_a = ecx; fl_b = 1;
                if fl_a != fl_b { pc = 0x5AB15E; continue; }
                pc = 0x5AB11D;
                continue;
            }
            0x5AB11D => {
                esi = 0x1E0;
                pc = 0x5AB122;
                continue;
            }
            0x5AB122 => {
                fl_a = eax & eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5AB154; continue; }
                pc = 0x5AB127;
                continue;
            }
            0x5AB127 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                edx = esp.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1AC), (ecx));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB138);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB138); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB100, 0x5AB138);
                pc = 0x5AB138;
                continue;
            }
            0x5AB138 => {
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB14A; continue; }
                pc = 0x5AB13E;
                continue;
            }
            0x5AB13E => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB147);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5AB147); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB100, 0x5AB147);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB14A;
                continue;
            }
            0x5AB14A => {
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AB154 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB159);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5AB159); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB100, 0x5AB159);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB138;
                continue;
            }
            0x5AB15E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x5ab170 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ab170(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AB170, 0);
        let mut pc = 0x5AB170u32;
        loop {
            match pc {
            0x5AB170 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x1E0;
                esp = esp.wrapping_sub(0x1E0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB1A4; continue; }
                pc = 0x5AB180;
                continue;
            }
            0x5AB180 => {
                fl_a = ecx & ecx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5AB19C; continue; }
                pc = 0x5AB185;
                continue;
            }
            0x5AB185 => {
                edx = self.m.r32(ebp.wrapping_add(8));
                eax = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1A4), (edx));
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB196);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB196); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB170, 0x5AB196);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AB19C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB1A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5AB1A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB170, 0x5AB1A1);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB1A4;
                continue;
            }
            0x5AB1A4 => {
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

    /// WA 0x5ab1b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ab1b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AB1B0, 0);
        let mut pc = 0x5AB1B0u32;
        loop {
            match pc {
            0x5AB1B0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB208; continue; }
                pc = 0x5AB1BC;
                continue;
            }
            0x5AB1BC => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB208; continue; }
                pc = 0x5AB1C0;
                continue;
            }
            0x5AB1C0 => {
                eax = self.m.r32(esi.wrapping_add(0x1A0));
                fl_a = eax & eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5AB1D1; continue; }
                pc = 0x5AB1CC;
                continue;
            }
            0x5AB1CC => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB1CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB1CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB1B0, 0x5AB1CF);
                pc = 0x5AB1D9;
                continue;
            }
            0x5AB1D1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB1D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5AB1D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB1B0, 0x5AB1D6);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB1D9;
                continue;
            }
            0x5AB1D9 => {
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5AB1F6; continue; }
                pc = 0x5AB1DF;
                continue;
            }
            0x5AB1DF => {
                fl_a = self.m.r32(esi.wrapping_add(0x60)) & 0x100000; fl_b = 0;
                if fl_a != 0 { pc = 0x5AB1F2; continue; }
                pc = 0x5AB1E8;
                continue;
            }
            0x5AB1E8 => {
                ecx = 0x678F90;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB1F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9440(&mut r) { self.gen_bt.push(0x5AB1F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB1B0, 0x5AB1F2);
                pc = 0x5AB1F2;
                continue;
            }
            0x5AB1F2 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB202; continue; }
                pc = 0x5AB1F6;
                continue;
            }
            0x5AB1F6 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB1FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5AB1FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB1B0, 0x5AB1FF);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB202;
                continue;
            }
            0x5AB202 => {
                eax = edi;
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
            0x5AB208 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ab210 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ab210(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AB210, 0);
        let mut pc = 0x5AB210u32;
        loop {
            match pc {
            0x5AB210 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB252; continue; }
                pc = 0x5AB217;
                continue;
            }
            0x5AB217 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB252; continue; }
                pc = 0x5AB21B;
                continue;
            }
            0x5AB21B => {
                eax = self.m.r32(esi.wrapping_add(0x1A0));
                fl_a = eax & eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5AB22C; continue; }
                pc = 0x5AB227;
                continue;
            }
            0x5AB227 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB22A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB22A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB210, 0x5AB22A);
                pc = 0x5AB234;
                continue;
            }
            0x5AB22C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB231);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5AB231); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB210, 0x5AB231);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB234;
                continue;
            }
            0x5AB234 => {
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5AB24D; continue; }
                pc = 0x5AB23A;
                continue;
            }
            0x5AB23A => {
                fl_a = self.m.r32(esi.wrapping_add(0x60)) & 0x100000; fl_b = 0;
                if fl_a != 0 { pc = 0x5AB24D; continue; }
                pc = 0x5AB243;
                continue;
            }
            0x5AB243 => {
                ecx = 0x678F90;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB24D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9440(&mut r) { self.gen_bt.push(0x5AB24D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB210, 0x5AB24D);
                pc = 0x5AB24D;
                continue;
            }
            0x5AB24D => {
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AB252 => {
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

    /// WA 0x5ab260 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ab260(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AB260, 0);
        let mut pc = 0x5AB260u32;
        loop {
            match pc {
            0x5AB260 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB27D; continue; }
                pc = 0x5AB264;
                continue;
            }
            0x5AB264 => {
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB27D; continue; }
                pc = 0x5AB268;
                continue;
            }
            0x5AB268 => {
                eax = self.m.r32(ecx.wrapping_add(0x1A4));
                fl_a = eax & eax; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5AB277; continue; }
                pc = 0x5AB273;
                continue;
            }
            0x5AB273 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB276);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB276); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB260, 0x5AB276);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AB277 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB27C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5AB27C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB260, 0x5AB27C);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5AB27D;
                continue;
            }
            0x5AB27D => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ab3c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ab3c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AB3C0, 0);
        let mut pc = 0x5AB3C0u32;
        loop {
            match pc {
            0x5AB3C0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = eax;
                if fl_a == fl_b { pc = 0x5AB3F9; continue; }
                pc = 0x5AB3C9;
                continue;
            }
            0x5AB3C9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x54)); fl_b = eax;
                self.m.w32(esi.wrapping_add(0x58), (eax));
                self.m.w32(esi.wrapping_add(0x50), (0x5AB350));
                self.m.w32(esi.wrapping_add(0x124), (0x5AB3A0));
                if fl_a == fl_b { pc = 0x5AB3F9; continue; }
                pc = 0x5AB3E2;
                continue;
            }
            0x5AB3E2 => {
                edx = 0x679068;
                self.m.w32(esi.wrapping_add(0x54), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB3EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5AB3EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB3C0, 0x5AB3EF);
                edx = 0x6790A0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB3F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5AB3F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB3C0, 0x5AB3F9);
                pc = 0x5AB3F9;
                continue;
            }
            0x5AB3F9 => {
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

    /// WA 0x5ab400 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ab400(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AB400, 0);
        let mut pc = 0x5AB400u32;
        loop {
            match pc {
            0x5AB400 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                eax = (eax & !0xFF) | ((0xA) & 0xFF);
                self.m.w8(esp.wrapping_add(5), ((eax & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(7), ((eax & 0xFF)) as u8);
                eax = self.m.r32(esi.wrapping_add(0x50));
                fl_a = eax & eax; fl_b = 0;
                self.m.w8(esp, (0x89) as u8);
                self.m.w8(esp.wrapping_add(1), (0x50) as u8);
                self.m.w8(esp.wrapping_add(2), (0x4E) as u8);
                self.m.w8(esp.wrapping_add(3), (0x47) as u8);
                self.m.w8(esp.wrapping_add(4), (0xD) as u8);
                self.m.w8(esp.wrapping_add(6), (0x1A) as u8);
                self.m.w32(esi.wrapping_add(0x1DC), (0x12));
                if fl_a == 0 { pc = 0x5AB457; continue; }
                pc = 0x5AB43B;
                continue;
            }
            0x5AB43B => {
                ecx = (self.m.r8(esi.wrapping_add(0x120)) as u32);
                edx = 8;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB452);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB452); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB400, 0x5AB452);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB47D;
                continue;
            }
            0x5AB457 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB469; continue; }
                pc = 0x5AB45E;
                continue;
            }
            0x5AB45E => {
                { let v = 0x679040; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB466);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB466); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB400, 0x5AB466);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB469;
                continue;
            }
            0x5AB469 => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB478; continue; }
                pc = 0x5AB470;
                continue;
            }
            0x5AB470 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB475);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB475); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB400, 0x5AB475);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB478;
                continue;
            }
            0x5AB478 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB47D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5AB47D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB400, 0x5AB47D);
                pc = 0x5AB47D;
                continue;
            }
            0x5AB47D => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x120)) as u32)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a >= fl_b { pc = 0x5AB48D; continue; }
                pc = 0x5AB486;
                continue;
            }
            0x5AB486 => {
                { let v = (self.m.r32(esi.wrapping_add(0x5C)) | 0x1000); self.m.w32(esi.wrapping_add(0x5C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x5C)); fl_b = 0;
                pc = 0x5AB48D;
                continue;
            }
            0x5AB48D => {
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

    /// WA 0x5ab4a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ab4a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AB4A0, 0);
        let mut pc = 0x5AB4A0u32;
        loop {
            match pc {
            0x5AB4A0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB4F4; continue; }
                pc = 0x5AB4B1;
                continue;
            }
            0x5AB4B1 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB4B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab500(&mut r) { self.gen_bt.push(0x5AB4B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB4A0, 0x5AB4B8);
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB4EF; continue; }
                pc = 0x5AB4BC;
                continue;
            }
            0x5AB4BC => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB4EF; continue; }
                pc = 0x5AB4C0;
                continue;
            }
            0x5AB4C0 => {
                eax = self.m.r32(esi.wrapping_add(0x50));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB4E1; continue; }
                pc = 0x5AB4C7;
                continue;
            }
            0x5AB4C7 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB4CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB4CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB4A0, 0x5AB4CC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edx = ebx;
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB4D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a80e0(&mut r) { self.gen_bt.push(0x5AB4D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB4A0, 0x5AB4D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB4DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab5e0(&mut r) { self.gen_bt.push(0x5AB4DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB4A0, 0x5AB4DD);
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
            0x5AB4E1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB4E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab320(&mut r) { self.gen_bt.push(0x5AB4E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB4A0, 0x5AB4E6);
                edx = ebx;
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB4EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a80e0(&mut r) { self.gen_bt.push(0x5AB4EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB4A0, 0x5AB4EF);
                pc = 0x5AB4EF;
                continue;
            }
            0x5AB4EF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB4F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab5e0(&mut r) { self.gen_bt.push(0x5AB4F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB4A0, 0x5AB4F4);
                pc = 0x5AB4F4;
                continue;
            }
            0x5AB4F4 => {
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

    /// WA 0x5ab500 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ab500(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AB500, 0);
        let mut pc = 0x5AB500u32;
        loop {
            match pc {
            0x5AB500 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB5CD; continue; }
                pc = 0x5AB50B;
                continue;
            }
            0x5AB50B => {
                ecx = eax;
                fl_c = (ecx >> (24 - 1)) & 1;
                ecx = (ecx >> (0x18 & 31));
                fl_a = ecx; fl_b = 0;
                edx = eax;
                fl_c = (edx >> (16 - 1)) & 1;
                edx = (edx >> (0x10 & 31));
                fl_a = edx; fl_b = 0;
                self.m.w8(esp, ((ecx & 0xFF)) as u8);
                ecx = eax;
                self.m.w8(esp.wrapping_add(3), ((eax & 0xFF)) as u8);
                eax = self.m.r32(esi.wrapping_add(0x50));
                self.m.w32(esi.wrapping_add(0x1DC), (0x22));
                self.m.w8(esp.wrapping_add(1), ((edx & 0xFF)) as u8);
                edx = self.m.r32(edi);
                fl_c = (ecx >> (8 - 1)) & 1;
                ecx = (ecx >> (8 & 31));
                fl_a = ecx; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(2), ((ecx & 0xFF)) as u8);
                self.m.w32(esp.wrapping_add(4), (edx));
                if fl_a == 0 { pc = 0x5AB54F; continue; }
                pc = 0x5AB540;
                continue;
            }
            0x5AB540 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB54A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB54A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB500, 0x5AB54A);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB575;
                continue;
            }
            0x5AB54F => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB561; continue; }
                pc = 0x5AB556;
                continue;
            }
            0x5AB556 => {
                { let v = 0x679040; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB55E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB55E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB500, 0x5AB55E);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB561;
                continue;
            }
            0x5AB561 => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB570; continue; }
                pc = 0x5AB568;
                continue;
            }
            0x5AB568 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB56D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB56D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB500, 0x5AB56D);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB570;
                continue;
            }
            0x5AB570 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB575);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5AB575); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB500, 0x5AB575);
                pc = 0x5AB575;
                continue;
            }
            0x5AB575 => {
                edx = self.m.r32(edi);
                fl_a = (((edx & 0xFF) & 0x20) & 0xFF); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x110), (edx));
                self.m.w32(esi.wrapping_add(0x104), (0));
                if fl_a == 0 { pc = 0x5AB5A9; continue; }
                pc = 0x5AB58C;
                continue;
            }
            0x5AB58C => {
                eax = self.m.r32(esi.wrapping_add(0x60));
                eax = eax & 0x300;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x300;
                if fl_a != fl_b { pc = 0x5AB5B2; continue; }
                pc = 0x5AB59B;
                continue;
            }
            0x5AB59B => {
                self.m.w32(esi.wrapping_add(0x1DC), (0x42));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AB5A9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x60)) & 0x800; fl_b = 0;
                if fl_a != 0 { pc = 0x5AB5C3; continue; }
                pc = 0x5AB5B2;
                continue;
            }
            0x5AB5B2 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB5BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae2f0(&mut r) { self.gen_bt.push(0x5AB5BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB500, 0x5AB5BD);
                self.m.w32(esi.wrapping_add(0x104), (eax));
                pc = 0x5AB5C3;
                continue;
            }
            0x5AB5C3 => {
                self.m.w32(esi.wrapping_add(0x1DC), (0x42));
                pc = 0x5AB5CD;
                continue;
            }
            0x5AB5CD => {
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

    /// WA 0x5ab5e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ab5e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AB5E0, 0);
        let mut pc = 0x5AB5E0u32;
        loop {
            match pc {
            0x5AB5E0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB64F; continue; }
                pc = 0x5AB5E5;
                continue;
            }
            0x5AB5E5 => {
                eax = self.m.r32(esi.wrapping_add(0x104));
                ecx = eax;
                fl_c = (ecx >> (24 - 1)) & 1;
                ecx = (ecx >> (0x18 & 31));
                fl_a = ecx; fl_b = 0;
                self.m.w8(esp, ((ecx & 0xFF)) as u8);
                edx = eax;
                ecx = eax;
                self.m.w8(esp.wrapping_add(3), ((eax & 0xFF)) as u8);
                eax = self.m.r32(esi.wrapping_add(0x50));
                fl_c = (edx >> (16 - 1)) & 1;
                edx = (edx >> (0x10 & 31));
                fl_a = edx; fl_b = 0;
                fl_c = (ecx >> (8 - 1)) & 1;
                ecx = (ecx >> (8 & 31));
                fl_a = ecx; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x1DC), (0x82));
                self.m.w8(esp.wrapping_add(1), ((edx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(2), ((ecx & 0xFF)) as u8);
                if fl_a == 0 { pc = 0x5AB629; continue; }
                pc = 0x5AB61A;
                continue;
            }
            0x5AB61A => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB624);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB624); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB5E0, 0x5AB624);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AB629 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB63B; continue; }
                pc = 0x5AB630;
                continue;
            }
            0x5AB630 => {
                { let v = 0x679040; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB638);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB638); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB5E0, 0x5AB638);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB63B;
                continue;
            }
            0x5AB63B => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB64A; continue; }
                pc = 0x5AB642;
                continue;
            }
            0x5AB642 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB647);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB647); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB5E0, 0x5AB647);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB64A;
                continue;
            }
            0x5AB64A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB64F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5AB64F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB5E0, 0x5AB64F);
                pc = 0x5AB64F;
                continue;
            }
            0x5AB64F => {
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

    /// WA 0x5ab660 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ab660(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AB660, 0);
        let mut pc = 0x5AB660u32;
        loop {
            match pc {
            0x5AB660 => {
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0x30));
                fl_a = eax; fl_b = 6;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0xC), (0x49) as u8);
                self.m.w8(esp.wrapping_add(0xD), (0x48) as u8);
                self.m.w8(esp.wrapping_add(0xE), (0x44) as u8);
                self.m.w8(esp.wrapping_add(0xF), (0x52) as u8);
                self.m.w8(esp.wrapping_add(0x10), (0) as u8);
                if fl_a > fl_b { pc = 0x5AB75A; continue; }
                pc = 0x5AB692;
                continue;
            }
            0x5AB692 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5ABA54));
                continue;
            }
            0x5AB699 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xF;
                if fl_a > fl_b { pc = 0x5AB6BF; continue; }
                pc = 0x5AB6A5;
                continue;
            }
            0x5AB6A5 => {
                eax = (self.m.r8(eax.wrapping_add(0x5ABA78)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5ABA70));
                continue;
            }
            0x5AB6B3 => {
                self.m.w8(esi.wrapping_add(0x11E), (1) as u8);
                pc = 0x5AB784;
                continue;
            }
            0x5AB6BF => {
                ecx = 0x6790D4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB6C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9440(&mut r) { self.gen_bt.push(0x5AB6C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB6C9);
                pc = 0x5AB784;
                continue;
            }
            0x5AB6CE => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                fl_a = eax; fl_b = 8;
                if fl_a == fl_b { pc = 0x5AB6E6; continue; }
                pc = 0x5AB6D7;
                continue;
            }
            0x5AB6D7 => {
                fl_a = eax; fl_b = 0x10;
                if fl_a == fl_b { pc = 0x5AB6E6; continue; }
                pc = 0x5AB6DC;
                continue;
            }
            0x5AB6DC => {
                ecx = 0x6790FC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB6E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9440(&mut r) { self.gen_bt.push(0x5AB6E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB6E6);
                pc = 0x5AB6E6;
                continue;
            }
            0x5AB6E6 => {
                self.m.w8(esi.wrapping_add(0x11E), (3) as u8);
                pc = 0x5AB784;
                continue;
            }
            0x5AB6F2 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 7;
                if fl_a > fl_b { pc = 0x5AB70C; continue; }
                pc = 0x5AB6FE;
                continue;
            }
            0x5AB6FE => {
                ecx = (self.m.r8(eax.wrapping_add(0x5ABA90)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x5ABA88));
                continue;
            }
            0x5AB70C => {
                ecx = 0x67911C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB716);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9440(&mut r) { self.gen_bt.push(0x5AB716); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB716);
                pc = 0x5AB784;
                continue;
            }
            0x5AB718 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                fl_a = eax; fl_b = 8;
                if fl_a == fl_b { pc = 0x5AB730; continue; }
                pc = 0x5AB721;
                continue;
            }
            0x5AB721 => {
                fl_a = eax; fl_b = 0x10;
                if fl_a == fl_b { pc = 0x5AB730; continue; }
                pc = 0x5AB726;
                continue;
            }
            0x5AB726 => {
                ecx = 0x679144;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB730);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9440(&mut r) { self.gen_bt.push(0x5AB730); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB730);
                pc = 0x5AB730;
                continue;
            }
            0x5AB730 => {
                self.m.w8(esi.wrapping_add(0x11E), (2) as u8);
                pc = 0x5AB784;
                continue;
            }
            0x5AB739 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                fl_a = eax; fl_b = 8;
                if fl_a == fl_b { pc = 0x5AB751; continue; }
                pc = 0x5AB742;
                continue;
            }
            0x5AB742 => {
                fl_a = eax; fl_b = 0x10;
                if fl_a == fl_b { pc = 0x5AB751; continue; }
                pc = 0x5AB747;
                continue;
            }
            0x5AB747 => {
                ecx = 0x679170;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB751);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9440(&mut r) { self.gen_bt.push(0x5AB751); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB751);
                pc = 0x5AB751;
                continue;
            }
            0x5AB751 => {
                self.m.w8(esi.wrapping_add(0x11E), (4) as u8);
                pc = 0x5AB784;
                continue;
            }
            0x5AB75A => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB77F; continue; }
                pc = 0x5AB75E;
                continue;
            }
            0x5AB75E => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB770; continue; }
                pc = 0x5AB765;
                continue;
            }
            0x5AB765 => {
                { let v = 0x679194; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB76D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB76D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB76D);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB770;
                continue;
            }
            0x5AB770 => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB77F; continue; }
                pc = 0x5AB777;
                continue;
            }
            0x5AB777 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB77C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB77C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB77C);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB77F;
                continue;
            }
            0x5AB77F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB784);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5AB784); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB784);
                pc = 0x5AB784;
                continue;
            }
            0x5AB784 => {
                fl_a = self.m.r32(esp.wrapping_add(0x38)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AB79D; continue; }
                pc = 0x5AB78B;
                continue;
            }
            0x5AB78B => {
                edx = 0x6791B8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB795);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5AB795); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB795);
                self.m.w32(esp.wrapping_add(0x38), (0));
                pc = 0x5AB79D;
                continue;
            }
            0x5AB79D => {
                fl_a = self.m.r32(esp.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AB7B6; continue; }
                pc = 0x5AB7A4;
                continue;
            }
            0x5AB7A4 => {
                edx = 0x6791DC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB7AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5AB7AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB7AE);
                self.m.w32(esp.wrapping_add(0x3C), (0));
                pc = 0x5AB7B6;
                continue;
            }
            0x5AB7B6 => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0x34)) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x30)) as u32)) & 0xFF);
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x38)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(0x11A), ((eax & 0xFF)) as u8);
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0x11E)) as u32)) & 0xFF);
                { let p = (eax as i32 as i64) * ((edx & 0xFF) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                self.m.w8(esi.wrapping_add(0x1AC), ((ecx & 0xFF)) as u8);
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w8(esi.wrapping_add(0x11D), ((eax & 0xFF)) as u8);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                self.m.w8(esi.wrapping_add(0x11B), ((edx & 0xFF)) as u8);
                self.m.w8(esi.wrapping_add(0x117), (0) as u8);
                self.m.w32(esi.wrapping_add(0xBC), (ebx));
                self.m.w32(esi.wrapping_add(0xC0), (ecx));
                eax = (eax & 0xFF);
                if fl_a < fl_b { pc = 0x5AB808; continue; }
                pc = 0x5AB800;
                continue;
            }
            0x5AB800 => {
                fl_c = (eax >> (3 - 1)) & 1;
                eax = (eax >> (3 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(ebx);
                pc = 0x5AB811;
                continue;
            }
            0x5AB808 => {
                eax = eax.wrapping_mul(ebx);
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                fl_c = (eax >> (3 - 1)) & 1;
                eax = (eax >> (3 & 31));
                fl_a = eax; fl_b = 0;
                pc = 0x5AB811;
                continue;
            }
            0x5AB811 => {
                self.m.w32(esi.wrapping_add(0xCC), (eax));
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0x11E)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(0x11F), ((eax & 0xFF)) as u8);
                eax = ebx;
                fl_c = (eax >> (24 - 1)) & 1;
                eax = (eax >> (0x18 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x14), ((eax & 0xFF)) as u8);
                eax = ebx;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x15), ((eax & 0xFF)) as u8);
                eax = ebx;
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x16), ((eax & 0xFF)) as u8);
                eax = ecx;
                fl_c = (eax >> (24 - 1)) & 1;
                eax = (eax >> (0x18 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x18), ((eax & 0xFF)) as u8);
                eax = ecx;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x19), ((eax & 0xFF)) as u8);
                eax = ecx;
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x1A), ((eax & 0xFF)) as u8);
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0x3C)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(0x11C), ((edx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x1B), ((ecx & 0xFF)) as u8);
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x34)) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(0x1C), ((edx & 0xFF)) as u8);
                edx = (edx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x38)) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(0x1F), ((eax & 0xFF)) as u8);
                eax = 0xD;
                edi = esp.wrapping_add(0xC);
                self.m.w32(esi.wrapping_add(0xC8), (ebx));
                self.m.w8(esp.wrapping_add(0x17), ((ebx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x1D), ((ecx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x1E), ((edx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x20), (0) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB89C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab500(&mut r) { self.gen_bt.push(0x5AB89C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB89C);
                eax = self.m.r32(esi.wrapping_add(0x50));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB8B2; continue; }
                pc = 0x5AB8A3;
                continue;
            }
            0x5AB8A3 => {
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB8AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB8AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB8AD);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB8D8;
                continue;
            }
            0x5AB8B2 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB8C4; continue; }
                pc = 0x5AB8B9;
                continue;
            }
            0x5AB8B9 => {
                { let v = 0x679040; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB8C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB8C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB8C1);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB8C4;
                continue;
            }
            0x5AB8C4 => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB8D3; continue; }
                pc = 0x5AB8CB;
                continue;
            }
            0x5AB8CB => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB8D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB8D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB8D0);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB8D3;
                continue;
            }
            0x5AB8D3 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB8D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5AB8D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB8D8);
                pc = 0x5AB8D8;
                continue;
            }
            0x5AB8D8 => {
                edx = 0xD;
                ecx = esp.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB8E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a80e0(&mut r) { self.gen_bt.push(0x5AB8E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB8E6);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB8EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab5e0(&mut r) { self.gen_bt.push(0x5AB8EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB8EB);
                fl_a = (((self.m.r8(esi.wrapping_add(0x119)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esi.wrapping_add(0x88), (0x5A8050));
                self.m.w32(esi.wrapping_add(0x8C), (0x5A80B0));
                self.m.w32(esi.wrapping_add(0x90), (esi));
                if fl_a != fl_b { pc = 0x5AB930; continue; }
                pc = 0x5AB90E;
                continue;
            }
            0x5AB90E => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x11A)) as u32)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a == fl_b { pc = 0x5AB929; continue; }
                pc = 0x5AB917;
                continue;
            }
            0x5AB917 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x11B)) as u32)) & 0xFF); fl_b = ((8) & 0xFF);
                if fl_a < fl_b { pc = 0x5AB929; continue; }
                pc = 0x5AB920;
                continue;
            }
            0x5AB920 => {
                self.m.w8(esi.wrapping_add(0x119), (0xF8) as u8);
                pc = 0x5AB930;
                continue;
            }
            0x5AB929 => {
                self.m.w8(esi.wrapping_add(0x119), (8) as u8);
                pc = 0x5AB930;
                continue;
            }
            0x5AB930 => {
                eax = self.m.r32(esi.wrapping_add(0x60));
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5AB949; continue; }
                pc = 0x5AB937;
                continue;
            }
            0x5AB937 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(esi.wrapping_add(0x119)) as u32)) & 0xFF); fl_b = ((8) & 0xFF);
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                self.m.w32(esi.wrapping_add(0xB8), (edx));
                pc = 0x5AB949;
                continue;
            }
            0x5AB949 => {
                fl_a = (((eax & 0xFF) & 2) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5AB957; continue; }
                pc = 0x5AB94D;
                continue;
            }
            0x5AB94D => {
                self.m.w32(esi.wrapping_add(0xA8), (0xFFFFFFFF));
                pc = 0x5AB957;
                continue;
            }
            0x5AB957 => {
                fl_a = (((eax & 0xFF) & 4) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5AB965; continue; }
                pc = 0x5AB95B;
                continue;
            }
            0x5AB95B => {
                self.m.w32(esi.wrapping_add(0xB4), (8));
                pc = 0x5AB965;
                continue;
            }
            0x5AB965 => {
                fl_a = (((eax & 0xFF) & 8) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5AB973; continue; }
                pc = 0x5AB969;
                continue;
            }
            0x5AB969 => {
                self.m.w32(esi.wrapping_add(0xB0), (0xF));
                pc = 0x5AB973;
                continue;
            }
            0x5AB973 => {
                fl_a = (((eax & 0xFF) & 0x10) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5AB981; continue; }
                pc = 0x5AB977;
                continue;
            }
            0x5AB977 => {
                self.m.w32(esi.wrapping_add(0xAC), (8));
                pc = 0x5AB981;
                continue;
            }
            0x5AB981 => {
                eax = self.m.r32(esi.wrapping_add(0xB8));
                ecx = self.m.r32(esi.wrapping_add(0xB4));
                edx = self.m.r32(esi.wrapping_add(0xB0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xAC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0xA8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x68);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB9AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae5e0(&mut r) { self.gen_bt.push(0x5AB9AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB9AC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5ABA27; continue; }
                pc = 0x5AB9B0;
                continue;
            }
            0x5AB9B0 => {
                fl_a = eax; fl_b = 0xFFFFFFFA;
                if fl_a != fl_b { pc = 0x5AB9C3; continue; }
                pc = 0x5AB9B5;
                continue;
            }
            0x5AB9B5 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB9ED; continue; }
                pc = 0x5AB9BC;
                continue;
            }
            0x5AB9BC => {
                { let v = 0x6791FC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5AB9E7;
                continue;
            }
            0x5AB9C3 => {
                fl_a = eax; fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x5AB9D6; continue; }
                pc = 0x5AB9C8;
                continue;
            }
            0x5AB9C8 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB9ED; continue; }
                pc = 0x5AB9CF;
                continue;
            }
            0x5AB9CF => {
                { let v = 0x679234; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5AB9E7;
                continue;
            }
            0x5AB9D6 => {
                fl_a = eax; fl_b = 0xFFFFFFFC;
                if fl_a != fl_b { pc = 0x5ABA01; continue; }
                pc = 0x5AB9DB;
                continue;
            }
            0x5AB9DB => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB9ED; continue; }
                pc = 0x5AB9E2;
                continue;
            }
            0x5AB9E2 => {
                { let v = 0x67926C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5AB9E7;
                continue;
            }
            0x5AB9E7 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB9EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB9EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB9EA);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB9ED;
                continue;
            }
            0x5AB9ED => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AB9FC; continue; }
                pc = 0x5AB9F4;
                continue;
            }
            0x5AB9F4 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AB9F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AB9F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5AB9F9);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AB9FC;
                continue;
            }
            0x5AB9FC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABA01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5ABA01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5ABA01);
                pc = 0x5ABA01;
                continue;
            }
            0x5ABA01 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5ABA13; continue; }
                pc = 0x5ABA08;
                continue;
            }
            0x5ABA08 => {
                { let v = 0x6792A0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABA10);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5ABA10); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5ABA10);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5ABA13;
                continue;
            }
            0x5ABA13 => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5ABA22; continue; }
                pc = 0x5ABA1A;
                continue;
            }
            0x5ABA1A => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABA1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5ABA1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5ABA1F);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5ABA22;
                continue;
            }
            0x5ABA22 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABA27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5ABA27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AB660, 0x5ABA27);
                pc = 0x5ABA27;
                continue;
            }
            0x5ABA27 => {
                edx = self.m.r32(esi.wrapping_add(0xA0));
                eax = self.m.r32(esi.wrapping_add(0xA4));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x74), (edx));
                self.m.w32(esi.wrapping_add(0x78), (eax));
                self.m.w32(esi.wrapping_add(0x94), (0));
                self.m.w32(esi.wrapping_add(0x5C), (1));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5abaa0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5abaa0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5ABAA0, 0);
        let mut pc = 0x5ABAA0u32;
        loop {
            match pc {
            0x5ABAA0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0x11A)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                self.m.w8(esp.wrapping_add(8), (0x50) as u8);
                self.m.w8(esp.wrapping_add(9), (0x4C) as u8);
                self.m.w8(esp.wrapping_add(0xA), (0x54) as u8);
                self.m.w8(esp.wrapping_add(0xB), (0x45) as u8);
                self.m.w8(esp.wrapping_add(0xC), (0) as u8);
                if fl_a != fl_b { pc = 0x5ABADD; continue; }
                pc = 0x5ABACE;
                continue;
            }
            0x5ABACE => {
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(0x11B)) as u32)) & 0xFF);
                edx = 1;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                pc = 0x5ABAE2;
                continue;
            }
            0x5ABADD => {
                edx = 0x100;
                pc = 0x5ABAE2;
                continue;
            }
            0x5ABAE2 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5ABAEA; continue; }
                pc = 0x5ABAE6;
                continue;
            }
            0x5ABAE6 => {
                fl_a = ebp; fl_b = edx;
                if fl_a <= fl_b { pc = 0x5ABB18; continue; }
                pc = 0x5ABAEA;
                continue;
            }
            0x5ABAEA => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a != fl_b { pc = 0x5ABBCB; continue; }
                pc = 0x5ABAF2;
                continue;
            }
            0x5ABAF2 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5ABB04; continue; }
                pc = 0x5ABAF9;
                continue;
            }
            0x5ABAF9 => {
                { let v = 0x6792C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABB01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5ABB01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABAA0, 0x5ABB01);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5ABB04;
                continue;
            }
            0x5ABB04 => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5ABB13; continue; }
                pc = 0x5ABB0B;
                continue;
            }
            0x5ABB0B => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABB10);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5ABB10); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABAA0, 0x5ABB10);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5ABB13;
                continue;
            }
            0x5ABB13 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABB18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5ABB18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABAA0, 0x5ABB18);
                pc = 0x5ABB18;
                continue;
            }
            0x5ABB18 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x11A)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5ABB33; continue; }
                pc = 0x5ABB21;
                continue;
            }
            0x5ABB21 => {
                edx = 0x6792EC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABB2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5ABB2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABAA0, 0x5ABB2B);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5ABB33 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(ebp.wrapping_mul(2));
                edi = esp.wrapping_add(0xC);
                self.m.w16(esi.wrapping_add(0x10C), ((ebp & 0xFFFF)) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABB48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab500(&mut r) { self.gen_bt.push(0x5ABB48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABAA0, 0x5ABB48);
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5ABBB9; continue; }
                pc = 0x5ABB4C;
                continue;
            }
            0x5ABB4C => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                let addo = 2;
                edi = edi.wrapping_add(2);
                fl_a = edi; fl_b = addo;
                pc = 0x5ABB53;
                continue;
            }
            0x5ABB53 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi.wrapping_sub(2)) as u32)) & 0xFF);
                ecx = (ecx & !0xFF) | (((self.m.r8(edi.wrapping_sub(1)) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(0x1C), ((eax & 0xFF)) as u8);
                eax = self.m.r32(esi.wrapping_add(0x50));
                fl_a = eax & eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x1D), ((ecx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x1E), ((edx & 0xFF)) as u8);
                if fl_a == 0 { pc = 0x5ABB7D; continue; }
                pc = 0x5ABB6E;
                continue;
            }
            0x5ABB6E => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABB78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5ABB78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABAA0, 0x5ABB78);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5ABBA3;
                continue;
            }
            0x5ABB7D => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5ABB8F; continue; }
                pc = 0x5ABB84;
                continue;
            }
            0x5ABB84 => {
                { let v = 0x679040; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABB8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5ABB8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABAA0, 0x5ABB8C);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5ABB8F;
                continue;
            }
            0x5ABB8F => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5ABB9E; continue; }
                pc = 0x5ABB96;
                continue;
            }
            0x5ABB96 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABB9B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5ABB9B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABAA0, 0x5ABB9B);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5ABB9E;
                continue;
            }
            0x5ABB9E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABBA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5ABBA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABAA0, 0x5ABBA3);
                pc = 0x5ABBA3;
                continue;
            }
            0x5ABBA3 => {
                edx = 3;
                ecx = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABBB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a80e0(&mut r) { self.gen_bt.push(0x5ABBB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABAA0, 0x5ABBB1);
                let addo = 3;
                edi = edi.wrapping_add(3);
                fl_a = edi; fl_b = addo;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5ABB53; continue; }
                pc = 0x5ABBB9;
                continue;
            }
            0x5ABBB9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABBBE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab5e0(&mut r) { self.gen_bt.push(0x5ABBBE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABAA0, 0x5ABBBE);
                { let v = (self.m.r32(esi.wrapping_add(0x5C)) | 2); self.m.w32(esi.wrapping_add(0x5C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x5C)); fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5ABBCB => {
                edx = 0x6792C8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABBD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5ABBD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABAA0, 0x5ABBD5);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5abbe0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5abbe0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5ABBE0, 0);
        let mut pc = 0x5ABBE0u32;
        loop {
            match pc {
            0x5ABBE0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = (((self.m.r8(esi.wrapping_add(0x5C)) as u32) & 4) & 0xFF); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0xC), (0x49) as u8);
                self.m.w8(esp.wrapping_add(0xD), (0x44) as u8);
                self.m.w8(esp.wrapping_add(0xE), (0x41) as u8);
                self.m.w8(esp.wrapping_add(0xF), (0x54) as u8);
                self.m.w8(esp.wrapping_add(0x10), (0) as u8);
                if fl_a != 0 { pc = 0x5ABD22; continue; }
                pc = 0x5ABC0D;
                continue;
            }
            0x5ABC0D => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x1AC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5ABD22; continue; }
                pc = 0x5ABC1A;
                continue;
            }
            0x5ABC1A => {
                edi = (self.m.r8(ebx) as u32);
                eax = edi;
                eax = (eax & !0xFF) | (((eax & 0xFF) & 0xF) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                if fl_a != fl_b { pc = 0x5ABCFC; continue; }
                pc = 0x5ABC29;
                continue;
            }
            0x5ABC29 => {
                ecx = edi;
                ecx = ecx & 0xF0;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x70;
                if fl_a > fl_b { pc = 0x5ABCFC; continue; }
                pc = 0x5ABC3A;
                continue;
            }
            0x5ABC3A => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 2;
                if fl_a < fl_b { pc = 0x5ABD22; continue; }
                pc = 0x5ABC45;
                continue;
            }
            0x5ABC45 => {
                edx = self.m.r32(esi.wrapping_add(0xC0));
                fl_a = edx; fl_b = 0x4000;
                if fl_a >= fl_b { pc = 0x5ABD22; continue; }
                pc = 0x5ABC57;
                continue;
            }
            0x5ABC57 => {
                ebp = self.m.r32(esi.wrapping_add(0xBC));
                fl_a = ebp; fl_b = 0x4000;
                if fl_a >= fl_b { pc = 0x5ABD22; continue; }
                pc = 0x5ABC69;
                continue;
            }
            0x5ABC69 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(0x11B)) as u32)) & 0xFF);
                eax = (self.m.r8(esi.wrapping_add(0x11E)) as u32);
                ebx = (ecx & 0xFF);
                eax = eax.wrapping_mul(ebx);
                eax = eax.wrapping_mul(ebp);
                let addo = 0xF;
                eax = eax.wrapping_add(0xF);
                fl_a = eax; fl_b = addo;
                fl_c = (eax >> (3 - 1)) & 1;
                eax = (eax >> (3 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(edx);
                fl_a = (((self.m.r8(esi.wrapping_add(0x117)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5ABCA7; continue; }
                pc = 0x5ABC91;
                continue;
            }
            0x5ABC91 => {
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = ecx & 6;
                fl_a = ecx; fl_b = 0;
                let addo = 7;
                edx = edx.wrapping_add(7);
                fl_a = edx; fl_b = addo;
                let addo = 6;
                ecx = ecx.wrapping_add(6);
                fl_a = ecx; fl_b = addo;
                fl_c = (edx >> (3 - 1)) & 1;
                edx = (edx >> (3 & 31));
                fl_a = edx; fl_b = 0;
                ecx = ecx.wrapping_mul(edx);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                pc = 0x5ABCA7;
                continue;
            }
            0x5ABCA7 => {
                fl_c = (edi >> (4 - 1)) & 1;
                edi = (edi >> (4 & 31));
                fl_a = edi; fl_b = 0;
                ecx = edi.wrapping_add(7);
                edx = 1;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                if fl_a > fl_b { pc = 0x5ABCC9; continue; }
                pc = 0x5ABCB8;
                continue;
            }
            0x5ABCB8 => {
                fl_a = edx; fl_b = 0x100;
                if fl_a < fl_b { pc = 0x5ABCC9; continue; }
                pc = 0x5ABCC0;
                continue;
            }
            0x5ABCC0 => {
                fl_c = (edx >> (1 - 1)) & 1;
                edx = (edx >> (1 & 31));
                fl_a = edx; fl_b = 0;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                fl_a = eax; fl_b = edx;
                if fl_a <= fl_b { pc = 0x5ABCB8; continue; }
                pc = 0x5ABCC9;
                continue;
            }
            0x5ABCC9 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                fl_c = ((edi as u64) >> (32 - 4)) as u32 & 1;
                edi = edi.wrapping_shl(4 & 31);
                fl_a = edi; fl_b = 0;
                edi = edi | 8;
                fl_a = edi; fl_b = 0;
                eax = edi;
                fl_a = (((self.m.r8(ebx) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5ABD22; continue; }
                pc = 0x5ABCD9;
                continue;
            }
            0x5ABCD9 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(ebx.wrapping_add(1)) as u32)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF) & 0xE0) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                edx = (ecx & 0xFF);
                self.m.w8(ebx, ((eax & 0xFF)) as u8);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                edi = 0x1F;
                { let n = ((edx as u64) << 32) | eax as u64; let d = edi as u64; if d == 0 { return Err(Gap::Insn(0x5ABCF0)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                let addo = ((0x1F) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add(0x1F)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w8(ebx.wrapping_add(1), ((ecx & 0xFF)) as u8);
                pc = 0x5ABD22;
                continue;
            }
            0x5ABCFC => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5ABD0E; continue; }
                pc = 0x5ABD03;
                continue;
            }
            0x5ABD03 => {
                { let v = 0x679324; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABD0B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5ABD0B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABBE0, 0x5ABD0B);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5ABD0E;
                continue;
            }
            0x5ABD0E => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5ABD1D; continue; }
                pc = 0x5ABD15;
                continue;
            }
            0x5ABD15 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABD1A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5ABD1A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABBE0, 0x5ABD1A);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5ABD1D;
                continue;
            }
            0x5ABD1D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABD22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5ABD22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABBE0, 0x5ABD22);
                pc = 0x5ABD22;
                continue;
            }
            0x5ABD22 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x14);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABD33);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab4a0(&mut r) { self.gen_bt.push(0x5ABD33); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABBE0, 0x5ABD33);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = (self.m.r32(esi.wrapping_add(0x5C)) | 4); self.m.w32(esi.wrapping_add(0x5C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x5C)); fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5abd50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5abd50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5ABD50, 0);
        let mut pc = 0x5ABD50u32;
        loop {
            match pc {
            0x5ABD50 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                fl_a = eax; fl_b = 3;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x24));
                self.m.w8(esp.wrapping_add(8), (0x74) as u8);
                self.m.w8(esp.wrapping_add(9), (0x52) as u8);
                self.m.w8(esp.wrapping_add(0xA), (0x4E) as u8);
                self.m.w8(esp.wrapping_add(0xB), (0x53) as u8);
                self.m.w8(esp.wrapping_add(0xC), (0) as u8);
                if fl_a != fl_b { pc = 0x5ABDB8; continue; }
                pc = 0x5ABD7B;
                continue;
            }
            0x5ABD7B => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5ABDA6; continue; }
                pc = 0x5ABD7F;
                continue;
            }
            0x5ABD7F => {
                eax = (self.m.r16(esi.wrapping_add(0x10C)) as u32);
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5ABDA6; continue; }
                pc = 0x5ABD8A;
                continue;
            }
            0x5ABD8A => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x10);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABD9B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab4a0(&mut r) { self.gen_bt.push(0x5ABD9B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABD50, 0x5ABD9B);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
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
            0x5ABDA6 => {
                edx = 0x679358;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABDB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5ABDB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABD50, 0x5ABDB0);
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
            0x5ABDB8 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5ABE59; continue; }
                pc = 0x5ABDC0;
                continue;
            }
            0x5ABDC0 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(0x11B)) as u32)) & 0xFF);
                eax = (self.m.r16(edi.wrapping_add(8)) as u32);
                edx = 1;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5ABDE7; continue; }
                pc = 0x5ABDD5;
                continue;
            }
            0x5ABDD5 => {
                edx = 0x679388;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABDDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5ABDDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABD50, 0x5ABDDF);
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
            0x5ABDE7 => {
                ecx = eax;
                fl_c = (ecx >> (8 - 1)) & 1;
                ecx = (ecx >> (8 & 31));
                fl_a = ecx; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x11), ((eax & 0xFF)) as u8);
                eax = 2;
                edi = esp.wrapping_add(8);
                self.m.w8(esp.wrapping_add(0x10), ((ecx & 0xFF)) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABE02);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab500(&mut r) { self.gen_bt.push(0x5ABE02); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABD50, 0x5ABE02);
                eax = self.m.r32(esi.wrapping_add(0x50));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5ABE18; continue; }
                pc = 0x5ABE09;
                continue;
            }
            0x5ABE09 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABE13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5ABE13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABD50, 0x5ABE13);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5ABE3E;
                continue;
            }
            0x5ABE18 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5ABE2A; continue; }
                pc = 0x5ABE1F;
                continue;
            }
            0x5ABE1F => {
                { let v = 0x679040; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABE27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5ABE27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABD50, 0x5ABE27);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5ABE2A;
                continue;
            }
            0x5ABE2A => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5ABE39; continue; }
                pc = 0x5ABE31;
                continue;
            }
            0x5ABE31 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABE36);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5ABE36); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABD50, 0x5ABE36);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5ABE39;
                continue;
            }
            0x5ABE39 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABE3E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5ABE3E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABD50, 0x5ABE3E);
                pc = 0x5ABE3E;
                continue;
            }
            0x5ABE3E => {
                edx = 2;
                ecx = esp.wrapping_add(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABE4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a80e0(&mut r) { self.gen_bt.push(0x5ABE4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABD50, 0x5ABE4C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABE51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab5e0(&mut r) { self.gen_bt.push(0x5ABE51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABD50, 0x5ABE51);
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
            0x5ABE59 => {
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x5ABED1; continue; }
                pc = 0x5ABE5E;
                continue;
            }
            0x5ABE5E => {
                eax = (self.m.r16(edi.wrapping_add(2)) as u32);
                ecx = eax;
                self.m.w8(esp.wrapping_add(0x11), ((eax & 0xFF)) as u8);
                eax = (self.m.r16(edi.wrapping_add(4)) as u32);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = (self.m.r16(edi.wrapping_add(6)) as u32);
                edx = eax;
                self.m.w8(esp.wrapping_add(0x17), ((eax & 0xFF)) as u8);
                eax = ebx;
                fl_c = (ecx >> (8 - 1)) & 1;
                ecx = (ecx >> (8 & 31));
                fl_a = ecx; fl_b = 0;
                fl_c = (edx >> (8 - 1)) & 1;
                edx = (edx >> (8 & 31));
                fl_a = edx; fl_b = 0;
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                fl_a = (((self.m.r8(esi.wrapping_add(0x11B)) as u32)) & 0xFF); fl_b = ((8) & 0xFF);
                self.m.w8(esp.wrapping_add(0x19), ((ebx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x14), ((ecx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x16), ((edx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x18), ((eax & 0xFF)) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5ABEB4; continue; }
                pc = 0x5ABE9C;
                continue;
            }
            0x5ABE9C => {
                eax = (eax & !0xFF) | (((eax & 0xFF) | (edx & 0xFF)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                eax = (eax & !0xFF) | (((eax & 0xFF) | (ecx & 0xFF)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5ABEB4; continue; }
                pc = 0x5ABEA2;
                continue;
            }
            0x5ABEA2 => {
                edx = 0x6793C8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABEAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5ABEAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABD50, 0x5ABEAC);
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
            0x5ABEB4 => {
                eax = esp.wrapping_add(0x10);
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x10);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABEC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab4a0(&mut r) { self.gen_bt.push(0x5ABEC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABD50, 0x5ABEC6);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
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
            0x5ABED1 => {
                edx = 0x679408;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABEDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9470(&mut r) { self.gen_bt.push(0x5ABEDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABD50, 0x5ABEDB);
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

    /// WA 0x5abef0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5abef0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5ABEF0, 0);
        let mut pc = 0x5ABEF0u32;
        loop {
            match pc {
            0x5ABEF0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = (self.m.r8(esi.wrapping_add(0x11F)) as u32);
                ecx = (self.m.r8(esi.wrapping_add(0x11C)) as u32);
                eax = eax.wrapping_mul(ecx);
                fl_a = eax; fl_b = 8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5ABF18; continue; }
                pc = 0x5ABF0A;
                continue;
            }
            0x5ABF0A => {
                fl_c = (eax >> (3 - 1)) & 1;
                eax = (eax >> (3 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(self.m.r32(esi.wrapping_add(0xBC)));
                ecx = eax;
                pc = 0x5ABF27;
                continue;
            }
            0x5ABF18 => {
                ecx = self.m.r32(esi.wrapping_add(0xBC));
                ecx = ecx.wrapping_mul(eax);
                let addo = 7;
                ecx = ecx.wrapping_add(7);
                fl_a = ecx; fl_b = addo;
                fl_c = (ecx >> (3 - 1)) & 1;
                ecx = (ecx >> (3 & 31));
                fl_a = ecx; fl_b = 0;
                pc = 0x5ABF27;
                continue;
            }
            0x5ABF27 => {
                ebx = ecx.wrapping_add(1);
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5ABF65; continue; }
                pc = 0x5ABF2E;
                continue;
            }
            0x5ABF2E => {
                eax = self.m.r32(esi.wrapping_add(0x1A0));
                fl_a = eax & eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5ABF3F; continue; }
                pc = 0x5ABF3A;
                continue;
            }
            0x5ABF3A => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABF3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5ABF3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABEF0, 0x5ABF3D);
                pc = 0x5ABF47;
                continue;
            }
            0x5ABF3F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABF44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5ABF44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABEF0, 0x5ABF44);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5ABF47;
                continue;
            }
            0x5ABF47 => {
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5ABF60; continue; }
                pc = 0x5ABF4D;
                continue;
            }
            0x5ABF4D => {
                fl_a = self.m.r32(esi.wrapping_add(0x60)) & 0x100000; fl_b = 0;
                if fl_a != 0 { pc = 0x5ABF60; continue; }
                pc = 0x5ABF56;
                continue;
            }
            0x5ABF56 => {
                ecx = 0x678F90;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABF60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a9440(&mut r) { self.gen_bt.push(0x5ABF60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABEF0, 0x5ABF60);
                pc = 0x5ABF60;
                continue;
            }
            0x5ABF60 => {
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5ABF67;
                continue;
            }
            0x5ABF65 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5ABF67;
                continue;
            }
            0x5ABF67 => {
                self.m.w32(esi.wrapping_add(0xE0), (eax));
                self.m.w8(eax, (0) as u8);
                fl_a = (((self.m.r8(esi.wrapping_add(0x119)) as u32) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5ABF92; continue; }
                pc = 0x5ABF79;
                continue;
            }
            0x5ABF79 => {
                ecx = self.m.r32(esi.wrapping_add(0xCC));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABF89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab210(&mut r) { self.gen_bt.push(0x5ABF89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABEF0, 0x5ABF89);
                self.m.w32(esi.wrapping_add(0xE4), (eax));
                self.m.w8(eax, (1) as u8);
                pc = 0x5ABF92;
                continue;
            }
            0x5ABF92 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x119)) as u32) & 0xE0) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5AC012; continue; }
                pc = 0x5ABF9B;
                continue;
            }
            0x5ABF9B => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABFA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab1b0(&mut r) { self.gen_bt.push(0x5ABFA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABEF0, 0x5ABFA3);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(esi.wrapping_add(0x119)) as u32) & 0x20) & 0xFF); fl_b = 0;
                self.m.w32(esi.wrapping_add(0xDC), (eax));
                if fl_a == 0 { pc = 0x5ABFCE; continue; }
                pc = 0x5ABFB5;
                continue;
            }
            0x5ABFB5 => {
                ecx = self.m.r32(esi.wrapping_add(0xCC));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABFC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab210(&mut r) { self.gen_bt.push(0x5ABFC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABEF0, 0x5ABFC5);
                self.m.w32(esi.wrapping_add(0xE8), (eax));
                self.m.w8(eax, (2) as u8);
                pc = 0x5ABFCE;
                continue;
            }
            0x5ABFCE => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x119)) as u32) & 0x40) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5ABFF0; continue; }
                pc = 0x5ABFD7;
                continue;
            }
            0x5ABFD7 => {
                ecx = self.m.r32(esi.wrapping_add(0xCC));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5ABFE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab210(&mut r) { self.gen_bt.push(0x5ABFE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABEF0, 0x5ABFE7);
                self.m.w32(esi.wrapping_add(0xEC), (eax));
                self.m.w8(eax, (3) as u8);
                pc = 0x5ABFF0;
                continue;
            }
            0x5ABFF0 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x119)) as u32) & 0x80) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5AC012; continue; }
                pc = 0x5ABFF9;
                continue;
            }
            0x5ABFF9 => {
                ecx = self.m.r32(esi.wrapping_add(0xCC));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC009);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab210(&mut r) { self.gen_bt.push(0x5AC009); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5ABEF0, 0x5AC009);
                self.m.w32(esi.wrapping_add(0xF0), (eax));
                self.m.w8(eax, (4) as u8);
                pc = 0x5AC012;
                continue;
            }
            0x5AC012 => {
                edx = self.m.r32(esi.wrapping_add(0xC0));
                eax = self.m.r32(esi.wrapping_add(0xBC));
                ecx = self.m.r32(esi.wrapping_add(0xA4));
                self.m.w32(esi.wrapping_add(0xC4), (edx));
                edx = self.m.r32(esi.wrapping_add(0xA0));
                self.m.w32(esi.wrapping_add(0xC8), (eax));
                self.m.w32(esi.wrapping_add(0x78), (ecx));
                self.m.w32(esi.wrapping_add(0x74), (edx));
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

}
