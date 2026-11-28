//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x410060 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_410060(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x410060, 0);
        let mut pc = 0x410060u32;
        loop {
            match pc {
            0x410060 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x38;
                esp = esp.wrapping_sub(0x38);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x410074);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cae9b(&mut r) { self.gen_bt.push(0x410074); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x410074);
                eax = self.m.r32(0x6B3908);
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebp;
                if fl_a != fl_b { pc = 0x410083; continue; }
                pc = 0x41007F;
                continue;
            }
            0x41007F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x410086;
                continue;
            }
            0x410083 => {
                eax = self.m.r32(eax.wrapping_add(0x20));
                pc = 0x410086;
                continue;
            }
            0x410086 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5B8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x410091);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x410091); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x410091);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x410097);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x410097); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x410097);
                ecx = self.m.r32(0x6B3908);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4100A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c647a(&mut r) { self.gen_bt.push(0x4100A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x4100A4);
                edx = self.m.r32(esi.wrapping_add(0x20));
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (ebp));
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                self.m.w32(esp.wrapping_add(0x28), (4));
                self.m.w32(esp.wrapping_add(0x2C), (8));
                let tgt = self.m.r32(0x61A5D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4100CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4100CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x4100CB);
                ecx = (self.m.r8(esp.wrapping_add(0x20)) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = (eax & !0xFF00) | ((((self.m.r8(esp.wrapping_add(0x24)) as u32)) & 0xFF) << 8);
                edi = esi.wrapping_add(0x74);
                ebx = (eax & 0xFFFF);
                ebx = ebx | ecx;
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4100E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40c610(&mut r) { self.gen_bt.push(0x4100E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x4100E5);
                { let v = 0x1E0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x280; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x48);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A648);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4100FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4100FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x4100FC);
                ecx = self.m.r32(esi.wrapping_add(0x20));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A620);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41010B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x41010B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x41010B);
                eax = self.m.r32(esp.wrapping_add(0x40));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x30)));
                ecx = 0;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x38));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x38)));
                { let v = 0x15; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = eax; fl_b = addo;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = ebp;
                edx = (edx & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & eax;
                fl_a = edx; fl_b = 0;
                eax = self.m.r32(esp.wrapping_add(0x38));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x48));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x48)));
                ebp = edx;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x40));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x40)));
                let addo = self.m.r32(esp.wrapping_add(0x50));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x50)));
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                eax = eax & ecx;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41015F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c64e1(&mut r) { self.gen_bt.push(0x41015F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x41015F);
                edx = self.m.r32(esi.wrapping_add(0x20));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A65C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41016F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x41016F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x41016F);
                eax = self.m.r32(esi.wrapping_add(0x108));
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (edi));
                eax = esp.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x410188);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404660(&mut r) { self.gen_bt.push(0x410188); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x410188);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41018F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c6336(&mut r) { self.gen_bt.push(0x41018F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x41018F);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) >= 0 { pc = 0x4101BF; continue; }
                pc = 0x410193;
                continue;
            }
            0x410193 => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41019A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c6336(&mut r) { self.gen_bt.push(0x41019A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x41019A);
                edx = self.m.r32(edi);
                fl_c = (eax >> (5 - 1)) & 1;
                eax = (eax >> (5 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x104), (eax));
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4101B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4101B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x4101B3);
                ecx = self.m.r32(esi.wrapping_add(0x20));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A624);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4101BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4101BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x4101BF);
                pc = 0x4101BF;
                continue;
            }
            0x4101BF => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4101CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c637a(&mut r) { self.gen_bt.push(0x4101CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x4101CC);
                edx = self.m.r32(esi.wrapping_add(0x20));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xBFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4101E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3e7c(&mut r) { self.gen_bt.push(0x4101E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x410060, 0x4101E0);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x4101f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4101f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4101F0, 0);
        let mut pc = 0x4101F0u32;
        loop {
            match pc {
            0x4101F0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AE78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41020E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c73d1(&mut r) { self.gen_bt.push(0x41020E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4101F0, 0x41020E);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x410223; continue; }
                pc = 0x410219;
                continue;
            }
            0x410219 => {
                { let v = 0x80004005; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x410223);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x410223); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4101F0, 0x410223);
                pc = 0x410223;
                continue;
            }
            0x410223 => {
                edx = self.m.r32(eax);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41022E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x41022E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4101F0, 0x41022E);
                ebp = eax.wrapping_add(0x10);
                self.m.w32(esp.wrapping_add(0xC), (ebp));
                esi = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x18), (0));
                fl_a = self.m.r32(esi); fl_b = 0;
                if fl_a == fl_b { pc = 0x41027C; continue; }
                pc = 0x410246;
                continue;
            }
            0x410246 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x410247;
                continue;
            }
            0x410247 => {
                eax = self.m.r32(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x410251);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c62a2(&mut r) { self.gen_bt.push(0x410251); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4101F0, 0x410251);
                edx = self.m.r32(esi.wrapping_add(4));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                edi = eax;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x410276; continue; }
                pc = 0x410260;
                continue;
            }
            0x410260 => {
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41026A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4a39f0(&mut r) { self.gen_bt.push(0x41026A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4101F0, 0x41026A);
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x410276);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c63a4(&mut r) { self.gen_bt.push(0x410276); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4101F0, 0x410276);
                pc = 0x410276;
                continue;
            }
            0x410276 => {
                fl_a = self.m.r32(esi); fl_b = 0;
                if fl_a != fl_b { pc = 0x410247; continue; }
                pc = 0x41027B;
                continue;
            }
            0x41027B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x41027C;
                continue;
            }
            0x41027C => {
                eax = ebp.wrapping_sub(0x10);
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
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
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) > 0 { pc = 0x4102A2; continue; }
                pc = 0x410298;
                continue;
            }
            0x410298 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4102A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4102A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4101F0, 0x4102A2);
                pc = 0x4102A2;
                continue;
            }
            0x4102A2 => {
                ecx = self.m.r32(esp.wrapping_add(8));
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

    /// WA 0x410360 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_410360(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x410360, 0);
        let mut pc = 0x410360u32;
        loop {
            match pc {
            0x410360 => {
                eax = self.m.r32(ecx);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(4));
                if fl_a != fl_b { pc = 0x410379; continue; }
                pc = 0x410368;
                continue;
            }
            0x410368 => {
                ecx = self.m.r32(ecx.wrapping_add(4));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(8));
                if fl_a != fl_b { pc = 0x410379; continue; }
                pc = 0x410371;
                continue;
            }
            0x410371 => {
                eax = 1;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x410379 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x413b90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_413b90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x413B90, 0);
        let mut pc = 0x413B90u32;
        loop {
            match pc {
            0x413B90 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B309; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x10), (0));
                self.m.w32(esp.wrapping_add(0x1C), (0));
                eax = self.m.r32(ebp);
                ecx = self.m.r32(eax.wrapping_sub(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x413BD4; continue; }
                pc = 0x413BC9;
                continue;
            }
            0x413BC9 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x413BD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x413BD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x413B90, 0x413BD0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x413BE2; continue; }
                pc = 0x413BD4;
                continue;
            }
            0x413BD4 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x413BD9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c73d1(&mut r) { self.gen_bt.push(0x413BD9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x413B90, 0x413BD9);
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x413BE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x413BE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x413B90, 0x413BE2);
                pc = 0x413BE2;
                continue;
            }
            0x413BE2 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x413BF7; continue; }
                pc = 0x413BED;
                continue;
            }
            0x413BED => {
                { let v = 0x80004005; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x413BF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x413BF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x413B90, 0x413BF7);
                pc = 0x413BF7;
                continue;
            }
            0x413BF7 => {
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x413C00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x413C00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x413B90, 0x413C00);
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                self.m.w32(esp.wrapping_add(0x1C), (1));
                if fl_a != 0 { pc = 0x413C1D; continue; }
                pc = 0x413C19;
                continue;
            }
            0x413C19 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x413C2D;
                continue;
            }
            0x413C1D => {
                eax = edi;
                edx = eax.wrapping_add(1);
                pc = 0x413C22;
                continue;
            }
            0x413C22 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x413C22; continue; }
                pc = 0x413C2B;
                continue;
            }
            0x413C2B => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                pc = 0x413C2D;
                continue;
            }
            0x413C2D => {
                ecx = self.m.r32(ebp);
                edx = self.m.r32(ecx.wrapping_sub(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x413C3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40f940(&mut r) { self.gen_bt.push(0x413C3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x413B90, 0x413C3D);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

}
