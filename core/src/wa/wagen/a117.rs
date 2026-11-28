//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x45c740 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_45c740(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x45C740, 0);
        let mut pc = 0x45C740u32;
        loop {
            match pc {
            0x45C740 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60C591; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x20));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x45C76D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c73d1(&mut r) { self.gen_bt.push(0x45C76D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x45C740, 0x45C76D);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x45C782; continue; }
                pc = 0x45C778;
                continue;
            }
            0x45C778 => {
                { let v = 0x80004005; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x45C782);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x45C782); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x45C740, 0x45C782);
                pc = 0x45C782;
                continue;
            }
            0x45C782 => {
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x45C78B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x45C78B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x45C740, 0x45C78B);
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                ecx = (ecx & !0xFF) | (((self.m.r8(0x697702) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (1));
                if fl_a != 0 { pc = 0x45C7D1; continue; }
                pc = 0x45C7A6;
                continue;
            }
            0x45C7A6 => {
                edx = (((self.m.r8(0x6B2DD6) as u32) as u8 as i8 as i32) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6508B4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x45C7B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_409c30(&mut r) { self.gen_bt.push(0x45C7B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x45C740, 0x45C7B9);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp.wrapping_add(8));
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x45C7D1 => {
                { let v = 0x6508C0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0xC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x45C7DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4019f0(&mut r) { self.gen_bt.push(0x45C7DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x45C740, 0x45C7DF);
                eax = esp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x1C), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x45C7F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401d20(&mut r) { self.gen_bt.push(0x45C7F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x45C740, 0x45C7F3);
                self.m.w8(esp.wrapping_add(0x18), ((ebx & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(8));
                let addo = 0xFFFFFFF0;
                eax = eax.wrapping_add(0xFFFFFFF0);
                fl_a = eax; fl_b = addo;
                ecx = eax.wrapping_add(0xC);
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                { let t = self.m.r32(ecx); let n = t.wrapping_add(edx);
                self.m.w32(ecx, (n));
                edx = t;
                fl_a = n; fl_b = 0; }
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x45C817; continue; }
                pc = 0x45C80D;
                continue;
            }
            0x45C80D => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x45C817);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x45C817); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x45C740, 0x45C817);
                pc = 0x45C817;
                continue;
            }
            0x45C817 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = esi;
                esi = self.m.r32(esp);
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

}
