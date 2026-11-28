//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5305e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5305e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5305E0, 0);
        let mut pc = 0x5305E0u32;
        loop {
            match pc {
            0x5305E0 => {
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x270)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x530645; continue; }
                pc = 0x5305F4;
                continue;
            }
            0x5305F4 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x53063B; continue; }
                pc = 0x5305FC;
                continue;
            }
            0x5305FC => {
                eax = self.m.r32(esi.wrapping_add(0x264));
                ecx = self.m.r32(esi.wrapping_add(0x268));
                self.m.w32(esp.wrapping_add(8), (eax));
                eax = self.m.r32(esi.wrapping_add(0x40));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                ecx = ebx.wrapping_add(0xC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53061B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x53061B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5305E0, 0x53061B);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x530633; continue; }
                pc = 0x53061F;
                continue;
            }
            0x53061F => {
                self.m.w32(eax, (8));
                edx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(eax.wrapping_add(4), (edx));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(8), (ecx));
                pc = 0x530633;
                continue;
            }
            0x530633 => {
                self.m.w32(esi.wrapping_add(0x270), (ebx));
                pc = 0x530645;
                continue;
            }
            0x53063B => {
                self.m.w32(esi.wrapping_add(0x270), (0xFFFFFFFF));
                pc = 0x530645;
                continue;
            }
            0x530645 => {
                fl_a = self.m.r32(esi.wrapping_add(0x478)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x53066A; continue; }
                pc = 0x53064D;
                continue;
            }
            0x53064D => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53065A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x53065A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5305E0, 0x53065A);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x530664; continue; }
                pc = 0x53065E;
                continue;
            }
            0x53065E => {
                self.m.w32(eax, (0x3A));
                pc = 0x530664;
                continue;
            }
            0x530664 => {
                self.m.w32(esi.wrapping_add(0x478), (ebx));
                pc = 0x53066A;
                continue;
            }
            0x53066A => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5306BD; continue; }
                pc = 0x530672;
                continue;
            }
            0x530672 => {
                edx = self.m.r32(esi.wrapping_add(0x40));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53067B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_536620(&mut r) { self.gen_bt.push(0x53067B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5305E0, 0x53067B);
                eax = self.m.r32(esi.wrapping_add(0x40));
                ecx = self.m.r32(esi.wrapping_add(8));
                self.m.w32(esp.wrapping_add(8), (eax));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(8));
                eax = esp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530699);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x530699); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5305E0, 0x530699);
                eax = self.m.r32(esi.wrapping_add(0x40));
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5306A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x5306A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5305E0, 0x5306A6);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x530797; continue; }
                pc = 0x5306AE;
                continue;
            }
            0x5306AE => {
                self.m.w32(eax, (2));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5306BD => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB0A)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5306E6; continue; }
                pc = 0x5306CE;
                continue;
            }
            0x5306CE => {
                ecx = self.m.r32(esi.wrapping_add(0x40));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5306DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5306DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5305E0, 0x5306DD);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5306E6 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x530718; continue; }
                pc = 0x5306EE;
                continue;
            }
            0x5306EE => {
                fl_a = self.m.r32(esi.wrapping_add(0x49C)); fl_b = 0xD;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x530718; continue; }
                pc = 0x5306F7;
                continue;
            }
            0x5306F7 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(esi.wrapping_add(0x40));
                eax = self.m.r32(eax.wrapping_add(8));
                ecx = esi.wrapping_add(0x54);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530709);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x530709); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5305E0, 0x530709);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53070F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52fc90(&mut r) { self.gen_bt.push(0x53070F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5305E0, 0x53070F);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x530718 => {
                self.m.w8(esi.wrapping_add(0x493), ((ebx & 0xFF)) as u8);
                fl_a = self.m.r32(ecx.wrapping_add(0x725C)); fl_b = ebx;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x530745; continue; }
                pc = 0x530727;
                continue;
            }
            0x530727 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(esi.wrapping_add(0x40));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530736);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x530736); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5305E0, 0x530736);
                self.m.w32(esi.wrapping_add(0x494), (ebx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x530745 => {
                ecx = self.m.r32(esi.wrapping_add(0x40));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530754);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x530754); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5305E0, 0x530754);
                eax = self.m.r32(esi.wrapping_add(0x494));
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x530763; continue; }
                pc = 0x53075E;
                continue;
            }
            0x53075E => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x530766;
                continue;
            }
            0x530763 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                pc = 0x530766;
                continue;
            }
            0x530766 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x494), (eax));
                eax = self.m.r32(esi.wrapping_add(0x40));
                self.m.w32(esp.wrapping_add(8), (eax));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(8));
                eax = esp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53078A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53078A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5305E0, 0x53078A);
                eax = self.m.r32(esi.wrapping_add(0x40));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530797);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x530797); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5305E0, 0x530797);
                pc = 0x530797;
                continue;
            }
            0x530797 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5307a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5307a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5307A0, 0);
        let mut pc = 0x5307A0u32;
        loop {
            match pc {
            0x5307A0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x32;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5307B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_531d00(&mut r) { self.gen_bt.push(0x5307B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5307A0, 0x5307B2);
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98B0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5307E7; continue; }
                pc = 0x5307C1;
                continue;
            }
            0x5307C1 => {
                ecx = edi;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5307E7; continue; }
                pc = 0x5307CA;
                continue;
            }
            0x5307CA => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5307D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52a910(&mut r) { self.gen_bt.push(0x5307D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5307A0, 0x5307D1);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5307D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_531d00(&mut r) { self.gen_bt.push(0x5307D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5307A0, 0x5307D8);
                edx = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(edx.wrapping_add(0x98B0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5307C1; continue; }
                pc = 0x5307E7;
                continue;
            }
            0x5307E7 => {
                edi = self.m.r32(esp);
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

    /// WA 0x5307f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5307f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5307F0, 0);
        let mut pc = 0x5307F0u32;
        loop {
            match pc {
            0x5307F0 => {
                let addo = 0xFFFFFFFA;
                eax = eax.wrapping_add(0xFFFFFFFA);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x71;
                if fl_a > fl_b { pc = 0x53080C; continue; }
                pc = 0x5307F8;
                continue;
            }
            0x5307F8 => {
                eax = (self.m.r8(eax.wrapping_add(0x530818)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x530810));
                continue;
            }
            0x530806 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53080C => {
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

    /// WA 0x530890 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_530890(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x530890, 0);
        let mut pc = 0x530890u32;
        loop {
            match pc {
            0x530890 => {
                fl_a = esp; fl_b = 0x414;
                esp = esp.wrapping_sub(0x414);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(edx.wrapping_add(0x44C)) as u32);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if (fl_a as i32) <= 0 { pc = 0x530902; continue; }
                pc = 0x5308B6;
                continue;
            }
            0x5308B6 => {
                edx = eax;
                edi = self.m.r32(edx.wrapping_add(0x24));
                edx = (edx & !0xFF) | (((self.m.r8(edi.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(0x13), ((edx & 0xFF)) as u8);
                edx = eax.wrapping_add(0x7DFD);
                ebp = eax.wrapping_add(0x4B34);
                let addo = 0x450;
                edi = edi.wrapping_add(0x450);
                fl_a = edi; fl_b = addo;
                pc = 0x5308D7;
                continue;
            }
            0x5308D7 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF);
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5308EA; continue; }
                pc = 0x5308DF;
                continue;
            }
            0x5308DF => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5308EA; continue; }
                pc = 0x5308E6;
                continue;
            }
            0x5308E6 => {
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x53094D; continue; }
                pc = 0x5308EA;
                continue;
            }
            0x5308EA => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0xBB8;
                edi = edi.wrapping_add(0xBB8);
                fl_a = edi; fl_b = addo;
                let addo = 0x51C;
                ebp = ebp.wrapping_add(0x51C);
                fl_a = ebp; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5308D7; continue; }
                pc = 0x530902;
                continue;
            }
            0x530902 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x53092A; continue; }
                pc = 0x53090D;
                continue;
            }
            0x53090D => {
                pc = 0x530910;
                continue;
            }
            0x530910 => {
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7DBC), ((ebx & 0xFF)) as u8);
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(edx) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x530910; continue; }
                pc = 0x53092A;
                continue;
            }
            0x53092A => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x53094D; continue; }
                pc = 0x53093B;
                continue;
            }
            0x53093B => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (((self.m.r8(edx.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                self.m.w8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DBC), (1) as u8);
                pc = 0x53094D;
                continue;
            }
            0x53094D => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E03)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if (fl_a as u8 as i8) <= (fl_b as u8 as i8) { pc = 0x5309C3; continue; }
                pc = 0x53095D;
                continue;
            }
            0x53095D => {
                pc = 0x530960;
                continue;
            }
            0x530960 => {
                fl_a = (((self.m.r8(eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x7DFD)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x53099C; continue; }
                pc = 0x530969;
                continue;
            }
            0x530969 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp.wrapping_add(1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530976);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_530a50(&mut r) { self.gen_bt.push(0x530976); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530890, 0x530976);
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530988);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_531880(&mut r) { self.gen_bt.push(0x530988); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530890, 0x530988);
                ecx = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(8));
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53099C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53099C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530890, 0x53099C);
                pc = 0x53099C;
                continue;
            }
            0x53099C => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = (((self.m.r8(eax.wrapping_add(0x7E03)) as u32) as u8 as i8 as i32) as u32);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x530960; continue; }
                pc = 0x5309B0;
                continue;
            }
            0x5309B0 => {
                edx = eax;
                self.m.w8(edx.wrapping_add(0x7E03), ((ebx & 0xFF)) as u8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5309C3 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(eax.wrapping_add(0x7E03), ((ebx & 0xFF)) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5309e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5309e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5309E0, 0);
        let mut pc = 0x5309E0u32;
        loop {
            match pc {
            0x5309E0 => {
                eax = self.m.r32(edx.wrapping_add(0x488));
                self.m.w8(eax.wrapping_add(0x7E04), (0) as u8);
                ecx = self.m.r32(edx.wrapping_add(0x488));
                eax = ecx.wrapping_add(0x7E05);
                let addo = 0x7DBC;
                ecx = ecx.wrapping_add(0x7DBC);
                fl_a = ecx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax);
                self.m.w32(ecx, (esi));
                esi = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(4), (esi));
                esi = self.m.r32(eax.wrapping_add(8));
                self.m.w32(ecx.wrapping_add(8), (esi));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0xC)) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(0xC), ((eax & 0xFF)) as u8);
                ecx = self.m.r32(edx.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x51C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x530A36; continue; }
                pc = 0x530A25;
                continue;
            }
            0x530A25 => {
                eax = ecx;
                ecx = self.m.r32(eax.wrapping_add(0x51C));
                eax = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w32(ecx.wrapping_add(0x28), (eax));
                pc = 0x530A36;
                continue;
            }
            0x530A36 => {
                ecx = self.m.r32(edx.wrapping_add(0x298));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x665300; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530A4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x530A4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5309E0, 0x530A4A);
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

    /// WA 0x530a50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_530a50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x530A50, 0);
        let mut pc = 0x530A50u32;
        loop {
            match pc {
            0x530A50 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x24;
                esp = esp.wrapping_sub(0x24);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ebx = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(ebx.wrapping_add(0x24));
                eax = (self.m.r8(edx.wrapping_add(0x44C)) as u32);
                ecx = self.m.r32(ebp.wrapping_add(8));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                if fl_a >= fl_b { pc = 0x530F68; continue; }
                pc = 0x530A84;
                continue;
            }
            0x530A84 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0xC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x530A98; continue; }
                pc = 0x530A8A;
                continue;
            }
            0x530A8A => {
                eax = (eax & !0xFF) | (((self.m.r8(ebx.wrapping_add(0x7E03)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x530B5F; continue; }
                pc = 0x530A98;
                continue;
            }
            0x530A98 => {
                ecx = ecx.wrapping_mul(0xBB8);
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = ebx;
                esi = self.m.r32(eax.wrapping_add(0x24));
                esi = (((self.m.r8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x450)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                ecx = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x7D88));
                self.m.w32(esp.wrapping_add(0xC), (esi));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if fl_a == fl_b { pc = 0x530D2A; continue; }
                pc = 0x530ACB;
                continue;
            }
            0x530ACB => {
                eax = self.m.r32(edi.wrapping_add(0x49C));
                fl_a = eax; fl_b = 0x11;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x530D2A; continue; }
                pc = 0x530ADA;
                continue;
            }
            0x530ADA => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x530AF8; continue; }
                pc = 0x530ADE;
                continue;
            }
            0x530ADE => {
                fl_a = eax; fl_b = 7;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x530AF8; continue; }
                pc = 0x530AE3;
                continue;
            }
            0x530AE3 => {
                eax = 0xB;
                self.m.w32(ebx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x7D88), (eax));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x530C96;
                continue;
            }
            0x530AF8 => {
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                ecx = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                fl_a = ecx; fl_b = esi;
                if fl_a == fl_b { pc = 0x530C96; continue; }
                pc = 0x530B09;
                continue;
            }
            0x530B09 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x530DB5; continue; }
                pc = 0x530B14;
                continue;
            }
            0x530B14 => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) <= 0 { pc = 0x530DC2; continue; }
                pc = 0x530B1C;
                continue;
            }
            0x530B1C => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x530DC2; continue; }
                pc = 0x530B24;
                continue;
            }
            0x530B24 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0xC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x530C96; continue; }
                pc = 0x530B2E;
                continue;
            }
            0x530B2E => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x7DBC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x530C96; continue; }
                pc = 0x530B3B;
                continue;
            }
            0x530B3B => {
                fl_a = self.m.r32(ebx.wrapping_add(0x7260)); fl_b = 0;
                if fl_a == fl_b { pc = 0x530B9D; continue; }
                pc = 0x530B44;
                continue;
            }
            0x530B44 => {
                eax = (eax & !0xFF) | (((self.m.r8(ebx.wrapping_add(0x7E03)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x530B5F; continue; }
                pc = 0x530B4E;
                continue;
            }
            0x530B4E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x7DFD), (eax));
                self.m.w16(ebx.wrapping_add(0x7E01), ((eax & 0xFFFF)) as u16);
                pc = 0x530B6E;
                continue;
            }
            0x530B5F => {
                edx = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x530B6E; continue; }
                pc = 0x530B67;
                continue;
            }
            0x530B67 => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530B6E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_530890(&mut r) { self.gen_bt.push(0x530B6E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530B6E);
                pc = 0x530B6E;
                continue;
            }
            0x530B6E => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = (ecx & !0xFF) | (((self.m.r8(ebp.wrapping_add(8)) as u32)) & 0xFF);
                self.m.w8(eax.wrapping_add(0x7E03), ((ecx & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(edi.wrapping_add(0x488));
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DFD), (1) as u8);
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x530B9D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x453;
                edx = edx.wrapping_add(0x453);
                fl_a = edx; fl_b = addo;
                self.m.w8(esp.wrapping_add(0x28), (0) as u8);
                self.m.w32(esp.wrapping_add(0x29), (eax));
                self.m.w8(esp.wrapping_add(0x2D), ((eax & 0xFF)) as u8);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                pc = 0x530BC0;
                continue;
            }
            0x530BC0 => {
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if fl_a == fl_b { pc = 0x530BFC; continue; }
                pc = 0x530BC6;
                continue;
            }
            0x530BC6 => {
                ecx = esi.wrapping_add(1);
                edx = ebx.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530BD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5224d0(&mut r) { self.gen_bt.push(0x530BD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530BD4);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x530BFC; continue; }
                pc = 0x530BD8;
                continue;
            }
            0x530BD8 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = (((self.m.r8(ecx) as u32) as u8 as i8 as i32) as u32);
                fl_a = (((self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28);
                if fl_a != fl_b { pc = 0x530BFC; continue; }
                pc = 0x530BEA;
                continue;
            }
            0x530BEA => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 0;
                self.m.w8(eax, (1) as u8);
                if fl_a != fl_b { pc = 0x530C1D; continue; }
                pc = 0x530BF4;
                continue;
            }
            0x530BF4 => {
                self.m.w32(esp.wrapping_add(0x1C), (1));
                pc = 0x530BFC;
                continue;
            }
            0x530BFC => {
                let addo = 0xBB8;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(0xBB8)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x530BC0; continue; }
                pc = 0x530C0D;
                continue;
            }
            0x530C0D => {
                esi = self.m.r32(esp.wrapping_add(0xC));
                self.m.w8(ebx.wrapping_add(0x7E04), (0xFF) as u8);
                pc = 0x530DE8;
                continue;
            }
            0x530C1D => {
                edx = self.m.r32(ebp.wrapping_add(8));
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x7268));
                if fl_a != fl_b { pc = 0x530C82; continue; }
                pc = 0x530C28;
                continue;
            }
            0x530C28 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x51C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x530C44; continue; }
                pc = 0x530C31;
                continue;
            }
            0x530C31 => {
                eax = ebx;
                ecx = self.m.r32(eax.wrapping_add(0x51C));
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x530C92; continue; }
                pc = 0x530C44;
                continue;
            }
            0x530C44 => {
                esi = self.m.r32(esp.wrapping_add(0xC));
                eax = ebx;
                self.m.w8(eax.wrapping_add(0x7E04), (1) as u8);
                ecx = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x7DBC));
                eax = ecx.wrapping_add(0x7DBC);
                let addo = 0x7E05;
                ecx = ecx.wrapping_add(0x7E05);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ecx, (edx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(4), (edx));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(ecx.wrapping_add(8), (edx));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0xC)) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(0xC), ((eax & 0xFF)) as u8);
                pc = 0x530DE8;
                continue;
            }
            0x530C82 => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x7E04)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x530C92; continue; }
                pc = 0x530C8B;
                continue;
            }
            0x530C8B => {
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530C92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5309e0(&mut r) { self.gen_bt.push(0x530C92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530C92);
                pc = 0x530C92;
                continue;
            }
            0x530C92 => {
                esi = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x530C96;
                continue;
            }
            0x530C96 => {
                ebx = self.m.r32(edi.wrapping_add(0x488));
                fl_a = (((self.m.r8(ebx.wrapping_add(0x7E04)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) <= (fl_b as u8 as i8) { pc = 0x530D2A; continue; }
                pc = 0x530CA9;
                continue;
            }
            0x530CA9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x28), (0) as u8);
                self.m.w32(esp.wrapping_add(0x29), (eax));
                self.m.w8(esp.wrapping_add(0x2D), ((eax & 0xFF)) as u8);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x530CC2;
                continue;
            }
            0x530CC2 => {
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if fl_a == fl_b { pc = 0x530D06; continue; }
                pc = 0x530CC8;
                continue;
            }
            0x530CC8 => {
                ecx = esi.wrapping_add(1);
                edx = ebx.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530CD6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5224d0(&mut r) { self.gen_bt.push(0x530CD6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530CD6);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x530D06; continue; }
                pc = 0x530CDA;
                continue;
            }
            0x530CDA => {
                edx = self.m.r32(ebx.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x14));
                eax = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x453)) as u32) as u8 as i8 as i32) as u32);
                fl_a = (((self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28);
                if fl_a != fl_b { pc = 0x530D06; continue; }
                pc = 0x530CF4;
                continue;
            }
            0x530CF4 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 0;
                self.m.w8(eax, (1) as u8);
                if fl_a != fl_b { pc = 0x530D26; continue; }
                pc = 0x530CFE;
                continue;
            }
            0x530CFE => {
                self.m.w32(esp.wrapping_add(0x1C), (1));
                pc = 0x530D06;
                continue;
            }
            0x530D06 => {
                ecx = self.m.r32(ebx.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0x44C)) as u32);
                let addo = 0xBB8;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(0xBB8)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x530CC2; continue; }
                pc = 0x530D1F;
                continue;
            }
            0x530D1F => {
                self.m.w8(ebx.wrapping_add(0x7E04), (0xFF) as u8);
                pc = 0x530D26;
                continue;
            }
            0x530D26 => {
                esi = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x530D2A;
                continue;
            }
            0x530D2A => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = (self.m.r8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x7DF0)) as u32);
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530D42);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52df40(&mut r) { self.gen_bt.push(0x530D42); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530D42);
                edx = self.m.r32(edi.wrapping_add(0x488));
                ecx = esi.wrapping_add(esi.wrapping_mul(4));
                ebx = eax;
                eax = self.m.r32(edx.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x24));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x456);
                edx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x690;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530D79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x530D79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530D79);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                ecx = 0x6519E4;
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530D88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5942b0(&mut r) { self.gen_bt.push(0x530D88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530D88);
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 3;
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x1C));
                if fl_a != fl_b { pc = 0x530E75; continue; }
                pc = 0x530D9C;
                continue;
            }
            0x530D9C => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x530E48; continue; }
                pc = 0x530DA4;
                continue;
            }
            0x530DA4 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(eax.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530DB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x530DB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530DB0);
                pc = 0x530E54;
                continue;
            }
            0x530DB5 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 6;
                if fl_a != fl_b { pc = 0x530C96; continue; }
                pc = 0x530DC0;
                continue;
            }
            0x530DC0 => {
                pc = 0x530DD2;
                continue;
            }
            0x530DC2 => {
                eax = 1;
                self.m.w32(ebx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x7D88), (eax));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x530DD2;
                continue;
            }
            0x530DD2 => {
                fl_a = esi & esi; fl_b = 0;
                ecx = self.m.r32(edi.wrapping_add(0x488));
                self.m.w8(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x7DBC), (0) as u8);
                if fl_a != 0 { pc = 0x530C96; continue; }
                pc = 0x530DE8;
                continue;
            }
            0x530DE8 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x530E1B; continue; }
                pc = 0x530DF7;
                continue;
            }
            0x530DF7 => {
                pc = 0x530E00;
                continue;
            }
            0x530E00 => {
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7DBC), (0) as u8);
                eax = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(edx) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x530E00; continue; }
                pc = 0x530E1B;
                continue;
            }
            0x530E1B => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x530C96; continue; }
                pc = 0x530E31;
                continue;
            }
            0x530E31 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (((self.m.r8(edx.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                self.m.w8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DBC), (1) as u8);
                pc = 0x530C96;
                continue;
            }
            0x530E48 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                eax = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7DBC)) as u32);
                pc = 0x530E54;
                continue;
            }
            0x530E54 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x530E75; continue; }
                pc = 0x530E58;
                continue;
            }
            0x530E58 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 5;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644A0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530E6D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_597970(&mut r) { self.gen_bt.push(0x530E6D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530E6D);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x530F58;
                continue;
            }
            0x530E75 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x530E96; continue; }
                pc = 0x530E79;
                continue;
            }
            0x530E79 => {
                eax = 5;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0x691;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530E8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5979b0(&mut r) { self.gen_bt.push(0x530E8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530E8E);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x530F58;
                continue;
            }
            0x530E96 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) <= 0 { pc = 0x530ED2; continue; }
                pc = 0x530EA9;
                continue;
            }
            0x530EA9 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7DBC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x530ED2; continue; }
                pc = 0x530EB2;
                continue;
            }
            0x530EB2 => {
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0x692;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530ECA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5979b0(&mut r) { self.gen_bt.push(0x530ECA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530ECA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x530F58;
                continue;
            }
            0x530ED2 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x530F1A; continue; }
                pc = 0x530EDB;
                continue;
            }
            0x530EDB => {
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) < 0 { pc = 0x530F1A; continue; }
                pc = 0x530EDF;
                continue;
            }
            0x530EDF => {
                edx = ecx;
                eax = self.m.r32(edx.wrapping_add(0x24));
                edx = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                edx = edx.wrapping_add(edx.wrapping_mul(4));
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4C)); fl_b = 0x84;
                if fl_a != fl_b { pc = 0x530F1A; continue; }
                pc = 0x530EFB;
                continue;
            }
            0x530EFB => {
                ecx = 0x6653A0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 5;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0x68D;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530F15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5979b0(&mut r) { self.gen_bt.push(0x530F15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530F15);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x530F58;
                continue;
            }
            0x530F1A => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7E1F)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x530F52; continue; }
                pc = 0x530F23;
                continue;
            }
            0x530F23 => {
                { let v = 0x1F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530F2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x530F2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530F2A);
                { let v = 0x693; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530F36);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x530F36); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530F36);
                ecx = 5;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6653AC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530F4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_597970(&mut r) { self.gen_bt.push(0x530F4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530F4F);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                pc = 0x530F52;
                continue;
            }
            0x530F52 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530F58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525ee0(&mut r) { self.gen_bt.push(0x530F58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530F58);
                pc = 0x530F58;
                continue;
            }
            0x530F58 => {
                eax = self.m.r32(edi.wrapping_add(0x298));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530F68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x530F68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530A50, 0x530F68);
                pc = 0x530F68;
                continue;
            }
            0x530F68 => {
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x530f80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_530f80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x530F80, 0);
        let mut pc = 0x530F80u32;
        loop {
            match pc {
            0x530F80 => {
                fl_a = esp; fl_b = 0x408;
                esp = esp.wrapping_sub(0x408);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x414));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x414));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x270)); fl_b = edi;
                esi = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53102B; continue; }
                pc = 0x530FA8;
                continue;
            }
            0x530FA8 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5310AB; continue; }
                pc = 0x530FB5;
                continue;
            }
            0x530FB5 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x5CC)); fl_b = edi;
                if fl_a != fl_b { pc = 0x531078; continue; }
                pc = 0x530FC7;
                continue;
            }
            0x530FC7 => {
                eax = self.m.r32(ebp.wrapping_add(0x49C));
                fl_a = eax; fl_b = 9;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x531078; continue; }
                pc = 0x530FD6;
                continue;
            }
            0x530FD6 => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x530FEB; continue; }
                pc = 0x530FE2;
                continue;
            }
            0x530FE2 => {
                fl_a = eax; fl_b = 0xD;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x531078; continue; }
                pc = 0x530FEB;
                continue;
            }
            0x530FEB => {
                fl_a = ebx; fl_b = 9;
                if fl_a == fl_b { pc = 0x53102B; continue; }
                pc = 0x530FF0;
                continue;
            }
            0x530FF0 => {
                fl_a = ebx; fl_b = 0xA;
                if fl_a == fl_b { pc = 0x53102B; continue; }
                pc = 0x530FF5;
                continue;
            }
            0x530FF5 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7E24)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x531052; continue; }
                pc = 0x530FFE;
                continue;
            }
            0x530FFE => {
                fl_a = ebx; fl_b = 0xF;
                if fl_a != fl_b { pc = 0x531042; continue; }
                pc = 0x531003;
                continue;
            }
            0x531003 => {
                eax = 1;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((self.m.r8(edx) as u32)) & 0xFF);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_a = eax; fl_b = edi;
                pc = 0x531010;
                continue;
            }
            0x531010 => {
                if fl_a == fl_b { pc = 0x531034; continue; }
                pc = 0x531012;
                continue;
            }
            0x531012 => {
                ecx = self.m.r32(ebp.wrapping_add(0x298));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6653B4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531025);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x531025); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x531025);
                self.m.w32(ebp.wrapping_add(0x270), (edi));
                pc = 0x53102B;
                continue;
            }
            0x53102B => {
                fl_a = ebx; fl_b = 0x77;
                if fl_a > fl_b { pc = 0x5312DF; continue; }
                pc = 0x531034;
                continue;
            }
            0x531034 => {
                edx = (self.m.r8(ebx.wrapping_add(0x5317D4)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x531788));
                continue;
            }
            0x531042 => {
                fl_a = ebx; fl_b = 0x70;
                if fl_a != fl_b { pc = 0x531012; continue; }
                pc = 0x531047;
                continue;
            }
            0x531047 => {
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = ((1) & 0xFF);
                if fl_a <= fl_b { pc = 0x531012; continue; }
                pc = 0x53104C;
                continue;
            }
            0x53104C => {
                fl_a = (((self.m.r8(esi.wrapping_add(8)) as u32)) & 0xFF); fl_b = ((1) & 0xFF);
                pc = 0x531010;
                continue;
            }
            0x531052 => {
                fl_a = ebx; fl_b = 0xF;
                if fl_a == fl_b { pc = 0x53102B; continue; }
                pc = 0x531057;
                continue;
            }
            0x531057 => {
                fl_a = ebx; fl_b = 6;
                if fl_a == fl_b { pc = 0x53102B; continue; }
                pc = 0x53105C;
                continue;
            }
            0x53105C => {
                fl_a = ebx; fl_b = 0xD;
                if fl_a != fl_b { pc = 0x531012; continue; }
                pc = 0x531061;
                continue;
            }
            0x531061 => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x531034; continue; }
                pc = 0x531069;
                continue;
            }
            0x531069 => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x531034; continue; }
                pc = 0x53106E;
                continue;
            }
            0x53106E => {
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x531034; continue; }
                pc = 0x531073;
                continue;
            }
            0x531073 => {
                fl_a = eax; fl_b = 5;
                pc = 0x531010;
                continue;
            }
            0x531078 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53107F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5307f0(&mut r) { self.gen_bt.push(0x53107F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x53107F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x531095; continue; }
                pc = 0x531083;
                continue;
            }
            0x531083 => {
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53108A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_532f50(&mut r) { self.gen_bt.push(0x53108A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x53108A);
                self.m.w8(ebp.wrapping_add(0x493), (0) as u8);
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x53102B;
                continue;
            }
            0x531095 => {
                fl_a = ebx; fl_b = 0x2B;
                if fl_a != fl_b { pc = 0x53102B; continue; }
                pc = 0x53109A;
                continue;
            }
            0x53109A => {
                fl_a = self.m.r32(ecx.wrapping_add(0x7264)); fl_b = edi;
                if fl_a == fl_b { pc = 0x531034; continue; }
                pc = 0x5310A2;
                continue;
            }
            0x5310A2 => {
                self.m.w8(ebp.wrapping_add(0x493), (1) as u8);
                pc = 0x531034;
                continue;
            }
            0x5310AB => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = edi;
                if fl_a == fl_b { pc = 0x53102B; continue; }
                pc = 0x5310BA;
                continue;
            }
            0x5310BA => {
                fl_a = self.m.r32(eax.wrapping_add(0x5CC)); fl_b = edi;
                if fl_a == fl_b { pc = 0x53102B; continue; }
                pc = 0x5310C6;
                continue;
            }
            0x5310C6 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7264)); fl_b = edi;
                if fl_a == fl_b { pc = 0x53102B; continue; }
                pc = 0x5310D2;
                continue;
            }
            0x5310D2 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5310D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5307f0(&mut r) { self.gen_bt.push(0x5310D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x5310D9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53102B; continue; }
                pc = 0x5310E1;
                continue;
            }
            0x5310E1 => {
                eax = self.m.r32(ebp.wrapping_add(0x268));
                edx = self.m.r32(ebp.wrapping_add(0x264));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x50));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531109);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x531109); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x531109);
                ecx = self.m.r32(ebp.wrapping_add(0x264));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(esp.wrapping_add(0x12), (ecx));
                self.m.w32(ebp.wrapping_add(0x270), (edi));
                eax = self.m.r32(edx.wrapping_add(0x726C));
                edx = self.m.r32(ebp.wrapping_add(0x268));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x15), ((eax & 0xFF)) as u8);
                esi = eax;
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                self.m.w8(esp.wrapping_add(0x18), (4) as u8);
                self.m.w32(esp.wrapping_add(0x1E), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531148);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52f0e0(&mut r) { self.gen_bt.push(0x531148); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x531148);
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
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x531158 => {
                ecx = self.m.r32(ebp.wrapping_add(0x494));
                fl_a = ecx; fl_b = edi;
                if fl_a != fl_b { pc = 0x5311D1; continue; }
                pc = 0x531162;
                continue;
            }
            0x531162 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x725C)); fl_b = edi;
                if fl_a != fl_b { pc = 0x531199; continue; }
                pc = 0x531172;
                continue;
            }
            0x531172 => {
                eax = self.m.r32(ebp.wrapping_add(0x40));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53117D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x53117D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x53117D);
                pc = 0x53117D;
                continue;
            }
            0x53117D => {
                self.m.w32(ebp.wrapping_add(0x494), (0xFFFFFFFF));
                pc = 0x531187;
                continue;
            }
            0x531187 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x531199 => {
                eax = self.m.r32(eax.wrapping_add(0x5CC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6653D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5311AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5311AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x5311AD);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x298));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5311BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x5311BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x5311BF);
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5311D1 => {
                fl_a = ecx; fl_b = 1;
                if fl_a == fl_b { pc = 0x53117D; continue; }
                pc = 0x5311D6;
                continue;
            }
            0x5311D6 => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                esi = eax;
                esi = esi ^ edx;
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                fl_a = ecx; fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x531224; continue; }
                pc = 0x5311E7;
                continue;
            }
            0x5311E7 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x5CC));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6653F4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531208);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x531208); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x531208);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x298));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53121A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x53121A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x53121A);
                self.m.w32(ebp.wrapping_add(0x494), (0xFFFFFFFF));
                pc = 0x531224;
                continue;
            }
            0x531224 => {
                fl_a = esi; fl_b = 1;
                ebx = 0x66541C;
                if fl_a != fl_b { pc = 0x531233; continue; }
                pc = 0x53122E;
                continue;
            }
            0x53122E => {
                ebx = 0x665424;
                pc = 0x531233;
                continue;
            }
            0x531233 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 5;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66542C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53125A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x53125A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x53125A);
                edx = self.m.r32(ebp.wrapping_add(0x298));
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53126D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x53126D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x53126D);
                eax = edi.wrapping_sub(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53127D => {
                eax = self.m.r32(esi);
                self.m.w32(ebp.wrapping_add(0x4B0), (eax));
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x531297 => {
                ecx = self.m.r32(ebp.wrapping_add(0x494));
                fl_a = ecx; fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5312DF; continue; }
                pc = 0x5312A2;
                continue;
            }
            0x5312A2 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x5CC));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6653F4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5312C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5312C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x5312C3);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x298));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5312D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x5312D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x5312D5);
                self.m.w32(ebp.wrapping_add(0x494), (0xFFFFFFFF));
                pc = 0x5312DF;
                continue;
            }
            0x5312DF => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5312EE => {
                esi = self.m.r32(esi);
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5312F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_536760(&mut r) { self.gen_bt.push(0x5312F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x5312F7);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5312DF; continue; }
                pc = 0x5312FB;
                continue;
            }
            0x5312FB => {
                eax = 0xFFFFFFFE;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53130D => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x531343; continue; }
                pc = 0x531316;
                continue;
            }
            0x531316 => {
                ecx = self.m.r32(esp.wrapping_add(0x424));
                eax = self.m.r32(ebp.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531328);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x531328); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x531328);
                ecx = self.m.r32(ebp.wrapping_add(0x28));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (((self.m.r8(eax.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531343);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b450(&mut r) { self.gen_bt.push(0x531343); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x531343);
                pc = 0x531343;
                continue;
            }
            0x531343 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x531355 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x53136B; continue; }
                pc = 0x53135E;
                continue;
            }
            0x53135E => {
                edx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(esi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53136B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e000(&mut r) { self.gen_bt.push(0x53136B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x53136B);
                pc = 0x53136B;
                continue;
            }
            0x53136B => {
                ebp = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ebp.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x531187; continue; }
                pc = 0x531381;
                continue;
            }
            0x531381 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x725C)); fl_b = edi;
                if fl_a == fl_b { pc = 0x531187; continue; }
                pc = 0x53138D;
                continue;
            }
            0x53138D => {
                ecx = self.m.r32(esi);
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0x726C));
                if fl_a != fl_b { pc = 0x531187; continue; }
                pc = 0x53139B;
                continue;
            }
            0x53139B => {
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
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5313AB => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x531187; continue; }
                pc = 0x5313B8;
                continue;
            }
            0x5313B8 => {
                eax = self.m.r32(esi.wrapping_add(4));
                edi = self.m.r32(esi);
                edx = esi.wrapping_add(8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5313C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e410(&mut r) { self.gen_bt.push(0x5313C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x5313C9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x531187; continue; }
                pc = 0x5313D1;
                continue;
            }
            0x5313D1 => {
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
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5313E1 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5313F5; continue; }
                pc = 0x5313EA;
                continue;
            }
            0x5313EA => {
                eax = self.m.r32(esi);
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5313F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e180(&mut r) { self.gen_bt.push(0x5313F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x5313F5);
                pc = 0x5313F5;
                continue;
            }
            0x5313F5 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x531407 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x53145A; continue; }
                pc = 0x531410;
                continue;
            }
            0x531410 => {
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = 0xD;
                if fl_a >= fl_b { pc = 0x5312DF; continue; }
                pc = 0x53141B;
                continue;
            }
            0x53141B => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                esi = self.m.r32(esi.wrapping_add(4));
                edx = eax.wrapping_add(eax.wrapping_mul(4));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 5;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x67B;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531448);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x531448); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x531448);
                ecx = self.m.r32(ebp.wrapping_add(0x298));
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53145A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x53145A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x53145A);
                pc = 0x53145A;
                continue;
            }
            0x53145A => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53146C => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x53148B; continue; }
                pc = 0x531475;
                continue;
            }
            0x531475 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 5;
                if fl_a <= fl_b { pc = 0x53147E; continue; }
                pc = 0x53147B;
                continue;
            }
            0x53147B => {
                self.m.w32(esi.wrapping_add(4), (edi));
                pc = 0x53147E;
                continue;
            }
            0x53147E => {
                edx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(esi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53148B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e180(&mut r) { self.gen_bt.push(0x53148B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x53148B);
                pc = 0x53148B;
                continue;
            }
            0x53148B => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53149D => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5314F6; continue; }
                pc = 0x5314A6;
                continue;
            }
            0x5314A6 => {
                esi = self.m.r32(esi);
                fl_a = esi; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5312DF; continue; }
                pc = 0x5314B0;
                continue;
            }
            0x5314B0 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DE3), (1) as u8);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = esi.wrapping_add(esi.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x68F;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5314E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x5314E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x5314E4);
                ecx = self.m.r32(ebp.wrapping_add(0x294));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5314F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x5314F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x5314F6);
                pc = 0x5314F6;
                continue;
            }
            0x5314F6 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x531508 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = edi;
                if fl_a == fl_b { pc = 0x531559; continue; }
                pc = 0x53150D;
                continue;
            }
            0x53150D => {
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = 9;
                if fl_a > fl_b { pc = 0x531187; continue; }
                pc = 0x531518;
                continue;
            }
            0x531518 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x53184C));
                continue;
            }
            0x53151F => {
                fl_a = self.m.r32(ebp.wrapping_add(0x49C)); fl_b = 0xA;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x531547; continue; }
                pc = 0x531528;
                continue;
            }
            0x531528 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53153A => {
                fl_a = self.m.r32(ebp.wrapping_add(0x49C)); fl_b = 0x11;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x531187; continue; }
                pc = 0x531547;
                continue;
            }
            0x531547 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x531559 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x474)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5312DF; continue; }
                pc = 0x531565;
                continue;
            }
            0x531565 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x484)); fl_b = 4;
                if fl_a == fl_b { pc = 0x5312DF; continue; }
                pc = 0x531572;
                continue;
            }
            0x531572 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53157A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_536550(&mut r) { self.gen_bt.push(0x53157A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x53157A);
                edx = self.m.r32(esi);
                self.m.w32(ebp.wrapping_add(0x474), (edx));
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x531591 => {
                eax = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53159C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_530a50(&mut r) { self.gen_bt.push(0x53159C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x53159C);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5315A9 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x270)); fl_b = edi;
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5315F1; continue; }
                pc = 0x5315B7;
                continue;
            }
            0x5315B7 => {
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x665458; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5315CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5315CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x5315CD);
                edx = self.m.r32(ebp.wrapping_add(0x298));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5315DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x5315DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x5315DF);
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5315F1 => {
                self.m.w32(ebp.wrapping_add(0x270), (edi));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x531619; continue; }
                pc = 0x531601;
                continue;
            }
            0x531601 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66547C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531611);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x531611); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x531611);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x5316E9;
                continue;
            }
            0x531619 => {
                edx = self.m.r32(ebp.wrapping_add(0x268));
                fl_a = edx; fl_b = self.m.r32(esi);
                if fl_a == fl_b { pc = 0x531632; continue; }
                pc = 0x531623;
                continue;
            }
            0x531623 => {
                eax = 0x6654A0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53162D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_594220(&mut r) { self.gen_bt.push(0x53162D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x53162D);
                pc = 0x5316E9;
                continue;
            }
            0x531632 => {
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF354)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5316F8; continue; }
                pc = 0x531642;
                continue;
            }
            0x531642 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531647);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4e40(&mut r) { self.gen_bt.push(0x531647); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x531647);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0xF358)); fl_b = edi;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x75D);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53166C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_594340(&mut r) { self.gen_bt.push(0x53166C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x53166C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531673);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x531673); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x531673);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5316B2; continue; }
                pc = 0x53167B;
                continue;
            }
            0x53167B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531680);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4e40(&mut r) { self.gen_bt.push(0x531680); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x531680);
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531689);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5126(&mut r) { self.gen_bt.push(0x531689); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x531689);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5316B2; continue; }
                pc = 0x531690;
                continue;
            }
            0x531690 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w8(eax.wrapping_add(0xF35C), (1) as u8);
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5316B2 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A350);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5316BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5316BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x5316BA);
                pc = 0x5316BA;
                continue;
            }
            0x5316BA => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                ecx = self.m.r32(ebp.wrapping_add(0x268));
                { let v = 0x649470; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x264)); fl_b = eax;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi);
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5316E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52ed50(&mut r) { self.gen_bt.push(0x5316E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x5316E9);
                pc = 0x5316E9;
                continue;
            }
            0x5316E9 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x298));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5316F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x5316F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x5316F8);
                pc = 0x5316F8;
                continue;
            }
            0x5316F8 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53170A => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = edi;
                if fl_a == fl_b { pc = 0x531743; continue; }
                pc = 0x531715;
                continue;
            }
            0x531715 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7264)); fl_b = edi;
                if fl_a == fl_b { pc = 0x531743; continue; }
                pc = 0x53171D;
                continue;
            }
            0x53171D => {
                edx = self.m.r32(esp.wrapping_add(0x424));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53172C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52f280(&mut r) { self.gen_bt.push(0x53172C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x53172C);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 2;
                fl_a = eax; fl_b = 0;
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x531743 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x531766; continue; }
                pc = 0x53174C;
                continue;
            }
            0x53174C => {
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = edi;
                if fl_a != fl_b { pc = 0x531766; continue; }
                pc = 0x531754;
                continue;
            }
            0x531754 => {
                ecx = self.m.r32(esp.wrapping_add(0x424));
                eax = self.m.r32(ebp.wrapping_add(0x50));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531766);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x531766); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x531766);
                pc = 0x531766;
                continue;
            }
            0x531766 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x531776; continue; }
                pc = 0x53176F;
                continue;
            }
            0x53176F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531776);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52f3a0(&mut r) { self.gen_bt.push(0x531776); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x530F80, 0x531776);
                pc = 0x531776;
                continue;
            }
            0x531776 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x531880 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_531880(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x531880, 0);
        let mut pc = 0x531880u32;
        loop {
            match pc {
            0x531880 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(ebp.wrapping_add(0x98A4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5318E4; continue; }
                pc = 0x531895;
                continue;
            }
            0x531895 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(edi.wrapping_add(8));
                edx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5318A9; continue; }
                pc = 0x5318A3;
                continue;
            }
            0x5318A3 => {
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                eax = ecx;
                pc = 0x5318B0;
                continue;
            }
            0x5318A9 => {
                eax = self.m.r32(edi.wrapping_add(4));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                pc = 0x5318B0;
                continue;
            }
            0x5318B0 => {
                eax = eax.wrapping_mul(0x64);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(edi.wrapping_add(4)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5318B4)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax; fl_b = 0x5F;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5318C8; continue; }
                pc = 0x5318BC;
                continue;
            }
            0x5318BC => {
                self.m.w32(ebp.wrapping_add(0x98A4), (0));
                pc = 0x5318E3;
                continue;
            }
            0x5318C8 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = 0x6C;
                if fl_a != fl_b { pc = 0x5318D6; continue; }
                pc = 0x5318D1;
                continue;
            }
            0x5318D1 => {
                eax = 2;
                pc = 0x5318D6;
                continue;
            }
            0x5318D6 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5318E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x5318E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531880, 0x5318E3);
                pc = 0x5318E3;
                continue;
            }
            0x5318E3 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5318E4;
                continue;
            }
            0x5318E4 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x531958; continue; }
                pc = 0x5318ED;
                continue;
            }
            0x5318ED => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x531958; continue; }
                pc = 0x5318FC;
                continue;
            }
            0x5318FC => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xDB0B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x53193C; continue; }
                pc = 0x531908;
                continue;
            }
            0x531908 => {
                fl_a = self.m.r32(eax.wrapping_add(0x725C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x53193C; continue; }
                pc = 0x531911;
                continue;
            }
            0x531911 => {
                fl_a = self.m.r32(esi.wrapping_add(0x498)); fl_b = 0;
                if fl_a != fl_b { pc = 0x531958; continue; }
                pc = 0x53191A;
                continue;
            }
            0x53191A => {
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                eax = self.m.r32(esi.wrapping_add(0x50));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x498), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531937);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x531937); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531880, 0x531937);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53193C => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x50));
                self.m.w32(esi.wrapping_add(0x498), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531958);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x531958); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531880, 0x531958);
                pc = 0x531958;
                continue;
            }
            0x531958 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x531960 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_531960(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x531960, 0);
        let mut pc = 0x531960u32;
        loop {
            match pc {
            0x531960 => {
                fl_a = esp; fl_b = 0x414;
                esp = esp.wrapping_sub(0x414);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x424));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x420));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0x40));
                fl_a = self.m.r32(esp.wrapping_add(0x428)); fl_b = esi;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                if fl_a != fl_b { pc = 0x531A70; continue; }
                pc = 0x53198A;
                continue;
            }
            0x53198A => {
                fl_a = edi; fl_b = 2;
                if fl_a == fl_b { pc = 0x531A70; continue; }
                pc = 0x531993;
                continue;
            }
            0x531993 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5319A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5319A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531960, 0x5319A4);
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0x1C), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x14));
                self.m.w32(esi.wrapping_add(0x20), (ecx));
                edx = self.m.r32(esi.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x24), (edx));
                pc = 0x5319B6;
                continue;
            }
            0x5319B6 => {
                fl_a = edi; fl_b = 0x33;
                if fl_a != fl_b { pc = 0x5319D6; continue; }
                pc = 0x5319BB;
                continue;
            }
            0x5319BB => {
                edx = self.m.r32(esp.wrapping_add(0x434));
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5319D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5319D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531960, 0x5319D4);
                pc = 0x5319F4;
                continue;
            }
            0x5319D6 => {
                fl_a = edi; fl_b = 0x32;
                if fl_a != fl_b { pc = 0x5319F4; continue; }
                pc = 0x5319DB;
                continue;
            }
            0x5319DB => {
                eax = self.m.r32(esp.wrapping_add(0x434));
                ecx = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x81; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5319F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5319F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531960, 0x5319F4);
                pc = 0x5319F4;
                continue;
            }
            0x5319F4 => {
                eax = esp.wrapping_add(0x18);
                self.m.w32(esp.wrapping_add(0x434), (eax));
                eax = self.m.r32(esi.wrapping_add(0x14));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x531A5C; continue; }
                pc = 0x531A08;
                continue;
            }
            0x531A08 => {
                ebx = self.m.r32(eax);
                edi = eax.wrapping_add(8);
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x531A5A; continue; }
                pc = 0x531A11;
                continue;
            }
            0x531A11 => {
                fl_a = ebx; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x531A5A; continue; }
                pc = 0x531A19;
                continue;
            }
            0x531A19 => {
                fl_a = ebx; fl_b = 4;
                ebx = ebx.wrapping_sub(4);
                if fl_a == fl_b { pc = 0x531A30; continue; }
                pc = 0x531A1E;
                continue;
            }
            0x531A1E => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531A2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x531A2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531960, 0x531A2D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x531A30;
                continue;
            }
            0x531A30 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                edi = self.m.r32(edi);
                if fl_a == 0 { pc = 0x531A51; continue; }
                pc = 0x531A39;
                continue;
            }
            0x531A39 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != 0 { pc = 0x531A48; continue; }
                pc = 0x531A43;
                continue;
            }
            0x531A43 => {
                eax = self.m.r32(esi.wrapping_add(8));
                pc = 0x531A4A;
                continue;
            }
            0x531A48 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                pc = 0x531A4A;
                continue;
            }
            0x531A4A => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x531A51;
                continue;
            }
            0x531A51 => {
                fl_a = edi; fl_b = 2;
                if fl_a != fl_b { pc = 0x5319B6; continue; }
                pc = 0x531A5A;
                continue;
            }
            0x531A5A => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x531A5C;
                continue;
            }
            0x531A5C => {
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                edx = self.m.r32(esi.wrapping_add(0x20));
                self.m.w32(esi.wrapping_add(0x14), (edx));
                eax = self.m.r32(esi.wrapping_add(0x24));
                self.m.w32(esi.wrapping_add(0x18), (eax));
                pc = 0x531A72;
                continue;
            }
            0x531A70 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x531A72;
                continue;
            }
            0x531A72 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x5CC)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x531A93; continue; }
                pc = 0x531A80;
                continue;
            }
            0x531A80 => {
                { let v = 0x258; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x774320; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531A90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x531A90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531960, 0x531A90);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x531A93;
                continue;
            }
            0x531A93 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9CD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a == fl_b { pc = 0x531B88; continue; }
                pc = 0x531AAD;
                continue;
            }
            0x531AAD => {
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x531B88; continue; }
                pc = 0x531ABB;
                continue;
            }
            0x531ABB => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                esi = 0xFA;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = esi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x531AC1)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x531B88; continue; }
                pc = 0x531ACB;
                continue;
            }
            0x531ACB => {
                ecx = self.m.r32(ecx.wrapping_add(0x528));
                edi = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x531B22; continue; }
                pc = 0x531AD8;
                continue;
            }
            0x531AD8 => {
                esi = self.m.r32(ecx.wrapping_add(0x24));
                pc = 0x531AE0;
                continue;
            }
            0x531AE0 => {
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x531B18; continue; }
                pc = 0x531AE6;
                continue;
            }
            0x531AE6 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9B3)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x531AFB; continue; }
                pc = 0x531AF3;
                continue;
            }
            0x531AF3 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = 0xB;
                pc = 0x531B01;
                continue;
            }
            0x531AFB => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = 0xF;
                pc = 0x531B01;
                continue;
            }
            0x531B01 => {
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x531B18; continue; }
                pc = 0x531B08;
                continue;
            }
            0x531B08 => {
                fl_a = self.m.r32(eax.wrapping_add(0x90)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x531B88; continue; }
                pc = 0x531B10;
                continue;
            }
            0x531B10 => {
                fl_a = self.m.r32(eax.wrapping_add(0x94)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x531B88; continue; }
                pc = 0x531B18;
                continue;
            }
            0x531B18 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x531AE0; continue; }
                pc = 0x531B22;
                continue;
            }
            0x531B22 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ebx = eax.wrapping_add(0xEC);
                edi = eax.wrapping_add(0x10C);
                ecx = 8;
                esi = ebx;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531B44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55cab0(&mut r) { self.gen_bt.push(0x531B44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531960, 0x531B44);
                esi = self.m.r32(esp.wrapping_add(0x14));
                ecx = 8;
                edi = ebx;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((0x13) & 0xFF);
                if (fl_a as u8 as i8) >= (fl_b as u8 as i8) { pc = 0x531B7A; continue; }
                pc = 0x531B63;
                continue;
            }
            0x531B63 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9B3)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x531B7A; continue; }
                pc = 0x531B6C;
                continue;
            }
            0x531B6C => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531B78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_561480(&mut r) { self.gen_bt.push(0x531B78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531960, 0x531B78);
                pc = 0x531B86;
                continue;
            }
            0x531B7A => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531B86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5613e0(&mut r) { self.gen_bt.push(0x531B86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531960, 0x531B86);
                pc = 0x531B86;
                continue;
            }
            0x531B86 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x531B88;
                continue;
            }
            0x531B88 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x45D4)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x531BD7; continue; }
                pc = 0x531B96;
                continue;
            }
            0x531B96 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9A5)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x531BD7; continue; }
                pc = 0x531BA2;
                continue;
            }
            0x531BA2 => {
                ecx = self.m.r32(eax.wrapping_add(0x510));
                eax = 0x5F5E100;
                self.m.w32(ecx.wrapping_add(0x2DDC), (eax));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x510));
                self.m.w32(ecx.wrapping_add(0x2C0C), (eax));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x510));
                self.m.w32(ecx.wrapping_add(0xA60), (eax));
                pc = 0x531BD7;
                continue;
            }
            0x531BD7 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(edx.wrapping_add(0x98AC)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x531C0E; continue; }
                pc = 0x531BE5;
                continue;
            }
            0x531BE5 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x531C0E; continue; }
                pc = 0x531BEE;
                continue;
            }
            0x531BEE => {
                ecx = self.m.r32(ebp.wrapping_add(0x50));
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531BFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x531BFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531960, 0x531BFC);
                eax = self.m.r32(ebp.wrapping_add(0x50));
                self.m.w32(eax.wrapping_add(0x18), (ebx));
                self.m.w32(eax.wrapping_add(0x14), (ebx));
                self.m.w32(eax.wrapping_add(0x10), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                pc = 0x531C0E;
                continue;
            }
            0x531C0E => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x5DC));
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x531C2D; continue; }
                pc = 0x531C1E;
                continue;
            }
            0x531C1E => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x5DC)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x5DC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = addo;
                pc = 0x531C3C;
                continue;
            }
            0x531C2D => {
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x531C3C; continue; }
                pc = 0x531C2F;
                continue;
            }
            0x531C2F => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x5DC)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x5DC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = addo;
                pc = 0x531C3C;
                continue;
            }
            0x531C3C => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x7E48));
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x531C57; continue; }
                pc = 0x531C4C;
                continue;
            }
            0x531C4C => {
                eax = ecx;
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x7E48)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x7E48), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = addo;
                pc = 0x531C62;
                continue;
            }
            0x531C57 => {
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x531C62; continue; }
                pc = 0x531C59;
                continue;
            }
            0x531C59 => {
                eax = ecx;
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x7E48)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x7E48), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = addo;
                pc = 0x531C62;
                continue;
            }
            0x531C62 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x531C70;
                continue;
            }
            0x531C70 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x73B0), (ebx));
                let addo = 0x14;
                eax = eax.wrapping_add(0x14);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x118;
                if fl_a < fl_b { pc = 0x531C70; continue; }
                pc = 0x531C87;
                continue;
            }
            0x531C87 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x739C), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x5D0), (1));
                ecx = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531CB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x531CB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531960, 0x531CB2);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7E41)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x531CE8; continue; }
                pc = 0x531CC1;
                continue;
            }
            0x531CC1 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531CD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x531CD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531960, 0x531CD0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531CDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_531880(&mut r) { self.gen_bt.push(0x531CDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531960, 0x531CDB);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w8(ecx.wrapping_add(0x7E41), (0) as u8);
                pc = 0x531CE8;
                continue;
            }
            0x531CE8 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x531d00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_531d00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x531D00, 0);
        let mut pc = 0x531D00u32;
        loop {
            match pc {
            0x531D00 => {
                fl_a = esp; fl_b = 0x414;
                esp = esp.wrapping_sub(0x414);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x420));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E23)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x13), (0) as u8);
                if fl_a == fl_b { pc = 0x531D3E; continue; }
                pc = 0x531D25;
                continue;
            }
            0x531D25 => {
                ecx = self.m.r32(esp.wrapping_add(0x42C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531D39);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_531960(&mut r) { self.gen_bt.push(0x531D39); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x531D39);
                self.m.w8(esp.wrapping_add(0x13), (1) as u8);
                pc = 0x531D3E;
                continue;
            }
            0x531D3E => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x531D50;
                continue;
            }
            0x531D50 => {
                edx = self.m.r32(esp.wrapping_add(0x42C));
                eax = self.m.r32(edx.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x531DAD; continue; }
                pc = 0x531D5E;
                continue;
            }
            0x531D5E => {
                ebx = self.m.r32(eax);
                esi = eax.wrapping_add(8);
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x531DAD; continue; }
                pc = 0x531D67;
                continue;
            }
            0x531D67 => {
                fl_a = ebx; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x531DAD; continue; }
                pc = 0x531D6F;
                continue;
            }
            0x531D6F => {
                fl_a = ebx; fl_b = 4;
                ebx = ebx.wrapping_sub(4);
                if fl_a == fl_b { pc = 0x531D86; continue; }
                pc = 0x531D74;
                continue;
            }
            0x531D74 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531D83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x531D83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x531D83);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x531D86;
                continue;
            }
            0x531D86 => {
                ecx = self.m.r32(esp.wrapping_add(0x42C));
                eax = self.m.r32(ecx.wrapping_add(0x14));
                edi = self.m.r32(esi);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x531DBC; continue; }
                pc = 0x531D98;
                continue;
            }
            0x531D98 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = edx;
                self.m.w32(ecx.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x531DB3; continue; }
                pc = 0x531DA2;
                continue;
            }
            0x531DA2 => {
                self.m.w32(ecx.wrapping_add(0x10), (edx));
                self.m.w32(ecx.wrapping_add(0xC), (edx));
                self.m.w32(ecx.wrapping_add(8), (edx));
                pc = 0x531DB8;
                continue;
            }
            0x531DAD => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = edx;
                pc = 0x531DCA;
                continue;
            }
            0x531DB3 => {
                fl_a = eax; fl_b = self.m.r32(ecx);
                eax = eax.wrapping_sub(self.m.r32(ecx));
                self.m.w32(ecx.wrapping_add(0xC), (eax));
                pc = 0x531DB8;
                continue;
            }
            0x531DB8 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ecx.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(ecx.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x18)); fl_b = addo;
                pc = 0x531DBC;
                continue;
            }
            0x531DBC => {
                fl_a = edi; fl_b = 0x2B;
                esi = 1;
                if fl_a == fl_b { pc = 0x531E62; continue; }
                pc = 0x531DCA;
                continue;
            }
            0x531DCA => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = (((self.m.r8(edx.wrapping_add(0x7E03)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x531DFB; continue; }
                pc = 0x531DD9;
                continue;
            }
            0x531DD9 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x531DF4; continue; }
                pc = 0x531DE0;
                continue;
            }
            0x531DE0 => {
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531DEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_531960(&mut r) { self.gen_bt.push(0x531DEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x531DEF);
                self.m.w8(esp.wrapping_add(0x13), (1) as u8);
                pc = 0x531DF4;
                continue;
            }
            0x531DF4 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531DFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_530890(&mut r) { self.gen_bt.push(0x531DFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x531DFB);
                pc = 0x531DFB;
                continue;
            }
            0x531DFB => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = (edx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0x7E04)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x531E53; continue; }
                pc = 0x531E0B;
                continue;
            }
            0x531E0B => {
                eax = self.m.r32(ebp.wrapping_add(0x484));
                fl_a = eax; fl_b = 4;
                if fl_a == fl_b { pc = 0x531E53; continue; }
                pc = 0x531E16;
                continue;
            }
            0x531E16 => {
                fl_a = eax; fl_b = 5;
                if fl_a == fl_b { pc = 0x531E53; continue; }
                pc = 0x531E1B;
                continue;
            }
            0x531E1B => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x531F9C; continue; }
                pc = 0x531E23;
                continue;
            }
            0x531E23 => {
                fl_a = edi; fl_b = 0x6C;
                if fl_a > fl_b { pc = 0x531E3F; continue; }
                pc = 0x531E28;
                continue;
            }
            0x531E28 => {
                eax = (self.m.r8(edi.wrapping_add(0x5322B4)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5322A4));
                continue;
            }
            0x531E36 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x725C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x531E53; continue; }
                pc = 0x531E3F;
                continue;
            }
            0x531E3F => {
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) > 0 { pc = 0x531E4C; continue; }
                pc = 0x531E43;
                continue;
            }
            0x531E43 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x7264)); fl_b = 0;
                pc = 0x531E4A;
                continue;
            }
            0x531E4A => {
                if fl_a == fl_b { pc = 0x531E53; continue; }
                pc = 0x531E4C;
                continue;
            }
            0x531E4C => {
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531E53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5309e0(&mut r) { self.gen_bt.push(0x531E53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x531E53);
                pc = 0x531E53;
                continue;
            }
            0x531E53 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x531FCB; continue; }
                pc = 0x531E5B;
                continue;
            }
            0x531E5B => {
                ecx = self.m.r32(esp.wrapping_add(0x42C));
                pc = 0x531E62;
                continue;
            }
            0x531E62 => {
                fl_a = edi; fl_b = 0x6C;
                if fl_a == fl_b { pc = 0x531FD2; continue; }
                pc = 0x531E6B;
                continue;
            }
            0x531E6B => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9D1)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x531F01; continue; }
                pc = 0x531E81;
                continue;
            }
            0x531E81 => {
                fl_a = self.m.r32(eax.wrapping_add(0x5FC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x531EA3; continue; }
                pc = 0x531E8A;
                continue;
            }
            0x531E8A => {
                self.m.w8(0x8C1EC0, (0) as u8);
                pc = 0x531F01;
                continue;
            }
            0x531E93 => {
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                edx = (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = edx;
                pc = 0x531E4A;
                continue;
            }
            0x531EA3 => {
                fl_a = (((self.m.r8(0x8C1EC0) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x531F01; continue; }
                pc = 0x531EAC;
                continue;
            }
            0x531EAC => {
                edx = self.m.r32(eax.wrapping_add(0x528));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0x20)); fl_b = ecx;
                self.m.w8(0x8C1EC0, (1) as u8);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x531F01; continue; }
                pc = 0x531EC0;
                continue;
            }
            0x531EC0 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x528));
                eax = self.m.r32(edx.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x531EED; continue; }
                pc = 0x531ED6;
                continue;
            }
            0x531ED6 => {
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = 0x12;
                if fl_a != fl_b { pc = 0x531EED; continue; }
                pc = 0x531EDC;
                continue;
            }
            0x531EDC => {
                edx = 0x8000;
                self.m.w32(eax.wrapping_add(0x24C), (edx));
                self.m.w32(eax.wrapping_add(0x270), (edx));
                pc = 0x531EED;
                continue;
            }
            0x531EED => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x528));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x531EC0; continue; }
                pc = 0x531F01;
                continue;
            }
            0x531F01 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531F0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_530f80(&mut r) { self.gen_bt.push(0x531F0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x531F0D);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x531FC2; continue; }
                pc = 0x531F15;
                continue;
            }
            0x531F15 => {
                if fl_a != 0 { pc = 0x531F8E; continue; }
                pc = 0x531F17;
                continue;
            }
            0x531F17 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x531F39; continue; }
                pc = 0x531F1E;
                continue;
            }
            0x531F1E => {
                edx = self.m.r32(esp.wrapping_add(0x42C));
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531F34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_531960(&mut r) { self.gen_bt.push(0x531F34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x531F34);
                self.m.w8(esp.wrapping_add(0x13), (1) as u8);
                pc = 0x531F39;
                continue;
            }
            0x531F39 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x7264)); fl_b = 0;
                if fl_a == fl_b { pc = 0x531F5B; continue; }
                pc = 0x531F48;
                continue;
            }
            0x531F48 => {
                fl_a = edi; fl_b = 0x2B;
                if fl_a == fl_b { pc = 0x531F5B; continue; }
                pc = 0x531F4D;
                continue;
            }
            0x531F4D => {
                ecx = self.m.r32(eax.wrapping_add(0x726C));
                self.m.w8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DF0), (0) as u8);
                pc = 0x531F5B;
                continue;
            }
            0x531F5B => {
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531F69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_531880(&mut r) { self.gen_bt.push(0x531F69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x531F69);
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(8));
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531F7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x531F7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x531F7B);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x4624)); fl_b = 6;
                if fl_a == fl_b { pc = 0x5320D4; continue; }
                pc = 0x531F8E;
                continue;
            }
            0x531F8E => {
                fl_a = edi; fl_b = 2;
                if fl_a != fl_b { pc = 0x531D50; continue; }
                pc = 0x531F97;
                continue;
            }
            0x531F97 => {
                pc = 0x5320D4;
                continue;
            }
            0x531F9C => {
                eax = ecx;
                fl_a = self.m.r32(eax.wrapping_add(0x725C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x531FCB; continue; }
                pc = 0x531FA7;
                continue;
            }
            0x531FA7 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E04)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) > (fl_b as u8 as i8) { pc = 0x531FB9; continue; }
                pc = 0x531FB0;
                continue;
            }
            0x531FB0 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7264)); fl_b = 0;
                if fl_a == fl_b { pc = 0x531FCB; continue; }
                pc = 0x531FB9;
                continue;
            }
            0x531FB9 => {
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531FC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5309e0(&mut r) { self.gen_bt.push(0x531FC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x531FC0);
                pc = 0x531FCB;
                continue;
            }
            0x531FC2 => {
                fl_a = eax; fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x532296; continue; }
                pc = 0x531FCB;
                continue;
            }
            0x531FCB => {
                ecx = self.m.r32(esp.wrapping_add(0x42C));
                pc = 0x531FD2;
                continue;
            }
            0x531FD2 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x531FE8; continue; }
                pc = 0x531FD9;
                continue;
            }
            0x531FD9 => {
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x531FE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_531960(&mut r) { self.gen_bt.push(0x531FE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x531FE8);
                pc = 0x531FE8;
                continue;
            }
            0x531FE8 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x532009; continue; }
                pc = 0x531FF1;
                continue;
            }
            0x531FF1 => {
                eax = self.m.r32(0x7A0884);
                ecx = self.m.r32(eax.wrapping_add(0xA0));
                fl_a = self.m.r32(ecx.wrapping_add(0x484)); fl_b = 4;
                if fl_a == fl_b { pc = 0x5320D4; continue; }
                pc = 0x532009;
                continue;
            }
            0x532009 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53201A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53201A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x53201A);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532027);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_531880(&mut r) { self.gen_bt.push(0x532027); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x532027);
                edi = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xEF38)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5320D4; continue; }
                pc = 0x53203D;
                continue;
            }
            0x53203D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532042);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x532042); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x532042);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53205D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53205D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x53205D);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                esi = self.m.r32(eax.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = 0x733; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532079);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x532079); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x532079);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x532086; continue; }
                pc = 0x532082;
                continue;
            }
            0x532082 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5320B0;
                continue;
            }
            0x532086 => {
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532096);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x532096); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x532096);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53209E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592300(&mut r) { self.gen_bt.push(0x53209E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x53209E);
                ecx = eax;
                eax = 0x779428;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5320AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_439400(&mut r) { self.gen_bt.push(0x5320AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x5320AA);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5320B0;
                continue;
            }
            0x5320B0 => {
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5320B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5320B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x5320B6);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5320D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5320D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x5320D1);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5320D4;
                continue;
            }
            0x5320D4 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF354)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x532135; continue; }
                pc = 0x5320E6;
                continue;
            }
            0x5320E6 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xF358)); fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x532135; continue; }
                pc = 0x5320F0;
                continue;
            }
            0x5320F0 => {
                self.m.w32(ebp.wrapping_add(0x474), (1));
                self.m.w32(ebp.wrapping_add(0x484), (4));
                self.m.w32(ebp.wrapping_add(0x47C), (edx));
                self.m.w32(ebp.wrapping_add(0x480), (edx));
                self.m.w32(ebp.wrapping_add(0xEC), (0xFFFFFFFF));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x4D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x532135; continue; }
                pc = 0x532126;
                continue;
            }
            0x532126 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x75; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532135);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x532135); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x532135);
                pc = 0x532135;
                continue;
            }
            0x532135 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x18));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53213F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53213F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x53213F);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x528));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532150);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fd300(&mut r) { self.gen_bt.push(0x532150); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x532150);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x5D0), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(esp.wrapping_add(0x42C));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x5CC)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x5CC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x5CC)); fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532178);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5329c0(&mut r) { self.gen_bt.push(0x532178); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x532178);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98B0)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x53228A; continue; }
                pc = 0x53218A;
                continue;
            }
            0x53218A => {
                fl_a = self.m.r32(eax.wrapping_add(0x8140)); fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if fl_a <= fl_b { pc = 0x53228A; continue; }
                pc = 0x53219A;
                continue;
            }
            0x53219A => {
                pc = 0x5321A0;
                continue;
            }
            0x5321A0 => {
                edi = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = (((self.m.r8(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x7F14)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x532241; continue; }
                pc = 0x5321B4;
                continue;
            }
            0x5321B4 => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5321BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5261e0(&mut r) { self.gen_bt.push(0x5321BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x5321BB);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5321C9; continue; }
                pc = 0x5321BF;
                continue;
            }
            0x5321BF => {
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5321C9; continue; }
                pc = 0x5321C5;
                continue;
            }
            0x5321C5 => {
                eax = (eax & !0xFF) | ((1) & 0xFF);
                pc = 0x5321CB;
                continue;
            }
            0x5321C9 => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                pc = 0x5321CB;
                continue;
            }
            0x5321CB => {
                esi = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x7F20));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x53220D; continue; }
                pc = 0x5321D6;
                continue;
            }
            0x5321D6 => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5321FA; continue; }
                pc = 0x5321DA;
                continue;
            }
            0x5321DA => {
                edx = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x7F0C));
                eax = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x7F04));
                ecx = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x7F00));
                edi = self.m.r32(edi.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5321FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5463f0(&mut r) { self.gen_bt.push(0x5321FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x5321FA);
                pc = 0x5321FA;
                continue;
            }
            0x5321FA => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ebx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7F20));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0xC)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = addo;
                pc = 0x532268;
                continue;
            }
            0x53220D => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x532268; continue; }
                pc = 0x532211;
                continue;
            }
            0x532211 => {
                eax = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x7F0C));
                ecx = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x7F04));
                edx = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x7F00));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x7F1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x7F18));
                edi = self.m.r32(edi.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53223F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546430(&mut r) { self.gen_bt.push(0x53223F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x53223F);
                pc = 0x532268;
                continue;
            }
            0x532241 => {
                eax = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x7F0C));
                ecx = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x7F08));
                edx = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x7F04));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x7F00));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532268);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526270(&mut r) { self.gen_bt.push(0x532268); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x531D00, 0x532268);
                pc = 0x532268;
                continue;
            }
            0x532268 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x24;
                ebx = ebx.wrapping_add(0x24);
                fl_a = ebx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x8140));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a < fl_b { pc = 0x5321A0; continue; }
                pc = 0x532288;
                continue;
            }
            0x532288 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x53228A;
                continue;
            }
            0x53228A => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x8140), (ebx));
                pc = 0x532296;
                continue;
            }
            0x532296 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x532330 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_532330(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x532330, 0);
        let mut pc = 0x532330u32;
        loop {
            match pc {
            0x532330 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                self.m.w32(ebx.wrapping_add(8), (eax));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(ebx.wrapping_add(0x20), (eax));
                self.m.w32(ebx.wrapping_add(0x1C), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0xD778));
                fl_a = esi; fl_b = 0xFFFFFFFF;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x38;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53247C; continue; }
                pc = 0x532367;
                continue;
            }
            0x532367 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = 0xFFFFFFFE;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                let addo = 0x5C8;
                eax = eax.wrapping_add(0x5C8);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532380);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x532380); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x532380);
                esi = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6654C0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532393);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x532393); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x532393);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x600;
                ecx = ecx.wrapping_add(0x600);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5323A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541660(&mut r) { self.gen_bt.push(0x5323A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x5323A5);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6654C8));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x360C;
                edx = edx.wrapping_add(0x360C);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5323C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541b80(&mut r) { self.gen_bt.push(0x5323C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x5323C2);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x3934;
                eax = eax.wrapping_add(0x3934);
                fl_a = eax; fl_b = addo;
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6654C8));
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5323DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541b80(&mut r) { self.gen_bt.push(0x5323DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x5323DE);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6654D0));
                let addo = 0x3C5C;
                ecx = ecx.wrapping_add(0x3C5C);
                fl_a = ecx; fl_b = addo;
                { let v = 0x47; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5323FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541b80(&mut r) { self.gen_bt.push(0x5323FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x5323FB);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6654D8));
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x3F84;
                edx = edx.wrapping_add(0x3F84);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532418);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541b80(&mut r) { self.gen_bt.push(0x532418); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x532418);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x45D4;
                eax = eax.wrapping_add(0x45D4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x10;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532430);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x532430); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x532430);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x45E8;
                ecx = ecx.wrapping_add(0x45E8);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532447);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x532447); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x532447);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6654C8));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x42AC;
                edx = edx.wrapping_add(0x42AC);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532468);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541b80(&mut r) { self.gen_bt.push(0x532468); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x532468);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x45F4;
                ecx = ecx.wrapping_add(0x45F4);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x34;
                pc = 0x5324F6;
                continue;
            }
            0x53247C => {
                let addo = 0x5C8;
                eax = eax.wrapping_add(0x5C8);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = 0x65;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5324CC; continue; }
                pc = 0x532489;
                continue;
            }
            0x532489 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53248E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x53248E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x53248E);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x600;
                edx = edx.wrapping_add(0x600);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5324A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541660(&mut r) { self.gen_bt.push(0x5324A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x5324A2);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x360C;
                eax = eax.wrapping_add(0x360C);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xFD8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5324B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5324B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x5324B8);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x45E8;
                ecx = ecx.wrapping_add(0x45E8);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x40;
                pc = 0x5324F6;
                continue;
            }
            0x5324CC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5324D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5324D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x5324D1);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x600;
                edx = edx.wrapping_add(0x600);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5324E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541660(&mut r) { self.gen_bt.push(0x5324E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x5324E5);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x360C;
                eax = eax.wrapping_add(0x360C);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x101C;
                pc = 0x5324F6;
                continue;
            }
            0x5324F6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5324FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5324FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x5324FB);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x4628;
                ecx = ecx.wrapping_add(0x4628);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53250F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_521d20(&mut r) { self.gen_bt.push(0x53250F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x53250F);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x528));
                eax = self.m.r32(ebx);
                edx = self.m.r32(ebx.wrapping_add(0xC));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (0x21) as u8);
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                let addo = 0x228;
                ecx = ecx.wrapping_add(0x228);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xC;
                esi = ebx;
                self.m.w32(ebx.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532545);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x532545); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x532545);
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = 0x234;
                eax = eax.wrapping_add(0x234);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532557);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x532557); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x532557);
                ecx = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532561);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x532561); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x532561);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1F1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x532584; continue; }
                pc = 0x532576;
                continue;
            }
            0x532576 => {
                edx = self.m.r32(eax.wrapping_add(0xD988));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532584);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x532584); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x532584);
                pc = 0x532584;
                continue;
            }
            0x532584 => {
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53258B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d910(&mut r) { self.gen_bt.push(0x53258B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532330, 0x53258B);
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

    /// WA 0x5325a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5325a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5325A0, 0);
        let mut pc = 0x5325A0u32;
        loop {
            match pc {
            0x5325A0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x6118C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5325CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5325CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x5325CB);
                ecx = self.m.r32(ebp.wrapping_add(8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = edi;
                if fl_a == fl_b { pc = 0x5325DD; continue; }
                pc = 0x5325D4;
                continue;
            }
            0x5325D4 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5325DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5325DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x5325DD);
                pc = 0x5325DD;
                continue;
            }
            0x5325DD => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x528));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5325EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fd300(&mut r) { self.gen_bt.push(0x5325EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x5325EE);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x528));
                fl_a = ecx; fl_b = edi;
                if fl_a == fl_b { pc = 0x532606; continue; }
                pc = 0x5325FE;
                continue;
            }
            0x5325FE => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532606);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x532606); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x532606);
                pc = 0x532606;
                continue;
            }
            0x532606 => {
                self.m.w32(ebx.wrapping_add(0xC), (edi));
                self.m.w32(ebx.wrapping_add(0x20), (edi));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(ecx.wrapping_add(0xD778));
                let addo = 0x5C8;
                eax = eax.wrapping_add(0x5C8);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                self.m.w32(ebx.wrapping_add(0xC), (edi));
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53276F; continue; }
                pc = 0x53262E;
                continue;
            }
            0x53262E => {
                ecx = self.m.r32(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532637);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x532637); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x532637);
                edx = self.m.r32(ebx.wrapping_add(0xC));
                let addo = 0x3B;
                edx = edx.wrapping_add(0x3B);
                fl_a = edx; fl_b = addo;
                edx = edx & 0xFFFFFFFC;
                fl_a = edx; fl_b = 0;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0xC), (edx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53265B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5416d0(&mut r) { self.gen_bt.push(0x53265B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x53265B);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x360C;
                eax = eax.wrapping_add(0x360C);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x10;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532671);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541af0(&mut r) { self.gen_bt.push(0x532671); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x532671);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x3934;
                ecx = ecx.wrapping_add(0x3934);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x10;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532688);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541af0(&mut r) { self.gen_bt.push(0x532688); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x532688);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x3C5C;
                edx = edx.wrapping_add(0x3C5C);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x47;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53269F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541af0(&mut r) { self.gen_bt.push(0x53269F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x53269F);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x3F84;
                eax = eax.wrapping_add(0x3F84);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x64;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5326B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541af0(&mut r) { self.gen_bt.push(0x5326B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x5326B5);
                edx = self.m.r32(ebx.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(ebx);
                let addo = 3;
                edx = edx.wrapping_add(3);
                fl_a = edx; fl_b = addo;
                edx = edx & 0xFFFFFFFC;
                fl_a = edx; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0xC), (edx));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(ecx);
                self.m.w32(eax.wrapping_add(0x45D4), (edx));
                edx = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(eax.wrapping_add(0x45D8), (edx));
                edx = self.m.r32(ecx.wrapping_add(8));
                self.m.w32(eax.wrapping_add(0x45DC), (edx));
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                let addo = 0x45D4;
                eax = eax.wrapping_add(0x45D4);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                let addo = 0x10;
                { let v = (self.m.r32(ebx.wrapping_add(0xC)).wrapping_add(0x10)); self.m.w32(ebx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = addo;
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = ecx.wrapping_add(3);
                ecx = self.m.r32(ebx);
                edx = edx & 0xFFFFFFFC;
                fl_a = edx; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0xC), (edx));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(ecx);
                self.m.w32(eax.wrapping_add(0x45E8), (edx));
                edx = self.m.r32(ecx.wrapping_add(4));
                let addo = 0x45E8;
                eax = eax.wrapping_add(0x45E8);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax.wrapping_add(4), (edx));
                ecx = self.m.r32(ecx.wrapping_add(8));
                self.m.w32(eax.wrapping_add(8), (ecx));
                let addo = 0xC;
                { let v = (self.m.r32(ebx.wrapping_add(0xC)).wrapping_add(0xC)); self.m.w32(ebx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = addo;
                edx = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x42AC;
                edx = edx.wrapping_add(0x42AC);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x10;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53273E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541af0(&mut r) { self.gen_bt.push(0x53273E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x53273E);
                eax = self.m.r32(ebx.wrapping_add(0xC));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ebx);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 0x45F4;
                ecx = ecx.wrapping_add(0x45F4);
                fl_a = ecx; fl_b = addo;
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                { let v = 0x34; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532763);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x532763); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x532763);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x34;
                { let v = (self.m.r32(ebx.wrapping_add(0xC)).wrapping_add(0x34)); self.m.w32(ebx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = addo;
                pc = 0x532845;
                continue;
            }
            0x53276F => {
                fl_a = ecx; fl_b = 0x65;
                ecx = self.m.r32(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5327F5; continue; }
                pc = 0x532778;
                continue;
            }
            0x532778 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53277D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x53277D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x53277D);
                let addo = 0x38;
                { let v = (self.m.r32(ebx.wrapping_add(0xC)).wrapping_add(0x38)); self.m.w32(ebx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532796);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5416d0(&mut r) { self.gen_bt.push(0x532796); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x532796);
                eax = self.m.r32(ebx.wrapping_add(0xC));
                edx = self.m.r32(ebx);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                { let v = 0xFD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x360C;
                ecx = ecx.wrapping_add(0x360C);
                fl_a = ecx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5327BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5327BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x5327BE);
                let addo = 0xFD8;
                { let v = (self.m.r32(ebx.wrapping_add(0xC)).wrapping_add(0xFD8)); self.m.w32(ebx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = addo;
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                edx = self.m.r32(ebx);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x45E8;
                eax = eax.wrapping_add(0x45E8);
                fl_a = eax; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0xC), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5327EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5327EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x5327EC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x40;
                { let v = (self.m.r32(ebx.wrapping_add(0xC)).wrapping_add(0x40)); self.m.w32(ebx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = addo;
                pc = 0x532845;
                continue;
            }
            0x5327F5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5327FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5327FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x5327FA);
                let addo = 0x38;
                { let v = (self.m.r32(ebx.wrapping_add(0xC)).wrapping_add(0x38)); self.m.w32(ebx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532813);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5416d0(&mut r) { self.gen_bt.push(0x532813); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x532813);
                eax = self.m.r32(ebx.wrapping_add(0xC));
                edx = self.m.r32(ebx);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                { let v = 0x101C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x360C;
                ecx = ecx.wrapping_add(0x360C);
                fl_a = ecx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53283B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x53283B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x53283B);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x101C;
                { let v = (self.m.r32(ebx.wrapping_add(0xC)).wrapping_add(0x101C)); self.m.w32(ebx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = addo;
                pc = 0x532845;
                continue;
            }
            0x532845 => {
                esi = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x4628;
                esi = esi.wrapping_add(0x4628);
                fl_a = esi; fl_b = addo;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532858);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_521ea0(&mut r) { self.gen_bt.push(0x532858); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x532858);
                { let v = 0x264; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532862);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x532862); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x532862);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x244; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532877);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x532877); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x532877);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if fl_a == fl_b { pc = 0x532895; continue; }
                pc = 0x532886;
                continue;
            }
            0x532886 => {
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532891);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb5f0(&mut r) { self.gen_bt.push(0x532891); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x532891);
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x532897;
                continue;
            }
            0x532895 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x532897;
                continue;
            }
            0x532897 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x528), (eax));
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = addo;
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x53291C; continue; }
                pc = 0x5328C1;
                continue;
            }
            0x5328C1 => {
                { let v = 0x324; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5328CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5328CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x5328CB);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x304; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5328DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5328DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x5328DC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x18), (1));
                if fl_a == fl_b { pc = 0x532915; continue; }
                pc = 0x5328EF;
                continue;
            }
            0x5328EF => {
                edi = self.m.r32(ebp.wrapping_add(0x48C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5328FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55b560(&mut r) { self.gen_bt.push(0x5328FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x5328FD);
                self.m.w32(esi, (0x669C28));
                self.m.w32(esi.wrapping_add(0x30), (0x669C44));
                self.m.w32(esi.wrapping_add(0x300), (edi));
                self.m.w32(ebp.wrapping_add(8), (esi));
                pc = 0x532959;
                continue;
            }
            0x532915 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_add(8), (esi));
                pc = 0x532959;
                continue;
            }
            0x53291C => {
                { let v = 0x320; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532926);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x532926); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x532926);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x300; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532937);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x532937); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x532937);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x18), (2));
                if fl_a == fl_b { pc = 0x532954; continue; }
                pc = 0x53294A;
                continue;
            }
            0x53294A => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532952);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55b560(&mut r) { self.gen_bt.push(0x532952); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x532952);
                pc = 0x532956;
                continue;
            }
            0x532954 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x532956;
                continue;
            }
            0x532956 => {
                self.m.w32(ebp.wrapping_add(8), (eax));
                pc = 0x532959;
                continue;
            }
            0x532959 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1F1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x532994; continue; }
                pc = 0x53296E;
                continue;
            }
            0x53296E => {
                eax = self.m.r32(ebx.wrapping_add(0xC));
                ecx = self.m.r32(ebx);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w32(eax.wrapping_add(0xD988), (ecx));
                pc = 0x532994;
                continue;
            }
            0x532994 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53299B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d830(&mut r) { self.gen_bt.push(0x53299B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5325A0, 0x53299B);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x72E4), (0xE));
                ecx = self.m.r32(esp.wrapping_add(8));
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

    /// WA 0x5329c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5329c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5329C0, 0);
        let mut pc = 0x5329C0u32;
        loop {
            match pc {
            0x5329C0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x532C8E; continue; }
                pc = 0x5329D1;
                continue;
            }
            0x5329D1 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = ebx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x532A95; continue; }
                pc = 0x5329E5;
                continue;
            }
            0x5329E5 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x18)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x532A95; continue; }
                pc = 0x5329EE;
                continue;
            }
            0x5329EE => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                self.m.w32(edx.wrapping_add(0xF344), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98B0)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x532A14; continue; }
                pc = 0x532A05;
                continue;
            }
            0x532A05 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532A14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x532A14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5329C0, 0x532A14);
                pc = 0x532A14;
                continue;
            }
            0x532A14 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x98AC), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x98B0), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                esi = 1;
                fl_a = self.m.r32(eax.wrapping_add(0x72D8)); fl_b = esi;
                if fl_a != fl_b { pc = 0x532A47; continue; }
                pc = 0x532A3F;
                continue;
            }
            0x532A3F => {
                fl_a = self.m.r32(eax.wrapping_add(0x72DC)); fl_b = esi;
                if fl_a == fl_b { pc = 0x532A89; continue; }
                pc = 0x532A47;
                continue;
            }
            0x532A47 => {
                self.m.w32(eax.wrapping_add(0x72D8), (0x10000));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xD988));
                self.m.w32(eax.wrapping_add(0x72DC), (edx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x532A89; continue; }
                pc = 0x532A71;
                continue;
            }
            0x532A71 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax.wrapping_add(0x72DC));
                edx = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x72D8));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532A89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x532A89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5329C0, 0x532A89);
                pc = 0x532A89;
                continue;
            }
            0x532A89 => {
                self.m.w32(ebp.wrapping_add(0xEC), (0xFFFFFFFF));
                pc = 0x532A9A;
                continue;
            }
            0x532A95 => {
                esi = 1;
                pc = 0x532A9A;
                continue;
            }
            0x532A9A => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98B0)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x532AB4; continue; }
                pc = 0x532AA8;
                continue;
            }
            0x532AA8 => {
                eax = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x38));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532AB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x532AB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5329C0, 0x532AB4);
                pc = 0x532AB4;
                continue;
            }
            0x532AB4 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98A0)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x532B5E; continue; }
                pc = 0x532AC6;
                continue;
            }
            0x532AC6 => {
                fl_a = self.m.r32(eax.wrapping_add(0x98A4)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x532B5E; continue; }
                pc = 0x532AD2;
                continue;
            }
            0x532AD2 => {
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x532B5E; continue; }
                pc = 0x532ADE;
                continue;
            }
            0x532ADE => {
                fl_a = self.m.r32(eax.wrapping_add(0x9890)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x532B5E; continue; }
                pc = 0x532AE6;
                continue;
            }
            0x532AE6 => {
                fl_a = self.m.r32(eax.wrapping_add(0x9894)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x532B5E; continue; }
                pc = 0x532AEE;
                continue;
            }
            0x532AEE => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(eax.wrapping_add(0x18), (ebx));
                self.m.w32(eax.wrapping_add(0x14), (ebx));
                self.m.w32(eax.wrapping_add(0x10), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w32(eax.wrapping_add(0x9898), (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x98A4), (esi));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x98B0), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x30));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532B3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x532B3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5329C0, 0x532B3A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x532B6A; continue; }
                pc = 0x532B3E;
                continue;
            }
            0x532B3E => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                esi = eax.wrapping_add(0x8168);
                edi = eax.wrapping_add(0x8CFC);
                ecx = 0x2E5;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                esi = 1;
                pc = 0x532B6A;
                continue;
            }
            0x532B5E => {
                fl_a = self.m.r32(eax.wrapping_add(0x98B4)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x532C26; continue; }
                pc = 0x532B6A;
                continue;
            }
            0x532B6A => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E20)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x532B7E; continue; }
                pc = 0x532B78;
                continue;
            }
            0x532B78 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x532B88;
                continue;
            }
            0x532B7E => {
                self.m.w32(eax.wrapping_add(0x7E44), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x532B88;
                continue;
            }
            0x532B88 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532B8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_532330(&mut r) { self.gen_bt.push(0x532B8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5329C0, 0x532B8E);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w32(ebp.wrapping_add(0x264), (ecx));
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E20)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x532BFC; continue; }
                pc = 0x532BA8;
                continue;
            }
            0x532BA8 => {
                ecx = self.m.r32(eax.wrapping_add(0x7E44));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x532BFC; continue; }
                pc = 0x532BB2;
                continue;
            }
            0x532BB2 => {
                edx = self.m.r32(eax.wrapping_add(0x520));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp.wrapping_add(0x26C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp.wrapping_add(0x268);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532BD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546170(&mut r) { self.gen_bt.push(0x532BD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5329C0, 0x532BD1);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x48));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532BE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x532BE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5329C0, 0x532BE1);
                let addo = eax;
                { let v = (self.m.r32(edi).wrapping_add(eax)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esi).wrapping_add(eax)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = addo;
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7E44), (0xFFFFFFFF));
                esi = 1;
                pc = 0x532C20;
                continue;
            }
            0x532BFC => {
                eax = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x48));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532C08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x532C08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5329C0, 0x532C08);
                edx = self.m.r32(ebp.wrapping_add(0xC));
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532C12);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546140(&mut r) { self.gen_bt.push(0x532C12); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5329C0, 0x532C12);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x268), (eax));
                self.m.w32(ebp.wrapping_add(0x26C), (eax));
                pc = 0x532C20;
                continue;
            }
            0x532C20 => {
                self.m.w32(ebp.wrapping_add(0x270), (esi));
                pc = 0x532C26;
                continue;
            }
            0x532C26 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x9890)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x532C3A; continue; }
                pc = 0x532C34;
                continue;
            }
            0x532C34 => {
                self.m.w32(eax.wrapping_add(0x98A0), (ebx));
                pc = 0x532C3A;
                continue;
            }
            0x532C3A => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x532C80; continue; }
                pc = 0x532C42;
                continue;
            }
            0x532C42 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98A8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x532C80; continue; }
                pc = 0x532C50;
                continue;
            }
            0x532C50 => {
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x532C80; continue; }
                pc = 0x532C58;
                continue;
            }
            0x532C58 => {
                fl_a = self.m.r32(eax.wrapping_add(0x98A4)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x532C80; continue; }
                pc = 0x532C60;
                continue;
            }
            0x532C60 => {
                eax = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x44));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532C6C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x532C6C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5329C0, 0x532C6C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x532C80; continue; }
                pc = 0x532C70;
                continue;
            }
            0x532C70 => {
                self.m.w32(ebp.wrapping_add(0x464), (0xFFFFFFFF));
                self.m.w32(ebp.wrapping_add(0x460), (esi));
                pc = 0x532C80;
                continue;
            }
            0x532C80 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x98A8), (ebx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x532C8E;
                continue;
            }
            0x532C8E => {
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

    /// WA 0x532ca0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_532ca0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x532CA0, 0);
        let mut pc = 0x532CA0u32;
        loop {
            match pc {
            0x532CA0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x22C), (0xFFFFFFFF));
                fl_a = self.m.r32(ebp.wrapping_add(0x49C)); fl_b = 1;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x532CD6; continue; }
                pc = 0x532CBF;
                continue;
            }
            0x532CBF => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 3;
                self.m.w8(esp.wrapping_add(0x1C), (1) as u8);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x532CDB; continue; }
                pc = 0x532CD6;
                continue;
            }
            0x532CD6 => {
                self.m.w8(esp.wrapping_add(0x1C), (0) as u8);
                pc = 0x532CDB;
                continue;
            }
            0x532CDB => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x532D39; continue; }
                pc = 0x532CEE;
                continue;
            }
            0x532CEE => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (self.m.r8(ecx) as u32);
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                edi = ebp.wrapping_add(0x22C);
                pc = 0x532D08;
                continue;
            }
            0x532D08 => {
                ecx = self.m.r32(edi);
                fl_a = ecx; fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x532D18; continue; }
                pc = 0x532D0F;
                continue;
            }
            0x532D0F => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x532D21;
                continue;
            }
            0x532D18 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x532D21; continue; }
                pc = 0x532D1C;
                continue;
            }
            0x532D1C => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                ebx = eax;
                pc = 0x532D21;
                continue;
            }
            0x532D21 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x532D08; continue; }
                pc = 0x532D2D;
                continue;
            }
            0x532D2D => {
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x532EBC; continue; }
                pc = 0x532D35;
                continue;
            }
            0x532D35 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x532D71; continue; }
                pc = 0x532D39;
                continue;
            }
            0x532D39 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ebp.wrapping_add(0x22C), (1));
                edx = self.m.r32(eax.wrapping_add(0x24));
                self.m.w8(edx.wrapping_add(0xD9DD), (0) as u8);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                edi = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532D65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522030(&mut r) { self.gen_bt.push(0x532D65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532CA0, 0x532D65);
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x532D71 => {
                fl_a = esi; fl_b = 1;
                if fl_a != fl_b { pc = 0x532DD5; continue; }
                pc = 0x532D76;
                continue;
            }
            0x532D76 => {
                ebx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ebp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x22C), (esi));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                self.m.w8(ecx.wrapping_add(0xD9DD), ((ebx & 0xFF)) as u8);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edi = (((ebx & 0xFF) as u8 as i8 as i32) as u32);
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532DA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522030(&mut r) { self.gen_bt.push(0x532DA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532CA0, 0x532DA3);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = ebx.wrapping_add(ebx.wrapping_mul(4));
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                eax = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x696;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532DC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x532DC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532CA0, 0x532DC8);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ebx = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x532F25;
                continue;
            }
            0x532DD5 => {
                eax = self.m.r32(0x7A0EE0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x532DF5; continue; }
                pc = 0x532DDE;
                continue;
            }
            0x532DDE => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x1A5C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x532DF5; continue; }
                pc = 0x532DEA;
                continue;
            }
            0x532DEA => {
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = self.m.r32(ecx.wrapping_add(0x1A5C));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x1A5C)));
                fl_a = eax; fl_b = addo;
                pc = 0x532E1A;
                continue;
            }
            0x532DF5 => {
                eax = self.m.r32(0x7A0EDC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x532E15; continue; }
                pc = 0x532DFE;
                continue;
            }
            0x532DFE => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x1A5C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x532E15; continue; }
                pc = 0x532E0A;
                continue;
            }
            0x532E0A => {
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = self.m.r32(ecx.wrapping_add(0x1A5C));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x1A5C)));
                fl_a = eax; fl_b = addo;
                pc = 0x532E1A;
                continue;
            }
            0x532E15 => {
                eax = self.m.r32(0x699164);
                pc = 0x532E1A;
                continue;
            }
            0x532E1A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532E1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_594220(&mut r) { self.gen_bt.push(0x532E1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532CA0, 0x532E1F);
                ecx = 0x6519E4;
                ebx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532E2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5942b0(&mut r) { self.gen_bt.push(0x532E2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532CA0, 0x532E2B);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if fl_a <= fl_b { pc = 0x532EB7; continue; }
                pc = 0x532E3E;
                continue;
            }
            0x532E3E => {
                ecx = ebp.wrapping_add(0x22C);
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                pc = 0x532E50;
                continue;
            }
            0x532E50 => {
                fl_a = self.m.r32(ecx); fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x532E92; continue; }
                pc = 0x532E55;
                continue;
            }
            0x532E55 => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x10));
                esi = 0x643F2B;
                if fl_a == fl_b { pc = 0x532E65; continue; }
                pc = 0x532E60;
                continue;
            }
            0x532E60 => {
                esi = 0x650DF8;
                pc = 0x532E65;
                continue;
            }
            0x532E65 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = 5;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6654E0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532E8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_597970(&mut r) { self.gen_bt.push(0x532E8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532CA0, 0x532E8B);
                eax = self.m.r32(esp.wrapping_add(0x34));
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                pc = 0x532E92;
                continue;
            }
            0x532E92 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = (self.m.r8(edx) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 0x50;
                edi = edi.wrapping_add(0x50);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x532E50; continue; }
                pc = 0x532EB7;
                continue;
            }
            0x532EB7 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x532F25;
                continue;
            }
            0x532EBC => {
                fl_a = edx; fl_b = 1;
                if fl_a != fl_b { pc = 0x532F32; continue; }
                pc = 0x532EC1;
                continue;
            }
            0x532EC1 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x532F32; continue; }
                pc = 0x532EC5;
                continue;
            }
            0x532EC5 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x1C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x532F32; continue; }
                pc = 0x532ECC;
                continue;
            }
            0x532ECC => {
                self.m.w32(ebp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x22C), (2));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w8(edx.wrapping_add(0xD9DD), ((ebx & 0xFF)) as u8);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edi = (((ebx & 0xFF) as u8 as i8 as i32) as u32);
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532EF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522030(&mut r) { self.gen_bt.push(0x532EF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532CA0, 0x532EF9);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = ebx.wrapping_add(ebx.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x68E;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532F1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x532F1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532CA0, 0x532F1F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x532F25;
                continue;
            }
            0x532F25 => {
                eax = self.m.r32(ebp.wrapping_add(0x294));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532F32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x532F32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532CA0, 0x532F32);
                pc = 0x532F32;
                continue;
            }
            0x532F32 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x532f50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_532f50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x532F50, 0);
        let mut pc = 0x532F50u32;
        loop {
            match pc {
            0x532F50 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x488));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x270), (0));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(esi.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x532F7C; continue; }
                pc = 0x532F6F;
                continue;
            }
            0x532F6F => {
                fl_a = self.m.r32(eax.wrapping_add(0x725C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x53310F; continue; }
                pc = 0x532F7C;
                continue;
            }
            0x532F7C => {
                ecx = self.m.r32(edi.wrapping_add(0x49C));
                fl_a = ecx; fl_b = 1;
                if fl_a != fl_b { pc = 0x532F94; continue; }
                pc = 0x532F87;
                continue;
            }
            0x532F87 => {
                fl_a = self.m.r32(esi.wrapping_add(0xD778)); fl_b = 3;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x532F94; continue; }
                pc = 0x532F90;
                continue;
            }
            0x532F90 => {
                ebx = (ebx & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                pc = 0x532F96;
                continue;
            }
            0x532F94 => {
                ebx = (ebx & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                pc = 0x532F96;
                continue;
            }
            0x532F96 => {
                fl_a = ecx; fl_b = 9;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53306D; continue; }
                pc = 0x532F9F;
                continue;
            }
            0x532F9F => {
                ecx = self.m.r32(eax.wrapping_add(0x725C));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x532FFD; continue; }
                pc = 0x532FA9;
                continue;
            }
            0x532FA9 => {
                eax = self.m.r32(eax.wrapping_add(0x726C));
                ecx = self.m.r32(edi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x22C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x532FCA; continue; }
                pc = 0x532FBA;
                continue;
            }
            0x532FBA => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x532FC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_532ca0(&mut r) { self.gen_bt.push(0x532FC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532F50, 0x532FC0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53310F; continue; }
                pc = 0x532FC8;
                continue;
            }
            0x532FC8 => {
                pc = 0x532FFD;
                continue;
            }
            0x532FCA => {
                if (fl_a as i32) < 0 { pc = 0x53310F; continue; }
                pc = 0x532FD0;
                continue;
            }
            0x532FD0 => {
                fl_a = ecx; fl_b = 2;
                if fl_a != fl_b { pc = 0x532FFD; continue; }
                pc = 0x532FD5;
                continue;
            }
            0x532FD5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x532FFD; continue; }
                pc = 0x532FDB;
                continue;
            }
            0x532FDB => {
                ecx = edi.wrapping_add(0x22C);
                pc = 0x532FE1;
                continue;
            }
            0x532FE1 => {
                self.m.w32(ecx, (1));
                edx = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(edx.wrapping_add(0x24));
                edx = (self.m.r8(edx) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x532FE1; continue; }
                pc = 0x532FFD;
                continue;
            }
            0x532FFD => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x53306D; continue; }
                pc = 0x533001;
                continue;
            }
            0x533001 => {
                fl_a = self.m.r32(edi.wrapping_add(0x22C)); fl_b = 0xFFFFFFFD;
                ecx = edi.wrapping_add(0x22C);
                if fl_a == fl_b { pc = 0x53310F; continue; }
                pc = 0x533014;
                continue;
            }
            0x533014 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x533020;
                continue;
            }
            0x533020 => {
                self.m.w32(ecx, (0xFFFFFFFD));
                edx = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(edx.wrapping_add(0x24));
                edx = (self.m.r8(edx) as u32);
                esi = eax;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = esi; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x533020; continue; }
                pc = 0x53303E;
                continue;
            }
            0x53303E => {
                ecx = 0x6654E4;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 5;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x698;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533056);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x533056); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532F50, 0x533056);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x294));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533069);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x533069); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532F50, 0x533069);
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
            0x53306D => {
                ecx = self.m.r32(edi.wrapping_add(0x26C));
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x268));
                if fl_a == fl_b { pc = 0x5330A6; continue; }
                pc = 0x53307B;
                continue;
            }
            0x53307B => {
                ecx = 0x643D10;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 5;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x699;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533093);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x533093); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532F50, 0x533093);
                edx = self.m.r32(edi.wrapping_add(0x298));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5330A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x5330A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532F50, 0x5330A6);
                pc = 0x5330A6;
                continue;
            }
            0x5330A6 => {
                eax = self.m.r32(edi.wrapping_add(0x49C));
                fl_a = eax; fl_b = 9;
                eax = eax.wrapping_sub(9);
                fl_a = eax; fl_b = 3;
                esi = 0x643F2B;
                if fl_a >= fl_b { pc = 0x5330D9; continue; }
                pc = 0x5330B9;
                continue;
            }
            0x5330B9 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x2B;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5330D9; continue; }
                pc = 0x5330CB;
                continue;
            }
            0x5330CB => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x493)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5330D9; continue; }
                pc = 0x5330D4;
                continue;
            }
            0x5330D4 => {
                esi = 0x6654F0;
                pc = 0x5330D9;
                continue;
            }
            0x5330D9 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x5CC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 5;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66550C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5330FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5330FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532F50, 0x5330FC);
                ecx = self.m.r32(edi.wrapping_add(0x298));
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53310F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x53310F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x532F50, 0x53310F);
                pc = 0x53310F;
                continue;
            }
            0x53310F => {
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

    /// WA 0x533120 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_533120(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x533120, 0);
        let mut pc = 0x533120u32;
        loop {
            match pc {
            0x533120 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(ebx.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0x44C)) as u32);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x53316D; continue; }
                pc = 0x53313F;
                continue;
            }
            0x53313F => {
                let addo = 0x450;
                ecx = ecx.wrapping_add(0x450);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                pc = 0x533150;
                continue;
            }
            0x533150 => {
                edx = (((self.m.r8(ecx) as u32) as u8 as i8 as i32) as u32);
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if fl_a != fl_b { pc = 0x53315C; continue; }
                pc = 0x533159;
                continue;
            }
            0x533159 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x53315C;
                continue;
            }
            0x53315C => {
                let addo = 0xBB8;
                ecx = ecx.wrapping_add(0xBB8);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                if fl_a != fl_b { pc = 0x533150; continue; }
                pc = 0x533169;
                continue;
            }
            0x533169 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x533192; continue; }
                pc = 0x53316D;
                continue;
            }
            0x53316D => {
                eax = self.m.r32(ebx.wrapping_add(0x7328));
                ecx = self.m.r32(esi.wrapping_add(0x2B0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x20));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_sub(7);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53318C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x53318C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533120, 0x53318C);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x533192 => {
                ecx = self.m.r32(ebx.wrapping_add(0x7328));
                edx = self.m.r32(esi.wrapping_add(0x2B0));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_sub(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x20));
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5331B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x5331B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533120, 0x5331B8);
                edx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if fl_a <= fl_b { pc = 0x533233; continue; }
                pc = 0x5331CF;
                continue;
            }
            0x5331CF => {
                pc = 0x5331D0;
                continue;
            }
            0x5331D0 => {
                eax = (((self.m.r8(ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x450)) as u32) as u8 as i8 as i32) as u32);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if fl_a != fl_b { pc = 0x53320E; continue; }
                pc = 0x5331DE;
                continue;
            }
            0x5331DE => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x451)) as u32);
                eax = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x730C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0xB);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x20));
                edx = ebp.wrapping_add(1);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(5);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53320B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x53320B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533120, 0x53320B);
                let addo = 6;
                edi = edi.wrapping_add(6);
                fl_a = edi; fl_b = addo;
                pc = 0x53320E;
                continue;
            }
            0x53320E => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = (self.m.r8(eax.wrapping_add(0x44C)) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0xBB8;
                ebx = ebx.wrapping_add(0xBB8);
                fl_a = ebx; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5331D0; continue; }
                pc = 0x533233;
                continue;
            }
            0x533233 => {
                edi = self.m.r32(esp);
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

    /// WA 0x533240 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_533240(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x533240, 0);
        let mut pc = 0x533240u32;
        loop {
            match pc {
            0x533240 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x7324));
                edx = self.m.r32(esi.wrapping_add(0x2B0));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edx.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                ebp = edi.wrapping_add(1);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x20));
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533273);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x533273); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533240, 0x533273);
                edx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x7328));
                ecx = self.m.r32(esi.wrapping_add(0x2B0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(1);
                ecx = eax.wrapping_add(eax.wrapping_mul(1));
                eax = self.m.r32(esi.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5332A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x5332A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533240, 0x5332A1);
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

    /// WA 0x5332b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5332b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5332B0, 0);
        let mut pc = 0x5332B0u32;
        loop {
            match pc {
            0x5332B0 => {
                fl_a = esp; fl_b = 0x130;
                esp = esp.wrapping_sub(0x130);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (self.m.r8(edx) as u32);
                edx = self.m.r32(esi.wrapping_add(0x2A8));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_mul(self.m.r32(esi.wrapping_add(0x2B0)));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x7328));
                eax = self.m.r32(esi.wrapping_add(0x388));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x20));
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x44), (edi));
                self.m.w32(esp.wrapping_add(0x38), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533309);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x533309); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5332B0, 0x533309);
                eax = esi.wrapping_add(0x1F8);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                ecx = 0xEB;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                eax = 9;
                edx = esi.wrapping_add(ecx.wrapping_mul(4));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(0x30), (ebx));
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                pc = 0x533334;
                continue;
            }
            0x533334 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x533354; continue; }
                pc = 0x53333A;
                continue;
            }
            0x53333A => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (((self.m.r8(ecx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = edx;
                if fl_a == fl_b { pc = 0x53367E; continue; }
                pc = 0x533354;
                continue;
            }
            0x533354 => {
                eax = self.m.r32(esi.wrapping_add(0x2AC));
                edi = self.m.r32(esp.wrapping_add(0x28));
                ecx = eax.wrapping_add(1);
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x533364)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = self.m.r32(esi.wrapping_add(0x388));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                ebp = ecx;
                self.m.w32(esp.wrapping_add(0x28), (edi));
                ebp = ebp.wrapping_mul(eax);
                eax = self.m.r32(esi.wrapping_add(0x2B0));
                edi = eax;
                edi = edi.wrapping_mul(edx);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                edx = eax.wrapping_add(edi.wrapping_mul(1));
                eax = self.m.r32(esi.wrapping_add(0x20));
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                fl_a = ebp; fl_b = ebx;
                self.m.w32(eax.wrapping_add(0x1C), (ebp));
                self.m.w32(eax.wrapping_add(0x20), (edi));
                self.m.w32(eax.wrapping_add(0x24), (ecx));
                self.m.w32(eax.wrapping_add(0x28), (edx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5333A1; continue; }
                pc = 0x53339E;
                continue;
            }
            0x53339E => {
                self.m.w32(eax.wrapping_add(0x1C), (ebx));
                pc = 0x5333A1;
                continue;
            }
            0x5333A1 => {
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5333A8; continue; }
                pc = 0x5333A5;
                continue;
            }
            0x5333A5 => {
                self.m.w32(eax.wrapping_add(0x20), (ebx));
                pc = 0x5333A8;
                continue;
            }
            0x5333A8 => {
                ebx = self.m.r32(eax.wrapping_add(0x14));
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5333B2; continue; }
                pc = 0x5333AF;
                continue;
            }
            0x5333AF => {
                self.m.w32(eax.wrapping_add(0x24), (ebx));
                pc = 0x5333B2;
                continue;
            }
            0x5333B2 => {
                ecx = self.m.r32(eax.wrapping_add(0x18));
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5333BC; continue; }
                pc = 0x5333B9;
                continue;
            }
            0x5333B9 => {
                self.m.w32(eax.wrapping_add(0x28), (ecx));
                pc = 0x5333BC;
                continue;
            }
            0x5333BC => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x34));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x533477; continue; }
                pc = 0x5333CA;
                continue;
            }
            0x5333CA => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x38), (eax));
                if (fl_a as i32) < 0 { pc = 0x53369C; continue; }
                pc = 0x5333DC;
                continue;
            }
            0x5333DC => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x53367E; continue; }
                pc = 0x5333E7;
                continue;
            }
            0x5333E7 => {
                fl_a = eax; fl_b = 0x10;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53367E; continue; }
                pc = 0x5333F0;
                continue;
            }
            0x5333F0 => {
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x44);
                { let v = 0x66552C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533406);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x533406); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5332B0, 0x533406);
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x48);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(2);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x284));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533438);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533438); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5332B0, 0x533438);
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x72CC));
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x388));
                ecx = eax.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x28));
                let addo = 5;
                edi = edi.wrapping_add(5);
                fl_a = edi; fl_b = addo;
                eax = edx.wrapping_add(ebp.wrapping_mul(1)).wrapping_sub(0xA);
                edx = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0xA);
                ecx = self.m.r32(esi.wrapping_add(0x20));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533472);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x533472); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5332B0, 0x533472);
                pc = 0x53367E;
                continue;
            }
            0x533477 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5334D2; continue; }
                pc = 0x53347F;
                continue;
            }
            0x53347F => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x24));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533487);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533487); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5332B0, 0x533487);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x533493; continue; }
                pc = 0x53348B;
                continue;
            }
            0x53348B => {
                ebx = self.m.r32(esi.wrapping_add(0x28C));
                pc = 0x5334FE;
                continue;
            }
            0x533493 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53349F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53349F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5332B0, 0x53349F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5334F8; continue; }
                pc = 0x5334A3;
                continue;
            }
            0x5334A3 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (self.m.r16(edx.wrapping_add(0xD78A)) as u32);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = 0xA;
                eax = eax.wrapping_sub(0xA);
                eax = eax.wrapping_mul(0x32);
                fl_a = self.m.r32(ecx.wrapping_sub(0x34)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5334CA; continue; }
                pc = 0x5334C2;
                continue;
            }
            0x5334C2 => {
                fl_a = self.m.r32(ecx); fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5335AA; continue; }
                pc = 0x5334CA;
                continue;
            }
            0x5334CA => {
                ebx = self.m.r32(esi.wrapping_add(0x298));
                pc = 0x5334FE;
                continue;
            }
            0x5334D2 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5334F8; continue; }
                pc = 0x5334DB;
                continue;
            }
            0x5334DB => {
                fl_a = self.m.r32(esi.wrapping_add(0x49C)); fl_b = 5;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5334F8; continue; }
                pc = 0x5334E4;
                continue;
            }
            0x5334E4 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = (((self.m.r8(ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DBC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5335AA; continue; }
                pc = 0x5334F8;
                continue;
            }
            0x5334F8 => {
                ebx = self.m.r32(esi.wrapping_add(0x280));
                pc = 0x5334FE;
                continue;
            }
            0x5334FE => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x30));
                eax = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x44);
                { let v = 0x64D5C0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53351F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x53351F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5332B0, 0x53351F);
                edx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x48);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53354B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53354B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5332B0, 0x53354B);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5335B5; continue; }
                pc = 0x533553;
                continue;
            }
            0x533553 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53355F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53355F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5332B0, 0x53355F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53367E; continue; }
                pc = 0x533567;
                continue;
            }
            0x533567 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = self.m.r32(eax.wrapping_sub(0xD0)); fl_b = 0;
                ebx = (ebx & !0xFF) | ((1) & 0xFF);
                self.m.w8(esp.wrapping_add(0x13), ((ebx & 0xFF)) as u8);
                if fl_a == fl_b { pc = 0x53361E; continue; }
                pc = 0x53357E;
                continue;
            }
            0x53357E => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x44);
                { let v = 0x66552C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533592);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x533592); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5332B0, 0x533592);
                eax = self.m.r32(esp.wrapping_add(0x24));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0xBC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5335EB; continue; }
                pc = 0x5335A2;
                continue;
            }
            0x5335A2 => {
                eax = self.m.r32(esi.wrapping_add(0x284));
                pc = 0x5335F1;
                continue;
            }
            0x5335AA => {
                ebx = self.m.r32(esi.wrapping_add(0x284));
                pc = 0x5334FE;
                continue;
            }
            0x5335B5 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5335E7; continue; }
                pc = 0x5335BE;
                continue;
            }
            0x5335BE => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5335E7; continue; }
                pc = 0x5335D0;
                continue;
            }
            0x5335D0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x49C)); fl_b = 0xD;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5335E7; continue; }
                pc = 0x5335D9;
                continue;
            }
            0x5335D9 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = (((self.m.r8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7DBC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x533567; continue; }
                pc = 0x5335E7;
                continue;
            }
            0x5335E7 => {
                ebx = (ebx & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                pc = 0x53361E;
                continue;
            }
            0x5335EB => {
                eax = self.m.r32(esi.wrapping_add(0x280));
                pc = 0x5335F1;
                continue;
            }
            0x5335F1 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(4));
                edx = self.m.r32(ecx);
                ebx = esp.wrapping_add(0x24);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esp.wrapping_add(0x24);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esp.wrapping_add(0x48);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ebp.wrapping_add(2);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x20));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x1C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53361A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53361A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5332B0, 0x53361A);
                ebx = (ebx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF);
                pc = 0x53361E;
                continue;
            }
            0x53361E => {
                eax = self.m.r32(esi.wrapping_add(0x388));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533631);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_533120(&mut r) { self.gen_bt.push(0x533631); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5332B0, 0x533631);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x53367E; continue; }
                pc = 0x533635;
                continue;
            }
            0x533635 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = self.m.r32(eax.wrapping_sub(0xD0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x53367E; continue; }
                pc = 0x533642;
                continue;
            }
            0x533642 => {
                ecx = self.m.r32(eax.wrapping_sub(0x104));
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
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
                ecx = eax;
                eax = 0x18;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x53367E; continue; }
                pc = 0x53366F;
                continue;
            }
            0x53366F => {
                edx = self.m.r32(esi.wrapping_add(0x388));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53367E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_533240(&mut r) { self.gen_bt.push(0x53367E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5332B0, 0x53367E);
                pc = 0x53367E;
                continue;
            }
            0x53367E => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                let addo = 0x50;
                { let v = (self.m.r32(esp.wrapping_add(0x30)).wrapping_add(0x50)); self.m.w32(esp.wrapping_add(0x30), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = addo;
                eax = 4;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x2C)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x2C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x533334;
                continue;
            }
            0x53369C => {
                esi = self.m.r32(esi.wrapping_add(0x20));
                eax = self.m.r32(esi.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                edx = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = edx;
                self.m.w32(esi.wrapping_add(0x1C), (0));
                self.m.w32(esi.wrapping_add(0x20), (0));
                self.m.w32(esi.wrapping_add(0x24), (eax));
                self.m.w32(esi.wrapping_add(0x28), (ecx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5336CB; continue; }
                pc = 0x5336C8;
                continue;
            }
            0x5336C8 => {
                self.m.w32(esi.wrapping_add(0x24), (edx));
                pc = 0x5336CB;
                continue;
            }
            0x5336CB => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5336D5; continue; }
                pc = 0x5336D2;
                continue;
            }
            0x5336D2 => {
                self.m.w32(esi.wrapping_add(0x28), (eax));
                pc = 0x5336D5;
                continue;
            }
            0x5336D5 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x130;
                esp = esp.wrapping_add(0x130);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5336e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5336e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5336E0, 0);
        let mut pc = 0x5336E0u32;
        loop {
            match pc {
            0x5336E0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5336F9; continue; }
                pc = 0x5336EF;
                continue;
            }
            0x5336EF => {
                self.m.w32(edi.wrapping_add(0x45C), (2));
                pc = 0x5336F9;
                continue;
            }
            0x5336F9 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x53370B; continue; }
                pc = 0x533702;
                continue;
            }
            0x533702 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x533724; continue; }
                pc = 0x53370B;
                continue;
            }
            0x53370B => {
                fl_a = self.m.r32(edi.wrapping_add(0x410)); fl_b = 0;
                if fl_a == fl_b { pc = 0x533724; continue; }
                pc = 0x533714;
                continue;
            }
            0x533714 => {
                fl_a = self.m.r32(edi.wrapping_add(0x45C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x533724; continue; }
                pc = 0x53371D;
                continue;
            }
            0x53371D => {
                ebp = 1;
                pc = 0x533726;
                continue;
            }
            0x533724 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x533726;
                continue;
            }
            0x533726 => {
                ebx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ebx);
                edx = self.m.r32(ecx.wrapping_add(4));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx); fl_b = eax;
                if fl_a == fl_b { pc = 0x53377E; continue; }
                pc = 0x533737;
                continue;
            }
            0x533737 => {
                eax = self.m.r32(0x7A0EE0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x533757; continue; }
                pc = 0x533740;
                continue;
            }
            0x533740 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x1B5C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x533757; continue; }
                pc = 0x53374C;
                continue;
            }
            0x53374C => {
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = self.m.r32(ecx.wrapping_add(0x1B5C));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x1B5C)));
                fl_a = eax; fl_b = addo;
                pc = 0x5337A9;
                continue;
            }
            0x533757 => {
                eax = self.m.r32(0x7A0EDC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x533777; continue; }
                pc = 0x533760;
                continue;
            }
            0x533760 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x1B5C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x533777; continue; }
                pc = 0x53376C;
                continue;
            }
            0x53376C => {
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = self.m.r32(ecx.wrapping_add(0x1B5C));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x1B5C)));
                fl_a = eax; fl_b = addo;
                pc = 0x5337A9;
                continue;
            }
            0x533777 => {
                eax = self.m.r32(0x699264);
                pc = 0x5337A9;
                continue;
            }
            0x53377E => {
                fl_a = self.m.r32(ecx.wrapping_add(8)); fl_b = eax;
                if fl_a == fl_b { pc = 0x53378A; continue; }
                pc = 0x533783;
                continue;
            }
            0x533783 => {
                { let v = 0x6D8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5337A4;
                continue;
            }
            0x53378A => {
                fl_a = self.m.r32(edi.wrapping_add(0x410)); fl_b = eax;
                if fl_a != fl_b { pc = 0x5337A9; continue; }
                pc = 0x533792;
                continue;
            }
            0x533792 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x414)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5337A9; continue; }
                pc = 0x53379A;
                continue;
            }
            0x53379A => {
                fl_a = self.m.r32(esi.wrapping_add(0x24)); fl_b = eax;
                if fl_a != fl_b { pc = 0x5337A9; continue; }
                pc = 0x53379F;
                continue;
            }
            0x53379F => {
                { let v = 0x6D9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5337A4;
                continue;
            }
            0x5337A4 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5337A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x5337A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x5337A9);
                pc = 0x5337A9;
                continue;
            }
            0x5337A9 => {
                ecx = self.m.r32(edi.wrapping_add(0x410));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5337C3; continue; }
                pc = 0x5337B3;
                continue;
            }
            0x5337B3 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x414)) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5337C3; continue; }
                pc = 0x5337BB;
                continue;
            }
            0x5337BB => {
                ebx = self.m.r32(ebx.wrapping_add(0x7324));
                pc = 0x5337C9;
                continue;
            }
            0x5337C3 => {
                ebx = self.m.r32(ebx.wrapping_add(0x732C));
                pc = 0x5337C9;
                continue;
            }
            0x5337C9 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5337D5; continue; }
                pc = 0x5337CD;
                continue;
            }
            0x5337CD => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x414)) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5337DA; continue; }
                pc = 0x5337D5;
                continue;
            }
            0x5337D5 => {
                ecx = 1;
                pc = 0x5337DA;
                continue;
            }
            0x5337DA => {
                edx = self.m.r32(edi.wrapping_add(0x404));
                ecx = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x280));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5337F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564480(&mut r) { self.gen_bt.push(0x5337F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x5337F9);
                ecx = self.m.r32(edi.wrapping_add(0x384));
                edx = self.m.r32(edi.wrapping_add(0x2B0));
                esi = self.m.r32(edi.wrapping_add(0x1C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = 3;
                ecx = ecx.wrapping_sub(3);
                fl_c = ((edx as u64) >> (32 - 5)) as u32 & 1;
                edx = edx.wrapping_shl(5 & 31);
                fl_a = edx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533828);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x533828); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x533828);
                fl_a = (((self.m.r8(edi.wrapping_add(0x414)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                esi = self.m.r32(edi.wrapping_add(0x1C));
                eax = self.m.r32(esi.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x18));
                eax = self.m.r32(edi.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x14));
                ebp = self.m.r32(eax.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if fl_a != fl_b { pc = 0x533872; continue; }
                pc = 0x53384F;
                continue;
            }
            0x53384F => {
                fl_a = self.m.r32(edi.wrapping_add(0x3FC)); fl_b = 0x10000;
                if fl_a == fl_b { pc = 0x533872; continue; }
                pc = 0x53385B;
                continue;
            }
            0x53385B => {
                edx = self.m.r32(edi.wrapping_add(0x2A0));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_mul(self.m.r32(edi.wrapping_add(0x2B0)));
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                fl_a = ecx; fl_b = 6;
                ecx = ecx.wrapping_sub(6);
                pc = 0x533876;
                continue;
            }
            0x533872 => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                pc = 0x533876;
                continue;
            }
            0x533876 => {
                edx = self.m.r32(edi.wrapping_add(0x384));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x40), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533896);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x533896); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x533896);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x7328));
                edx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x384));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5338C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x5338C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x5338C2);
                edx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(edi.wrapping_add(0x1C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5338DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x5338DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x5338DA);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x2B0));
                ecx = ecx.wrapping_sub(self.m.r32(edi.wrapping_add(0x2B0)));
                edx = self.m.r32(edi.wrapping_add(0x1C));
                eax = self.m.r32(edi.wrapping_add(0x384));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = 3;
                ecx = ecx.wrapping_sub(3);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5338FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x5338FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x5338FA);
                eax = self.m.r32(edi.wrapping_add(0x384));
                ecx = self.m.r32(edi.wrapping_add(0x1C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533911);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x533911); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x533911);
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(edi.wrapping_add(0x1C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533929);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x533929); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x533929);
                ecx = self.m.r32(edi.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53393B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x53393B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x53393B);
                fl_a = (((self.m.r8(edi.wrapping_add(0x414)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x53395B; continue; }
                pc = 0x533944;
                continue;
            }
            0x533944 => {
                fl_a = self.m.r32(edi.wrapping_add(0x410)); fl_b = 0;
                if fl_a != fl_b { pc = 0x53395B; continue; }
                pc = 0x53394D;
                continue;
            }
            0x53394D => {
                edx = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x7328));
                pc = 0x53395D;
                continue;
            }
            0x53395B => {
                eax = ebx;
                pc = 0x53395D;
                continue;
            }
            0x53395D => {
                ecx = self.m.r32(edi.wrapping_add(0x384));
                edx = self.m.r32(edi.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x2B0));
                fl_a = ecx; fl_b = 4;
                ecx = ecx.wrapping_sub(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 5)) as u32 & 1;
                eax = eax.wrapping_shl(5 & 31);
                fl_a = eax; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53397F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x53397F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x53397F);
                fl_a = self.m.r32(edi.wrapping_add(0x404)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5339C6; continue; }
                pc = 0x533988;
                continue;
            }
            0x533988 => {
                eax = self.m.r32(edi.wrapping_add(0x400));
                edx = self.m.r32(edi.wrapping_add(0x2B0));
                ecx = self.m.r32(edi.wrapping_add(0x18));
                esi = self.m.r32(edi.wrapping_add(0x1C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x384));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((edx as u64) >> (32 - 5)) as u32 & 1;
                edx = edx.wrapping_shl(5 & 31);
                fl_a = edx; fl_b = 0;
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 7;
                eax = eax.wrapping_sub(7);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5339BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x5339BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x5339BC);
                self.m.w32(edi.wrapping_add(0x404), (0));
                pc = 0x5339C6;
                continue;
            }
            0x5339C6 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x50));
                { let v = 0x100000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x1C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5339F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5339F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x5339F1);
                fl_a = (((self.m.r8(edi.wrapping_add(0x414)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x533A06; continue; }
                pc = 0x5339FA;
                continue;
            }
            0x5339FA => {
                fl_a = self.m.r32(edi.wrapping_add(0x3FC)); fl_b = 0x10000;
                if fl_a != fl_b { pc = 0x533A77; continue; }
                pc = 0x533A06;
                continue;
            }
            0x533A06 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533A20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533A20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x533A20);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x70));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533A44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533A44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x533A44);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x6C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533A58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533A58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x533A58);
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x38));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533A77);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533A77); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5336E0, 0x533A77);
                pc = 0x533A77;
                continue;
            }
            0x533A77 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x533a80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_533a80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x533A80, 0);
        let mut pc = 0x533A80u32;
        loop {
            match pc {
            0x533A80 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | ((0xFF) & 0xFF);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x480));
                self.m.w8(esp.wrapping_add(0x14), ((eax & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x15), ((eax & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x16), ((eax & 0xFF)) as u8);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ebx = self.m.r32(eax.wrapping_add(0x7394));
                fl_a = ecx; fl_b = ebx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1F), (0) as u8);
                self.m.w8(esp.wrapping_add(0x14), (0) as u8);
                self.m.w8(esp.wrapping_add(0x15), (0) as u8);
                self.m.w8(esp.wrapping_add(0x16), (0) as u8);
                self.m.w8(esp.wrapping_add(0x17), (0) as u8);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x533ACA; continue; }
                pc = 0x533AC8;
                continue;
            }
            0x533AC8 => {
                ebx = ecx;
                pc = 0x533ACA;
                continue;
            }
            0x533ACA => {
                ecx = self.m.r32(ebp.wrapping_add(0x468));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x7390));
                if fl_a != fl_b { pc = 0x533AF2; continue; }
                pc = 0x533AD8;
                continue;
            }
            0x533AD8 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x46C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x533AF2; continue; }
                pc = 0x533AE0;
                continue;
            }
            0x533AE0 => {
                edx = self.m.r32(ebp.wrapping_add(0x470));
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x7398));
                if fl_a == fl_b { pc = 0x533C67; continue; }
                pc = 0x533AF2;
                continue;
            }
            0x533AF2 => {
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533AFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533AFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533A80, 0x533AFE);
                edi = self.m.r32(ebp.wrapping_add(0x88));
                esi = eax;
                ecx = 0x1C3;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ebp.wrapping_add(0x88));
                eax = self.m.r32(eax.wrapping_add(0x7398));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533B2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5414f0(&mut r) { self.gen_bt.push(0x533B2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533A80, 0x533B2A);
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x88));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533B3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5414f0(&mut r) { self.gen_bt.push(0x533B3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533A80, 0x533B3D);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(4));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533B4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533B4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533A80, 0x533B4F);
                edi = self.m.r32(ebp.wrapping_add(0x8C));
                esi = eax;
                ecx = 0x1C3;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(ebp.wrapping_add(0x8C));
                eax = self.m.r32(eax.wrapping_add(0x7390));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533B7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5414f0(&mut r) { self.gen_bt.push(0x533B7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533A80, 0x533B7B);
                eax = self.m.r32(ebp.wrapping_add(0x8C));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x7398));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533B94);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5414f0(&mut r) { self.gen_bt.push(0x533B94); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533A80, 0x533B94);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x8C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533BA7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5414f0(&mut r) { self.gen_bt.push(0x533BA7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533A80, 0x533BA7);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533BB9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533BB9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533A80, 0x533BB9);
                edi = self.m.r32(ebp.wrapping_add(0x90));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                esi = eax;
                ecx = 0x1C3;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                eax = self.m.r32(ebp.wrapping_add(0x90));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x7398));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533BE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5414f0(&mut r) { self.gen_bt.push(0x533BE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533A80, 0x533BE5);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x90));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533BF8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5414f0(&mut r) { self.gen_bt.push(0x533BF8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533A80, 0x533BF8);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(ebp.wrapping_add(0x88));
                edx = self.m.r32(edx.wrapping_add(0x60));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533C11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533C11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533A80, 0x533C11);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(ebp.wrapping_add(0x8C));
                edx = self.m.r32(edx.wrapping_add(0x60));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533C2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533C2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533A80, 0x533C2A);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(ebp.wrapping_add(0x90));
                edx = self.m.r32(edx.wrapping_add(0x60));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533C43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533C43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533A80, 0x533C43);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ebp.wrapping_add(0x46C), (ebx));
                ecx = self.m.r32(eax.wrapping_add(0x7390));
                self.m.w32(ebp.wrapping_add(0x468), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x7398));
                self.m.w32(ebp.wrapping_add(0x470), (edx));
                pc = 0x533C67;
                continue;
            }
            0x533C67 => {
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

    /// WA 0x533c80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_533c80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x533C80, 0);
        let mut pc = 0x533C80u32;
        loop {
            match pc {
            0x533C80 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x686458; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6060F4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x18), (esp));
                ebx = self.m.r32(ebp.wrapping_add(8));
                fl_a = (((self.m.r8(0x7A085E) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x533D9E; continue; }
                pc = 0x533CB6;
                continue;
            }
            0x533CB6 => {
                self.m.w32(ebp.wrapping_sub(4), (0));
                ecx = self.m.r32(0x77499C);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(0x77499C, (ecx));
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                eax = eax.wrapping_mul(0x32);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                if fl_a != fl_b { pc = 0x533D97; continue; }
                pc = 0x533CE8;
                continue;
            }
            0x533CE8 => {
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(4));
                edx = self.m.r32(ecx);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533CFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533CFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533C80, 0x533CFA);
                ecx = 0x1C3;
                esi = eax;
                edi = self.m.r32(ebx.wrapping_add(0x8C));
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(0x77499C);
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
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0x8C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533D2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5415a0(&mut r) { self.gen_bt.push(0x533D2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533C80, 0x533D2D);
                eax = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x8C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edx.wrapping_add(0x60));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533D46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533D46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533C80, 0x533D46);
                pc = 0x533D97;
                continue;
            }
            0x533D97 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFF));
                pc = 0x533D9E;
                continue;
            }
            0x533D9E => {
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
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

    /// WA 0x533dc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_533dc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x533DC0, 0);
        let mut pc = 0x533DC0u32;
        loop {
            match pc {
            0x533DC0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi.wrapping_add(0x488));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x7E68)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5344A3; continue; }
                pc = 0x533DE3;
                continue;
            }
            0x533DE3 => {
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(4));
                { let v = (self.m.r32(0x7A087C) ^ 1); self.m.w32(0x7A087C, v); }
                fl_a = self.m.r32(0x7A087C); fl_b = 0;
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533DFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533DFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x533DFE);
                edx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x77A8));
                fl_a = ecx; fl_b = self.m.r32(edx.wrapping_add(0x77A4));
                ecx = ecx.wrapping_sub(self.m.r32(edx.wrapping_add(0x77A4)));
                esi = self.m.r32(edx.wrapping_add(0x77A0));
                fl_a = esi; fl_b = self.m.r32(edx.wrapping_add(0x779C));
                esi = esi.wrapping_sub(self.m.r32(edx.wrapping_add(0x779C)));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                ecx = ecx & 0xFFFFFFFE;
                fl_a = ecx; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x1C)); fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if fl_a == fl_b { pc = 0x533E77; continue; }
                pc = 0x533E30;
                continue;
            }
            0x533E30 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x414)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x533E4D; continue; }
                pc = 0x533E38;
                continue;
            }
            0x533E38 => {
                ebp = self.m.r32(edi.wrapping_add(0x2A4));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                ebp = ebp.wrapping_mul(self.m.r32(edi.wrapping_add(0x2B0)));
                let addo = 6;
                ebp = ebp.wrapping_add(6);
                fl_a = ebp; fl_b = addo;
                pc = 0x533E4F;
                continue;
            }
            0x533E4D => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x533E4F;
                continue;
            }
            0x533E4F => {
                eax = self.m.r32(edi.wrapping_add(0x2A0));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(self.m.r32(edi.wrapping_add(0x2B0)));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                let addo = 6;
                eax = eax.wrapping_add(6);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(self.m.r32(edi.wrapping_add(0x3FC)));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFE;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x533E77;
                continue;
            }
            0x533E77 => {
                ebp = self.m.r32(edx.wrapping_add(0x77B0));
                self.m.w32(edx.wrapping_add(0x77B4), (ebp));
                edx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = esi; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x533E8D; continue; }
                pc = 0x533E8B;
                continue;
            }
            0x533E8B => {
                esi = edx;
                pc = 0x533E8D;
                continue;
            }
            0x533E8D => {
                edx = self.m.r32(edi.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x77AC), (esi));
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x533EA5; continue; }
                pc = 0x533EA3;
                continue;
            }
            0x533EA3 => {
                ecx = edx;
                pc = 0x533EA5;
                continue;
            }
            0x533EA5 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x77B0), (ecx));
                eax = self.m.r32(edi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x77B4)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x533ECB; continue; }
                pc = 0x533EBF;
                continue;
            }
            0x533EBF => {
                ecx = self.m.r32(eax.wrapping_add(0x77B0));
                self.m.w32(eax.wrapping_add(0x77B4), (ecx));
                pc = 0x533ECB;
                continue;
            }
            0x533ECB => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x77A0));
                ecx = self.m.r32(eax.wrapping_add(0x77A4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x779C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x77B0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x77A8));
                edx = eax.wrapping_add(0x8CBC);
                eax = self.m.r32(eax.wrapping_add(0x77AC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533F05);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542f10(&mut r) { self.gen_bt.push(0x533F05); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x533F05);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x77A0));
                edx = self.m.r32(eax.wrapping_add(0x77A4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x779C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x77B0));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(0x8CCC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x77A8));
                eax = self.m.r32(eax.wrapping_add(0x77AC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533F3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542f10(&mut r) { self.gen_bt.push(0x533F3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x533F3F);
                eax = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x77A0));
                ecx = self.m.r32(eax.wrapping_add(0x77A4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x779C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x77B0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x77A8));
                edx = eax.wrapping_add(0x8CEC);
                eax = self.m.r32(eax.wrapping_add(0x77AC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533F79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542f10(&mut r) { self.gen_bt.push(0x533F79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x533F79);
                eax = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x524));
                self.m.w32(eax.wrapping_add(0x10004), (ebx));
                self.m.w32(eax, (0x10000));
                ecx = self.m.r32(edi.wrapping_add(0x488));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x7EA0), (ebx));
                ecx = self.m.r32(edi.wrapping_add(8));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x533FAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x533FAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x533FAC);
                ecx = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x8CEC));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                eax = self.m.r32(ecx.wrapping_add(0x8CF0));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                edx = self.m.r32(ecx.wrapping_add(0x8CF4));
                self.m.w32(esp.wrapping_add(0x28), (edx));
                eax = self.m.r32(ecx.wrapping_add(0x8CF8));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x77D4));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(ecx.wrapping_add(0x8154));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x8154)));
                fl_a = eax; fl_b = addo;
                edx = eax.wrapping_mul(8);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = 0x51EB851F;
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
                ebp = eax;
                ebp = ebp & 0x3F;
                fl_a = ebp; fl_b = 0;
                esi = eax;
                fl_c = ((ebp as u64) >> (32 - 10)) as u32 & 1;
                ebp = ebp.wrapping_shl(0xA & 31);
                fl_a = ebp; fl_b = 0;
                fl_c = (((esi as i32) >> (6 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (6 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                edx = eax;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1864));
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(ecx.wrapping_add(0x7798)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ebx = eax;
                esi = esi & 0x3FF;
                fl_a = esi; fl_b = 0;
                edx = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1C60));
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1C64));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = 0x100;
                esi = esi.wrapping_add(0x100);
                fl_a = esi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = self.m.r32(esp.wrapping_add(0x24));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x24)));
                fl_a = ebx; fl_b = addo;
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(ecx.wrapping_add(0x7794)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(0x7A0884);
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                fl_a = self.m.r32(edx.wrapping_add(0x64)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5344A3; continue; }
                pc = 0x5340A0;
                continue;
            }
            0x5340A0 => {
                edx = self.m.r32(ecx.wrapping_add(4));
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5340B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542350(&mut r) { self.gen_bt.push(0x5340B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x5340B4);
                esi = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(esi.wrapping_add(0x77D8));
                eax = 0x51EB851F;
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
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x77B0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = self.m.r32(esi.wrapping_add(4));
                ebx = self.m.r32(ecx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = 0x10;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esi.wrapping_add(0x77AC));
                { let v = 0x253; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 10)) as u32 & 1;
                eax = eax.wrapping_shl(0xA & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x27C));
                eax = eax.wrapping_sub(self.m.r32(edi.wrapping_add(0x27C)));
                fl_c = ((eax as u64) >> (32 - 6)) as u32 & 1;
                eax = eax.wrapping_shl(6 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x4C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534117);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534117); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x534117);
                esi = self.m.r32(edi.wrapping_add(0x454));
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x53413C; continue; }
                pc = 0x534121;
                continue;
            }
            0x534121 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x7EA0)); fl_b = edx;
                edx = (edx & !0xFF) | ((((fl_a as i32) > (fl_b as i32)) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(edi.wrapping_add(0x458), (edx));
                pc = 0x53413C;
                continue;
            }
            0x53413C => {
                ebx = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(ebx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xF37C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5341A6; continue; }
                pc = 0x53414E;
                continue;
            }
            0x53414E => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5341A6; continue; }
                pc = 0x534152;
                continue;
            }
            0x534152 => {
                edx = self.m.r32(ebx.wrapping_add(0x77D8));
                esi = esi.wrapping_mul(0x46);
                eax = 0x51EB851F;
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
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x77B0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(ebx.wrapping_add(4));
                let addo = 0x23;
                eax = eax.wrapping_add(0x23);
                fl_a = eax; fl_b = addo;
                ebp = self.m.r32(ecx);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                eax = self.m.r32(ebx.wrapping_add(0x77AC));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_add(0x4C));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x23;
                eax = eax.wrapping_sub(0x23);
                eax = eax.wrapping_mul(self.m.r32(edi.wrapping_add(0x458)));
                { let v = 0x46; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5341A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5341A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x5341A6);
                pc = 0x5341A6;
                continue;
            }
            0x5341A6 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x77AC));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x77AC)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ebx = eax;
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x77B0));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x77B0)));
                fl_c = (((ebx as i32) >> (1 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (1 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                esi = eax;
                fl_c = (((esi as i32) >> (1 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (1 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x53433A; continue; }
                pc = 0x5341D8;
                continue;
            }
            0x5341D8 => {
                ecx = self.m.r32(ecx.wrapping_add(4));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x6C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5341E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5341E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x5341E6);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x70));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53420A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53420A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x53420A);
                ebp = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x534216; continue; }
                pc = 0x534212;
                continue;
            }
            0x534212 => {
                esi = ebp;
                pc = 0x534231;
                continue;
            }
            0x534216 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x48));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534231);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534231); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x534231);
                pc = 0x534231;
                continue;
            }
            0x534231 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x77B0));
                edx = self.m.r32(edx.wrapping_add(0x48));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x28));
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534260);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534260); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x534260);
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x53429F; continue; }
                pc = 0x534264;
                continue;
            }
            0x534264 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x48));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53427F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53427F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x53427F);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x48));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53429F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53429F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x53429F);
                pc = 0x53429F;
                continue;
            }
            0x53429F => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(4));
                ecx = self.m.r32(edi.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(eax);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x18));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = ebp;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(eax.wrapping_add(0x6C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5342DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5342DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x5342DF);
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x70));
                eax = ebp;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534301);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534301); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x534301);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534307);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5336e0(&mut r) { self.gen_bt.push(0x534307); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x534307);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(eax.wrapping_add(0x77B0));
                ebp = self.m.r32(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x6C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534335);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534335); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x534335);
                pc = 0x534452;
                continue;
            }
            0x53433A => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5343AF; continue; }
                pc = 0x53433E;
                continue;
            }
            0x53433E => {
                ecx = self.m.r32(ecx.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x6C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53434C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53434C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x53434C);
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x70));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534370);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534370); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x534370);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x48));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53438D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53438D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x53438D);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x48));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5343AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5343AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x5343AF);
                pc = 0x5343AF;
                continue;
            }
            0x5343AF => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x534428; continue; }
                pc = 0x5343B3;
                continue;
            }
            0x5343B3 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x6C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5343C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5343C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x5343C7);
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x70));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5343EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5343EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x5343EB);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x48));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534407);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534407); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x534407);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(esp.wrapping_add(0x14));
                ebp = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x48));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534428);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534428); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x534428);
                pc = 0x534428;
                continue;
            }
            0x534428 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(4));
                ebp = self.m.r32(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_add(0x6C));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534452);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534452); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x534452);
                pc = 0x534452;
                continue;
            }
            0x534452 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ebp = self.m.r32(eax.wrapping_add(0x77B0));
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(eax.wrapping_add(0x77AC));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x70));
                let addo = esi;
                ebp = ebp.wrapping_add(esi);
                fl_a = ebp; fl_b = addo;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                fl_c = ((ebp as u64) >> (32 - 16)) as u32 & 1;
                ebp = ebp.wrapping_shl(0x10 & 31);
                fl_a = ebp; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((esi as u64) >> (32 - 16)) as u32 & 1;
                esi = esi.wrapping_shl(0x10 & 31);
                fl_a = esi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534482);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534482); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x534482);
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534489);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_535000(&mut r) { self.gen_bt.push(0x534489); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x534489);
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534490);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_534f20(&mut r) { self.gen_bt.push(0x534490); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x534490);
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534497);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_534e00(&mut r) { self.gen_bt.push(0x534497); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x534497);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53449D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_533c80(&mut r) { self.gen_bt.push(0x53449D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x53449D);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5344A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_533a80(&mut r) { self.gen_bt.push(0x5344A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x533DC0, 0x5344A3);
                pc = 0x5344A3;
                continue;
            }
            0x5344A3 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

}
