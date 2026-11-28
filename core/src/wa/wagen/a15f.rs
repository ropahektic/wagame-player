//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x57c2b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57c2b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57C2B0, 0);
        let mut pc = 0x57C2B0u32;
        loop {
            match pc {
            0x57C2B0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                let addo = 0x8C;
                edi = edi.wrapping_add(0x8C);
                fl_a = edi; fl_b = addo;
                ebx = 0xF;
                pc = 0x57C2C0;
                continue;
            }
            0x57C2C0 => {
                esi = self.m.r32(edi);
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x57C2EE; continue; }
                pc = 0x57C2C6;
                continue;
            }
            0x57C2C6 => {
                ecx = self.m.r32(esi);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57C2D5; continue; }
                pc = 0x57C2CC;
                continue;
            }
            0x57C2CC => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C2D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57C2D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C2B0, 0x57C2D5);
                pc = 0x57C2D5;
                continue;
            }
            0x57C2D5 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57C2E5; continue; }
                pc = 0x57C2DC;
                continue;
            }
            0x57C2DC => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C2E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57C2E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C2B0, 0x57C2E5);
                pc = 0x57C2E5;
                continue;
            }
            0x57C2E5 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C2EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x57C2EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C2B0, 0x57C2EB);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x57C2EE;
                continue;
            }
            0x57C2EE => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x57C2C0; continue; }
                pc = 0x57C2F6;
                continue;
            }
            0x57C2F6 => {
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

    /// WA 0x57c300 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57c300(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57C300, 0);
        let mut pc = 0x57C300u32;
        loop {
            match pc {
            0x57C300 => {
                fl_a = esp; fl_b = 0x68;
                esp = esp.wrapping_sub(0x68);
                eax = self.m.r32(edi.wrapping_add(0xD0));
                edx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x74));
                self.m.w32(esp.wrapping_add(0x74), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x48), (eax));
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ebx = ebp;
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                ebx = ebx & 0x1F;
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x4C), (esi));
                esi = eax;
                fl_c = (((esi as i32) >> (2 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (2 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x10));
                ecx = self.m.r32(ecx.wrapping_add(8));
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x8C));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C35F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3392(&mut r) { self.gen_bt.push(0x57C35F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C300, 0x57C35F);
                eax = self.m.r32(edi.wrapping_add(0xB2C));
                ecx = self.m.r32(edi.wrapping_add(0xB30));
                edx = self.m.r32(edi.wrapping_add(0xB24));
                esi = self.m.r32(edi.wrapping_add(0xB28));
                self.m.w32(esp.wrapping_add(0x5C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x48));
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x60), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x44));
                self.m.w32(esp.wrapping_add(0x6C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x7C));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x5C));
                self.m.w32(esp.wrapping_add(0x54), (edx));
                self.m.w32(esp.wrapping_add(0x70), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57C7CF; continue; }
                pc = 0x57C3A5;
                continue;
            }
            0x57C3A5 => {
                fl_a = self.m.r32(esp.wrapping_add(0x6C)); fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57C7CF; continue; }
                pc = 0x57C3AF;
                continue;
            }
            0x57C3AF => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x60));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57C7CF; continue; }
                pc = 0x57C3B9;
                continue;
            }
            0x57C3B9 => {
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57C7CF; continue; }
                pc = 0x57C3C1;
                continue;
            }
            0x57C3C1 => {
                fl_a = ebp; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57C3CB; continue; }
                pc = 0x57C3C5;
                continue;
            }
            0x57C3C5 => {
                self.m.w32(esp.wrapping_add(0x54), (ebp));
                edx = ebp;
                pc = 0x57C3CB;
                continue;
            }
            0x57C3CB => {
                eax = self.m.r32(esp.wrapping_add(0x6C));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x5C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57C3D9; continue; }
                pc = 0x57C3D5;
                continue;
            }
            0x57C3D5 => {
                self.m.w32(esp.wrapping_add(0x5C), (eax));
                pc = 0x57C3D9;
                continue;
            }
            0x57C3D9 => {
                eax = self.m.r32(esp.wrapping_add(0x7C));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57C3E3; continue; }
                pc = 0x57C3E1;
                continue;
            }
            0x57C3E1 => {
                esi = eax;
                pc = 0x57C3E3;
                continue;
            }
            0x57C3E3 => {
                eax = self.m.r32(esp.wrapping_add(0x70));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x60));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57C3F1; continue; }
                pc = 0x57C3ED;
                continue;
            }
            0x57C3ED => {
                self.m.w32(esp.wrapping_add(0x60), (eax));
                pc = 0x57C3F1;
                continue;
            }
            0x57C3F1 => {
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x5C));
                if fl_a == fl_b { pc = 0x57C7CF; continue; }
                pc = 0x57C3FB;
                continue;
            }
            0x57C3FB => {
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x60));
                if fl_a == fl_b { pc = 0x57C7CF; continue; }
                pc = 0x57C405;
                continue;
            }
            0x57C405 => {
                eax = self.m.r32(edi.wrapping_add(0x914));
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(edi.wrapping_add(0x910));
                self.m.w32(esp.wrapping_add(0x48), (ecx));
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(edi.wrapping_add(0x908));
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x44), (ecx));
                ecx = self.m.r32(edi.wrapping_add(0x90C));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(ecx.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x40), (eax));
                eax = self.m.r32(edi.wrapping_add(0x91C));
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(0x10));
                fl_a = ebx; fl_b = ebp;
                ebx = ebx.wrapping_sub(ebp);
                let addo = edx;
                ebx = ebx.wrapping_add(edx);
                fl_a = ebx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x4C), (ecx));
                ecx = self.m.r32(edi.wrapping_add(0x920));
                ebp = ebx;
                self.m.w32(esp.wrapping_add(0x34), (eax));
                eax = self.m.r32(ecx.wrapping_add(8));
                ebx = esi;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x7C));
                ebx = ebx.wrapping_sub(self.m.r32(esp.wrapping_add(0x7C)));
                ecx = ebp;
                ecx = ecx & 0x1F;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x50), (eax));
                if fl_a == 0 { pc = 0x57C4C2; continue; }
                pc = 0x57C482;
                continue;
            }
            0x57C482 => {
                eax = self.m.r32(esp.wrapping_add(0x60));
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x78));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                eax = eax.wrapping_mul(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x18));
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = edx.wrapping_add(ecx.wrapping_mul(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C4BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b33e4(&mut r) { self.gen_bt.push(0x57C4BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C300, 0x57C4BE);
                edx = self.m.r32(esp.wrapping_add(0x54));
                pc = 0x57C4C2;
                continue;
            }
            0x57C4C2 => {
                ebp = ebp & 0xFFFFFFE0;
                fl_a = ebp; fl_b = 0;
                edx = edx & 0xFFFFFFE0;
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                ebp = edx;
                eax = ebp;
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x5C));
                edx = eax;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                if fl_a == 0 { pc = 0x57C549; continue; }
                pc = 0x57C4E4;
                continue;
            }
            0x57C4E4 => {
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                ecx = 0x20;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                edx = (edx >> ((ecx & 0xFF) & 31));
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x60));
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x80), (eax));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x80));
                eax = ebx;
                eax = eax.wrapping_mul(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x88));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x30));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x18));
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = edx.wrapping_add(ecx.wrapping_mul(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C545);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b33e4(&mut r) { self.gen_bt.push(0x57C545); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C300, 0x57C545);
                eax = self.m.r32(esp.wrapping_add(0x5C));
                pc = 0x57C549;
                continue;
            }
            0x57C549 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                let addo = 0x1F;
                eax = eax.wrapping_add(0x1F);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFE0;
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x2C)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x7C), (esi));
                if fl_a == fl_b { pc = 0x57C6AC; continue; }
                pc = 0x57C560;
                continue;
            }
            0x57C560 => {
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x60));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57C7C1; continue; }
                pc = 0x57C56A;
                continue;
            }
            0x57C56A => {
                ebx = ebx.wrapping_mul(self.m.r32(esp.wrapping_add(0x78)));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x24));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                ebx = esi;
                ebx = ebx.wrapping_mul(self.m.r32(esp.wrapping_add(0x18)));
                let addo = self.m.r32(esp.wrapping_add(0x38));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x38)));
                fl_a = ebx; fl_b = addo;
                edx = esi;
                edx = edx.wrapping_mul(self.m.r32(esp.wrapping_add(0x10)));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                eax = esi;
                esi = esi.wrapping_mul(self.m.r32(esp.wrapping_add(0x34)));
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x14)));
                let addo = self.m.r32(esp.wrapping_add(0x4C));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x4C)));
                fl_a = esi; fl_b = addo;
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                let addo = ebp;
                ebx = ebx.wrapping_add(ebp);
                fl_a = ebx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                pc = 0x57C5D8;
                continue;
            }
            0x57C5D0 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x57C5D8;
                continue;
            }
            0x57C5D8 => {
                ebp = self.m.r32(edi.wrapping_add(0x8F4));
                eax = self.m.r32(esp.wrapping_add(0x7C));
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x54));
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x34));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(edi.wrapping_add(0x8F0));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x50));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x58));
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x60));
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                eax = edx.wrapping_add(eax.wrapping_mul(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x44));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x68));
                edx = ecx.wrapping_add(eax.wrapping_mul(4));
                eax = self.m.r32(esp.wrapping_add(0x3C));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x54));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x54)));
                fl_a = eax; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(eax.wrapping_mul(4));
                eax = self.m.r32(esp.wrapping_add(0xA8));
                ecx = self.m.r32(eax.wrapping_mul(8).wrapping_add(0x6A68CC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C661);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57C661); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C300, 0x57C661);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57C7CF; continue; }
                pc = 0x57C669;
                continue;
            }
            0x57C669 => {
                edx = self.m.r32(esp.wrapping_add(0x78));
                eax = self.m.r32(esp.wrapping_add(0x7C));
                let addo = edx;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_add(edx)); self.m.w32(esp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = self.m.r32(esp.wrapping_add(0x34));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = esi; fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(esp.wrapping_add(0x24)).wrapping_add(edx)); self.m.w32(esp.wrapping_add(0x24), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x18));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = ebx; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x60));
                self.m.w32(esp.wrapping_add(0x7C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57C5D0; continue; }
                pc = 0x57C69E;
                continue;
            }
            0x57C69E => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x68;
                esp = esp.wrapping_add(0x68);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57C6AC => {
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x60));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57C7C1; continue; }
                pc = 0x57C6B6;
                continue;
            }
            0x57C6B6 => {
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                ebx = ebx.wrapping_mul(self.m.r32(esp.wrapping_add(0x78)));
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x24));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x30), (eax));
                eax = esi;
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x14)));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = esi;
                esi = esi.wrapping_mul(self.m.r32(esp.wrapping_add(0x18)));
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x10)));
                let addo = self.m.r32(esp.wrapping_add(0x38));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x38)));
                fl_a = esi; fl_b = addo;
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                pc = 0x57C718;
                continue;
            }
            0x57C710 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x57C718;
                continue;
            }
            0x57C718 => {
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x8F0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x44));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x88));
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 8)) as u32 & 1;
                edx = edx.wrapping_shl(8 & 31);
                fl_a = edx; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x4C));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x4C)));
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x54));
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                eax = edx.wrapping_add(eax.wrapping_mul(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x5C));
                edx = ecx.wrapping_add(eax.wrapping_mul(4));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x48));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x48)));
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(eax.wrapping_mul(4));
                eax = self.m.r32(esp.wrapping_add(0x9C));
                ecx = self.m.r32(eax.wrapping_mul(8).wrapping_add(0x6A68C8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C790);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57C790); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C300, 0x57C790);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57C7CF; continue; }
                pc = 0x57C794;
                continue;
            }
            0x57C794 => {
                eax = self.m.r32(esp.wrapping_add(0x7C));
                edx = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                let addo = self.m.r32(esp.wrapping_add(0x78));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x78)));
                fl_a = ebx; fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(esp.wrapping_add(0x24)).wrapping_add(edx)); self.m.w32(esp.wrapping_add(0x24), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x18));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = esi; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x60));
                self.m.w32(esp.wrapping_add(0x7C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57C710; continue; }
                pc = 0x57C7C1;
                continue;
            }
            0x57C7C1 => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x68;
                esp = esp.wrapping_add(0x68);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57C7CF => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x68;
                esp = esp.wrapping_add(0x68);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57c7e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57c7e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57C7E0, 0);
        let mut pc = 0x57C7E0u32;
        loop {
            match pc {
            0x57C7E0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                fl_a = self.m.r32(edi.wrapping_add(0xB3C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x57C80F; continue; }
                pc = 0x57C7F6;
                continue;
            }
            0x57C7F6 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C7FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57c300(&mut r) { self.gen_bt.push(0x57C7FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C7E0, 0x57C7FF);
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57C80F; continue; }
                pc = 0x57C806;
                continue;
            }
            0x57C806 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C80F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57c300(&mut r) { self.gen_bt.push(0x57C80F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C7E0, 0x57C80F);
                pc = 0x57C80F;
                continue;
            }
            0x57C80F => {
                edi = self.m.r32(esp);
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

    /// WA 0x57c820 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57c820(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57C820, 0);
        let mut pc = 0x57C820u32;
        loop {
            match pc {
            0x57C820 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AAC0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x78;
                esp = esp.wrapping_sub(0x78);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                fl_a = self.m.r32(ebx.wrapping_add(0xB3C)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x57CB7A; continue; }
                pc = 0x57C850;
                continue;
            }
            0x57C850 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x57C863; continue; }
                pc = 0x57C857;
                continue;
            }
            0x57C857 => {
                self.m.w32(ebp.wrapping_add(8), (0));
                pc = 0x57CA24;
                continue;
            }
            0x57C863 => {
                fl_a = eax; fl_b = 0x64;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57CA27; continue; }
                pc = 0x57C86C;
                continue;
            }
            0x57C86C => {
                ecx = self.m.r32(ebx.wrapping_add(4));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 6;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57CA1D; continue; }
                pc = 0x57C87F;
                continue;
            }
            0x57C87F => {
                fl_a = eax; fl_b = 0xC8;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57C890; continue; }
                pc = 0x57C886;
                continue;
            }
            0x57C886 => {
                self.m.w32(ebp.wrapping_add(8), (0xC8));
                eax = self.m.r32(ebp.wrapping_add(8));
                pc = 0x57C890;
                continue;
            }
            0x57C890 => {
                let addo = 5;
                eax = eax.wrapping_add(5);
                fl_a = eax; fl_b = addo;
                edi = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                esi = esp.wrapping_add(0x2C);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C8AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57C8AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57C8AA);
                self.m.w32(esp.wrapping_add(0x28), (0x664118));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                esi = esp.wrapping_add(0x58);
                self.m.w32(esp.wrapping_add(0x90), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C8CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57C8CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57C8CC);
                self.m.w32(esp.wrapping_add(0x54), (0x664118));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_add(0xC));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                esi = edi.wrapping_add(ecx.wrapping_mul(1));
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                self.m.w8(esp.wrapping_add(0x9C), (1) as u8);
                self.m.w32(esp.wrapping_add(0x30), (esi));
                self.m.w32(esp.wrapping_add(0x2C), (edi));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C90F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57d2b0(&mut r) { self.gen_bt.push(0x57C90F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57C90F);
                eax = self.m.r32(ebx.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9B0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x57C96A; continue; }
                pc = 0x57C91E;
                continue;
            }
            0x57C91E => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                eax = 0x4EC4EC4F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 1;
                esi = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C94C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f65f0(&mut r) { self.gen_bt.push(0x57C94C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57C94C);
                fl_a = self.m.r32(ebx.wrapping_add(0xB3C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x57C96A; continue; }
                pc = 0x57C955;
                continue;
            }
            0x57C955 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C96A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57c300(&mut r) { self.gen_bt.push(0x57C96A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57C96A);
                pc = 0x57C96A;
                continue;
            }
            0x57C96A => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 1;
                esi = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C982);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f65f0(&mut r) { self.gen_bt.push(0x57C982); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57C982);
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x60);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C992);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f65f0(&mut r) { self.gen_bt.push(0x57C992); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57C992);
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C9A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f65f0(&mut r) { self.gen_bt.push(0x57C9A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57C9A3);
                edi = self.m.r32(esp.wrapping_add(0x14));
                edx = esi;
                esi = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x30);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C9BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57c7e0(&mut r) { self.gen_bt.push(0x57C9BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57C9BA);
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C9CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57cc10(&mut r) { self.gen_bt.push(0x57C9CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57C9CD);
                fl_a = self.m.r32(esp.wrapping_add(0x58)); fl_b = 0;
                esi = 0x6640EC;
                self.m.w32(esp.wrapping_add(0x54), (esi));
                if fl_a != fl_b { pc = 0x57C9EA; continue; }
                pc = 0x57C9DD;
                continue;
            }
            0x57C9DD => {
                edx = self.m.r32(esp.wrapping_add(0x5C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C9E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x57C9E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57C9E7);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x57C9EA;
                continue;
            }
            0x57C9EA => {
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x28), (esi));
                if fl_a != fl_b { pc = 0x57CB7A; continue; }
                pc = 0x57C9F9;
                continue;
            }
            0x57C9F9 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CA03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x57CA03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57CA03);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x84));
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
            0x57CA1D => {
                self.m.w32(ebp.wrapping_add(8), (0x64));
                pc = 0x57CA24;
                continue;
            }
            0x57CA24 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                pc = 0x57CA27;
                continue;
            }
            0x57CA27 => {
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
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
                eax = self.m.r32(ebx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(8));
                edi = self.m.r32(eax.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                let addo = self.m.r32(ebp.wrapping_add(0x10));
                edi = edi.wrapping_add(self.m.r32(ebp.wrapping_add(0x10)));
                fl_a = edi; fl_b = addo;
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = edi;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CA83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57d2b0(&mut r) { self.gen_bt.push(0x57CA83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57CA83);
                eax = self.m.r32(ebx.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9B0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x57CADA; continue; }
                pc = 0x57CA92;
                continue;
            }
            0x57CA92 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0x4B;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57CADA; continue; }
                pc = 0x57CA98;
                continue;
            }
            0x57CA98 => {
                eax = 0x7E07E07F;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x20)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                fl_a = self.m.r32(ebx.wrapping_add(0xB3C)); fl_b = 0;
                ecx = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(8));
                if fl_a != fl_b { pc = 0x57CADA; continue; }
                pc = 0x57CAB8;
                continue;
            }
            0x57CAB8 => {
                eax = self.m.r32(ecx.wrapping_add(0x18));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_add(0x10));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(ecx.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CADA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57c300(&mut r) { self.gen_bt.push(0x57CADA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57CADA);
                pc = 0x57CADA;
                continue;
            }
            0x57CADA => {
                eax = self.m.r32(ebx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(8));
                edi = self.m.r32(eax.wrapping_add(0x18));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                esi = self.m.r32(ebx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x48));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_add(0x10));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_add(0xC));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_a = self.m.r32(ebx.wrapping_add(0xB3C)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                self.m.w32(esp.wrapping_add(0x20), (edi));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0xC), (edx));
                if fl_a != fl_b { pc = 0x57CB5F; continue; }
                pc = 0x57CB25;
                continue;
            }
            0x57CB25 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CB38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57c300(&mut r) { self.gen_bt.push(0x57CB38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57CB38);
                fl_a = esi & esi; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0xC));
                if fl_a == 0 { pc = 0x57CB53; continue; }
                pc = 0x57CB40;
                continue;
            }
            0x57CB40 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CB4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57c300(&mut r) { self.gen_bt.push(0x57CB4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57CB4F);
                edx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x57CB53;
                continue;
            }
            0x57CB53 => {
                edi = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x57CB5F;
                continue;
            }
            0x57CB5F => {
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x10));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                let addo = self.m.r32(ebp.wrapping_add(0x10));
                edi = edi.wrapping_add(self.m.r32(ebp.wrapping_add(0x10)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(ebp.wrapping_add(0xC));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0xC)));
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CB7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57cc10(&mut r) { self.gen_bt.push(0x57CB7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57C820, 0x57CB7A);
                pc = 0x57CB7A;
                continue;
            }
            0x57CB7A => {
                ecx = self.m.r32(esp.wrapping_add(0x84));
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57cba0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57cba0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57CBA0, 0);
        let mut pc = 0x57CBA0u32;
        loop {
            match pc {
            0x57CBA0 => {
                eax = self.m.r32(edi.wrapping_add(0x8D4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x57CBAB; continue; }
                pc = 0x57CBAA;
                continue;
            }
            0x57CBAA => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57CBAB => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x57CBF9; continue; }
                pc = 0x57CBB2;
                continue;
            }
            0x57CBB2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_add(0xD8);
                pc = 0x57CBC0;
                continue;
            }
            0x57CBC0 => {
                edx = (((self.m.r16(esi.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                ecx = self.m.r32(edi.wrapping_add(0x900));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x9C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (((self.m.r16(esi.wrapping_sub(2)) as u32) as u16 as i16 as i32) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (((self.m.r16(esi.wrapping_sub(4)) as u32) as u16 as i16 as i32) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x904));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CBEA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57CBEA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CBA0, 0x57CBEA);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 8;
                esi = esi.wrapping_add(8);
                fl_a = esi; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(edi.wrapping_add(0x8D4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57CBC0; continue; }
                pc = 0x57CBF8;
                continue;
            }
            0x57CBF8 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x57CBF9;
                continue;
            }
            0x57CBF9 => {
                self.m.w32(edi.wrapping_add(0x8D4), (0));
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

    /// WA 0x57cc10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57cc10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57CC10, 0);
        let mut pc = 0x57CC10u32;
        loop {
            match pc {
            0x57CC10 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                fl_a = self.m.r32(edi.wrapping_add(0x8D4)); fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57CC24; continue; }
                pc = 0x57CC1F;
                continue;
            }
            0x57CC1F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CC24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57cba0(&mut r) { self.gen_bt.push(0x57CC24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CC10, 0x57CC24);
                pc = 0x57CC24;
                continue;
            }
            0x57CC24 => {
                eax = self.m.r32(edi.wrapping_add(0x8D4));
                ecx = (ecx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                self.m.w16(edi.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0xD4), ((ecx & 0xFFFF)) as u16);
                edx = self.m.r32(edi.wrapping_add(0x8D4));
                eax = (eax & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                self.m.w16(edi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0xD6), ((eax & 0xFFFF)) as u16);
                ecx = self.m.r32(edi.wrapping_add(0x8D4));
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0x10)) as u32)) & 0xFFFF);
                self.m.w16(edi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0xD8), ((edx & 0xFFFF)) as u16);
                eax = self.m.r32(edi.wrapping_add(0x8D4));
                ecx = (ecx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0x14)) as u32)) & 0xFFFF);
                self.m.w16(edi.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0xDA), ((ecx & 0xFFFF)) as u16);
                eax = 1;
                let addo = eax;
                { let v = (self.m.r32(edi.wrapping_add(0x8D4)).wrapping_add(eax)); self.m.w32(edi.wrapping_add(0x8D4), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x8D4)); fl_b = addo;
                self.m.w8(edi.wrapping_add(0x8D8), ((eax & 0xFF)) as u8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57cc90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57cc90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57CC90, 0);
        let mut pc = 0x57CC90u32;
        loop {
            match pc {
            0x57CC90 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                esi = ecx;
                ecx = self.m.r32(esi.wrapping_add(0x914));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CCAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57CCAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CC90, 0x57CCAC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x57CCB8; continue; }
                pc = 0x57CCB0;
                continue;
            }
            0x57CCB0 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57CCB8 => {
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9B0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x57CCDC; continue; }
                pc = 0x57CCC9;
                continue;
            }
            0x57CCC9 => {
                ecx = self.m.r32(esi.wrapping_add(0x918));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CCD6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57CCD6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CC90, 0x57CCD6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57CCB0; continue; }
                pc = 0x57CCDA;
                continue;
            }
            0x57CCDA => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x57CCDC;
                continue;
            }
            0x57CCDC => {
                ecx = self.m.r32(esi.wrapping_add(0x910));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CCE9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57CCE9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CC90, 0x57CCE9);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x57ccf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57ccf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57CCF0, 0);
        let mut pc = 0x57CCF0u32;
        loop {
            match pc {
            0x57CCF0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esi = self.m.r32(edi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x88));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x14));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x14)));
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x10));
                ebx = ebx.wrapping_sub(self.m.r32(esi.wrapping_add(0x10)));
                edx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi.wrapping_add(8));
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                self.m.w32(esp.wrapping_add(0x20), (edx));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CD34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57d2b0(&mut r) { self.gen_bt.push(0x57CD34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CCF0, 0x57CD34);
                fl_a = self.m.r32(edi.wrapping_add(0xB3C)); fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(4));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                if fl_a != fl_b { pc = 0x57CD66; continue; }
                pc = 0x57CD44;
                continue;
            }
            0x57CD44 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(esi);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CD52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57c300(&mut r) { self.gen_bt.push(0x57CD52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CCF0, 0x57CD52);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57CD66; continue; }
                pc = 0x57CD5A;
                continue;
            }
            0x57CD5A => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CD66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57c300(&mut r) { self.gen_bt.push(0x57CD66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CCF0, 0x57CD66);
                pc = 0x57CD66;
                continue;
            }
            0x57CD66 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CD7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57cc10(&mut r) { self.gen_bt.push(0x57CD7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CCF0, 0x57CD7C);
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57cd90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57cd90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57CD90, 0);
        let mut pc = 0x57CD90u32;
        loop {
            match pc {
            0x57CD90 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                eax = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x88));
                edx = self.m.r32(eax.wrapping_add(0x14));
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = edx;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_sub(edx)); self.m.w32(esp.wrapping_add(0x14), v); }
                ecx = self.m.r32(eax);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ebp; fl_b = self.m.r32(eax.wrapping_add(0x10));
                ebp = ebp.wrapping_sub(self.m.r32(eax.wrapping_add(0x10)));
                eax = self.m.r32(eax.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if (fl_a as i32) <= 0 { pc = 0x57CE19; continue; }
                pc = 0x57CDCA;
                continue;
            }
            0x57CDCA => {
                pc = 0x57CDD0;
                continue;
            }
            0x57CDD0 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57CE12; continue; }
                pc = 0x57CDD8;
                continue;
            }
            0x57CDD8 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CDE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57CDE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CD90, 0x57CDE1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57CE01; continue; }
                pc = 0x57CDE5;
                continue;
            }
            0x57CDE5 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(ebx.wrapping_add(0x914));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x10));
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(ebp.wrapping_mul(1));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CDFD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57CDFD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CD90, 0x57CDFD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x57CE23; continue; }
                pc = 0x57CE01;
                continue;
            }
            0x57CE01 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57CDD8; continue; }
                pc = 0x57CE0E;
                continue;
            }
            0x57CE0E => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x57CE12;
                continue;
            }
            0x57CE12 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57CDD0; continue; }
                pc = 0x57CE19;
                continue;
            }
            0x57CE19 => {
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
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57CE23 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57ce30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57ce30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57CE30, 0);
        let mut pc = 0x57CE30u32;
        loop {
            match pc {
            0x57CE30 => {
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                eax = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ecx;
                ecx = self.m.r32(eax.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(0x30));
                fl_a = eax & eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if fl_a == 0 { pc = 0x57CE5F; continue; }
                pc = 0x57CE53;
                continue;
            }
            0x57CE53 => {
                ecx = self.m.r32(eax.wrapping_add(0x14));
                eax = self.m.r32(eax.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x57CE63;
                continue;
            }
            0x57CE5F => {
                self.m.w32(esp.wrapping_add(0x10), (edx));
                pc = 0x57CE63;
                continue;
            }
            0x57CE63 => {
                esi = self.m.r32(esp.wrapping_add(0x2C));
                ebx = self.m.r32(esp.wrapping_add(0x30));
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edi = esi;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x10));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x30)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x30), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = addo;
                eax = ebx.wrapping_add(edx.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                self.m.w32(esp.wrapping_add(0x34), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CEC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57d2b0(&mut r) { self.gen_bt.push(0x57CEC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CE30, 0x57CEC1);
                eax = self.m.r32(esp.wrapping_add(0x34));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x44));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0x914));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CEE9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x57CEE9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CE30, 0x57CEE9);
                ecx = self.m.r32(esp.wrapping_add(0x34));
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(0x18));
                esi = self.m.r32(ebp.wrapping_add(0x910));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x44));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x44));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CF15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x57CF15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CE30, 0x57CF15);
                edx = self.m.r32(esp.wrapping_add(0x38));
                ecx = self.m.r32(ebp.wrapping_add(0x91C));
                eax = self.m.r32(ecx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(eax.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CF39);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57CF39); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CE30, 0x57CF39);
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CF4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57cc10(&mut r) { self.gen_bt.push(0x57CF4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CE30, 0x57CF4C);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57cf60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57cf60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57CF60, 0);
        let mut pc = 0x57CF60u32;
        loop {
            match pc {
            0x57CF60 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x914));
                edi = self.m.r32(eax.wrapping_add(0x14));
                ebp = ebx.wrapping_add(1);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CF82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57d2b0(&mut r) { self.gen_bt.push(0x57CF82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CF60, 0x57CF82);
                ecx = self.m.r32(esi.wrapping_add(0x910));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CF95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x57CF95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CF60, 0x57CF95);
                ecx = self.m.r32(esi.wrapping_add(0x91C));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x28));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CFA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57CFA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CF60, 0x57CFA9);
                ecx = self.m.r32(esi.wrapping_add(0x914));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CFBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x57CFBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CF60, 0x57CFBC);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57CFC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57cc10(&mut r) { self.gen_bt.push(0x57CFC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CF60, 0x57CFC8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x57cfe0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57cfe0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57CFE0, 0);
        let mut pc = 0x57CFE0u32;
        loop {
            match pc {
            0x57CFE0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx.wrapping_add(0x48);
                edi = 0x10;
                pc = 0x57CFF0;
                continue;
            }
            0x57CFF0 => {
                ecx = self.m.r32(esi.wrapping_sub(0x40));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57D000; continue; }
                pc = 0x57CFF7;
                continue;
            }
            0x57CFF7 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D000);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57D000); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CFE0, 0x57D000);
                pc = 0x57D000;
                continue;
            }
            0x57D000 => {
                ecx = self.m.r32(esi);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57D00F; continue; }
                pc = 0x57D006;
                continue;
            }
            0x57D006 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D00F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57D00F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57CFE0, 0x57D00F);
                pc = 0x57D00F;
                continue;
            }
            0x57D00F => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x57CFF0; continue; }
                pc = 0x57D017;
                continue;
            }
            0x57D017 => {
                ecx = self.m.r32(ebx.wrapping_add(0xD0));
                fl_a = ecx & ecx; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x57D033; continue; }
                pc = 0x57D024;
                continue;
            }
            0x57D024 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(4), (1));
                pc = edx;
                continue;
            }
            0x57D033 => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57d040 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57d040(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57D040, 0);
        let mut pc = 0x57D040u32;
        loop {
            match pc {
            0x57D040 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A060; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x48;
                eax = eax.wrapping_add(0x48);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x57D074;
                continue;
            }
            0x57D070 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x57D074;
                continue;
            }
            0x57D074 => {
                eax = 0x88888889;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                ebp = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(6);
                ebx = ebp.wrapping_add(5);
                edi = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(1);
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D09B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57D09B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D040, 0x57D09B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D0AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57D0AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D040, 0x57D0AA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (0));
                if fl_a == 0 { pc = 0x57D0D0; continue; }
                pc = 0x57D0BD;
                continue;
            }
            0x57D0BD => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D0C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57D0C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D040, 0x57D0C8);
                self.m.w32(esi, (0x664118));
                pc = 0x57D0D2;
                continue;
            }
            0x57D0D0 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57D0D2;
                continue;
            }
            0x57D0D2 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x34), (0xFFFFFFFF));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 1;
                self.m.w32(edx.wrapping_sub(0x40), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D0EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f65f0(&mut r) { self.gen_bt.push(0x57D0EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D040, 0x57D0EE);
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D0F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57D0F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D040, 0x57D0F5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D104);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57D104); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D040, 0x57D104);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi & esi; fl_b = 0;
                ecx = edi;
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                if fl_a == 0 { pc = 0x57D127; continue; }
                pc = 0x57D115;
                continue;
            }
            0x57D115 => {
                edi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D11F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57D11F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D040, 0x57D11F);
                self.m.w32(esi, (0x664118));
                pc = 0x57D129;
                continue;
            }
            0x57D127 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57D129;
                continue;
            }
            0x57D129 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x34), (0xFFFFFFFF));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 1;
                self.m.w32(eax, (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D144);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f65f0(&mut r) { self.gen_bt.push(0x57D144); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D040, 0x57D144);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x20));
                esi = self.m.r32(ebx);
                edi = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D154);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f65f0(&mut r) { self.gen_bt.push(0x57D154); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D040, 0x57D154);
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = 0x5E;
                eax = eax.wrapping_add(0x5E);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                fl_a = eax; fl_b = 0x5E0;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57D070; continue; }
                pc = 0x57D171;
                continue;
            }
            0x57D171 => {
                ebx = self.m.r32(esp.wrapping_add(0x34));
                ecx = self.m.r32(ebx.wrapping_add(4));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 6;
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57D1C6; continue; }
                pc = 0x57D186;
                continue;
            }
            0x57D186 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D18B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57D18B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D040, 0x57D18B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D199);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57D199); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D040, 0x57D199);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x34), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (2));
                if fl_a == 0 { pc = 0x57D207; continue; }
                pc = 0x57D1AC;
                continue;
            }
            0x57D1AC => {
                ecx = edi.wrapping_add(1);
                { let v = 0x1BB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x19B;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D1BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57D1BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D040, 0x57D1BE);
                self.m.w32(esi, (0x664118));
                pc = 0x57D209;
                continue;
            }
            0x57D1C6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D1CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57D1CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D040, 0x57D1CB);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D1DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57D1DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D040, 0x57D1DA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x34), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (3));
                if fl_a == 0 { pc = 0x57D207; continue; }
                pc = 0x57D1ED;
                continue;
            }
            0x57D1ED => {
                edi = self.m.r32(esp.wrapping_add(0x1C));
                eax = edi.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D1FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57D1FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D040, 0x57D1FF);
                self.m.w32(esi, (0x664118));
                pc = 0x57D209;
                continue;
            }
            0x57D207 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57D209;
                continue;
            }
            0x57D209 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0xD0), (esi));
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

    /// WA 0x57d230 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57d230(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57D230, 0);
        let mut pc = 0x57D230u32;
        loop {
            match pc {
            0x57D230 => {
                ecx = self.m.r32(ecx.wrapping_add(0x914));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x10));
                pc = eax;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57d240 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57d240(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57D240, 0);
        let mut pc = 0x57D240u32;
        loop {
            match pc {
            0x57D240 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if (fl_a as i32) < 0 { pc = 0x57D290; continue; }
                pc = 0x57D253;
                continue;
            }
            0x57D253 => {
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                edi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x57D260;
                continue;
            }
            0x57D260 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(eax.wrapping_add(0x914));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                eax = ebx;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D27D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57D27D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D240, 0x57D27D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x57D29B; continue; }
                pc = 0x57D281;
                continue;
            }
            0x57D281 => {
                let addo = self.m.r32(esp.wrapping_add(0x20));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x24));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x24)));
                fl_a = ebx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57D260; continue; }
                pc = 0x57D290;
                continue;
            }
            0x57D290 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57D29B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57d2b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57d2b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57D2B0, 0);
        let mut pc = 0x57D2B0u32;
        loop {
            match pc {
            0x57D2B0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0xB40)); fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57D2CC; continue; }
                pc = 0x57D2C6;
                continue;
            }
            0x57D2C6 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D2CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57b560(&mut r) { self.gen_bt.push(0x57D2CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D2B0, 0x57D2CC);
                pc = 0x57D2CC;
                continue;
            }
            0x57D2CC => {
                fl_a = self.m.r32(esi.wrapping_add(0x8F8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x57D50B; continue; }
                pc = 0x57D2D8;
                continue;
            }
            0x57D2D8 => {
                fl_a = self.m.r32(esi.wrapping_add(0x8FC)); fl_b = edi;
                if fl_a != fl_b { pc = 0x57D50B; continue; }
                pc = 0x57D2E4;
                continue;
            }
            0x57D2E4 => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57D2F2; continue; }
                pc = 0x57D2EC;
                continue;
            }
            0x57D2EC => {
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                edx = edi;
                pc = 0x57D2F2;
                continue;
            }
            0x57D2F2 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ecx; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57D300; continue; }
                pc = 0x57D2FA;
                continue;
            }
            0x57D2FA => {
                self.m.w32(esp.wrapping_add(0x20), (edi));
                ecx = edi;
                pc = 0x57D300;
                continue;
            }
            0x57D300 => {
                eax = self.m.r32(esi.wrapping_add(4));
                edi = self.m.r32(eax.wrapping_add(0x77C0));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ebp; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57D318; continue; }
                pc = 0x57D312;
                continue;
            }
            0x57D312 => {
                self.m.w32(esp.wrapping_add(0x28), (edi));
                ebp = edi;
                pc = 0x57D318;
                continue;
            }
            0x57D318 => {
                eax = self.m.r32(eax.wrapping_add(0x77C4));
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57D328; continue; }
                pc = 0x57D322;
                continue;
            }
            0x57D322 => {
                ebx = eax;
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                pc = 0x57D328;
                continue;
            }
            0x57D328 => {
                fl_a = edx; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57D50A; continue; }
                pc = 0x57D330;
                continue;
            }
            0x57D330 => {
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57D50A; continue; }
                pc = 0x57D338;
                continue;
            }
            0x57D338 => {
                eax = self.m.r32(esi.wrapping_add(0x8E4));
                edi = self.m.r32(esi.wrapping_add(0x8E0));
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x8E8));
                self.m.w32(esi.wrapping_add(0x8E4), (eax));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x57D4C8; continue; }
                pc = 0x57D35B;
                continue;
            }
            0x57D35B => {
                eax = self.m.r32(esi.wrapping_add(0x8DC));
                self.m.w32(edi.wrapping_add(0x14), (eax));
                self.m.w32(esi.wrapping_add(0x8DC), (edi));
                self.m.w16(edi.wrapping_add(6), ((ebx & 0xFFFF)) as u16);
                self.m.w16(edi.wrapping_add(4), ((ebp & 0xFFFF)) as u16);
                self.m.w16(edi, ((edx & 0xFFFF)) as u16);
                self.m.w16(edi.wrapping_add(2), ((ecx & 0xFFFF)) as u16);
                eax = self.m.r32(esi.wrapping_add(0x910));
                ebx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(esi.wrapping_add(0x8E4));
                let addo = self.m.r32(esi.wrapping_add(0x8E0));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x8E0)));
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(edi.wrapping_add(0x10), (eax));
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                ebx = eax;
                ebx = ebx.wrapping_mul(ebp);
                let addo = ebx;
                { let v = (self.m.r32(esi.wrapping_add(0x8E4)).wrapping_add(ebx)); self.m.w32(esi.wrapping_add(0x8E4), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x8E4)); fl_b = addo;
                ebx = self.m.r32(esi.wrapping_add(0x8E4));
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x8E8));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x57D4C8; continue; }
                pc = 0x57D3C5;
                continue;
            }
            0x57D3C5 => {
                ebx = self.m.r32(edi.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                ebx = self.m.r32(esp.wrapping_add(0x10));
                ebx = ebx.wrapping_mul(ecx);
                let addo = self.m.r32(esp.wrapping_add(0x18));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = ebx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                let addo = edx;
                ebx = ebx.wrapping_add(edx);
                fl_a = ebx; fl_b = addo;
                pc = 0x57D3E0;
                continue;
            }
            0x57D3E0 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D3EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x57D3EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D2B0, 0x57D3EC);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = ebx; fl_b = addo;
                let addo = ebp;
                { let v = (self.m.r32(esp.wrapping_add(0x38)).wrapping_add(ebp)); self.m.w32(esp.wrapping_add(0x38), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x38)); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x18), v); }
                if fl_a != fl_b { pc = 0x57D3E0; continue; }
                pc = 0x57D3FE;
                continue;
            }
            0x57D3FE => {
                edx = self.m.r32(esi.wrapping_add(0x908));
                ebp = self.m.r32(edx.wrapping_add(0x10));
                ecx = self.m.r32(edx.wrapping_add(8));
                ebx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esi.wrapping_add(0x8E4));
                let addo = self.m.r32(esi.wrapping_add(0x8E0));
                edx = edx.wrapping_add(self.m.r32(esi.wrapping_add(0x8E0)));
                fl_a = edx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x20));
                let addo = 7;
                ebx = ebx.wrapping_add(7);
                fl_a = ebx; fl_b = addo;
                ebx = ebx & 0xFFFFFFF8;
                fl_a = ebx; fl_b = 0;
                eax = eax & 0xFFFFFFF8;
                fl_a = eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(8), (edx));
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                fl_c = (((ebx as i32) >> (3 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (3 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                edx = edx.wrapping_mul(ebx);
                let addo = edx;
                { let v = (self.m.r32(esi.wrapping_add(0x8E4)).wrapping_add(edx)); self.m.w32(esi.wrapping_add(0x8E4), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x8E4)); fl_b = addo;
                self.m.w32(esp.wrapping_add(0x28), (edx));
                edx = self.m.r32(esi.wrapping_add(0x8E4));
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x8E8));
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x57D4C8; continue; }
                pc = 0x57D452;
                continue;
            }
            0x57D452 => {
                edx = self.m.r32(edi.wrapping_add(8));
                ebp = ebp.wrapping_mul(self.m.r32(esp.wrapping_add(0x24)));
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = ecx;
                ebp = ebp.wrapping_add(ecx);
                fl_a = ebp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                pc = 0x57D477;
                continue;
            }
            0x57D477 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D483);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x57D483); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D2B0, 0x57D483);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                ebp = ebp.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = ebp; fl_b = addo;
                let addo = ebx;
                { let v = (self.m.r32(esp.wrapping_add(0x38)).wrapping_add(ebx)); self.m.w32(esp.wrapping_add(0x38), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x38)); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x20), v); }
                if fl_a != fl_b { pc = 0x57D477; continue; }
                pc = 0x57D495;
                continue;
            }
            0x57D495 => {
                eax = self.m.r32(esi.wrapping_add(0x914));
                edx = self.m.r32(esi.wrapping_add(0x8E4));
                ecx = self.m.r32(eax.wrapping_add(8));
                ebp = self.m.r32(eax.wrapping_add(0x10));
                let addo = self.m.r32(esi.wrapping_add(0x8E0));
                edx = edx.wrapping_add(self.m.r32(esi.wrapping_add(0x8E0)));
                fl_a = edx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(edi.wrapping_add(0xC), (edx));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x8E4)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x8E4), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x8E4)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x8E4));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x8E8));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57D4DC; continue; }
                pc = 0x57D4C8;
                continue;
            }
            0x57D4C8 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x8FC), (1));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57D4DC => {
                edi = self.m.r32(edi.wrapping_add(0xC));
                esi = ebp;
                esi = esi.wrapping_mul(self.m.r32(esp.wrapping_add(0x24)));
                let addo = self.m.r32(esp.wrapping_add(0x18));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = esi; fl_b = addo;
                let addo = ecx;
                esi = esi.wrapping_add(ecx);
                fl_a = esi; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                pc = 0x57D4F4;
                continue;
            }
            0x57D4F4 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D4FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x57D4FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D2B0, 0x57D4FC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x24)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x24), v); }
                if fl_a != fl_b { pc = 0x57D4F4; continue; }
                pc = 0x57D50A;
                continue;
            }
            0x57D50A => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x57D50B;
                continue;
            }
            0x57D50B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57d520 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57d520(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57D520, 0);
        let mut pc = 0x57D520u32;
        loop {
            match pc {
            0x57D520 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D52A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57D52A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D520, 0x57D52A);
                eax = 1;
                self.m.w32(esi.wrapping_add(0x8F8), (eax));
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

    /// WA 0x57d540 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57d540(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57D540, 0);
        let mut pc = 0x57D540u32;
        loop {
            match pc {
            0x57D540 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(esi.wrapping_add(0x914));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D54F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6400(&mut r) { self.gen_bt.push(0x57D54F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D540, 0x57D54F);
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x21;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57D585; continue; }
                pc = 0x57D560;
                continue;
            }
            0x57D560 => {
                fl_a = self.m.r32(eax.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x57D578; continue; }
                pc = 0x57D566;
                continue;
            }
            0x57D566 => {
                ecx = self.m.r32(esi.wrapping_add(0x91C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D571);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6400(&mut r) { self.gen_bt.push(0x57D571); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D540, 0x57D571);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57D578 => {
                ecx = self.m.r32(esi.wrapping_add(0x910));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D583);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6400(&mut r) { self.gen_bt.push(0x57D583); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D540, 0x57D583);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                pc = 0x57D585;
                continue;
            }
            0x57D585 => {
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

    /// WA 0x57d590 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57d590(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57D590, 0);
        let mut pc = 0x57D590u32;
        loop {
            match pc {
            0x57D590 => {
                self.m.w32(ecx.wrapping_add(0x8F8), (0));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57d5a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57d5a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57D5A0, 0);
        let mut pc = 0x57D5A0u32;
        loop {
            match pc {
            0x57D5A0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x8F8), (eax));
                self.m.w32(ecx.wrapping_add(0x8FC), (eax));
                self.m.w32(ecx.wrapping_add(0x8E4), (eax));
                self.m.w32(ecx.wrapping_add(0x8DC), (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57d5c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57d5c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57D5C0, 0);
        let mut pc = 0x57D5C0u32;
        loop {
            match pc {
            0x57D5C0 => {
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                fl_a = self.m.r32(ecx.wrapping_add(0x8FC)); fl_b = 0;
                self.m.w32(esp.wrapping_add(8), (ecx));
                if fl_a == fl_b { pc = 0x57D5D6; continue; }
                pc = 0x57D5D0;
                continue;
            }
            0x57D5D0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57D5D6 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ecx.wrapping_add(0x8DC));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x57D7B5; continue; }
                pc = 0x57D5E5;
                continue;
            }
            0x57D5E5 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x57D5F4;
                continue;
            }
            0x57D5F0 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x57D5F4;
                continue;
            }
            0x57D5F4 => {
                ecx = self.m.r32(ecx.wrapping_add(0x910));
                ecx = self.m.r32(ecx.wrapping_add(8));
                esi = (((self.m.r16(ebx.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                ebp = (((self.m.r16(ebx) as u32) as u16 as i16 as i32) as u32);
                eax = (((self.m.r16(ebx.wrapping_add(6)) as u32) as u16 as i16 as i32) as u32);
                edi = (((self.m.r16(ebx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ecx.wrapping_add(0x910));
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                edx = esi;
                fl_a = edx; fl_b = ebp;
                edx = edx.wrapping_sub(ebp);
                fl_a = edi; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x24), (esi));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x28), (edx));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57D67F; continue; }
                pc = 0x57D63C;
                continue;
            }
            0x57D63C => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                esi = esi.wrapping_mul(edi);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = esi; fl_b = addo;
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                pc = 0x57D655;
                continue;
            }
            0x57D651 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x57D655;
                continue;
            }
            0x57D655 => {
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D661);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x57D661); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D5C0, 0x57D661);
                eax = self.m.r32(esp.wrapping_add(0x34));
                let addo = self.m.r32(esp.wrapping_add(0x20));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = esi; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x1C), v); }
                if fl_a != fl_b { pc = 0x57D651; continue; }
                pc = 0x57D677;
                continue;
            }
            0x57D677 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                esi = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x57D67F;
                continue;
            }
            0x57D67F => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ecx.wrapping_add(0x908));
                ecx = self.m.r32(ecx.wrapping_add(8));
                edx = esi.wrapping_add(7);
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ecx.wrapping_add(0x908));
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                edx = edx & 0xFFFFFFF8;
                fl_a = edx; fl_b = 0;
                ebp = ebp & 0xFFFFFFF8;
                fl_a = ebp; fl_b = 0;
                esi = edx;
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(8));
                fl_c = (((esi as i32) >> (3 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (3 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_a = edi; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57D71E; continue; }
                pc = 0x57D6C4;
                continue;
            }
            0x57D6C4 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                ecx = ecx.wrapping_mul(edi);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = ecx; fl_b = addo;
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                pc = 0x57D6F4;
                continue;
            }
            0x57D6F0 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x57D6F4;
                continue;
            }
            0x57D6F4 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D700);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x57D700); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D5C0, 0x57D700);
                eax = self.m.r32(esp.wrapping_add(0x20));
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x28), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = addo;
                let addo = esi;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_add(esi)); self.m.w32(esp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x28), v); }
                if fl_a != fl_b { pc = 0x57D6F0; continue; }
                pc = 0x57D716;
                continue;
            }
            0x57D716 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x57D71E;
                continue;
            }
            0x57D71E => {
                fl_a = edi; fl_b = eax;
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ecx.wrapping_add(0x914));
                ecx = self.m.r32(ecx.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ecx.wrapping_add(0x914));
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57D79A; continue; }
                pc = 0x57D74B;
                continue;
            }
            0x57D74B => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = ebp;
                ecx = ecx.wrapping_mul(edi);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = ecx; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ebp = eax;
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_c = (((ebp as i32) >> (3 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (3 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                let addo = ecx;
                ebp = ebp.wrapping_add(ecx);
                fl_a = ebp; fl_b = addo;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x57D770;
                continue;
            }
            0x57D770 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D77C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x57D77C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D5C0, 0x57D77C);
                let addo = self.m.r32(esp.wrapping_add(0x20));
                ebp = ebp.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = ebp; fl_b = addo;
                let addo = esi;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_add(esi)); self.m.w32(esp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x28), v); }
                if fl_a != fl_b { pc = 0x57D770; continue; }
                pc = 0x57D78E;
                continue;
            }
            0x57D78E => {
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x57D79A;
                continue;
            }
            0x57D79A => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D7A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57cc10(&mut r) { self.gen_bt.push(0x57D7A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D5C0, 0x57D7A7);
                ebx = self.m.r32(ebx.wrapping_add(0x14));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x57D5F0; continue; }
                pc = 0x57D7B2;
                continue;
            }
            0x57D7B2 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x57D7B5;
                continue;
            }
            0x57D7B5 => {
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57d7c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57d7c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57D7C0, 0);
        let mut pc = 0x57D7C0u32;
        loop {
            match pc {
            0x57D7C0 => {
                eax = self.m.r32(ecx.wrapping_add(0x8FC));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57d7d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57d7d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57D7D0, 0);
        let mut pc = 0x57D7D0u32;
        loop {
            match pc {
            0x57D7D0 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x8F8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x57D7E8; continue; }
                pc = 0x57D7D9;
                continue;
            }
            0x57D7D9 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x8FC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x57D7E8; continue; }
                pc = 0x57D7E2;
                continue;
            }
            0x57D7E2 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57D7E8 => {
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

    /// WA 0x57d7f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57d7f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57D7F0, 0);
        let mut pc = 0x57D7F0u32;
        loop {
            match pc {
            0x57D7F0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                eax = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x30));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (eax));
                eax = self.m.r32(esp.wrapping_add(0x34));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = self.m.r32(esp.wrapping_add(0x34));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(edi.wrapping_add(0x910));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                eax = self.m.r32(eax.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                self.m.w32(esp.wrapping_add(0x34), (eax));
                if fl_a == fl_b { pc = 0x57D8B2; continue; }
                pc = 0x57D834;
                continue;
            }
            0x57D834 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0xB24), (8));
                if (fl_a as i32) <= 0 { pc = 0x57D8B2; continue; }
                pc = 0x57D844;
                continue;
            }
            0x57D844 => {
                self.m.w32(esp.wrapping_add(0x40), (4));
                pc = 0x57D850;
                continue;
            }
            0x57D850 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57D852;
                continue;
            }
            0x57D852 => {
                ecx = self.m.r32(edi.wrapping_add(0x914));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D863);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57D863); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D7F0, 0x57D863);
                ecx = self.m.r32(esp.wrapping_add(0x40));
                ebp = ecx.wrapping_add(esi.wrapping_mul(1));
                ecx = self.m.r32(edi.wrapping_add(0x910));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                fl_c = (((ebp as i32) >> (3 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (3 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                ebp = ebp & 1;
                fl_a = ebp; fl_b = 0;
                eax = self.m.r32(esp.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D884);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57D884); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D7F0, 0x57D884);
                edx = self.m.r32(esp.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x18));
                ecx = self.m.r32(edi.wrapping_add(0x91C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D898);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57D898); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D7F0, 0x57D898);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57D852; continue; }
                pc = 0x57D8A0;
                continue;
            }
            0x57D8A0 => {
                fl_a = self.m.r32(esp.wrapping_add(0x40)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x40)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x40), v); }
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x34));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57D850; continue; }
                pc = 0x57D8AE;
                continue;
            }
            0x57D8AE => {
                eax = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x57D8B2;
                continue;
            }
            0x57D8B2 => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 0;
                if fl_a == fl_b { pc = 0x57D950; continue; }
                pc = 0x57D8BD;
                continue;
            }
            0x57D8BD => {
                ebp = self.m.r32(esp.wrapping_add(0x38));
                let addo = 0xFFFFFFF8;
                ebp = ebp.wrapping_add(0xFFFFFFF8);
                fl_a = ebp; fl_b = addo;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x3C), (ebp));
                self.m.w32(edi.wrapping_add(0xB2C), (ebp));
                if (fl_a as i32) <= 0 { pc = 0x57D950; continue; }
                pc = 0x57D8D4;
                continue;
            }
            0x57D8D4 => {
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x38));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57D949; continue; }
                pc = 0x57D8DA;
                continue;
            }
            0x57D8DA => {
                esi = ebp;
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x40), (esi));
                pc = 0x57D8F4;
                continue;
            }
            0x57D8F0 => {
                esi = self.m.r32(esp.wrapping_add(0x40));
                pc = 0x57D8F4;
                continue;
            }
            0x57D8F4 => {
                ecx = self.m.r32(edi.wrapping_add(0x914));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D905);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57D905); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D7F0, 0x57D905);
                ecx = self.m.r32(edi.wrapping_add(0x910));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                fl_c = (((esi as i32) >> (3 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (3 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                esi = esi & 1;
                fl_a = esi; fl_b = 0;
                eax = self.m.r32(esp.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D91F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57D91F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D7F0, 0x57D91F);
                edx = self.m.r32(esp.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x18));
                ecx = self.m.r32(edi.wrapping_add(0x91C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D933);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57D933); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D7F0, 0x57D933);
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x40)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x40), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x40)); fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x38));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57D8F0; continue; }
                pc = 0x57D941;
                continue;
            }
            0x57D941 => {
                eax = self.m.r32(esp.wrapping_add(0x34));
                ebp = self.m.r32(esp.wrapping_add(0x3C));
                pc = 0x57D949;
                continue;
            }
            0x57D949 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57D8D4; continue; }
                pc = 0x57D950;
                continue;
            }
            0x57D950 => {
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x57D9E6; continue; }
                pc = 0x57D95B;
                continue;
            }
            0x57D95B => {
                self.m.w32(edi.wrapping_add(0xB28), (8));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x40), (4));
                pc = 0x57D970;
                continue;
            }
            0x57D970 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x38)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57D9D3; continue; }
                pc = 0x57D978;
                continue;
            }
            0x57D978 => {
                pc = 0x57D980;
                continue;
            }
            0x57D980 => {
                ecx = self.m.r32(edi.wrapping_add(0x914));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D991);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57D991); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D7F0, 0x57D991);
                ecx = self.m.r32(esp.wrapping_add(0x40));
                ebp = ecx.wrapping_add(esi.wrapping_mul(1));
                ecx = self.m.r32(edi.wrapping_add(0x910));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                fl_c = (((ebp as i32) >> (3 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (3 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                ebp = ebp & 1;
                fl_a = ebp; fl_b = 0;
                eax = self.m.r32(esp.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D9B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57D9B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D7F0, 0x57D9B2);
                edx = self.m.r32(esp.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x18));
                ecx = self.m.r32(edi.wrapping_add(0x91C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57D9C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57D9C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D7F0, 0x57D9C6);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x38));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57D980; continue; }
                pc = 0x57D9CF;
                continue;
            }
            0x57D9CF => {
                eax = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x57D9D3;
                continue;
            }
            0x57D9D3 => {
                ecx = self.m.r32(esp.wrapping_add(0x40));
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ecx; fl_b = 0xFFFFFFFC;
                self.m.w32(esp.wrapping_add(0x40), (ecx));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x57D970; continue; }
                pc = 0x57D9E6;
                continue;
            }
            0x57D9E6 => {
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = 0;
                if fl_a == fl_b { pc = 0x57DA7F; continue; }
                pc = 0x57D9F1;
                continue;
            }
            0x57D9F1 => {
                ebx = eax.wrapping_sub(8);
                fl_a = ebx; fl_b = eax;
                self.m.w32(edi.wrapping_add(0xB30), (ebx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57DA7F; continue; }
                pc = 0x57DA02;
                continue;
            }
            0x57DA02 => {
                ecx = 4;
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                self.m.w32(esp.wrapping_add(0x40), (ecx));
                pc = 0x57DA10;
                continue;
            }
            0x57DA10 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x38)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57DA73; continue; }
                pc = 0x57DA18;
                continue;
            }
            0x57DA18 => {
                pc = 0x57DA20;
                continue;
            }
            0x57DA20 => {
                ecx = self.m.r32(edi.wrapping_add(0x914));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DA31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57DA31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D7F0, 0x57DA31);
                ecx = self.m.r32(esp.wrapping_add(0x40));
                ebp = ecx.wrapping_add(esi.wrapping_mul(1));
                ecx = self.m.r32(edi.wrapping_add(0x910));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                fl_c = (((ebp as i32) >> (3 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (3 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                ebp = ebp & 1;
                fl_a = ebp; fl_b = 0;
                eax = self.m.r32(esp.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DA52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57DA52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D7F0, 0x57DA52);
                edx = self.m.r32(esp.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x18));
                ecx = self.m.r32(edi.wrapping_add(0x91C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DA66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57DA66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D7F0, 0x57DA66);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x38));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57DA20; continue; }
                pc = 0x57DA6F;
                continue;
            }
            0x57DA6F => {
                eax = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x57DA73;
                continue;
            }
            0x57DA73 => {
                fl_a = self.m.r32(esp.wrapping_add(0x40)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x40)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x40), v); }
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57DA10; continue; }
                pc = 0x57DA7F;
                continue;
            }
            0x57DA7F => {
                fl_a = self.m.r32(edi.wrapping_add(0x8D4)); fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57DA94; continue; }
                pc = 0x57DA8B;
                continue;
            }
            0x57DA8B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DA90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57cba0(&mut r) { self.gen_bt.push(0x57DA90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57D7F0, 0x57DA90);
                eax = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x57DA94;
                continue;
            }
            0x57DA94 => {
                edx = self.m.r32(edi.wrapping_add(0x8D4));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w16(edi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0xD4), ((ecx & 0xFFFF)) as u16);
                edx = self.m.r32(edi.wrapping_add(0x8D4));
                self.m.w16(edi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0xD6), ((ecx & 0xFFFF)) as u16);
                ecx = self.m.r32(edi.wrapping_add(0x8D4));
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0x38)) as u32)) & 0xFFFF);
                self.m.w16(edi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0xD8), ((edx & 0xFFFF)) as u16);
                ecx = self.m.r32(edi.wrapping_add(0x8D4));
                self.m.w16(edi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0xDA), ((eax & 0xFFFF)) as u16);
                let addo = 1;
                { let v = (self.m.r32(edi.wrapping_add(0x8D4)).wrapping_add(1)); self.m.w32(edi.wrapping_add(0x8D4), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x8D4)); fl_b = addo;
                self.m.w8(edi.wrapping_add(0x8D8), (0) as u8);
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
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57daf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57daf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57DAF0, 0);
        let mut pc = 0x57DAF0u32;
        loop {
            match pc {
            0x57DAF0 => {
                eax = self.m.r32(ecx.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(edx, (eax));
                eax = self.m.r32(ecx.wrapping_add(0x18));
                edx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(edx, (eax));
                eax = self.m.r32(ecx.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(edx, (eax));
                eax = self.m.r32(ecx.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ecx, (eax));
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57db20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57db20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57DB20, 0);
        let mut pc = 0x57DB20u32;
        loop {
            match pc {
            0x57DB20 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A030; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x28));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                self.m.w32(ebp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                self.m.w32(ebp.wrapping_add(0x18), (eax));
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                eax = ebp.wrapping_add(0x1C);
                self.m.w32(ebp, (0x66B268));
                self.m.w32(ebp.wrapping_add(4), (1));
                self.m.w32(ebp.wrapping_add(8), (ebx));
                self.m.w32(ebp.wrapping_add(0xC), (esi));
                self.m.w32(ebp.wrapping_add(0x10), (edx));
                self.m.w32(esp.wrapping_add(0x34), (ebx));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                pc = 0x57DB88;
                continue;
            }
            0x57DB88 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DB8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57DB8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DB20, 0x57DB8F);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DB9B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57DB9B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DB20, 0x57DB9B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x1C), (1) as u8);
                if fl_a == 0 { pc = 0x57DBC8; continue; }
                pc = 0x57DBAB;
                continue;
            }
            0x57DBAB => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                let addo = self.m.r32(esp.wrapping_add(0x34));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DBC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57DBC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DB20, 0x57DBC0);
                self.m.w32(esi, (0x664118));
                pc = 0x57DBCA;
                continue;
            }
            0x57DBC8 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57DBCA;
                continue;
            }
            0x57DBCA => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                self.m.w8(esp.wrapping_add(0x1C), (0) as u8);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ecx, (esi));
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57DC32; continue; }
                pc = 0x57DBDC;
                continue;
            }
            0x57DBDC => {
                pc = 0x57DBE0;
                continue;
            }
            0x57DBE0 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57DC2A; continue; }
                pc = 0x57DBE7;
                continue;
            }
            0x57DBE7 => {
                esi = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x57DBF0;
                continue;
            }
            0x57DBF0 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x2C));
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DC09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57DC09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DB20, 0x57DC09);
                ecx = self.m.r32(esp.wrapping_add(0x30));
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DC1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57DC1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DB20, 0x57DC1F);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57DBF0; continue; }
                pc = 0x57DC2A;
                continue;
            }
            0x57DC2A => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_add(0x10));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57DBE0; continue; }
                pc = 0x57DC32;
                continue;
            }
            0x57DC32 => {
                eax = self.m.r32(esp.wrapping_add(0x34));
                let addo = 4;
                { let v = (self.m.r32(esp.wrapping_add(0x30)).wrapping_add(4)); self.m.w32(esp.wrapping_add(0x30), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x28), v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x20;
                self.m.w32(esp.wrapping_add(0x34), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57DB88; continue; }
                pc = 0x57DC50;
                continue;
            }
            0x57DC50 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x57dc70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57dc70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57DC70, 0);
        let mut pc = 0x57DC70u32;
        loop {
            match pc {
            0x57DC70 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DC78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57dc90(&mut r) { self.gen_bt.push(0x57DC78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DC70, 0x57DC78);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x57DC88; continue; }
                pc = 0x57DC7F;
                continue;
            }
            0x57DC7F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DC85);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x57DC85); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DC70, 0x57DC85);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x57DC88;
                continue;
            }
            0x57DC88 => {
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

    /// WA 0x57dc90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57dc90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57DC90, 0);
        let mut pc = 0x57DC90u32;
        loop {
            match pc {
            0x57DC90 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x609E78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                self.m.w32(esp.wrapping_add(4), (edi));
                self.m.w32(edi, (0x66B268));
                self.m.w32(esp.wrapping_add(0x10), (0));
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x57DCFA; continue; }
                pc = 0x57DCC1;
                continue;
            }
            0x57DCC1 => {
                ecx = self.m.r32(edi.wrapping_add(0x1C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57DCD1; continue; }
                pc = 0x57DCC8;
                continue;
            }
            0x57DCC8 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DCD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57DCD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DC90, 0x57DCD1);
                pc = 0x57DCD1;
                continue;
            }
            0x57DCD1 => {
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x57DCFA; continue; }
                pc = 0x57DCD7;
                continue;
            }
            0x57DCD7 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_add(0x20);
                ebx = 0x1F;
                pc = 0x57DCE1;
                continue;
            }
            0x57DCE1 => {
                ecx = self.m.r32(esi);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57DCF0; continue; }
                pc = 0x57DCE7;
                continue;
            }
            0x57DCE7 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DCF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57DCF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DC90, 0x57DCF0);
                pc = 0x57DCF0;
                continue;
            }
            0x57DCF0 => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x57DCE1; continue; }
                pc = 0x57DCF8;
                continue;
            }
            0x57DCF8 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x57DCFA;
                continue;
            }
            0x57DCFA => {
                ecx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(edi, (0x667C00));
                edi = self.m.r32(esp);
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

    /// WA 0x57dd10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57dd10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57DD10, 0);
        let mut pc = 0x57DD10u32;
        loop {
            match pc {
            0x57DD10 => {
                fl_a = esp; fl_b = 0x100;
                esp = esp.wrapping_sub(0x100);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x10)); fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57DD54; continue; }
                pc = 0x57DD21;
                continue;
            }
            0x57DD21 => {
                eax = self.m.r32(edi.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x57DD25;
                continue;
            }
            0x57DD25 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x57DD46; continue; }
                pc = 0x57DD2B;
                continue;
            }
            0x57DD2B => {
                pc = 0x57DD30;
                continue;
            }
            0x57DD30 => {
                ecx = self.m.r32(edi.wrapping_add(0x1C));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DD3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57DD3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DD10, 0x57DD3C);
                eax = self.m.r32(edi.wrapping_add(0xC));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57DD30; continue; }
                pc = 0x57DD46;
                continue;
            }
            0x57DD46 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(edi.wrapping_add(0x10));
                self.m.w8(esp.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0xC), (0) as u8);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57DD25; continue; }
                pc = 0x57DD53;
                continue;
            }
            0x57DD53 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x57DD54;
                continue;
            }
            0x57DD54 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x57dd60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57dd60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57DD60, 0);
        let mut pc = 0x57DD60u32;
        loop {
            match pc {
            0x57DD60 => {
                fl_a = esp; fl_b = 0x38;
                esp = esp.wrapping_sub(0x38);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x48));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ebx = self.m.r32(esi.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x40), (ebx));
                ebx = self.m.r32(edx.wrapping_add(0x14));
                let addo = self.m.r32(esp.wrapping_add(0x48));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x48)));
                fl_a = ebx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x30), (ebx));
                ebx = self.m.r32(edx.wrapping_add(0x18));
                let addo = ebp;
                ebx = ebx.wrapping_add(ebp);
                fl_a = ebx; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x4C)); fl_b = edi;
                self.m.w32(esp.wrapping_add(0x34), (ebx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57DE90; continue; }
                pc = 0x57DD99;
                continue;
            }
            0x57DD99 => {
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57DE90; continue; }
                pc = 0x57DDA3;
                continue;
            }
            0x57DDA3 => {
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x44));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57DE90; continue; }
                pc = 0x57DDAD;
                continue;
            }
            0x57DDAD => {
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57DE90; continue; }
                pc = 0x57DDB5;
                continue;
            }
            0x57DDB5 => {
                ebx = self.m.r32(esp.wrapping_add(0x4C));
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x57DDBF; continue; }
                pc = 0x57DDBD;
                continue;
            }
            0x57DDBD => {
                ecx = ebx;
                pc = 0x57DDBF;
                continue;
            }
            0x57DDBF => {
                ebx = self.m.r32(esp.wrapping_add(0x30));
                fl_a = ebx; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57DDC9; continue; }
                pc = 0x57DDC7;
                continue;
            }
            0x57DDC7 => {
                edi = ebx;
                pc = 0x57DDC9;
                continue;
            }
            0x57DDC9 => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x57DDCF; continue; }
                pc = 0x57DDCD;
                continue;
            }
            0x57DDCD => {
                eax = ebp;
                pc = 0x57DDCF;
                continue;
            }
            0x57DDCF => {
                ebx = self.m.r32(esp.wrapping_add(0x34));
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x44));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57DDDD; continue; }
                pc = 0x57DDD9;
                continue;
            }
            0x57DDD9 => {
                self.m.w32(esp.wrapping_add(0x44), (ebx));
                pc = 0x57DDDD;
                continue;
            }
            0x57DDDD => {
                ebx = self.m.r32(edx.wrapping_add(8));
                edx = self.m.r32(edx.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                ebx = self.m.r32(esi.wrapping_add(8));
                esi = self.m.r32(esi.wrapping_add(0x10));
                ecx = ecx & 0xFFFFFFE0;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                ebx = ecx;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x4C));
                ebx = ebx.wrapping_sub(self.m.r32(esp.wrapping_add(0x4C)));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                let addo = 0x1F;
                edi = edi.wrapping_add(0x1F);
                fl_a = edi; fl_b = addo;
                ecx = eax;
                edi = edi & 0xFFFFFFE0;
                fl_a = edi; fl_b = 0;
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_c = (((esi as i32) >> (2 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (2 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x44));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57DE90; continue; }
                pc = 0x57DE1C;
                continue;
            }
            0x57DE1C => {
                eax = eax.wrapping_mul(esi);
                ecx = ecx.wrapping_mul(edx);
                self.m.w32(esp.wrapping_add(0x50), (eax));
                eax = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x4C), (ecx));
                pc = 0x57DE2E;
                continue;
            }
            0x57DE2E => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57DE77; continue; }
                pc = 0x57DE32;
                continue;
            }
            0x57DE32 => {
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                pc = 0x57DE44;
                continue;
            }
            0x57DE40 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x57DE44;
                continue;
            }
            0x57DE44 => {
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                fl_c = (((ebx as i32) >> (5 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (5 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x4C));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x4C)));
                fl_a = ebx; fl_b = addo;
                ecx = eax;
                ebx = self.m.r32(ebp.wrapping_add(ebx.wrapping_mul(4)));
                ebp = self.m.r32(esp.wrapping_add(0x20));
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x50));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x50)));
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4))) & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x57DE9C; continue; }
                pc = 0x57DE68;
                continue;
            }
            0x57DE68 => {
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57DE40; continue; }
                pc = 0x57DE6F;
                continue;
            }
            0x57DE6F => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ebx = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x57DE77;
                continue;
            }
            0x57DE77 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                let addo = edx;
                { let v = (self.m.r32(esp.wrapping_add(0x4C)).wrapping_add(edx)); self.m.w32(esp.wrapping_add(0x4C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x4C)); fl_b = addo;
                let addo = esi;
                { let v = (self.m.r32(esp.wrapping_add(0x50)).wrapping_add(esi)); self.m.w32(esp.wrapping_add(0x50), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x50)); fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x44));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57DE2E; continue; }
                pc = 0x57DE90;
                continue;
            }
            0x57DE90 => {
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
                let addo = 0x38;
                esp = esp.wrapping_add(0x38);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57DE9C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x38;
                esp = esp.wrapping_add(0x38);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57deb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57deb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57DEB0, 0);
        let mut pc = 0x57DEB0u32;
        loop {
            match pc {
            0x57DEB0 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(ecx.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x18));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x18)));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x14));
                edx = edx.wrapping_sub(self.m.r32(ecx.wrapping_add(0x14)));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DEE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x57DEE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DEB0, 0x57DEE1);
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

    /// WA 0x57def0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57def0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57DEF0, 0);
        let mut pc = 0x57DEF0u32;
        loop {
            match pc {
            0x57DEF0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57DF4C; continue; }
                pc = 0x57DF00;
                continue;
            }
            0x57DF00 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x57DF01;
                continue;
            }
            0x57DF01 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57DF43; continue; }
                pc = 0x57DF08;
                continue;
            }
            0x57DF08 => {
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DF14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57DF14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DEF0, 0x57DF14);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57DF3B; continue; }
                pc = 0x57DF18;
                continue;
            }
            0x57DF18 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ebp);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx;
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x18));
                edx = edx.wrapping_sub(self.m.r32(esi.wrapping_add(0x18)));
                ecx = edi;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x14));
                ecx = ecx.wrapping_sub(self.m.r32(esi.wrapping_add(0x14)));
                let addo = self.m.r32(esp.wrapping_add(0x20));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = edx; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = ecx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DF3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57DF3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DEF0, 0x57DF3B);
                pc = 0x57DF3B;
                continue;
            }
            0x57DF3B => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0xC));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57DF08; continue; }
                pc = 0x57DF43;
                continue;
            }
            0x57DF43 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x10));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57DF01; continue; }
                pc = 0x57DF4B;
                continue;
            }
            0x57DF4B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x57DF4C;
                continue;
            }
            0x57DF4C => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57DF69; continue; }
                pc = 0x57DF54;
                continue;
            }
            0x57DF54 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DF69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57DF69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DEF0, 0x57DF69);
                pc = 0x57DF69;
                continue;
            }
            0x57DF69 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x57df70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57df70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57DF70, 0);
        let mut pc = 0x57DF70u32;
        loop {
            match pc {
            0x57DF70 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                ebx = ebx.wrapping_sub(self.m.r32(ebp.wrapping_add(0xC)));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_add(8));
                esi = esi.wrapping_sub(self.m.r32(ebp.wrapping_add(8)));
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x57DFBE; continue; }
                pc = 0x57DF8C;
                continue;
            }
            0x57DF8C => {
                edi = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(edi.wrapping_add(0x14));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x14));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x14)));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                esi = self.m.r32(edi.wrapping_add(0x18));
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0x18));
                esi = esi.wrapping_sub(self.m.r32(ecx.wrapping_add(0x18)));
                edx = eax;
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                eax = eax & 0xFFFFFFE0;
                fl_a = eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DFB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57dd60(&mut r) { self.gen_bt.push(0x57DFB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DF70, 0x57DFB5);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57DFBE => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ecx.wrapping_add(0x14));
                edi = self.m.r32(ecx.wrapping_add(0x18));
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x14));
                edx = edx.wrapping_sub(self.m.r32(eax.wrapping_add(0x14)));
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(0x18));
                edi = edi.wrapping_sub(self.m.r32(eax.wrapping_add(0x18)));
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x57DFF6; continue; }
                pc = 0x57DFD7;
                continue;
            }
            0x57DFD7 => {
                esi = edx;
                edx = edx & 0xFFFFFFE0;
                fl_a = edx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esi & 0x1F;
                fl_a = esi; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x1C));
                eax = self.m.r32(ecx.wrapping_add(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57DFED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57dd60(&mut r) { self.gen_bt.push(0x57DFED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DF70, 0x57DFED);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57DFF6 => {
                ebx = self.m.r32(eax.wrapping_add(0x1C));
                esi = self.m.r32(eax.wrapping_add(0x10));
                eax = self.m.r32(eax.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(0x1C));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57E016);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x57E016); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57DF70, 0x57E016);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
