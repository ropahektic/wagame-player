//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x40c1c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40c1c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40C1C0, 0);
        let mut pc = 0x40C1C0u32;
        loop {
            match pc {
            0x40C1C0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                fl_a = self.m.r32(ebp.wrapping_add(0xA4)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x40C22E; continue; }
                pc = 0x40C1D1;
                continue;
            }
            0x40C1D1 => {
                eax = self.m.r32(ebp.wrapping_add(0xA0));
                edi = self.m.r32(eax);
                esi = ebp.wrapping_add(0x9C);
                pc = 0x40C1E0;
                continue;
            }
            0x40C1E0 => {
                fl_a = esi & esi; fl_b = 0;
                ebx = self.m.r32(esi.wrapping_add(4));
                if fl_a == 0 { pc = 0x40C1EB; continue; }
                pc = 0x40C1E7;
                continue;
            }
            0x40C1E7 => {
                fl_a = esi; fl_b = esi;
                if fl_a == fl_b { pc = 0x40C1F0; continue; }
                pc = 0x40C1EB;
                continue;
            }
            0x40C1EB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C1F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40C1F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C1C0, 0x40C1F0);
                pc = 0x40C1F0;
                continue;
            }
            0x40C1F0 => {
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x40C22E; continue; }
                pc = 0x40C1F4;
                continue;
            }
            0x40C1F4 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x40C1FD; continue; }
                pc = 0x40C1F8;
                continue;
            }
            0x40C1F8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C1FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40C1FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C1C0, 0x40C1FD);
                pc = 0x40C1FD;
                continue;
            }
            0x40C1FD => {
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(4));
                if fl_a != fl_b { pc = 0x40C207; continue; }
                pc = 0x40C202;
                continue;
            }
            0x40C202 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C207);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40C207); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C1C0, 0x40C207);
                pc = 0x40C207;
                continue;
            }
            0x40C207 => {
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x40C220; continue; }
                pc = 0x40C20D;
                continue;
            }
            0x40C20D => {
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(4));
                if fl_a != fl_b { pc = 0x40C217; continue; }
                pc = 0x40C212;
                continue;
            }
            0x40C212 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C217);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40C217); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C1C0, 0x40C217);
                pc = 0x40C217;
                continue;
            }
            0x40C217 => {
                ecx = self.m.r32(edi.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C220);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40bf60(&mut r) { self.gen_bt.push(0x40C220); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C1C0, 0x40C220);
                pc = 0x40C220;
                continue;
            }
            0x40C220 => {
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(4));
                if fl_a != fl_b { pc = 0x40C22A; continue; }
                pc = 0x40C225;
                continue;
            }
            0x40C225 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C22A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40C22A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C1C0, 0x40C22A);
                pc = 0x40C22A;
                continue;
            }
            0x40C22A => {
                edi = self.m.r32(edi);
                pc = 0x40C1E0;
                continue;
            }
            0x40C22E => {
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

    /// WA 0x40c240 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40c240(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40C240, 0);
        let mut pc = 0x40C240u32;
        loop {
            match pc {
            0x40C240 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0xA8)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x40C315; continue; }
                pc = 0x40C255;
                continue;
            }
            0x40C255 => {
                eax = self.m.r32(0x6B2DA8);
                ecx = self.m.r32(eax.wrapping_add(0x168));
                edx = self.m.r32(eax.wrapping_add(0x16C));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                let tgt = self.m.r32(0x61A614);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C274);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C274); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C240, 0x40C274);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40C292; continue; }
                pc = 0x40C278;
                continue;
            }
            0x40C278 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x20)); fl_b = eax;
                if fl_a == fl_b { pc = 0x40C292; continue; }
                pc = 0x40C280;
                continue;
            }
            0x40C280 => {
                edx = self.m.r32(esi.wrapping_add(0xA8));
                ecx = self.m.r32(edx.wrapping_add(0x5C));
                fl_a = self.m.r32(ecx.wrapping_add(0x20)); fl_b = eax;
                if fl_a != fl_b { pc = 0x40C315; continue; }
                pc = 0x40C292;
                continue;
            }
            0x40C292 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C2A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40bbb0(&mut r) { self.gen_bt.push(0x40C2A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C240, 0x40C2A4);
                ecx = self.m.r32(esi.wrapping_add(0xA8));
                edi = self.m.r32(0x7A03EC);
                fl_a = edi; fl_b = ecx;
                if fl_a == fl_b { pc = 0x40C2DF; continue; }
                pc = 0x40C2B4;
                continue;
            }
            0x40C2B4 => {
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x40C315; continue; }
                pc = 0x40C2B8;
                continue;
            }
            0x40C2B8 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x10C)); fl_b = esi;
                if fl_a != fl_b { pc = 0x40C315; continue; }
                pc = 0x40C2C0;
                continue;
            }
            0x40C2C0 => {
                self.m.w32(0x7A03EC, (ecx));
                self.m.w8(0x7A03D9, (0) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C2D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_41bcd0(&mut r) { self.gen_bt.push(0x40C2D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C240, 0x40C2D2);
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x40C315; continue; }
                pc = 0x40C2D6;
                continue;
            }
            0x40C2D6 => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C2DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_41bcd0(&mut r) { self.gen_bt.push(0x40C2DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C240, 0x40C2DD);
                pc = 0x40C315;
                continue;
            }
            0x40C2DF => {
                fl_a = (((self.m.r8(0x7A03D9) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x40C315; continue; }
                pc = 0x40C2E8;
                continue;
            }
            0x40C2E8 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x40C37D; continue; }
                pc = 0x40C2F0;
                continue;
            }
            0x40C2F0 => {
                self.m.w32(0x7A03EC, (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C2FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_41bcd0(&mut r) { self.gen_bt.push(0x40C2FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C240, 0x40C2FA);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x40C2FC;
                continue;
            }
            0x40C2FC => {
                eax = self.m.r32(esi.wrapping_add(0xA8));
                fl_a = ecx; fl_b = eax;
                if fl_a != fl_b { pc = 0x40C315; continue; }
                pc = 0x40C306;
                continue;
            }
            0x40C306 => {
                ecx = self.m.r32(eax.wrapping_add(0x20));
                self.m.w8(0x7A03D9, (1) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C315);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4e4350(&mut r) { self.gen_bt.push(0x40C315); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C240, 0x40C315);
                pc = 0x40C315;
                continue;
            }
            0x40C315 => {
                fl_a = self.m.r32(esi.wrapping_add(0xA4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x40C385; continue; }
                pc = 0x40C31E;
                continue;
            }
            0x40C31E => {
                eax = self.m.r32(esi.wrapping_add(0xA0));
                edi = self.m.r32(eax);
                let addo = 0x9C;
                esi = esi.wrapping_add(0x9C);
                fl_a = esi; fl_b = addo;
                pc = 0x40C330;
                continue;
            }
            0x40C330 => {
                fl_a = esi & esi; fl_b = 0;
                ebp = self.m.r32(esi.wrapping_add(4));
                if fl_a == 0 { pc = 0x40C33B; continue; }
                pc = 0x40C337;
                continue;
            }
            0x40C337 => {
                fl_a = esi; fl_b = esi;
                if fl_a == fl_b { pc = 0x40C340; continue; }
                pc = 0x40C33B;
                continue;
            }
            0x40C33B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C340);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40C340); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C240, 0x40C340);
                pc = 0x40C340;
                continue;
            }
            0x40C340 => {
                fl_a = edi; fl_b = ebp;
                if fl_a == fl_b { pc = 0x40C385; continue; }
                pc = 0x40C344;
                continue;
            }
            0x40C344 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x40C34D; continue; }
                pc = 0x40C348;
                continue;
            }
            0x40C348 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C34D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40C34D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C240, 0x40C34D);
                pc = 0x40C34D;
                continue;
            }
            0x40C34D => {
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(4));
                if fl_a != fl_b { pc = 0x40C357; continue; }
                pc = 0x40C352;
                continue;
            }
            0x40C352 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C357);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40C357); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C240, 0x40C357);
                pc = 0x40C357;
                continue;
            }
            0x40C357 => {
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x40C36F; continue; }
                pc = 0x40C35D;
                continue;
            }
            0x40C35D => {
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(4));
                if fl_a != fl_b { pc = 0x40C367; continue; }
                pc = 0x40C362;
                continue;
            }
            0x40C362 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C367);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40C367); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C240, 0x40C367);
                pc = 0x40C367;
                continue;
            }
            0x40C367 => {
                ecx = self.m.r32(edi.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C36F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40c240(&mut r) { self.gen_bt.push(0x40C36F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C240, 0x40C36F);
                pc = 0x40C36F;
                continue;
            }
            0x40C36F => {
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(4));
                if fl_a != fl_b { pc = 0x40C379; continue; }
                pc = 0x40C374;
                continue;
            }
            0x40C374 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C379);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40C379); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C240, 0x40C379);
                pc = 0x40C379;
                continue;
            }
            0x40C379 => {
                edi = self.m.r32(edi);
                pc = 0x40C330;
                continue;
            }
            0x40C37D => {
                ecx = eax.wrapping_sub(0x54);
                pc = 0x40C2FC;
                continue;
            }
            0x40C385 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x40c430 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40c430(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40C430, 0);
        let mut pc = 0x40C430u32;
        loop {
            match pc {
            0x40C430 => {
                eax = self.m.r32(esp.wrapping_add(8));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx.wrapping_add(0xC);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x98), (eax));
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C44C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C44C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C430, 0x40C44C);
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

    /// WA 0x40c460 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40c460(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40C460, 0);
        let mut pc = 0x40C460u32;
        loop {
            match pc {
            0x40C460 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                eax = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = eax & eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if fl_a != 0 { pc = 0x40C47A; continue; }
                pc = 0x40C477;
                continue;
            }
            0x40C477 => {
                eax = ecx.wrapping_add(0xC);
                pc = 0x40C47A;
                continue;
            }
            0x40C47A => {
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(eax);
                esi = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(eax.wrapping_add(0xC));
                edi = ecx;
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                if fl_a != fl_b { pc = 0x40C48E; continue; }
                pc = 0x40C48B;
                continue;
            }
            0x40C48B => {
                ecx = edx.wrapping_add(8);
                pc = 0x40C48E;
                continue;
            }
            0x40C48E => {
                edi = eax;
                fl_a = edi; fl_b = esi;
                edi = edi.wrapping_sub(esi);
                if fl_a != fl_b { pc = 0x40C497; continue; }
                pc = 0x40C494;
                continue;
            }
            0x40C494 => {
                eax = esi.wrapping_add(8);
                pc = 0x40C497;
                continue;
            }
            0x40C497 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x40C590; continue; }
                pc = 0x40C4A1;
                continue;
            }
            0x40C4A1 => {
                ebx = eax;
                fl_a = ebx; fl_b = esi;
                ebx = ebx.wrapping_sub(esi);
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                pc = 0x40C4AB;
                continue;
            }
            0x40C4AB => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C4B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x40C4B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C460, 0x40C4B2);
                edi = 0;
                fl_a = 0; fl_b = 0;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x40C4C6; continue; }
                pc = 0x40C4BB;
                continue;
            }
            0x40C4BB => {
                self.m.w32(eax.wrapping_add(4), (edi));
                self.m.w32(eax, (0x643F64));
                edi = eax;
                pc = 0x40C4C6;
                continue;
            }
            0x40C4C6 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                esi = self.m.r32(eax.wrapping_add(0x90));
                fl_a = 0; fl_b = esi;
                esi = 0u32.wrapping_sub(esi);
                esi = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                esi = esi & 0x10;
                fl_a = esi; fl_b = 0;
                esi = esi | self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esi; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                if fl_a != fl_b { pc = 0x40C4F4; continue; }
                pc = 0x40C4E4;
                continue;
            }
            0x40C4E4 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C4F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C4F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C460, 0x40C4F1);
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x40C4F4;
                continue;
            }
            0x40C4F4 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C509);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C509); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C460, 0x40C509);
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0;
                if fl_a != fl_b { pc = 0x40C59E; continue; }
                pc = 0x40C514;
                continue;
            }
            0x40C514 => {
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x40C52A; continue; }
                pc = 0x40C51A;
                continue;
            }
            0x40C51A => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C527);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C527); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C460, 0x40C527);
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x40C52A;
                continue;
            }
            0x40C52A => {
                ecx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x28));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x34);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C540);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C540); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C460, 0x40C540);
                esi = self.m.r32(esp.wrapping_add(0x10));
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x6C;
                esi = esi.wrapping_add(0x6C);
                fl_a = esi; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C551);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_402e90(&mut r) { self.gen_bt.push(0x40C551); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C460, 0x40C551);
                edx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = self.m.r32(edx.wrapping_add(0x90)); fl_b = 0;
                if fl_a == fl_b { pc = 0x40C586; continue; }
                pc = 0x40C55E;
                continue;
            }
            0x40C55E => {
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x40C574; continue; }
                pc = 0x40C564;
                continue;
            }
            0x40C564 => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C571);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C571); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C460, 0x40C571);
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x40C574;
                continue;
            }
            0x40C574 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C586);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C586); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C460, 0x40C586);
                pc = 0x40C586;
                continue;
            }
            0x40C586 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 1;
                { let v = (self.m.r32(ebp.wrapping_add(8)).wrapping_sub(1)); self.m.w32(ebp.wrapping_add(8), v); }
                if fl_a != fl_b { pc = 0x40C4AB; continue; }
                pc = 0x40C590;
                continue;
            }
            0x40C590 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x40C59E => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C5A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C5A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C460, 0x40C5A8);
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
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x40c5c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40c5c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40C5C0, 0);
        let mut pc = 0x40C5C0u32;
        loop {
            match pc {
            0x40C5C0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x70));
                fl_a = eax & eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != 0 { pc = 0x40C5CF; continue; }
                pc = 0x40C5CB;
                continue;
            }
            0x40C5CB => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x40C5D7;
                continue;
            }
            0x40C5CF => {
                edi = self.m.r32(esi.wrapping_add(0x74));
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                fl_c = (((edi as i32) >> (2 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (2 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                pc = 0x40C5D7;
                continue;
            }
            0x40C5D7 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(4));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C5DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C5DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C5C0, 0x40C5DE);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C5E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C5E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C5C0, 0x40C5E7);
                ecx = self.m.r32(esi.wrapping_add(0x98));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(esi.wrapping_add(0x88), (0));
                self.m.w32(esi.wrapping_add(0x8C), (0));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C60C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C60C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C5C0, 0x40C60C);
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

    /// WA 0x40c610 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40c610(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40C610, 0);
        let mut pc = 0x40C610u32;
        loop {
            match pc {
            0x40C610 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ebx & ebx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(8));
                if fl_a == 0 { pc = 0x40C738; continue; }
                pc = 0x40C62A;
                continue;
            }
            0x40C62A => {
                ecx = self.m.r32(edi.wrapping_add(8));
                edx = self.m.r32(ecx.wrapping_add(0x20));
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A620);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C63C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C63C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C610, 0x40C63C);
                eax = self.m.r32(edi.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A634);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C649);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C649); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C610, 0x40C649);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C64F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x40C64F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C610, 0x40C64F);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x40C738; continue; }
                pc = 0x40C659;
                continue;
            }
            0x40C659 => {
                edx = self.m.r32(esi.wrapping_add(0x20));
                edi = self.m.r32(0x61A694);
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C66A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C66A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C610, 0x40C66A);
                ecx = self.m.r32(esi.wrapping_add(0x20));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C675);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C675); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C610, 0x40C675);
                eax = self.m.r32(esp.wrapping_add(0x10));
                eax = eax.wrapping_mul(4).wrapping_add(2);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = (ebx & 0xFF);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x40C684)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_c = (ebx >> (8 - 1)) & 1;
                ebx = (ebx >> (8 & 31));
                fl_a = ebx; fl_b = 0;
                edi = (ebx & 0xFF);
                self.m.w32(esp.wrapping_add(0xC), (edi));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_mul(4).wrapping_add(2);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_mul(8).wrapping_add(4);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x40C6AD)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_c = (((esi as i32) >> (2 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (2 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                eax = eax.wrapping_mul(8).wrapping_add(4);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_mul(4).wrapping_add(2);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x40C6D1)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_c = (((edi as i32) >> (3 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (3 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                eax = eax.wrapping_mul(4).wrapping_add(2);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x20));
                eax = eax.wrapping_mul(8).wrapping_add(4);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esp.wrapping_add(0x10)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x40C6F5)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                eax = eax.wrapping_mul(8).wrapping_add(4);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(ebp.wrapping_add(8));
                ebx = self.m.r32(edx.wrapping_add(8));
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(edx.wrapping_add(8), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C730);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c6400(&mut r) { self.gen_bt.push(0x40C730); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C610, 0x40C730);
                edx = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(edx.wrapping_add(8), (ebx));
                edi = edx;
                pc = 0x40C738;
                continue;
            }
            0x40C738 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C741);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C741); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C610, 0x40C741);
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

    /// WA 0x40c750 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40c750(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40C750, 0);
        let mut pc = 0x40C750u32;
        loop {
            match pc {
            0x40C750 => {
                fl_a = esp; fl_b = 0x2C;
                esp = esp.wrapping_sub(0x2C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ebx = self.m.r32(esi.wrapping_add(0x94));
                fl_a = ebx & ebx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x40C784; continue; }
                pc = 0x40C763;
                continue;
            }
            0x40C763 => {
                ecx = self.m.r32(ebx.wrapping_add(0x94));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x40C7E6; continue; }
                pc = 0x40C76D;
                continue;
            }
            0x40C76D => {
                eax = self.m.r32(ebx.wrapping_add(0x70));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40C77E; continue; }
                pc = 0x40C774;
                continue;
            }
            0x40C774 => {
                edx = self.m.r32(ebx.wrapping_add(0x74));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x40C7E6; continue; }
                pc = 0x40C77E;
                continue;
            }
            0x40C77E => {
                ebx = ecx;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x40C763; continue; }
                pc = 0x40C784;
                continue;
            }
            0x40C784 => {
                edi = self.m.r32(0x61A648);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C798);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C798); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C750, 0x40C798);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C7A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C7A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C750, 0x40C7A6);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C7B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C7B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C750, 0x40C7B4);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x3C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C7C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C7C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C750, 0x40C7C2);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x4C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C7D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C7D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C750, 0x40C7D0);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x5C;
                esi = esi.wrapping_add(0x5C);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C7DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C7DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C750, 0x40C7DE);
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
            0x40C7E6 => {
                edx = self.m.r32(ebx.wrapping_add(0x18));
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x10));
                edx = edx.wrapping_sub(self.m.r32(ebx.wrapping_add(0x10)));
                eax = self.m.r32(ebx.wrapping_add(0x14));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0xC));
                eax = eax.wrapping_sub(self.m.r32(ebx.wrapping_add(0xC)));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esi.wrapping_add(0x2C);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A648);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C802);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C802); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C750, 0x40C802);
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = self.m.r32(ecx.wrapping_add(0x20));
                edi = esi.wrapping_add(0xC);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A620);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C813);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C813); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C750, 0x40C813);
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = self.m.r32(ecx.wrapping_add(0x20));
                eax = esi.wrapping_add(0x5C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A608);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C824);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C824); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C750, 0x40C824);
                ecx = self.m.r32(esi.wrapping_add(0x94));
                edx = self.m.r32(ecx.wrapping_add(8));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A620);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C83C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C83C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C750, 0x40C83C);
                ecx = self.m.r32(edi);
                edx = self.m.r32(edi.wrapping_add(4));
                eax = esi.wrapping_add(0x1C);
                self.m.w32(eax, (ecx));
                ecx = self.m.r32(edi.wrapping_add(8));
                self.m.w32(eax.wrapping_add(4), (edx));
                edx = self.m.r32(edi.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(8), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0xC), (edx));
                edx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C86A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C86A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C750, 0x40C86A);
                ecx = self.m.r32(0x6B3908);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x40C87A; continue; }
                pc = 0x40C874;
                continue;
            }
            0x40C874 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C87A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ca4a4(&mut r) { self.gen_bt.push(0x40C87A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C750, 0x40C87A);
                pc = 0x40C87A;
                continue;
            }
            0x40C87A => {
                eax = self.m.r32(edi);
                ecx = self.m.r32(edi.wrapping_add(4));
                edx = self.m.r32(edi.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(edi.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                ecx = self.m.r32(ebx.wrapping_add(0x10));
                edx = self.m.r32(ebx.wrapping_add(0xC));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C8AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40C8AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C750, 0x40C8AC);
                ebp = self.m.r32(ebp);
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x40C96D; continue; }
                pc = 0x40C8B9;
                continue;
            }
            0x40C8B9 => {
                eax = self.m.r32(esi.wrapping_add(0x34));
                edx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x40C96D; continue; }
                pc = 0x40C8C8;
                continue;
            }
            0x40C8C8 => {
                edi = self.m.r32(esi.wrapping_add(0x30));
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x40C96D; continue; }
                pc = 0x40C8D5;
                continue;
            }
            0x40C8D5 => {
                eax = self.m.r32(esi.wrapping_add(0x38));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x40C96D; continue; }
                pc = 0x40C8E4;
                continue;
            }
            0x40C8E4 => {
                fl_a = edx; fl_b = ebp;
                self.m.w32(esi.wrapping_add(0x84), (0));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x40C8F4; continue; }
                pc = 0x40C8F2;
                continue;
            }
            0x40C8F2 => {
                edx = ebp;
                pc = 0x40C8F4;
                continue;
            }
            0x40C8F4 => {
                fl_a = ecx; fl_b = edi;
                self.m.w32(esi.wrapping_add(0x4C), (edx));
                edx = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x40C8FF; continue; }
                pc = 0x40C8FD;
                continue;
            }
            0x40C8FD => {
                edx = edi;
                pc = 0x40C8FF;
                continue;
            }
            0x40C8FF => {
                ecx = self.m.r32(esi.wrapping_add(0x34));
                self.m.w32(esi.wrapping_add(0x50), (edx));
                edx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x40C90F; continue; }
                pc = 0x40C90D;
                continue;
            }
            0x40C90D => {
                ecx = edx;
                pc = 0x40C90F;
                continue;
            }
            0x40C90F => {
                self.m.w32(esi.wrapping_add(0x54), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x40C91C; continue; }
                pc = 0x40C91A;
                continue;
            }
            0x40C91A => {
                eax = ecx;
                pc = 0x40C91C;
                continue;
            }
            0x40C91C => {
                self.m.w32(esi.wrapping_add(0x58), (eax));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x40C92F; continue; }
                pc = 0x40C929;
                continue;
            }
            0x40C929 => {
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x18));
                ebp = ebp.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                ecx = ebp;
                pc = 0x40C92F;
                continue;
            }
            0x40C92F => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x40C93B; continue; }
                pc = 0x40C937;
                continue;
            }
            0x40C937 => {
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                eax = edi;
                pc = 0x40C93B;
                continue;
            }
            0x40C93B => {
                edx = self.m.r32(esi.wrapping_add(0x58));
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x50));
                edx = edx.wrapping_sub(self.m.r32(esi.wrapping_add(0x50)));
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x54));
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x4C));
                edx = edx.wrapping_sub(self.m.r32(esi.wrapping_add(0x4C)));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x3C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40C957);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4038b0(&mut r) { self.gen_bt.push(0x40C957); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C750, 0x40C957);
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x88), (eax));
                self.m.w32(ebx.wrapping_add(0x8C), (eax));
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
            0x40C96D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x84), (1));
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

    /// WA 0x40c9f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40c9f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40C9F0, 0);
        let mut pc = 0x40C9F0u32;
        loop {
            match pc {
            0x40C9F0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0x94)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x40CA07; continue; }
                pc = 0x40C9FD;
                continue;
            }
            0x40C9FD => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x40CA07 => {
                eax = self.m.r32(0x7A03DC);
                self.m.w32(esi.wrapping_add(4), (eax));
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x40CA29; continue; }
                pc = 0x40CA17;
                continue;
            }
            0x40CA17 => {
                eax = self.m.r32(0x6B2DA8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40CA27; continue; }
                pc = 0x40CA20;
                continue;
            }
            0x40CA20 => {
                let addo = 0xA4;
                eax = eax.wrapping_add(0xA4);
                fl_a = eax; fl_b = addo;
                pc = 0x40CA29;
                continue;
            }
            0x40CA27 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x40CA29;
                continue;
            }
            0x40CA29 => {
                edi = self.m.r32(esp.wrapping_add(0xC));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x94), (eax));
                if fl_a == 0 { pc = 0x40CA40; continue; }
                pc = 0x40CA37;
                continue;
            }
            0x40CA37 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CA3E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40bb60(&mut r) { self.gen_bt.push(0x40CA3E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C9F0, 0x40CA3E);
                pc = 0x40CA53;
                continue;
            }
            0x40CA40 => {
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x14), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CA53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404660(&mut r) { self.gen_bt.push(0x40CA53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C9F0, 0x40CA53);
                pc = 0x40CA53;
                continue;
            }
            0x40CA53 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CA5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c6336(&mut r) { self.gen_bt.push(0x40CA5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C9F0, 0x40CA5B);
                ecx = self.m.r32(esi.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (eax >> (5 - 1)) & 1;
                eax = (eax >> (5 & 31));
                fl_a = eax; fl_b = 0;
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x90), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CA75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c637a(&mut r) { self.gen_bt.push(0x40CA75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C9F0, 0x40CA75);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CA7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40c610(&mut r) { self.gen_bt.push(0x40CA7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C9F0, 0x40CA7C);
                edx = self.m.r32(esi);
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CA8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CA8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40C9F0, 0x40CA8C);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x40cca0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40cca0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40CCA0, 0);
        let mut pc = 0x40CCA0u32;
        loop {
            match pc {
            0x40CCA0 => {
                ecx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CCAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404820(&mut r) { self.gen_bt.push(0x40CCAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CCA0, 0x40CCAA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40CCB0; continue; }
                pc = 0x40CCAE;
                continue;
            }
            0x40CCAE => {
                self.m.w32(eax, (eax));
                pc = 0x40CCB0;
                continue;
            }
            0x40CCB0 => {
                ecx = eax.wrapping_add(4);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x40CCB9; continue; }
                pc = 0x40CCB7;
                continue;
            }
            0x40CCB7 => {
                self.m.w32(ecx, (eax));
                pc = 0x40CCB9;
                continue;
            }
            0x40CCB9 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x40ccc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40ccc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40CCC0, 0);
        let mut pc = 0x40CCC0u32;
        loop {
            match pc {
            0x40CCC0 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(ecx);
                self.m.w32(ecx, (ecx));
                ecx = self.m.r32(esi.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(4), (ecx));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(4));
                self.m.w32(esi.wrapping_add(8), (0));
                if fl_a == fl_b { pc = 0x40CCF3; continue; }
                pc = 0x40CCD9;
                continue;
            }
            0x40CCD9 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x40CCE0;
                continue;
            }
            0x40CCE0 => {
                edi = self.m.r32(eax);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CCE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x40CCE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CCC0, 0x40CCE8);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(4));
                eax = edi;
                if fl_a != fl_b { pc = 0x40CCE0; continue; }
                pc = 0x40CCF2;
                continue;
            }
            0x40CCF2 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x40CCF3;
                continue;
            }
            0x40CCF3 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x40ce20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40ce20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40CE20, 0);
        let mut pc = 0x40CE20u32;
        loop {
            match pc {
            0x40CE20 => {
                eax = self.m.r32(esp.wrapping_add(4));
                self.m.w32(esi.wrapping_add(0x40), (eax));
                eax = self.m.r32(esi.wrapping_add(0x4A4));
                fl_a = esp; fl_b = 0x28;
                esp = esp.wrapping_sub(0x28);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40CE45; continue; }
                pc = 0x40CE34;
                continue;
            }
            0x40CE34 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CE3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CE3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CE3B);
                self.m.w32(esi.wrapping_add(0x4A4), (0));
                pc = 0x40CE45;
                continue;
            }
            0x40CE45 => {
                fl_a = self.m.r32(0x88E3EC); fl_b = 0;
                if fl_a == fl_b { pc = 0x40D07F; continue; }
                pc = 0x40CE52;
                continue;
            }
            0x40CE52 => {
                fl_a = self.m.r32(esi.wrapping_add(0x498)); fl_b = 0;
                if fl_a == fl_b { pc = 0x40D05A; continue; }
                pc = 0x40CE5F;
                continue;
            }
            0x40CE5F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5FC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CE6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CE6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CE6A);
                ecx = self.m.r32(esi.wrapping_add(0x4A0));
                edx = self.m.r32(esi.wrapping_add(0x49C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                let tgt = self.m.r32(0x61A074);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CE86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CE86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CE86);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(esi.wrapping_add(0x49C));
                self.m.w32(0x6AC9F4, (eax));
                ecx = self.m.r32(esi.wrapping_add(0x4A0));
                self.m.w32(0x6AC9F8, (ecx));
                edx = self.m.r32(esi.wrapping_add(0x49C));
                let addo = 3;
                edx = edx.wrapping_add(3);
                fl_a = edx; fl_b = addo;
                edx = edx & 0xFFFFFFFC;
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_mul(self.m.r32(esi.wrapping_add(0x4A0)));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                { let v = 0x6AC9F0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x6ACA04, (edx));
                let tgt = self.m.r32(0x61A060);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CED2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CED2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CED2);
                ebx = self.m.r32(0x61A064);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CEDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CEDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CEDF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax;
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CEE4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CEE4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CEE4);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                let tgt = self.m.r32(0x61A064);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CEED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CEED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CEED);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x5C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A060);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CF07);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CF07); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CF07);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = (self.m.r16(esi.wrapping_add(0x6A)) as u32);
                eax = eax.wrapping_mul(self.m.r32(esi.wrapping_add(0x64)));
                eax = eax.wrapping_mul(self.m.r32(esi.wrapping_add(0x60)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x498));
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CF32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x40CF32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CF32);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A054);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CF41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CF41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CF41);
                eax = self.m.r32(esi.wrapping_add(0x7C));
                edx = esi.wrapping_add(0x98);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A078);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CF55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CF55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CF55);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A054);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CF61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CF61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CF61);
                edx = self.m.r32(esi.wrapping_add(0x4A0));
                eax = self.m.r32(esi.wrapping_add(0x49C));
                { let v = 0x42; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A05C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CF82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CF82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CF82);
                ecx = self.m.r32(esp.wrapping_add(0x38));
                { let v = 0xCC0020; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A05C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CFA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CFA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CFA1);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(0x61A06C);
                let tgt = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CFAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CFAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CFAA);
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A068);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CFB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CFB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CFB5);
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A054);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CFC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CFC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CFC5);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A058);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CFCE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CFCE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CFCE);
                edx = self.m.r32(esi.wrapping_add(0x4A0));
                eax = self.m.r32(esi.wrapping_add(0x49C));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = 0xCC0020; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A05C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CFF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CFF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CFF5);
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CFFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CFFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CFFC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40CFFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40CFFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40CFFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5E4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40D008);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40D008); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40D008);
                eax = self.m.r32(esp.wrapping_add(0x38));
                ecx = self.m.r32(eax.wrapping_mul(8).wrapping_add(0x6AC678));
                edx = self.m.r32(eax.wrapping_mul(8).wrapping_add(0x6AC67C));
                edi = self.m.r32(esp.wrapping_add(0x14));
                ebx = self.m.r32(esp.wrapping_add(0x18));
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (0));
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                self.m.w32(esp.wrapping_add(0x30), (edi));
                self.m.w32(esp.wrapping_add(0x34), (ebx));
                let tgt = self.m.r32(0x61A5F4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40D045);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40D045); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40D045);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(0x61A068);
                self.m.w32(esi.wrapping_add(0x4A4), (eax));
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40D054);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40D054); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40D054);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40D057);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40D057); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40D057);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x40D05A;
                continue;
            }
            0x40D05A => {
                fl_a = self.m.r32(0x88E3EC); fl_b = 0;
                if fl_a == fl_b { pc = 0x40D07F; continue; }
                pc = 0x40D063;
                continue;
            }
            0x40D063 => {
                fl_a = self.m.r32(0x7C0A1C); fl_b = 0;
                if fl_a != fl_b { pc = 0x40D07F; continue; }
                pc = 0x40D06C;
                continue;
            }
            0x40D06C => {
                ecx = self.m.r32(esi.wrapping_add(0x4A4));
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(4), (ecx));
                pc = self.m.r32(0x61A5E0);
                continue;
            }
            0x40D07F => {
                { let v = 0x7F00; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5F0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40D08C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40D08C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40CE20, 0x40D08C);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(4), (eax));
                pc = self.m.r32(0x61A5E0);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x40d3c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40d3c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40D3C0, 0);
        let mut pc = 0x40D3C0u32;
        loop {
            match pc {
            0x401000 => {
                fl_a = eax; fl_b = 0x50;
                if fl_a > fl_b { pc = 0x401018; continue; }
                pc = 0x401005;
                continue;
            }
            0x401005 => {
                ecx = (self.m.r8(eax.wrapping_add(0x401030)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x401020));
                continue;
            }
            0x401013 => {
                pc = 0x5C0BAD;
                continue;
            }
            0x401018 => {
                pc = 0x5C0BE1;
                continue;
            }
            0x40101D => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x40D3C0 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40D3D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d11ff(&mut r) { self.gen_bt.push(0x40D3D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40D3C0, 0x40D3D9);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x401000;
                continue;
            }
            0x5C0BAD => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x680018; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (0x695180));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0BC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x5C0BC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40D3C0, 0x5C0BC6);
                return Err(Gap::Insn(0x5C0BC6));
            }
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
                self.m.ctx = (0x40D3C0, 0x5C0BFA);
                return Err(Gap::Insn(0x5C0BFA));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x40f940 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40f940(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40F940, 0);
        let mut pc = 0x40F940u32;
        loop {
            match pc {
            0x40F940 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x18));
                esi = edi.wrapping_add(eax.wrapping_mul(1));
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_sub(8));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
                ecx = 1;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0xC));
                ecx = ecx.wrapping_sub(self.m.r32(eax.wrapping_add(0xC)));
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                ecx = ecx | edx;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x40F970; continue; }
                pc = 0x40F968;
                continue;
            }
            0x40F968 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40F970);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401f40(&mut r) { self.gen_bt.push(0x40F970); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40F940, 0x40F970);
                pc = 0x40F970;
                continue;
            }
            0x40F970 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ebx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40F980);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1184(&mut r) { self.gen_bt.push(0x40F980); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40F940, 0x40F980);
                eax = self.m.r32(esp.wrapping_add(0x34));
                ecx = self.m.r32(esp.wrapping_add(0x30));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edi;
                ebp = ebp.wrapping_add(edi);
                fl_a = ebp; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40F993);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1184(&mut r) { self.gen_bt.push(0x40F993); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40F940, 0x40F993);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) < 0 { pc = 0x40F9AF; continue; }
                pc = 0x40F99B;
                continue;
            }
            0x40F99B => {
                eax = self.m.r32(ebx);
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_sub(8));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x40F9AF; continue; }
                pc = 0x40F9A2;
                continue;
            }
            0x40F9A2 => {
                self.m.w32(eax.wrapping_sub(0xC), (esi));
                edx = self.m.r32(ebx);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(esi.wrapping_add(edx.wrapping_mul(1)), (0) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x40F9AF => {
                { let v = 0x80070057; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40F9B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x40F9B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40F940, 0x40F9B9);
                return Err(Gap::Insn(0x40F9B9));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x40f9c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40f9c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40F9C0, 0);
        let mut pc = 0x40F9C0u32;
        loop {
            match pc {
            0x40F9C0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi);
                ebx = self.m.r32(eax.wrapping_sub(0xC));
                edx = self.m.r32(eax.wrapping_sub(8));
                ecx = 1;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_sub(4));
                ecx = ecx.wrapping_sub(self.m.r32(eax.wrapping_sub(4)));
                esi = ebx.wrapping_add(1);
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                ecx = ecx | edx;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x40F9E6; continue; }
                pc = 0x40F9DE;
                continue;
            }
            0x40F9DE => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40F9E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401f40(&mut r) { self.gen_bt.push(0x40F9E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40F9C0, 0x40F9E6);
                pc = 0x40F9E6;
                continue;
            }
            0x40F9E6 => {
                fl_a = esi & esi; fl_b = 0;
                eax = self.m.r32(edi);
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x10)) as u32)) & 0xFF);
                self.m.w8(ebx.wrapping_add(eax.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                if (fl_a as i32) < 0 { pc = 0x40FA09; continue; }
                pc = 0x40F9F3;
                continue;
            }
            0x40F9F3 => {
                eax = self.m.r32(edi);
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_sub(8));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x40FA09; continue; }
                pc = 0x40F9FA;
                continue;
            }
            0x40F9FA => {
                self.m.w32(eax.wrapping_sub(0xC), (esi));
                edx = self.m.r32(edi);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(esi.wrapping_add(edx.wrapping_mul(1)), (0) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x40FA09 => {
                { let v = 0x80070057; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FA13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x40FA13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40F9C0, 0x40FA13);
                return Err(Gap::Insn(0x40FA13));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x40fa30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40fa30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40FA30, 0);
        let mut pc = 0x40FA30u32;
        loop {
            match pc {
            0x40FA30 => {
                edx = (self.m.r16(esp.wrapping_add(4)) as u32);
                self.m.w32(esp.wrapping_add(4), (edx));
                pc = 0x5CB3FE;
                continue;
            }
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
                self.m.ctx = (0x40FA30, 0x5CB423);
                esi = self.m.r32(eax.wrapping_add(0xC));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB430);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB430); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FA30, 0x5CB430);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB438);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB438); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FA30, 0x5CB438);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB447);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cb3c5(&mut r) { self.gen_bt.push(0x5CB447); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FA30, 0x5CB447);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                let tgt = self.m.r32(0x61A3AC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB450);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB450); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FA30, 0x5CB450);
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

    /// WA 0x40fa40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40fa40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40FA40, 0);
        let mut pc = 0x40FA40u32;
        loop {
            match pc {
            0x40FA40 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60F538; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FA6D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cab39(&mut r) { self.gen_bt.push(0x40FA6D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FA40, 0x40FA6D);
                edi = esi.wrapping_add(0x74);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FA7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40bd30(&mut r) { self.gen_bt.push(0x40FA7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FA40, 0x40FA7E);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(edi, (0x64A070));
                self.m.w32(esi.wrapping_add(0x120), (ebx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi, (0x649F08));
                eax = esi;
                esi = self.m.r32(esp);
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

    /// WA 0x40fb70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40fb70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40FB70, 0);
        let mut pc = 0x40FB70u32;
        loop {
            match pc {
            0x40FB70 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B388; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = esi.wrapping_add(0x74);
                self.m.w32(esp.wrapping_add(4), (esi));
                self.m.w32(esi, (0x649F08));
                self.m.w32(ecx, (0x64A070));
                self.m.w32(esp.wrapping_add(0x10), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FBA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40bde0(&mut r) { self.gen_bt.push(0x40FBA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FB70, 0x40FBA9);
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x10), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FBB8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5caaae(&mut r) { self.gen_bt.push(0x40FBB8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FB70, 0x40FBB8);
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

    /// WA 0x40fbe0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40fbe0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40FBE0, 0);
        let mut pc = 0x40FBE0u32;
        loop {
            match pc {
            0x40FBE0 => {
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(esp.wrapping_add(0x28)) as u32) & 4) & 0xFF); fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                if fl_a == 0 { pc = 0x40FC06; continue; }
                pc = 0x40FBF3;
                continue;
            }
            0x40FBF3 => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FBFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c631c(&mut r) { self.gen_bt.push(0x40FBFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FBFA);
                fl_a = eax & 0x10000000; fl_b = 0;
                if fl_a != 0 { pc = 0x40FC06; continue; }
                pc = 0x40FC01;
                continue;
            }
            0x40FC01 => {
                ebp = ebx.wrapping_add(1);
                pc = 0x40FC08;
                continue;
            }
            0x40FC06 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x40FC08;
                continue;
            }
            0x40FC08 => {
                eax = self.m.r32(edi.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A634);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FC12);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FC12); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FC12);
                { let v = (self.m.r32(edi.wrapping_add(0x3C)) | 0x18); self.m.w32(edi.wrapping_add(0x3C), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x3C)); fl_b = 0;
                pc = 0x40FC16;
                continue;
            }
            0x40FC16 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FC1B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ed590(&mut r) { self.gen_bt.push(0x40FC1B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FC1B);
                esi = self.m.r32(0x61A5D8);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FC30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FC30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FC30);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x40FCF1; continue; }
                pc = 0x40FC38;
                continue;
            }
            0x40FC38 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x40FC51; continue; }
                pc = 0x40FC3C;
                continue;
            }
            0x40FC3C => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FC45);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c643e(&mut r) { self.gen_bt.push(0x40FC45); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FC45);
                edx = self.m.r32(edi.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FC4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FC4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FC4F);
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x40FC51;
                continue;
            }
            0x40FC51 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(edi);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x15C));
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FC69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FC69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FC69);
                fl_a = self.m.r32(0x6B3504); fl_b = 0x19;
                if fl_a == fl_b { pc = 0x40FC93; continue; }
                pc = 0x40FC72;
                continue;
            }
            0x40FC72 => {
                fl_a = (((self.m.r8(0x7A083D) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x40FC93; continue; }
                pc = 0x40FC7B;
                continue;
            }
            0x40FC7B => {
                ecx = self.m.r32(0x6AC8A0);
                fl_a = self.m.r32(ecx); fl_b = 2;
                if fl_a != fl_b { pc = 0x40FC93; continue; }
                pc = 0x40FC86;
                continue;
            }
            0x40FC86 => {
                fl_a = (((self.m.r8(0x88E484) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x40FC93; continue; }
                pc = 0x40FC8F;
                continue;
            }
            0x40FC8F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x40FC98;
                continue;
            }
            0x40FC93 => {
                eax = 1;
                pc = 0x40FC98;
                continue;
            }
            0x40FC98 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FC9F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FC9F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FC9F);
                let tgt = self.m.r32(0x61A618);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FCA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FCA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FCA5);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x40FCD0; continue; }
                pc = 0x40FCAB;
                continue;
            }
            0x40FCAB => {
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x40FCD0; continue; }
                pc = 0x40FCAF;
                continue;
            }
            0x40FCAF => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xBFFE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi;
                let tgt = self.m.r32(0x61A65C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FCC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FCC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FCC1);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(0x7A03E8, (eax));
                if fl_a != 0 { pc = 0x40FCD0; continue; }
                pc = 0x40FCCA;
                continue;
            }
            0x40FCCA => {
                self.m.w32(0x7A03E8, (esi));
                pc = 0x40FCD0;
                continue;
            }
            0x40FCD0 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FCE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FCE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FCE3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40FC38; continue; }
                pc = 0x40FCEB;
                continue;
            }
            0x40FCEB => {
                esi = self.m.r32(0x61A5D8);
                pc = 0x40FCF1;
                continue;
            }
            0x40FCF1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FCF6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ed590(&mut r) { self.gen_bt.push(0x40FCF6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FCF6);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FCFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8470(&mut r) { self.gen_bt.push(0x40FCFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FCFB);
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x5C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FD04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FD04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FD04);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40FD39; continue; }
                pc = 0x40FD08;
                continue;
            }
            0x40FD08 => {
                fl_a = self.m.r32(0x6B3908); fl_b = 0;
                if fl_a == fl_b { pc = 0x40FD40; continue; }
                pc = 0x40FD11;
                continue;
            }
            0x40FD11 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x80));
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FD1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FD1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FD1D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40FD4F; continue; }
                pc = 0x40FD21;
                continue;
            }
            0x40FD21 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FD30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FD30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FD30);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x40FCF1; continue; }
                pc = 0x40FD34;
                continue;
            }
            0x40FD34 => {
                pc = 0x40FC16;
                continue;
            }
            0x40FD39 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FD40);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8e11(&mut r) { self.gen_bt.push(0x40FD40); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FBE0, 0x40FD40);
                pc = 0x40FD40;
                continue;
            }
            0x40FD40 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0x44), (eax));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x40FD4F => {
                { let v = (self.m.r32(edi.wrapping_add(0x3C)) & 0xFFFFFFE7); self.m.w32(edi.wrapping_add(0x3C), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x3C)); fl_b = 0;
                eax = self.m.r32(edi.wrapping_add(0x44));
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

    /// WA 0x40fd60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40fd60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40FD60, 0);
        let mut pc = 0x40FD60u32;
        loop {
            match pc {
            0x40FD60 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A3A5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x24;
                esp = esp.wrapping_sub(0x24);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(ebp.wrapping_sub(0x10), (esp));
                let tgt = self.m.r32(0x61A640);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FD8A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FD8A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FD8A);
                eax = self.m.r32(0x7A03DC);
                ecx = self.m.r32(edi.wrapping_add(0x60));
                esi = self.m.r32(edi.wrapping_add(0x5C));
                self.m.w32(edi.wrapping_add(0x124), (eax));
                self.m.w32(0x7A03DC, (edi));
                self.m.w32(ebp.wrapping_sub(0x18), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FDA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x40FDA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FDA9);
                fl_a = self.m.r32(edi.wrapping_add(0x58)); fl_b = 0;
                ebx = self.m.r32(eax.wrapping_add(0xC));
                if fl_a == fl_b { pc = 0x40FDD1; continue; }
                pc = 0x40FDB2;
                continue;
            }
            0x40FDB2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FDB7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x40FDB7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FDB7);
                edx = self.m.r32(edi.wrapping_add(0x58));
                ebx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FDC7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FDC7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FDC7);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FDCF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FDCF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FDCF);
                esi = eax;
                pc = 0x40FDD1;
                continue;
            }
            0x40FDD1 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x40FDDF; continue; }
                pc = 0x40FDD5;
                continue;
            }
            0x40FDD5 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3C0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FDDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FDDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FDDC);
                self.m.w32(ebp.wrapping_sub(0x18), (eax));
                pc = 0x40FDDF;
                continue;
            }
            0x40FDDF => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                if fl_a != fl_b { pc = 0x40FDFB; continue; }
                pc = 0x40FDE5;
                continue;
            }
            0x40FDE5 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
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
            0x40FDFB => {
                let tgt = self.m.r32(0x61A618);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FE01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FE01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FE01);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xBFFE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                let tgt = self.m.r32(0x61A65C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FE14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FE14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FE14);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40FE1B; continue; }
                pc = 0x40FE18;
                continue;
            }
            0x40FE18 => {
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                pc = 0x40FE1B;
                continue;
            }
            0x40FE1B => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FE22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cad21(&mut r) { self.gen_bt.push(0x40FE22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FE22);
                ecx = self.m.r32(edi.wrapping_add(0x68));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x40FE33; continue; }
                pc = 0x40FE29;
                continue;
            }
            0x40FE29 => {
                esi = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x1C), (esi));
                if fl_a != 0 { pc = 0x40FE38; continue; }
                pc = 0x40FE33;
                continue;
            }
            0x40FE33 => {
                esi = eax;
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                pc = 0x40FE38;
                continue;
            }
            0x40FE38 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FE3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c35e7(&mut r) { self.gen_bt.push(0x40FE3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FE3D);
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x20), (0));
                if fl_a == 0 { pc = 0x40FE63; continue; }
                pc = 0x40FE48;
                continue;
            }
            0x40FE48 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5C4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FE4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FE4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FE4F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40FE63; continue; }
                pc = 0x40FE53;
                continue;
            }
            0x40FE53 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A660);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FE5C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FE5C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FE5C);
                self.m.w32(ebp.wrapping_sub(0x20), (1));
                pc = 0x40FE63;
                continue;
            }
            0x40FE63 => {
                ecx = ebp.wrapping_sub(0x30);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FE6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0d39(&mut r) { self.gen_bt.push(0x40FE6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FE6B);
                self.m.w32(ebp.wrapping_sub(4), (0));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ebp.wrapping_sub(4), (1) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FE7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c4fe0(&mut r) { self.gen_bt.push(0x40FE7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FE7C);
                eax = self.m.r32(0x6B2DA8);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x7C), (edi));
                if fl_a == 0 { pc = 0x40FE8F; continue; }
                pc = 0x40FE88;
                continue;
            }
            0x40FE88 => {
                let addo = 0xA4;
                eax = eax.wrapping_add(0xA4);
                fl_a = eax; fl_b = addo;
                pc = 0x40FE91;
                continue;
            }
            0x40FE8F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x40FE91;
                continue;
            }
            0x40FE91 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x108), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FE9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x40FE9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FE9D);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FEAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cafd7(&mut r) { self.gen_bt.push(0x40FEAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FEAA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40FF20; continue; }
                pc = 0x40FEAE;
                continue;
            }
            0x40FEAE => {
                ecx = self.m.r32(edi.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5D0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FEB8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FEB8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FEB8);
                fl_a = (((self.m.r8(edi.wrapping_add(0x3C)) as u32) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x40FEE1; continue; }
                pc = 0x40FEBE;
                continue;
            }
            0x40FEBE => {
                ecx = edi;
                ebx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FECA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c631c(&mut r) { self.gen_bt.push(0x40FECA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FECA);
                fl_a = eax & 0x100; fl_b = 0;
                if fl_a == 0 { pc = 0x40FED6; continue; }
                pc = 0x40FED1;
                continue;
            }
            0x40FED1 => {
                ebx = 5;
                pc = 0x40FED6;
                continue;
            }
            0x40FED6 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FEDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40fbe0(&mut r) { self.gen_bt.push(0x40FEDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FEDC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FEE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ed590(&mut r) { self.gen_bt.push(0x40FEE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FEE1);
                pc = 0x40FEE1;
                continue;
            }
            0x40FEE1 => {
                fl_a = self.m.r32(edi.wrapping_add(0x20)); fl_b = 0;
                if fl_a == fl_b { pc = 0x40FF20; continue; }
                pc = 0x40FEE7;
                continue;
            }
            0x40FEE7 => {
                { let v = 0x97; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FEFD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c64e1(&mut r) { self.gen_bt.push(0x40FEFD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FEFD);
                pc = 0x40FF20;
                continue;
            }
            0x40FF20 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FF2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0d4f(&mut r) { self.gen_bt.push(0x40FF2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FF2C);
                fl_a = self.m.r32(0x6B3908); fl_b = 0;
                if fl_a == fl_b { pc = 0x40FF78; continue; }
                pc = 0x40FF35;
                continue;
            }
            0x40FF35 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x40FF5A; continue; }
                pc = 0x40FF39;
                continue;
            }
            0x40FF39 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                if fl_a == fl_b { pc = 0x40FF48; continue; }
                pc = 0x40FF3F;
                continue;
            }
            0x40FF3F => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A660);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FF48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FF48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FF48);
                pc = 0x40FF48;
                continue;
            }
            0x40FF48 => {
                let tgt = self.m.r32(0x61A5BC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FF4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FF4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FF4E);
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x20));
                if fl_a != fl_b { pc = 0x40FF5A; continue; }
                pc = 0x40FF53;
                continue;
            }
            0x40FF53 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5C8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FF5A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FF5A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FF5A);
                pc = 0x40FF5A;
                continue;
            }
            0x40FF5A => {
                eax = self.m.r32(ebp.wrapping_sub(0x24));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40FF68; continue; }
                pc = 0x40FF61;
                continue;
            }
            0x40FF61 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5C0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FF68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FF68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FF68);
                pc = 0x40FF68;
                continue;
            }
            0x40FF68 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x60));
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FF71);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40FF71); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FF71);
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40FF78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cad5b(&mut r) { self.gen_bt.push(0x40FF78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40FD60, 0x40FF78);
                pc = 0x40FF78;
                continue;
            }
            0x40FF78 => {
                eax = self.m.r32(edi.wrapping_add(0x44));
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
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

    /// WA 0x40d250: the hand-written shim `sh_os_cursor`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_40d250(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_os_cursor(r);
        self.gen_sp = sp_save;
        res
    }

}
