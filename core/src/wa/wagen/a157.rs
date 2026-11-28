//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x55c300 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55c300(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55C300, 0);
        let mut pc = 0x55C300u32;
        loop {
            match pc {
            0x55C300 => {
                fl_a = esp; fl_b = 0x43C;
                esp = esp.wrapping_sub(0x43C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x448));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x448));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = esi;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55C32A; continue; }
                pc = 0x55C31E;
                continue;
            }
            0x55C31E => {
                fl_a = self.m.r32(ebp.wrapping_add(0x12C)); fl_b = esi;
                if fl_a == fl_b { pc = 0x55C575; continue; }
                pc = 0x55C32A;
                continue;
            }
            0x55C32A => {
                edi = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xEF38)); fl_b = esi;
                if fl_a == fl_b { pc = 0x55C4C0; continue; }
                pc = 0x55C33C;
                continue;
            }
            0x55C33C => {
                fl_a = self.m.r32(ebp.wrapping_add(0x108)); fl_b = esi;
                if fl_a != fl_b { pc = 0x55C4C0; continue; }
                pc = 0x55C348;
                continue;
            }
            0x55C348 => {
                { let v = (self.m.r32(ebp.wrapping_add(0x2D4)) as i32 as f64); self.fpu.push(v); }
                { let v = ({ let a = 0x6797A0; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 1); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x18); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = (self.m.r32(ebp.wrapping_add(0x2D8)) as i32 as f64) / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x10); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C36B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x55C36B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C36B);
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C383);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C383); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C383);
                eax = self.m.r32(ebp.wrapping_add(0x12C));
                edi = self.m.r32(ebp.wrapping_add(0x2C));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C394);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f190(&mut r) { self.gen_bt.push(0x55C394); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C394);
                { let v = ({ let a = esp.wrapping_add(0x18); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                ecx = esp.wrapping_add(0x38);
                { let v = 0x669F14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C3AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x55C3AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C3AD);
                { let v = ({ let a = esp.wrapping_add(0x20); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                edx = esp.wrapping_add(0x28);
                { let v = 0x669F14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C3C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x55C3C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C3C6);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                if fl_a != fl_b { pc = 0x55C3D5; continue; }
                pc = 0x55C3CE;
                continue;
            }
            0x55C3CE => {
                eax = 0x727;
                pc = 0x55C3E2;
                continue;
            }
            0x55C3D5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = 2;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 0x728;
                eax = eax.wrapping_add(0x728);
                fl_a = eax; fl_b = addo;
                pc = 0x55C3E2;
                continue;
            }
            0x55C3E2 => {
                esi = 5;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x34);
                ebx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C3F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x55C3F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C3F3);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xEF38));
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (edx));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x72A;
                if fl_a != fl_b { pc = 0x55C442; continue; }
                pc = 0x55C41F;
                continue;
            }
            0x55C41F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C424);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x55C424); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C424);
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x669F1C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C43D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C43D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C43D);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x55C4B7;
                continue;
            }
            0x55C442 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C447);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x55C447); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C447);
                edx = self.m.r32(esp.wrapping_add(0x24));
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x669F1C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C466);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x55C466); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C466);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55C482; continue; }
                pc = 0x55C472;
                continue;
            }
            0x55C472 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C478);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C478); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C478);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C47D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x55C47D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C47D);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x55C482;
                continue;
            }
            0x55C482 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x55C4A4; continue; }
                pc = 0x55C490;
                continue;
            }
            0x55C490 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55C490; continue; }
                pc = 0x55C4A4;
                continue;
            }
            0x55C4A4 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C4B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C4B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C4B4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x55C4B7;
                continue;
            }
            0x55C4B7 => {
                ebx = self.m.r32(esp.wrapping_add(0x454));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55C4C0;
                continue;
            }
            0x55C4C0 => {
                fl_a = ebx; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55C575; continue; }
                pc = 0x55C4C8;
                continue;
            }
            0x55C4C8 => {
                ecx = self.m.r32(ebp.wrapping_add(0x12C));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(8));
                eax = esp.wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x37; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x4C), (ecx));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C4E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C4E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C4E9);
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(8));
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x39; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C500);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C500); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C500);
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(8));
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C517);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C517); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C517);
                edx = 0xE;
                ecx = ebp;
                self.m.w32(ebp.wrapping_add(0x170), (esi));
                self.m.w32(ebp.wrapping_add(0x174), (esi));
                self.m.w32(ebp.wrapping_add(0x178), (esi));
                self.m.w32(ebp.wrapping_add(0x12C), (esi));
                self.m.w32(ebp.wrapping_add(0x130), (esi));
                self.m.w32(ebp.wrapping_add(0x150), (esi));
                self.m.w32(ebp.wrapping_add(0x1E0), (esi));
                self.m.w32(ebp.wrapping_add(0x194), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C553);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d80(&mut r) { self.gen_bt.push(0x55C553); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C300, 0x55C553);
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD945)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55C56C; continue; }
                pc = 0x55C562;
                continue;
            }
            0x55C562 => {
                self.m.w32(eax.wrapping_add(0x4624), (4));
                pc = 0x55C56C;
                continue;
            }
            0x55C56C => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x5FC), (esi));
                pc = 0x55C575;
                continue;
            }
            0x55C575 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x43C;
                esp = esp.wrapping_add(0x43C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55c590 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55c590(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55C590, 0);
        let mut pc = 0x55C590u32;
        loop {
            match pc {
            0x55C590 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0xEF38)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x55C913; continue; }
                pc = 0x55C5AF;
                continue;
            }
            0x55C5AF => {
                eax = (self.m.r8(eax.wrapping_add(0x44C)) as u32);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55C913; continue; }
                pc = 0x55C5C1;
                continue;
            }
            0x55C5C1 => {
                ecx = edi.wrapping_add(0x72A8);
                pc = 0x55C5C7;
                continue;
            }
            0x55C5C7 => {
                fl_a = self.m.r32(ecx); fl_b = ebx;
                if fl_a == fl_b { pc = 0x55C5CE; continue; }
                pc = 0x55C5CB;
                continue;
            }
            0x55C5CB => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                pc = 0x55C5CE;
                continue;
            }
            0x55C5CE => {
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55C5C7; continue; }
                pc = 0x55C5D6;
                continue;
            }
            0x55C5D6 => {
                fl_a = edx; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if fl_a == fl_b { pc = 0x55C913; continue; }
                pc = 0x55C5E2;
                continue;
            }
            0x55C5E2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C5E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x55C5E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C5E7);
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C5FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C5FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C5FF);
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                esi = self.m.r32(ecx.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = 0x72B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C618);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x55C618); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C618);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x55C624; continue; }
                pc = 0x55C620;
                continue;
            }
            0x55C620 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55C679;
                continue;
            }
            0x55C624 => {
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C634);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x55C634); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C634);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x55C650; continue; }
                pc = 0x55C640;
                continue;
            }
            0x55C640 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C646);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C646); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C646);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C64B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x55C64B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C64B);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x55C650;
                continue;
            }
            0x55C650 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x55C673; continue; }
                pc = 0x55C65D;
                continue;
            }
            0x55C65D => {
                pc = 0x55C660;
                continue;
            }
            0x55C660 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x55C660; continue; }
                pc = 0x55C673;
                continue;
            }
            0x55C673 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55C679;
                continue;
            }
            0x55C679 => {
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C67F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C67F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C67F);
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C697);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C697); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C697);
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ecx.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = ((1) & 0xFF);
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (1));
                if fl_a < fl_b { pc = 0x55C8C8; continue; }
                pc = 0x55C6B9;
                continue;
            }
            0x55C6B9 => {
                ebx = 0x72A8;
                pc = 0x55C6C0;
                continue;
            }
            0x55C6C0 => {
                fl_a = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(1))); fl_b = 0;
                if fl_a == fl_b { pc = 0x55C8A3; continue; }
                pc = 0x55C6CA;
                continue;
            }
            0x55C6CA => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(1)));
                eax = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xEF38));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x669F28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C6E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C6E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C6E6);
                edi = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(ebx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x18));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55C7D3; continue; }
                pc = 0x55C6F8;
                continue;
            }
            0x55C6F8 => {
                edx = self.m.r32(0x7A0EE0);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 1;
                eax = (eax & !0xFF) | ((((fl_a as i32) > (fl_b as i32)) as u32) & 0xFF);
                let addo = 0x72D;
                eax = eax.wrapping_add(0x72D);
                fl_a = eax; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x55C722; continue; }
                pc = 0x55C70F;
                continue;
            }
            0x55C70F => {
                esi = self.m.r32(edx.wrapping_add(8));
                fl_a = self.m.r32(esi.wrapping_add(eax.wrapping_mul(4))); fl_b = 0;
                esi = esi.wrapping_add(eax.wrapping_mul(4));
                if fl_a == fl_b { pc = 0x55C722; continue; }
                pc = 0x55C71B;
                continue;
            }
            0x55C71B => {
                eax = self.m.r32(edx.wrapping_add(4));
                let addo = self.m.r32(esi);
                eax = eax.wrapping_add(self.m.r32(esi));
                fl_a = eax; fl_b = addo;
                pc = 0x55C746;
                continue;
            }
            0x55C722 => {
                esi = self.m.r32(0x7A0EDC);
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x55C73F; continue; }
                pc = 0x55C72C;
                continue;
            }
            0x55C72C => {
                edx = self.m.r32(esi.wrapping_add(8));
                fl_a = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4))); fl_b = 0;
                edx = edx.wrapping_add(eax.wrapping_mul(4));
                if fl_a == fl_b { pc = 0x55C73F; continue; }
                pc = 0x55C738;
                continue;
            }
            0x55C738 => {
                eax = self.m.r32(esi.wrapping_add(4));
                let addo = self.m.r32(edx);
                eax = eax.wrapping_add(self.m.r32(edx));
                fl_a = eax; fl_b = addo;
                pc = 0x55C746;
                continue;
            }
            0x55C73F => {
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x697708));
                pc = 0x55C746;
                continue;
            }
            0x55C746 => {
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                edx = self.m.r32(edi.wrapping_add(0x24));
                esi = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x669F2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x55C76B; continue; }
                pc = 0x55C75F;
                continue;
            }
            0x55C75F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C766);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C766); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C766);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x55C7D3;
                continue;
            }
            0x55C76B => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C77C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x55C77C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C77C);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55C798; continue; }
                pc = 0x55C788;
                continue;
            }
            0x55C788 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C78E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C78E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C78E);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C793);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x55C793); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C793);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x55C798;
                continue;
            }
            0x55C798 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x55C7C4; continue; }
                pc = 0x55C7A6;
                continue;
            }
            0x55C7A6 => {
                pc = 0x55C7B0;
                continue;
            }
            0x55C7B0 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55C7B0; continue; }
                pc = 0x55C7C4;
                continue;
            }
            0x55C7C4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C7D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C7D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C7D0);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x55C7D3;
                continue;
            }
            0x55C7D3 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                esi = self.m.r32(ecx.wrapping_add(0xEF38));
                { let v = 0x72C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C7E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x55C7E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C7E9);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55C7F6; continue; }
                pc = 0x55C7F2;
                continue;
            }
            0x55C7F2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55C84A;
                continue;
            }
            0x55C7F6 => {
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C806);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x55C806); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C806);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55C822; continue; }
                pc = 0x55C812;
                continue;
            }
            0x55C812 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C818);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C818); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C818);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C81D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x55C81D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C81D);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x55C822;
                continue;
            }
            0x55C822 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x55C844; continue; }
                pc = 0x55C830;
                continue;
            }
            0x55C830 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55C830; continue; }
                pc = 0x55C844;
                continue;
            }
            0x55C844 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55C84A;
                continue;
            }
            0x55C84A => {
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C850);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C850); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C850);
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C868);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C868); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C868);
                eax = self.m.r32(esp.wrapping_add(0x24));
                edi = self.m.r32(ebp.wrapping_add(0x2C));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C877);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f190(&mut r) { self.gen_bt.push(0x55C877); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C877);
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a == fl_b { pc = 0x55C8A3; continue; }
                pc = 0x55C888;
                continue;
            }
            0x55C888 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xEF38));
                { let v = 0x650DF8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C8A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C8A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C8A0);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x55C8A3;
                continue;
            }
            0x55C8A3 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = (self.m.r8(edx.wrapping_add(0x44C)) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55C6C0; continue; }
                pc = 0x55C8C6;
                continue;
            }
            0x55C8C6 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55C8C8;
                continue;
            }
            0x55C8C8 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xEF38));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C8DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C8DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55C590, 0x55C8DD);
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                let addo = 0x4628;
                ecx = ecx.wrapping_add(0x4628);
                fl_a = ecx; fl_b = addo;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x1EB0)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55C913; continue; }
                pc = 0x55C8F3;
                continue;
            }
            0x55C8F3 => {
                eax = ecx.wrapping_add(0x2C98);
                pc = 0x55C900;
                continue;
            }
            0x55C900 => {
                self.m.w32(eax.wrapping_sub(0x18), (ebx));
                self.m.w32(eax, (ebx));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x1EB0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55C900; continue; }
                pc = 0x55C913;
                continue;
            }
            0x55C913 => {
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

    /// WA 0x55c920 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55c920(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55C920, 0);
        let mut pc = 0x55C920u32;
        loop {
            match pc {
            0x55C920 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                edx = (self.m.r8(eax.wrapping_add(0xD0BC)) as u32);
                ebx = (self.m.r8(eax.wrapping_add(0x44C)) as u32);
                eax = (((self.m.r8(eax.wrapping_add(0xD772)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(ebp.wrapping_add(0xEC), (eax));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x16;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55C9DA; continue; }
                pc = 0x55C95C;
                continue;
            }
            0x55C95C => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55CA11; continue; }
                pc = 0x55C966;
                continue;
            }
            0x55C966 => {
                eax = ebp.wrapping_add(0xF0);
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x55C974;
                continue;
            }
            0x55C974 => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                esi = (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0xD0BE)) as u32) as u8 as i8 as i32) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55C9B1; continue; }
                pc = 0x55C98C;
                continue;
            }
            0x55C98C => {
                let addo = 0x453;
                ecx = ecx.wrapping_add(0x453);
                fl_a = ecx; fl_b = addo;
                pc = 0x55C992;
                continue;
            }
            0x55C992 => {
                edx = (((self.m.r8(ecx) as u32) as u8 as i8 as i32) as u32);
                fl_a = edx; fl_b = edi;
                if fl_a != fl_b { pc = 0x55C9A0; continue; }
                pc = 0x55C999;
                continue;
            }
            0x55C999 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x55C9AD; continue; }
                pc = 0x55C99D;
                continue;
            }
            0x55C99D => {
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                pc = 0x55C9A0;
                continue;
            }
            0x55C9A0 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0xBB8;
                ecx = ecx.wrapping_add(0xBB8);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55C992; continue; }
                pc = 0x55C9AD;
                continue;
            }
            0x55C9AD => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x55C9B1;
                continue;
            }
            0x55C9B1 => {
                let addo = 0x11E;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_add(0x11E)); self.m.w32(esp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = addo;
                ecx = eax.wrapping_add(1);
                eax = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(eax, (ecx));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = edi; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55C974; continue; }
                pc = 0x55C9D0;
                continue;
            }
            0x55C9D0 => {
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
            0x55C9DA => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55CA11; continue; }
                pc = 0x55C9DE;
                continue;
            }
            0x55C9DE => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = ebp.wrapping_add(0xF0);
                pc = 0x55C9F0;
                continue;
            }
            0x55C9F0 => {
                esi = self.m.r32(ebp.wrapping_add(0x2C));
                esi = self.m.r32(esi.wrapping_add(0x24));
                esi = (((self.m.r8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0xD0BE)) as u32) as u8 as i8 as i32) as u32);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                self.m.w32(eax, (esi));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                let addo = 0x11E;
                ecx = ecx.wrapping_add(0x11E);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55C9F0; continue; }
                pc = 0x55CA11;
                continue;
            }
            0x55CA11 => {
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

    /// WA 0x55ca20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55ca20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55CA20, 0);
        let mut pc = 0x55CA20u32;
        loop {
            match pc {
            0x55CA20 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ebx.wrapping_add(0xEC);
                edi = ebx.wrapping_add(0x2E0);
                ecx = 8;
                esi = ebp;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                esi = self.m.r32(eax.wrapping_add(0x7234));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55CA50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55cab0(&mut r) { self.gen_bt.push(0x55CA50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55CA20, 0x55CA50);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x7234), (esi));
                esi = self.m.r32(esp.wrapping_add(0x14));
                edi = ebp;
                ecx = 8;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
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

    /// WA 0x55ca70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55ca70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55CA70, 0);
        let mut pc = 0x55CA70u32;
        loop {
            match pc {
            0x55CA70 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax.wrapping_add(0xEC);
                ebp = eax.wrapping_add(0x10C);
                ecx = 8;
                esi = ebx;
                edi = ebp;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55CA91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55cab0(&mut r) { self.gen_bt.push(0x55CA91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55CA70, 0x55CA91);
                esi = ebp;
                edi = ebx;
                ecx = 8;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55cab0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55cab0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55CAB0, 0);
        let mut pc = 0x55CAB0u32;
        loop {
            match pc {
            0x55CAB0 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55CAC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5228d0(&mut r) { self.gen_bt.push(0x55CAC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55CAB0, 0x55CAC8);
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if fl_a != fl_b { pc = 0x55CAEF; continue; }
                pc = 0x55CAD2;
                continue;
            }
            0x55CAD2 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x108)); fl_b = edi;
                if fl_a == fl_b { pc = 0x55CAEF; continue; }
                pc = 0x55CADA;
                continue;
            }
            0x55CADA => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55CAE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55c920(&mut r) { self.gen_bt.push(0x55CAE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55CAB0, 0x55CAE0);
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                self.m.w32(ebp.wrapping_add(0x108), (edi));
                self.m.w32(eax.wrapping_add(0x7234), (edi));
                pc = 0x55CAEF;
                continue;
            }
            0x55CAEF => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x10), (edi));
                let addo = 0x24;
                eax = eax.wrapping_add(0x24);
                fl_a = eax; fl_b = addo;
                pc = 0x55CB00;
                continue;
            }
            0x55CB00 => {
                ecx = self.m.r32(eax);
                esi = self.m.r32(ebp.wrapping_add(0xEC));
                ecx = (self.m.r8(ecx.wrapping_add(0xD0BC)) as u32);
                eax = esi.wrapping_add(1);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x55CB13)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esp.wrapping_add(0x14), (esi));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                self.m.w32(ebp.wrapping_add(0xEC), (edx));
                pc = 0x55CB34;
                continue;
            }
            0x55CB30 => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x55CB34;
                continue;
            }
            0x55CB34 => {
                edi = self.m.r32(ebp.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0xF0));
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(ebp.wrapping_add(0xE8)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x55CB3E)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esp.wrapping_add(0x20), (edi));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(ebp.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0xF0), (edx));
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                edx = edi;
                edx = edx.wrapping_mul(0xBB8);
                eax = ecx.wrapping_add(0x24);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(eax);
                ebx = edx.wrapping_add(eax.wrapping_mul(1));
                edx = (((self.m.r8(ebx.wrapping_sub(0x765)) as u32) as u8 as i8 as i32) as u32);
                fl_a = edx; fl_b = esi;
                if fl_a != fl_b { pc = 0x55CBF6; continue; }
                pc = 0x55CB78;
                continue;
            }
            0x55CB78 => {
                eax = edi;
                eax = eax.wrapping_mul(0x51C);
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = esi;
                if fl_a != fl_b { pc = 0x55CBF6; continue; }
                pc = 0x55CB8B;
                continue;
            }
            0x55CB8B => {
                edi = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4624));
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55CBF6; continue; }
                pc = 0x55CB96;
                continue;
            }
            0x55CB96 => {
                edx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4188);
                pc = 0x55CBA0;
                continue;
            }
            0x55CBA0 => {
                let addo = self.m.r32(edx);
                esi = esi.wrapping_add(self.m.r32(edx));
                fl_a = esi; fl_b = addo;
                let addo = 0x9C;
                edx = edx.wrapping_add(0x9C);
                fl_a = edx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55CBA0; continue; }
                pc = 0x55CBAD;
                continue;
            }
            0x55CBAD => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55CBF6; continue; }
                pc = 0x55CBB1;
                continue;
            }
            0x55CBB1 => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = edi;
                if fl_a == fl_b { pc = 0x55CBE7; continue; }
                pc = 0x55CBB7;
                continue;
            }
            0x55CBB7 => {
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = edi;
                if fl_a != fl_b { pc = 0x55CBF6; continue; }
                pc = 0x55CBC0;
                continue;
            }
            0x55CBC0 => {
                esi = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4624));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55CBF6; continue; }
                pc = 0x55CBCD;
                continue;
            }
            0x55CBCD => {
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x412C);
                pc = 0x55CBD4;
                continue;
            }
            0x55CBD4 => {
                fl_a = self.m.r32(eax); fl_b = 0x64;
                if fl_a == fl_b { pc = 0x55CC25; continue; }
                pc = 0x55CBD9;
                continue;
            }
            0x55CBD9 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55CBD4; continue; }
                pc = 0x55CBE5;
                continue;
            }
            0x55CBE5 => {
                pc = 0x55CBF6;
                continue;
            }
            0x55CBE7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ebx.wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55CC25; continue; }
                pc = 0x55CBF6;
                continue;
            }
            0x55CBF6 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 6;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55CB30; continue; }
                pc = 0x55CC0A;
                continue;
            }
            0x55CC0A => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 6;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55CC33; continue; }
                pc = 0x55CC1A;
                continue;
            }
            0x55CC1A => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55CB00;
                continue;
            }
            0x55CC25 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55CC33 => {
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

    /// WA 0x55cc40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55cc40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55CC40, 0);
        let mut pc = 0x55CC40u32;
        loop {
            match pc {
            0x55CC40 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x4624)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55CC52; continue; }
                pc = 0x55CC4C;
                continue;
            }
            0x55CC4C => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55CC52 => {
                ecx = eax;
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD941)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55CC72; continue; }
                pc = 0x55CC60;
                continue;
            }
            0x55CC60 => {
                fl_a = self.m.r32(esi.wrapping_add(0x184)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55CC72; continue; }
                pc = 0x55CC69;
                continue;
            }
            0x55CC69 => {
                fl_a = self.m.r32(esi.wrapping_add(0x12C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55CC4C; continue; }
                pc = 0x55CC72;
                continue;
            }
            0x55CC72 => {
                eax = self.m.r32(ecx.wrapping_add(0xD9D4));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x55CCB4; continue; }
                pc = 0x55CC7D;
                continue;
            }
            0x55CC7D => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x55CC99; continue; }
                pc = 0x55CC82;
                continue;
            }
            0x55CC82 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55CC4C; continue; }
                pc = 0x55CC87;
                continue;
            }
            0x55CC87 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55CC8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55ccf0(&mut r) { self.gen_bt.push(0x55CC8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55CC40, 0x55CC8E);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 1;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                eax = edx;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55CC99 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55CCA0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55ccf0(&mut r) { self.gen_bt.push(0x55CCA0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55CC40, 0x55CCA0);
                fl_a = eax; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55CC4C; continue; }
                pc = 0x55CCA5;
                continue;
            }
            0x55CCA5 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55CCAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55cdc0(&mut r) { self.gen_bt.push(0x55CCAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55CC40, 0x55CCAC);
                fl_a = eax; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55CC4C; continue; }
                pc = 0x55CCB1;
                continue;
            }
            0x55CCB1 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55CCB4 => {
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x34;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55CCD8; continue; }
                pc = 0x55CCBD;
                continue;
            }
            0x55CCBD => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD0BC)) as u32)) & 0xFF); fl_b = ((1) & 0xFF);
                if fl_a != fl_b { pc = 0x55CCD8; continue; }
                pc = 0x55CCC6;
                continue;
            }
            0x55CCC6 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55CCCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55ce90(&mut r) { self.gen_bt.push(0x55CCCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55CC40, 0x55CCCD);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 1;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                eax = ecx;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55CCD8 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55CCDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55ce90(&mut r) { self.gen_bt.push(0x55CCDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55CC40, 0x55CCDF);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 2;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                eax = edx;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55ccf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55ccf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55CCF0, 0);
        let mut pc = 0x55CCF0u32;
        loop {
            match pc {
            0x55CCF0 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(eax.wrapping_add(0x2C));
                eax = self.m.r32(ebp.wrapping_add(0x64D8));
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55CDA4; continue; }
                pc = 0x55CD20;
                continue;
            }
            0x55CD20 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = 0x51C;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x55CD30;
                continue;
            }
            0x55CD30 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x55CD8F; continue; }
                pc = 0x55CD3B;
                continue;
            }
            0x55CD3B => {
                edx = self.m.r32(esi.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4624));
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55CD8F; continue; }
                pc = 0x55CD46;
                continue;
            }
            0x55CD46 => {
                eax = esi.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4188);
                pc = 0x55CD50;
                continue;
            }
            0x55CD50 => {
                let addo = self.m.r32(eax);
                ecx = ecx.wrapping_add(self.m.r32(eax));
                fl_a = ecx; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55CD50; continue; }
                pc = 0x55CD5C;
                continue;
            }
            0x55CD5C => {
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55CD8F; continue; }
                pc = 0x55CD60;
                continue;
            }
            0x55CD60 => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                fl_a = (((self.m.r8(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x452)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x55CD75; continue; }
                pc = 0x55CD6C;
                continue;
            }
            0x55CD6C => {
                fl_a = self.m.r32(eax.wrapping_add(0xD9D4)); fl_b = 1;
                if fl_a == fl_b { pc = 0x55CD8F; continue; }
                pc = 0x55CD75;
                continue;
            }
            0x55CD75 => {
                fl_a = (((self.m.r8(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x450)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x55CD8F; continue; }
                pc = 0x55CD7E;
                continue;
            }
            0x55CD7E => {
                eax = (((self.m.r8(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x453)) as u32) as u8 as i8 as i32) as u32);
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x14)).wrapping_add(1)); self.m.w32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x14)); fl_b = addo;
                eax = esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x14);
                pc = 0x55CD8F;
                continue;
            }
            0x55CD8F => {
                let addo = 0x51C;
                esi = esi.wrapping_add(0x51C);
                fl_a = esi; fl_b = addo;
                let addo = 0xBB8;
                edi = edi.wrapping_add(0xBB8);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                if fl_a != fl_b { pc = 0x55CD30; continue; }
                pc = 0x55CDA2;
                continue;
            }
            0x55CDA2 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x55CDA4;
                continue;
            }
            0x55CDA4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55CDA8;
                continue;
            }
            0x55CDA8 => {
                fl_a = self.m.r32(esp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xC)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x55CDB1; continue; }
                pc = 0x55CDAE;
                continue;
            }
            0x55CDAE => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x55CDB1;
                continue;
            }
            0x55CDB1 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 6;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55CDA8; continue; }
                pc = 0x55CDB9;
                continue;
            }
            0x55CDB9 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55cdc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55cdc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55CDC0, 0);
        let mut pc = 0x55CDC0u32;
        loop {
            match pc {
            0x55CDC0 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x64D8));
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55CE6C; continue; }
                pc = 0x55CDF0;
                continue;
            }
            0x55CDF0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                esi = 0x51C;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x55CE00;
                continue;
            }
            0x55CE00 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x55CE57; continue; }
                pc = 0x55CE0B;
                continue;
            }
            0x55CE0B => {
                edx = self.m.r32(esi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4624));
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55CE57; continue; }
                pc = 0x55CE16;
                continue;
            }
            0x55CE16 => {
                eax = esi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4188);
                pc = 0x55CE20;
                continue;
            }
            0x55CE20 => {
                let addo = self.m.r32(eax);
                ecx = ecx.wrapping_add(self.m.r32(eax));
                fl_a = ecx; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55CE20; continue; }
                pc = 0x55CE2C;
                continue;
            }
            0x55CE2C => {
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55CE57; continue; }
                pc = 0x55CE30;
                continue;
            }
            0x55CE30 => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x452)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                eax = ecx.wrapping_add(ebp.wrapping_mul(1));
                if fl_a != fl_b { pc = 0x55CE57; continue; }
                pc = 0x55CE3F;
                continue;
            }
            0x55CE3F => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x450)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if (fl_a as u8 as i8) >= (fl_b as u8 as i8) { pc = 0x55CE57; continue; }
                pc = 0x55CE47;
                continue;
            }
            0x55CE47 => {
                eax = (((self.m.r8(eax.wrapping_add(0x453)) as u32) as u8 as i8 as i32) as u32);
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x14)).wrapping_add(1)); self.m.w32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x14)); fl_b = addo;
                eax = esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x14);
                pc = 0x55CE57;
                continue;
            }
            0x55CE57 => {
                let addo = 0x51C;
                esi = esi.wrapping_add(0x51C);
                fl_a = esi; fl_b = addo;
                let addo = 0xBB8;
                ebp = ebp.wrapping_add(0xBB8);
                fl_a = ebp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                if fl_a != fl_b { pc = 0x55CE00; continue; }
                pc = 0x55CE6A;
                continue;
            }
            0x55CE6A => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x55CE6C;
                continue;
            }
            0x55CE6C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55CE70;
                continue;
            }
            0x55CE70 => {
                fl_a = self.m.r32(esp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xC)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x55CE79; continue; }
                pc = 0x55CE76;
                continue;
            }
            0x55CE76 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x55CE79;
                continue;
            }
            0x55CE79 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 6;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55CE70; continue; }
                pc = 0x55CE81;
                continue;
            }
            0x55CE81 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55ce90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55ce90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55CE90, 0);
        let mut pc = 0x55CE90u32;
        loop {
            match pc {
            0x55CE90 => {
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x64D8));
                fl_a = eax; fl_b = edx;
                self.m.w32(esp.wrapping_add(4), (edx));
                self.m.w32(esp.wrapping_add(8), (edx));
                self.m.w32(esp.wrapping_add(0xC), (edx));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55CF2A; continue; }
                pc = 0x55CEBB;
                continue;
            }
            0x55CEBB => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0x51C;
                ebp = eax;
                pc = 0x55CED0;
                continue;
            }
            0x55CED0 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = edx;
                if fl_a != fl_b { pc = 0x55CF16; continue; }
                pc = 0x55CEDB;
                continue;
            }
            0x55CEDB => {
                edx = self.m.r32(esi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4624));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55CF14; continue; }
                pc = 0x55CEE6;
                continue;
            }
            0x55CEE6 => {
                eax = esi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4188);
                pc = 0x55CEF0;
                continue;
            }
            0x55CEF0 => {
                let addo = self.m.r32(eax);
                ecx = ecx.wrapping_add(self.m.r32(eax));
                fl_a = ecx; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55CEF0; continue; }
                pc = 0x55CEFC;
                continue;
            }
            0x55CEFC => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55CF14; continue; }
                pc = 0x55CF00;
                continue;
            }
            0x55CF00 => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                eax = (((self.m.r8(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x453)) as u32) as u8 as i8 as i32) as u32);
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x10)).wrapping_add(1)); self.m.w32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x10)); fl_b = addo;
                eax = esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x10);
                pc = 0x55CF14;
                continue;
            }
            0x55CF14 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55CF16;
                continue;
            }
            0x55CF16 => {
                let addo = 0x51C;
                esi = esi.wrapping_add(0x51C);
                fl_a = esi; fl_b = addo;
                let addo = 0xBB8;
                ebx = ebx.wrapping_add(0xBB8);
                fl_a = ebx; fl_b = addo;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55CED0; continue; }
                pc = 0x55CF27;
                continue;
            }
            0x55CF27 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x55CF2A;
                continue;
            }
            0x55CF2A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x55CF30;
                continue;
            }
            0x55CF30 => {
                fl_a = self.m.r32(esp.wrapping_add(ecx.wrapping_mul(4))); fl_b = edx;
                if fl_a == fl_b { pc = 0x55CF38; continue; }
                pc = 0x55CF35;
                continue;
            }
            0x55CF35 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x55CF38;
                continue;
            }
            0x55CF38 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 6;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55CF30; continue; }
                pc = 0x55CF40;
                continue;
            }
            0x55CF40 => {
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

    /// WA 0x55cf50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55cf50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55CF50, 0);
        let mut pc = 0x55CF50u32;
        loop {
            match pc {
            0x55CF50 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                ecx = self.m.r32(edx.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0xBB8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(0x64D8));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x765)) as u32) as u8 as i8 as i32) as u32);
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = esi;
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x14), (esi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55D006; continue; }
                pc = 0x55CF87;
                continue;
            }
            0x55CF87 => {
                eax = self.m.r32(edx.wrapping_add(0x2C));
                ebp = self.m.r32(eax.wrapping_add(0x24));
                ecx = ebp.wrapping_add(0x453);
                ebx = eax.wrapping_add(0x46A4);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x55CFA0;
                continue;
            }
            0x55CFA0 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = (((self.m.r8(edx) as u32) as u8 as i8 as i32) as u32);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if fl_a != fl_b { pc = 0x55CFE6; continue; }
                pc = 0x55CFAD;
                continue;
            }
            0x55CFAD => {
                edi = self.m.r32(ebx.wrapping_add(0x49C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55CFE2; continue; }
                pc = 0x55CFB9;
                continue;
            }
            0x55CFB9 => {
                edx = ebx;
                pc = 0x55CFC0;
                continue;
            }
            0x55CFC0 => {
                fl_a = self.m.r32(edx); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x55CFD5; continue; }
                pc = 0x55CFC5;
                continue;
            }
            0x55CFC5 => {
                ecx = esi.wrapping_add(eax.wrapping_mul(1));
                ecx = ecx.wrapping_add(ecx.wrapping_mul(4));
                fl_a = (((self.m.r8(ebp.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0xEC6)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55D010; continue; }
                pc = 0x55CFD5;
                continue;
            }
            0x55CFD5 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x9C;
                edx = edx.wrapping_add(0x9C);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55CFC0; continue; }
                pc = 0x55CFE2;
                continue;
            }
            0x55CFE2 => {
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x55CFE6;
                continue;
            }
            0x55CFE6 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0xBB8;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(0xBB8)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x51C;
                ebx = ebx.wrapping_add(0x51C);
                fl_a = ebx; fl_b = addo;
                let addo = 0x4B;
                esi = esi.wrapping_add(0x4B);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55CFA0; continue; }
                pc = 0x55D006;
                continue;
            }
            0x55D006 => {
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
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55D010 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x55d020 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55d020(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55D020, 0);
        let mut pc = 0x55D020u32;
        loop {
            match pc {
            0x55D020 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(eax.wrapping_add(0x64D8));
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax.wrapping_add(1);
                fl_a = ebp; fl_b = esi;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55D078; continue; }
                pc = 0x55D03C;
                continue;
            }
            0x55D03C => {
                ebx = 0x51C;
                pc = 0x55D041;
                continue;
            }
            0x55D041 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(ebx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55D067; continue; }
                pc = 0x55D04E;
                continue;
            }
            0x55D04E => {
                eax = esi;
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D057);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55cf50(&mut r) { self.gen_bt.push(0x55D057); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D020, 0x55D057);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55D067; continue; }
                pc = 0x55D05B;
                continue;
            }
            0x55D05B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D063);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55bb50(&mut r) { self.gen_bt.push(0x55D063); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D020, 0x55D063);
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                pc = 0x55D067;
                continue;
            }
            0x55D067 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 0x51C;
                ebx = ebx.wrapping_add(0x51C);
                fl_a = ebx; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55D041; continue; }
                pc = 0x55D074;
                continue;
            }
            0x55D074 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x55D078;
                continue;
            }
            0x55D078 => {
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

    /// WA 0x55d080 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55d080(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55D080, 0);
        let mut pc = 0x55D080u32;
        loop {
            match pc {
            0x55D080 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x64D8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax.wrapping_add(1);
                fl_a = ecx; fl_b = esi;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55D0F7; continue; }
                pc = 0x55D0A0;
                continue;
            }
            0x55D0A0 => {
                ebp = 0x51C;
                pc = 0x55D0A5;
                continue;
            }
            0x55D0A5 => {
                ebx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(ebx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55D0E4; continue; }
                pc = 0x55D0B2;
                continue;
            }
            0x55D0B2 => {
                eax = esi;
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D0BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55d1c0(&mut r) { self.gen_bt.push(0x55D0BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D080, 0x55D0BB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55D0D8; continue; }
                pc = 0x55D0BF;
                continue;
            }
            0x55D0BF => {
                ecx = self.m.r32(ebx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD9D4)); fl_b = 1;
                if fl_a != fl_b { pc = 0x55D0E4; continue; }
                pc = 0x55D0CB;
                continue;
            }
            0x55D0CB => {
                eax = esi;
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D0D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55d100(&mut r) { self.gen_bt.push(0x55D0D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D080, 0x55D0D4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55D0E4; continue; }
                pc = 0x55D0D8;
                continue;
            }
            0x55D0D8 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D0E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55bb50(&mut r) { self.gen_bt.push(0x55D0E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D080, 0x55D0E0);
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0xC)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = addo;
                pc = 0x55D0E4;
                continue;
            }
            0x55D0E4 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 0x51C;
                ebp = ebp.wrapping_add(0x51C);
                fl_a = ebp; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55D0A5; continue; }
                pc = 0x55D0F3;
                continue;
            }
            0x55D0F3 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x55D0F7;
                continue;
            }
            0x55D0F7 => {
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

    /// WA 0x55d100 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55d100(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55D100, 0);
        let mut pc = 0x55D100u32;
        loop {
            match pc {
            0x55D100 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                ecx = self.m.r32(edx.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0xBB8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(edx.wrapping_add(0x2C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(0x64D8));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x765)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(8), (0));
                if fl_a != fl_b { pc = 0x55D143; continue; }
                pc = 0x55D13B;
                continue;
            }
            0x55D13B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55D143 => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55D1A9; continue; }
                pc = 0x55D147;
                continue;
            }
            0x55D147 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x51C;
                ebp = ecx.wrapping_add(0x452);
                pc = 0x55D154;
                continue;
            }
            0x55D154 => {
                edx = (((self.m.r8(ebp.wrapping_add(1)) as u32) as u8 as i8 as i32) as u32);
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if fl_a != fl_b { pc = 0x55D196; continue; }
                pc = 0x55D15E;
                continue;
            }
            0x55D15E => {
                fl_a = (((self.m.r8(ebp) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55D196; continue; }
                pc = 0x55D164;
                continue;
            }
            0x55D164 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x55D196; continue; }
                pc = 0x55D16F;
                continue;
            }
            0x55D16F => {
                edx = self.m.r32(esi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x4624));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55D196; continue; }
                pc = 0x55D17A;
                continue;
            }
            0x55D17A => {
                eax = esi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x4188);
                pc = 0x55D181;
                continue;
            }
            0x55D181 => {
                let addo = self.m.r32(eax);
                ecx = ecx.wrapping_add(self.m.r32(eax));
                fl_a = ecx; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55D181; continue; }
                pc = 0x55D18D;
                continue;
            }
            0x55D18D => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55D196; continue; }
                pc = 0x55D191;
                continue;
            }
            0x55D191 => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                pc = 0x55D196;
                continue;
            }
            0x55D196 => {
                let addo = 0x51C;
                esi = esi.wrapping_add(0x51C);
                fl_a = esi; fl_b = addo;
                let addo = 0xBB8;
                ebp = ebp.wrapping_add(0xBB8);
                fl_a = ebp; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55D154; continue; }
                pc = 0x55D1A7;
                continue;
            }
            0x55D1A7 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x55D1A9;
                continue;
            }
            0x55D1A9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = eax;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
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

    /// WA 0x55d1c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55d1c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55D1C0, 0);
        let mut pc = 0x55D1C0u32;
        loop {
            match pc {
            0x55D1C0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                ecx = self.m.r32(edx.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0xBB8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x64D8));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x765)) as u32) as u8 as i8 as i32) as u32);
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (esi));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) <= 0 { pc = 0x55D255; continue; }
                pc = 0x55D1EF;
                continue;
            }
            0x55D1EF => {
                edi = self.m.r32(edx.wrapping_add(0x2C));
                ebx = self.m.r32(edi.wrapping_add(0x24));
                esi = 0x51C;
                let addo = 0x452;
                ebx = ebx.wrapping_add(0x452);
                fl_a = ebx; fl_b = addo;
                pc = 0x55D200;
                continue;
            }
            0x55D200 => {
                ecx = (((self.m.r8(ebx.wrapping_add(1)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if fl_a != fl_b { pc = 0x55D240; continue; }
                pc = 0x55D20A;
                continue;
            }
            0x55D20A => {
                fl_a = (((self.m.r8(ebx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55D240; continue; }
                pc = 0x55D20F;
                continue;
            }
            0x55D20F => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x55D25F; continue; }
                pc = 0x55D21A;
                continue;
            }
            0x55D21A => {
                edx = self.m.r32(esi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4624));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55D25F; continue; }
                pc = 0x55D225;
                continue;
            }
            0x55D225 => {
                eax = esi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4188);
                pc = 0x55D230;
                continue;
            }
            0x55D230 => {
                let addo = self.m.r32(eax);
                ecx = ecx.wrapping_add(self.m.r32(eax));
                fl_a = ecx; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55D230; continue; }
                pc = 0x55D23C;
                continue;
            }
            0x55D23C => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55D25F; continue; }
                pc = 0x55D240;
                continue;
            }
            0x55D240 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 0x51C;
                esi = esi.wrapping_add(0x51C);
                fl_a = esi; fl_b = addo;
                let addo = 0xBB8;
                ebx = ebx.wrapping_add(0xBB8);
                fl_a = ebx; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55D200; continue; }
                pc = 0x55D255;
                continue;
            }
            0x55D255 => {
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
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55D25F => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55d270 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55d270(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55D270, 0);
        let mut pc = 0x55D270u32;
        loop {
            match pc {
            0x55D270 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x64D8));
                fl_a = self.m.r32(ebx); fl_b = edi;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x55D319; continue; }
                pc = 0x55D28F;
                continue;
            }
            0x55D28F => {
                pc = 0x55D290;
                continue;
            }
            0x55D290 => {
                edx = self.m.r32(ebx);
                ebp = self.m.r32(esi.wrapping_add(0x2C));
                ecx = edx;
                ecx = ecx.wrapping_mul(0x51C);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = eax;
                ecx = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4628);
                if fl_a != fl_b { pc = 0x55D30C; continue; }
                pc = 0x55D2AF;
                continue;
            }
            0x55D2AF => {
                edi = self.m.r32(ecx.wrapping_sub(4));
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55D308; continue; }
                pc = 0x55D2B6;
                continue;
            }
            0x55D2B6 => {
                let addo = 0xFFFFFB60;
                ecx = ecx.wrapping_add(0xFFFFFB60);
                fl_a = ecx; fl_b = addo;
                pc = 0x55D2C0;
                continue;
            }
            0x55D2C0 => {
                let addo = self.m.r32(ecx);
                eax = eax.wrapping_add(self.m.r32(ecx));
                fl_a = eax; fl_b = addo;
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55D2C0; continue; }
                pc = 0x55D2CD;
                continue;
            }
            0x55D2CD => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55D308; continue; }
                pc = 0x55D2D1;
                continue;
            }
            0x55D2D1 => {
                edx = self.m.r32(ebp.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD941)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55D322; continue; }
                pc = 0x55D2DD;
                continue;
            }
            0x55D2DD => {
                eax = ebp;
                ecx = self.m.r32(eax.wrapping_add(0x530));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x68));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D2EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55D2EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D270, 0x55D2EC);
                edx = self.m.r32(ebx);
                edi = self.m.r32(esi.wrapping_add(0x2C));
                edi = self.m.r32(edi.wrapping_add(0x24));
                ecx = edx;
                ecx = ecx.wrapping_mul(0xBB8);
                ecx = (((self.m.r8(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(0x765)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ecx; fl_b = eax;
                if fl_a == fl_b { pc = 0x55D322; continue; }
                pc = 0x55D308;
                continue;
            }
            0x55D308 => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x55D30C;
                continue;
            }
            0x55D30C => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = edi;
                self.m.w32(ebx, (edx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55D290; continue; }
                pc = 0x55D319;
                continue;
            }
            0x55D319 => {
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55D322 => {
                eax = self.m.r32(ebx);
                ebp = self.m.r32(esi.wrapping_add(0x2C));
                edx = eax;
                edx = edx.wrapping_mul(0x51C);
                edi = self.m.r32(edx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4624));
                edx = edx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4628);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55D361; continue; }
                pc = 0x55D343;
                continue;
            }
            0x55D343 => {
                let addo = 0xFFFFFB74;
                edx = edx.wrapping_add(0xFFFFFB74);
                fl_a = edx; fl_b = addo;
                pc = 0x55D350;
                continue;
            }
            0x55D350 => {
                let addo = self.m.r32(edx);
                ecx = ecx.wrapping_add(self.m.r32(edx));
                fl_a = ecx; fl_b = addo;
                let addo = 0x9C;
                edx = edx.wrapping_add(0x9C);
                fl_a = edx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55D350; continue; }
                pc = 0x55D35D;
                continue;
            }
            0x55D35D => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x55D37D; continue; }
                pc = 0x55D361;
                continue;
            }
            0x55D361 => {
                eax = eax.wrapping_mul(0xF0);
                eax = self.m.r32(eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x7738));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55D397;
                continue;
            }
            0x55D37D => {
                eax = eax.wrapping_mul(0xF0);
                ecx = self.m.r32(eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x77C0));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55D397;
                continue;
            }
            0x55D397 => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D39E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x55D39E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D270, 0x55D39E);
                eax = self.m.r32(ebx);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                edx = eax;
                edx = edx.wrapping_mul(0xBB8);
                fl_a = (((self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55D3FD; continue; }
                pc = 0x55D3B8;
                continue;
            }
            0x55D3B8 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x51C);
                ebp = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4114);
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x69E;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D3D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x55D3D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D270, 0x55D3D6);
                edx = self.m.r32(ebx);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0xBB8);
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x11;
                ecx = ecx.wrapping_add(0x11);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0xFFFFFFFE;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D3FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5480f0(&mut r) { self.gen_bt.push(0x55D3FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D270, 0x55D3FD);
                pc = 0x55D3FD;
                continue;
            }
            0x55D3FD => {
                ecx = self.m.r32(ebx);
                edx = ecx;
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                eax = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x15);
                eax = eax & 0x800000FF;
                fl_a = eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x55D416; continue; }
                pc = 0x55D40F;
                continue;
            }
            0x55D40F => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax | 0xFFFFFF00;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x55D416;
                continue;
            }
            0x55D416 => {
                edx = self.m.r32(esi.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4)));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55D44E; continue; }
                pc = 0x55D420;
                continue;
            }
            0x55D420 => {
                edx = 0x15;
                pc = 0x55D425;
                continue;
            }
            0x55D425 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = edx;
                if fl_a != fl_b { pc = 0x55D42F; continue; }
                pc = 0x55D42A;
                continue;
            }
            0x55D42A => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x55D437; continue; }
                pc = 0x55D42F;
                continue;
            }
            0x55D42F => {
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55D425; continue; }
                pc = 0x55D435;
                continue;
            }
            0x55D435 => {
                pc = 0x55D44E;
                continue;
            }
            0x55D437 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55D44E; continue; }
                pc = 0x55D43E;
                continue;
            }
            0x55D43E => {
                edx = self.m.r32(eax);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D44E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55D44E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D270, 0x55D44E);
                pc = 0x55D44E;
                continue;
            }
            0x55D44E => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = 0xFFFFFF6A;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0x96;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55D469; continue; }
                pc = 0x55D463;
                continue;
            }
            0x55D463 => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x55D469;
                continue;
            }
            0x55D469 => {
                esi = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(esi.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55D47A; continue; }
                pc = 0x55D474;
                continue;
            }
            0x55D474 => {
                self.m.w32(esi.wrapping_add(0x7E48), (edx));
                pc = 0x55D47A;
                continue;
            }
            0x55D47A => {
                let addo = 1;
                { let v = (self.m.r32(ebx).wrapping_add(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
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

    /// WA 0x55d490 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55d490(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55D490, 0);
        let mut pc = 0x55D490u32;
        loop {
            match pc {
            0x55D490 => {
                eax = eax.wrapping_mul(0x1D0);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edi.wrapping_add(0x510));
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1C));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x55D4F9; continue; }
                pc = 0x55D4A8;
                continue;
            }
            0x55D4A8 => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                eax = eax.wrapping_mul(0x3E8);
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55D4D2; continue; }
                pc = 0x55D4BA;
                continue;
            }
            0x55D4BA => {
                ecx = (self.m.r8(ecx.wrapping_add(0xD92E)) as u32);
                edx = eax;
                ecx = ecx.wrapping_mul(0x3E8);
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                pc = 0x55D4E1;
                continue;
            }
            0x55D4D2 => {
                ecx = eax;
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esi.wrapping_add(0x17C));
                pc = 0x55D4E1;
                continue;
            }
            0x55D4E1 => {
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
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x55D4F1; continue; }
                pc = 0x55D4EF;
                continue;
            }
            0x55D4EF => {
                eax = ecx;
                pc = 0x55D4F1;
                continue;
            }
            0x55D4F1 => {
                self.m.w32(esi.wrapping_add(0x17C), (eax));
                pc = 0x55D503;
                continue;
            }
            0x55D4F9 => {
                self.m.w32(esi.wrapping_add(0x17C), (0));
                pc = 0x55D503;
                continue;
            }
            0x55D503 => {
                eax = self.m.r32(esi.wrapping_add(0x12C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55D576; continue; }
                pc = 0x55D50D;
                continue;
            }
            0x55D50D => {
                edx = self.m.r32(esi.wrapping_add(0x130));
                eax = eax.wrapping_mul(0x51C);
                edx = edx.wrapping_mul(0x9C);
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                eax = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4090));
                fl_a = eax; fl_b = 0x78;
                if fl_a == fl_b { pc = 0x55D554; continue; }
                pc = 0x55D52D;
                continue;
            }
            0x55D52D => {
                fl_a = eax; fl_b = 0x7A;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55D537; continue; }
                pc = 0x55D532;
                continue;
            }
            0x55D532 => {
                fl_a = eax; fl_b = 0x7D;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55D554; continue; }
                pc = 0x55D537;
                continue;
            }
            0x55D537 => {
                fl_a = eax; fl_b = 0x73;
                if fl_a != fl_b { pc = 0x55D576; continue; }
                pc = 0x55D53C;
                continue;
            }
            0x55D53C => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD964)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55D576; continue; }
                pc = 0x55D548;
                continue;
            }
            0x55D548 => {
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x173;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55D576; continue; }
                pc = 0x55D554;
                continue;
            }
            0x55D554 => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                eax = (self.m.r8(eax.wrapping_add(0xD92D)) as u32);
                ecx = self.m.r32(esi.wrapping_add(0x17C));
                eax = eax.wrapping_mul(0x3E8);
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55D570; continue; }
                pc = 0x55D56E;
                continue;
            }
            0x55D56E => {
                eax = ecx;
                pc = 0x55D570;
                continue;
            }
            0x55D570 => {
                self.m.w32(esi.wrapping_add(0x17C), (eax));
                pc = 0x55D576;
                continue;
            }
            0x55D576 => {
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

    /// WA 0x55d580 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55d580(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55D580, 0);
        let mut pc = 0x55D580u32;
        loop {
            match pc {
            0x55D580 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x55D66A; continue; }
                pc = 0x55D58F;
                continue;
            }
            0x55D58F => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55D66A; continue; }
                pc = 0x55D59A;
                continue;
            }
            0x55D59A => {
                fl_a = self.m.r32(ecx.wrapping_add(0x1D8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55D5AB; continue; }
                pc = 0x55D5A3;
                continue;
            }
            0x55D5A3 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x1D4));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55D5B7; continue; }
                pc = 0x55D5AB;
                continue;
            }
            0x55D5AB => {
                self.m.w32(ecx.wrapping_add(0x1D4), (edx));
                self.m.w32(ecx.wrapping_add(0x1D8), (eax));
                pc = 0x55D5B7;
                continue;
            }
            0x55D5B7 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                ebx = ebx.wrapping_mul(0xBB8);
                ebp = edi;
                ebp = ebp.wrapping_mul(0xBB8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x2C));
                edx = self.m.r32(esi.wrapping_add(0x24));
                ebx = (((self.m.r8(ebx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x765)) as u32) as u8 as i8 as i32) as u32);
                edx = (((self.m.r8(edx.wrapping_add(ebp.wrapping_mul(1)).wrapping_sub(0x765)) as u32) as u8 as i8 as i32) as u32);
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                ebp = ebp.wrapping_mul(0x9C);
                edx = esi.wrapping_add(0x4628);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = edi;
                edx = edx.wrapping_mul(0x51C);
                let addo = self.m.r32(esp.wrapping_add(0xC));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0xC)));
                fl_a = edx; fl_b = addo;
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_sub(0x508));
                ebp = self.m.r32(esp.wrapping_add(0x18));
                if fl_a != fl_b { pc = 0x55D620; continue; }
                pc = 0x55D612;
                continue;
            }
            0x55D612 => {
                fl_a = ebp; fl_b = self.m.r32(edx.wrapping_sub(0x504));
                if fl_a != fl_b { pc = 0x55D620; continue; }
                pc = 0x55D61A;
                continue;
            }
            0x55D61A => {
                self.m.w32(ecx.wrapping_add(0x1C0), (edi));
                pc = 0x55D620;
                continue;
            }
            0x55D620 => {
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if fl_a != fl_b { pc = 0x55D63E; continue; }
                pc = 0x55D626;
                continue;
            }
            0x55D626 => {
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x55D638; continue; }
                pc = 0x55D62A;
                continue;
            }
            0x55D62A => {
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if fl_a != fl_b { pc = 0x55D638; continue; }
                pc = 0x55D630;
                continue;
            }
            0x55D630 => {
                self.m.w32(ecx.wrapping_add(0x1C8), (edi));
                pc = 0x55D63E;
                continue;
            }
            0x55D638 => {
                self.m.w32(ecx.wrapping_add(0x1C4), (edi));
                pc = 0x55D63E;
                continue;
            }
            0x55D63E => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                eax = eax.wrapping_mul(0x51C);
                ebp = ebp.wrapping_mul(0x9C);
                let addo = edx;
                { let v = (self.m.r32(ecx.wrapping_add(0x1A8)).wrapping_add(edx)); self.m.w32(ecx.wrapping_add(0x1A8), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x1A8)); fl_b = addo;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x40EC)); fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x55D66A; continue; }
                pc = 0x55D663;
                continue;
            }
            0x55D663 => {
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(0x1A4)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(0x1A4), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x1A4)); fl_b = addo;
                pc = 0x55D66A;
                continue;
            }
            0x55D66A => {
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55d670 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55d670(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55D670, 0);
        let mut pc = 0x55D670u32;
        loop {
            match pc {
            0x55D670 => {
                eax = self.m.r32(esi.wrapping_add(0x134));
                fl_a = eax & eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x55D76A; continue; }
                pc = 0x55D680;
                continue;
            }
            0x55D680 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1AC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55D76A; continue; }
                pc = 0x55D68D;
                continue;
            }
            0x55D68D => {
                ecx = self.m.r32(esi.wrapping_add(0x138));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x54C)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x54C), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x54C)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x1A8)); fl_b = 0;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x54C);
                if fl_a != fl_b { pc = 0x55D6F4; continue; }
                pc = 0x55D6C2;
                continue;
            }
            0x55D6C2 => {
                eax = self.m.r32(esi.wrapping_add(0x134));
                ecx = self.m.r32(esi.wrapping_add(0x138));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x548)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x548), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x548)); fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x548);
                pc = 0x55D6F4;
                continue;
            }
            0x55D6F4 => {
                eax = self.m.r32(esi.wrapping_add(0x134));
                ecx = self.m.r32(esi.wrapping_add(0x138));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                edi = self.m.r32(esi.wrapping_add(0x1A4));
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x588));
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x588);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55D72F; continue; }
                pc = 0x55D72D;
                continue;
            }
            0x55D72D => {
                self.m.w32(eax, (edi));
                pc = 0x55D72F;
                continue;
            }
            0x55D72F => {
                eax = self.m.r32(esi.wrapping_add(0x134));
                ecx = self.m.r32(esi.wrapping_add(0x138));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                edi = self.m.r32(esi.wrapping_add(0x1A8));
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x584));
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x584);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55D76A; continue; }
                pc = 0x55D768;
                continue;
            }
            0x55D768 => {
                self.m.w32(eax, (edi));
                pc = 0x55D76A;
                continue;
            }
            0x55D76A => {
                eax = self.m.r32(esi.wrapping_add(0x1C8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55D8A0; continue; }
                pc = 0x55D778;
                continue;
            }
            0x55D778 => {
                ecx = self.m.r32(esi.wrapping_add(0x1F0));
                edx = self.m.r32(esi.wrapping_add(0x1EC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D790);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f3f0(&mut r) { self.gen_bt.push(0x55D790); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D670, 0x55D790);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x55D79C; continue; }
                pc = 0x55D796;
                continue;
            }
            0x55D796 => {
                ebx = self.m.r32(esi.wrapping_add(0x1C8));
                pc = 0x55D79C;
                continue;
            }
            0x55D79C => {
                ecx = self.m.r32(esi.wrapping_add(0x1C8));
                edi = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = eax;
                ecx = ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4628);
                if fl_a != fl_b { pc = 0x55D891; continue; }
                pc = 0x55D7C1;
                continue;
            }
            0x55D7C1 => {
                edx = self.m.r32(ecx.wrapping_sub(4));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55D891; continue; }
                pc = 0x55D7CC;
                continue;
            }
            0x55D7CC => {
                let addo = 0xFFFFFB60;
                ecx = ecx.wrapping_add(0xFFFFFB60);
                fl_a = ecx; fl_b = addo;
                pc = 0x55D7D2;
                continue;
            }
            0x55D7D2 => {
                let addo = self.m.r32(ecx);
                eax = eax.wrapping_add(self.m.r32(ecx));
                fl_a = eax; fl_b = addo;
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55D7D2; continue; }
                pc = 0x55D7DF;
                continue;
            }
            0x55D7DF => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55D891; continue; }
                pc = 0x55D7E7;
                continue;
            }
            0x55D7E7 => {
                fl_a = self.m.r32(esi.wrapping_add(0x168)); fl_b = edx;
                if fl_a == fl_b { pc = 0x55D891; continue; }
                pc = 0x55D7F3;
                continue;
            }
            0x55D7F3 => {
                eax = self.m.r32(edi.wrapping_add(0x5CC));
                let addo = self.m.r32(edi.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                ecx = 3;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x45EC), (eax));
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x55D818)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_sub(0);
                if fl_a == fl_b { pc = 0x55D86D; continue; }
                pc = 0x55D81F;
                continue;
            }
            0x55D81F => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x55D84E; continue; }
                pc = 0x55D824;
                continue;
            }
            0x55D824 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55D891; continue; }
                pc = 0x55D829;
                continue;
            }
            0x55D829 => {
                edx = self.m.r32(esi.wrapping_add(0x1C8));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0xF0);
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7704));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55D88A;
                continue;
            }
            0x55D84E => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ebx = ebx.wrapping_mul(0xF0);
                eax = self.m.r32(ebx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x777C));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55D88A;
                continue;
            }
            0x55D86D => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ebx = ebx.wrapping_mul(0xF0);
                edx = self.m.r32(ebx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x77B0));
                pc = 0x55D87D;
                continue;
            }
            0x55D87D => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55D88A;
                continue;
            }
            0x55D88A => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D891);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x55D891); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D670, 0x55D891);
                pc = 0x55D891;
                continue;
            }
            0x55D891 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D898);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55dba0(&mut r) { self.gen_bt.push(0x55D898); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D670, 0x55D898);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55D8A0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1D0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55D8F9; continue; }
                pc = 0x55D8A9;
                continue;
            }
            0x55D8A9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1A8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55D8F9; continue; }
                pc = 0x55D8B2;
                continue;
            }
            0x55D8B2 => {
                eax = self.m.r32(esi.wrapping_add(0x13C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55D8F9; continue; }
                pc = 0x55D8BC;
                continue;
            }
            0x55D8BC => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0xF0);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7734));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D8E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x55D8E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D670, 0x55D8E0);
                eax = esi;
                self.m.w32(esi.wrapping_add(0x1D0), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D8F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55dba0(&mut r) { self.gen_bt.push(0x55D8F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D670, 0x55D8F1);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55D8F9 => {
                edi = self.m.r32(esi.wrapping_add(0x1C4));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x55D936; continue; }
                pc = 0x55D903;
                continue;
            }
            0x55D903 => {
                ebx = self.m.r32(esi.wrapping_add(0x2C));
                edx = ebx.wrapping_add(0x4628);
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D913);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5224d0(&mut r) { self.gen_bt.push(0x55D913); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D670, 0x55D913);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55D936; continue; }
                pc = 0x55D917;
                continue;
            }
            0x55D917 => {
                edi = edi.wrapping_mul(0xF0);
                eax = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x77B8));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55D88A;
                continue;
            }
            0x55D936 => {
                eax = self.m.r32(esi.wrapping_add(0x1B0));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55D955; continue; }
                pc = 0x55D940;
                continue;
            }
            0x55D940 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0xF0);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x77A4));
                pc = 0x55D87D;
                continue;
            }
            0x55D955 => {
                eax = self.m.r32(esi.wrapping_add(0x1B4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55D974; continue; }
                pc = 0x55D95F;
                continue;
            }
            0x55D95F => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0xF0);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x76F8));
                pc = 0x55D87D;
                continue;
            }
            0x55D974 => {
                eax = self.m.r32(esi.wrapping_add(0x1B8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55D993; continue; }
                pc = 0x55D97E;
                continue;
            }
            0x55D97E => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0xF0);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7724));
                pc = 0x55D87D;
                continue;
            }
            0x55D993 => {
                eax = self.m.r32(esi.wrapping_add(0x1BC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55D9B2; continue; }
                pc = 0x55D99D;
                continue;
            }
            0x55D99D => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0xF0);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7700));
                pc = 0x55D87D;
                continue;
            }
            0x55D9B2 => {
                edi = self.m.r32(esi.wrapping_add(0x1C0));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x55D9EF; continue; }
                pc = 0x55D9BC;
                continue;
            }
            0x55D9BC => {
                ebx = self.m.r32(esi.wrapping_add(0x2C));
                edx = ebx.wrapping_add(0x4628);
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55D9CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5224d0(&mut r) { self.gen_bt.push(0x55D9CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D670, 0x55D9CC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55D9EF; continue; }
                pc = 0x55D9D0;
                continue;
            }
            0x55D9D0 => {
                edi = edi.wrapping_mul(0xF0);
                eax = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x77A8));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55D88A;
                continue;
            }
            0x55D9EF => {
                fl_a = self.m.r32(esi.wrapping_add(0x1CC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55DA17; continue; }
                pc = 0x55D9F8;
                continue;
            }
            0x55D9F8 => {
                eax = self.m.r32(esi.wrapping_add(0x134));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55DA17; continue; }
                pc = 0x55DA02;
                continue;
            }
            0x55DA02 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0xF0);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7728));
                pc = 0x55D87D;
                continue;
            }
            0x55DA17 => {
                ebx = self.m.r32(esi.wrapping_add(0x1A8));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x55DAEF; continue; }
                pc = 0x55DA25;
                continue;
            }
            0x55DA25 => {
                ecx = self.m.r32(esi.wrapping_add(0x1D8));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55DAE7; continue; }
                pc = 0x55DA33;
                continue;
            }
            0x55DA33 => {
                edi = self.m.r32(esi.wrapping_add(0x2C));
                edx = edi.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DA41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5224d0(&mut r) { self.gen_bt.push(0x55DA41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D670, 0x55DA41);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55DAE7; continue; }
                pc = 0x55DA49;
                continue;
            }
            0x55DA49 => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DA50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x55DA50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D670, 0x55DA50);
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 3;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x55DA5A)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_sub(0);
                if fl_a == fl_b { pc = 0x55DABF; continue; }
                pc = 0x55DA61;
                continue;
            }
            0x55DA61 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x55DA97; continue; }
                pc = 0x55DA66;
                continue;
            }
            0x55DA66 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55D891; continue; }
                pc = 0x55DA6F;
                continue;
            }
            0x55DA6F => {
                edx = self.m.r32(esi.wrapping_add(0x1D8));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0xF0);
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x77D4));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55D88A;
                continue;
            }
            0x55DA97 => {
                edx = self.m.r32(esi.wrapping_add(0x1D8));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0xF0);
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7760));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55D88A;
                continue;
            }
            0x55DABF => {
                edx = self.m.r32(esi.wrapping_add(0x1D8));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0xF0);
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7750));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55D88A;
                continue;
            }
            0x55DAE7 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x55DB94; continue; }
                pc = 0x55DAEF;
                continue;
            }
            0x55DAEF => {
                fl_a = self.m.r32(esi.wrapping_add(0x1AC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55DB94; continue; }
                pc = 0x55DAFC;
                continue;
            }
            0x55DAFC => {
                eax = self.m.r32(esi.wrapping_add(0x13C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55DB94; continue; }
                pc = 0x55DB0A;
                continue;
            }
            0x55DB0A => {
                edx = self.m.r32(esi.wrapping_add(0x1F0));
                ecx = self.m.r32(esi.wrapping_add(0x1EC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DB22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f3f0(&mut r) { self.gen_bt.push(0x55DB22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D670, 0x55DB22);
                edx = eax;
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x55DB2E; continue; }
                pc = 0x55DB28;
                continue;
            }
            0x55DB28 => {
                edx = self.m.r32(esi.wrapping_add(0x13C));
                pc = 0x55DB2E;
                continue;
            }
            0x55DB2E => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DB36);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x55DB36); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D670, 0x55DB36);
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(0);
                if fl_a == fl_b { pc = 0x55DB6C; continue; }
                pc = 0x55DB41;
                continue;
            }
            0x55DB41 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55D891; continue; }
                pc = 0x55DB4A;
                continue;
            }
            0x55DB4A => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0xF0);
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7770));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55D88A;
                continue;
            }
            0x55DB6C => {
                edx = self.m.r32(esi.wrapping_add(0x13C));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0xF0);
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7798));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55D88A;
                continue;
            }
            0x55DB94 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DB9B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55dba0(&mut r) { self.gen_bt.push(0x55DB9B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55D670, 0x55DB9B);
                edi = self.m.r32(esp);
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

    /// WA 0x55dba0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55dba0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55DBA0, 0);
        let mut pc = 0x55DBA0u32;
        loop {
            match pc {
            0x55DBA0 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x1A4), (ecx));
                self.m.w32(eax.wrapping_add(0x1A8), (ecx));
                self.m.w32(eax.wrapping_add(0x1AC), (ecx));
                self.m.w32(eax.wrapping_add(0x1B0), (ecx));
                self.m.w32(eax.wrapping_add(0x1B4), (ecx));
                self.m.w32(eax.wrapping_add(0x1B8), (ecx));
                self.m.w32(eax.wrapping_add(0x1BC), (ecx));
                self.m.w32(eax.wrapping_add(0x1C0), (ecx));
                self.m.w32(eax.wrapping_add(0x1C4), (ecx));
                self.m.w32(eax.wrapping_add(0x1C8), (ecx));
                self.m.w32(eax.wrapping_add(0x1CC), (ecx));
                self.m.w32(eax.wrapping_add(0x1D4), (ecx));
                self.m.w32(eax.wrapping_add(0x1D8), (ecx));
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
    pub(in crate::wa) fn f_55dc00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55DC00, 0);
        let mut pc = 0x55DC00u32;
        loop {
            match pc {
            0x55DC00 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x814;
                esp = esp.wrapping_sub(0x814);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_sub(2);
                fl_a = eax; fl_b = 0x7B;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a > fl_b { pc = 0x55E4F4; continue; }
                pc = 0x55DC20;
                continue;
            }
            0x55DC20 => {
                eax = (self.m.r8(eax.wrapping_add(0x55E570)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x55E514));
                continue;
            }
            0x55DC2E => {
                eax = self.m.r32(esi.wrapping_add(0x134));
                ecx = self.m.r32(esi.wrapping_add(0x138));
                eax = eax.wrapping_mul(0x51C);
                esi = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                esi = esi.wrapping_add(0x4628);
                fl_a = esi; fl_b = addo;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x568)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x568), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x568)); fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x568);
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
            0x55DC69 => {
                ecx = self.m.r32(esi.wrapping_add(0x134));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55E508; continue; }
                pc = 0x55DC77;
                continue;
            }
            0x55DC77 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                edi = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x1C);
                ecx = self.m.r32(edi);
                let addo = ecx;
                { let v = (self.m.r32(eax).wrapping_add(ecx)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DCA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553bd0(&mut r) { self.gen_bt.push(0x55DCA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55DCA1);
                ecx = self.m.r32(edi.wrapping_add(4));
                ecx = ecx.wrapping_mul(0x3E8);
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x18C)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x18C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18C)); fl_b = addo;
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
            0x55DCB9 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ecx.wrapping_add(8));
                fl_a = eax; fl_b = 0x43;
                eax = eax.wrapping_sub(0x43);
                edx = 1;
                if fl_a == fl_b { pc = 0x55DD55; continue; }
                pc = 0x55DCCD;
                continue;
            }
            0x55DCCD => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x55DD4A; continue; }
                pc = 0x55DCD1;
                continue;
            }
            0x55DCD1 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                if fl_a != fl_b { pc = 0x55E508; continue; }
                pc = 0x55DCD9;
                continue;
            }
            0x55DCD9 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD9AF)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x55DCF8; continue; }
                pc = 0x55DCE9;
                continue;
            }
            0x55DCE9 => {
                ecx = (ecx & 0xFF);
                fl_a = self.m.r32(esi.wrapping_add(0x1E4)); fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55E508; continue; }
                pc = 0x55DCF8;
                continue;
            }
            0x55DCF8 => {
                let addo = edx;
                { let v = (self.m.r32(esi.wrapping_add(0x1E4)).wrapping_add(edx)); self.m.w32(esi.wrapping_add(0x1E4), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1E4)); fl_b = addo;
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1E4;
                ecx = self.m.r32(esi.wrapping_add(0x1E4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55E508; continue; }
                pc = 0x55DD17;
                continue;
            }
            0x55DD17 => {
                eax = self.m.r32(esi.wrapping_add(0x12C));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (eax));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = esi;
                self.m.w32(esp.wrapping_add(0x28), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DD41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x55DD41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55DD41);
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
            0x55DD4A => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x7D84), (edx));
                pc = 0x55DD62;
                continue;
            }
            0x55DD55 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x5F0), (2));
                pc = 0x55DD62;
                continue;
            }
            0x55DD62 => {
                eax = self.m.r32(ecx);
                ecx = self.m.r32(ecx.wrapping_add(8));
                eax = eax.wrapping_mul(0x51C);
                esi = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x1D0);
                eax = eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4628);
                esi = self.m.r32(esi.wrapping_add(0x510));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x3C));
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                { let v = (self.m.r32(eax) | edx); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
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
            0x55DD94 => {
                self.m.w32(esi.wrapping_add(0x164), (1));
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
            0x55DDA7 => {
                self.m.w32(esi.wrapping_add(0x164), (0));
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
            0x55DDBA => {
                fl_a = self.m.r32(esi.wrapping_add(0x134)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E508; continue; }
                pc = 0x55DDC7;
                continue;
            }
            0x55DDC7 => {
                self.m.w32(esi.wrapping_add(0x1CC), (1));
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
            0x55DDDA => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(esi.wrapping_add(0x1EC), (edx));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x1F0), (ecx));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55E4F8;
                continue;
            }
            0x55DDF5 => {
                eax = self.m.r32(esi.wrapping_add(0x134));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55E508; continue; }
                pc = 0x55DE03;
                continue;
            }
            0x55DE03 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x4E;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55E508; continue; }
                pc = 0x55DE16;
                continue;
            }
            0x55DE16 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ecx);
                fl_a = ecx; fl_b = 0x64;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55DE2F; continue; }
                pc = 0x55DE20;
                continue;
            }
            0x55DE20 => {
                self.m.w32(esi.wrapping_add(0x1B0), (eax));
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
            0x55DE2F => {
                fl_a = ecx; fl_b = 0x50;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55DE43; continue; }
                pc = 0x55DE34;
                continue;
            }
            0x55DE34 => {
                self.m.w32(esi.wrapping_add(0x1B4), (eax));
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
            0x55DE43 => {
                fl_a = ecx; fl_b = 0x41;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55DE57; continue; }
                pc = 0x55DE48;
                continue;
            }
            0x55DE48 => {
                self.m.w32(esi.wrapping_add(0x1B8), (eax));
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
            0x55DE57 => {
                fl_a = ecx; fl_b = 0x32;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55E508; continue; }
                pc = 0x55DE60;
                continue;
            }
            0x55DE60 => {
                self.m.w32(esi.wrapping_add(0x1BC), (eax));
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
            0x55DE6F => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DE83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553bd0(&mut r) { self.gen_bt.push(0x55DE83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55DE83);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DE88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55d670(&mut r) { self.gen_bt.push(0x55DE88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55DE88);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55DEC2; continue; }
                pc = 0x55DE8C;
                continue;
            }
            0x55DE8C => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xA8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55DEC2; continue; }
                pc = 0x55DE9E;
                continue;
            }
            0x55DE9E => {
                ecx = 0xFFFFFF9C;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55DEB1; continue; }
                pc = 0x55DEAB;
                continue;
            }
            0x55DEAB => {
                self.m.w32(eax.wrapping_add(0x5DC), (ecx));
                pc = 0x55DEB1;
                continue;
            }
            0x55DEB1 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55DEC2; continue; }
                pc = 0x55DEBC;
                continue;
            }
            0x55DEBC => {
                self.m.w32(eax.wrapping_add(0x7E48), (ecx));
                pc = 0x55DEC2;
                continue;
            }
            0x55DEC2 => {
                self.m.w32(esi.wrapping_add(0x1D0), (1));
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
            0x55DED5 => {
                eax = self.m.r32(esi.wrapping_add(0x134));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55E508; continue; }
                pc = 0x55DEE3;
                continue;
            }
            0x55DEE3 => {
                ecx = self.m.r32(esi.wrapping_add(0x138));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55E508; continue; }
                pc = 0x55DEF1;
                continue;
            }
            0x55DEF1 => {
                ebx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebx.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx);
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DF12);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5223f0(&mut r) { self.gen_bt.push(0x55DF12); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55DF12);
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E508; continue; }
                pc = 0x55DF1C;
                continue;
            }
            0x55DF1C => {
                eax = self.m.r32(ebx.wrapping_add(8));
                ecx = self.m.r32(esi.wrapping_add(0x138));
                edx = self.m.r32(ebx.wrapping_add(4));
                edi = self.m.r32(esi.wrapping_add(0x134));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DF3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55d580(&mut r) { self.gen_bt.push(0x55DF3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55DF3A);
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DF4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553bd0(&mut r) { self.gen_bt.push(0x55DF4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55DF4E);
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
            0x55DF57 => {
                edi = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xEF38)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55DFF8; continue; }
                pc = 0x55DF6A;
                continue;
            }
            0x55DF6A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DF6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x55DF6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55DF6F);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DF87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55DF87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55DF87);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                edi = self.m.r32(edx.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = 0x72F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DFA0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x55DFA0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55DFA0);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55DFAD; continue; }
                pc = 0x55DFA9;
                continue;
            }
            0x55DFA9 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55DFD7;
                continue;
            }
            0x55DFAD => {
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DFBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x55DFBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55DFBD);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DFC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592300(&mut r) { self.gen_bt.push(0x55DFC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55DFC5);
                ecx = eax;
                eax = 0x779428;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DFD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_439400(&mut r) { self.gen_bt.push(0x55DFD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55DFD1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55DFD7;
                continue;
            }
            0x55DFD7 => {
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DFDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55DFDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55DFDD);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55DFF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55DFF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55DFF5);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x55DFF8;
                continue;
            }
            0x55DFF8 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD941)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55E011; continue; }
                pc = 0x55E007;
                continue;
            }
            0x55E007 => {
                self.m.w32(esi.wrapping_add(0x154), (1));
                pc = 0x55E011;
                continue;
            }
            0x55E011 => {
                self.m.w32(esi.wrapping_add(0x184), (0));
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
            0x55E024 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x5EC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E508; continue; }
                pc = 0x55E034;
                continue;
            }
            0x55E034 => {
                eax = self.m.r32(esi.wrapping_add(0x12C));
                edx = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(edx); fl_b = eax;
                if fl_a != fl_b { pc = 0x55E508; continue; }
                pc = 0x55E045;
                continue;
            }
            0x55E045 => {
                edi = self.m.r32(esi.wrapping_add(0x130));
                eax = eax.wrapping_mul(0x51C);
                edi = edi.wrapping_mul(0x9C);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55E508; continue; }
                pc = 0x55E067;
                continue;
            }
            0x55E067 => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1E4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55E083; continue; }
                pc = 0x55E076;
                continue;
            }
            0x55E076 => {
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55E508; continue; }
                pc = 0x55E083;
                continue;
            }
            0x55E083 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E094);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553bd0(&mut r) { self.gen_bt.push(0x55E094); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E094);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x4624)); fl_b = 6;
                if fl_a == fl_b { pc = 0x55E508; continue; }
                pc = 0x55E0A4;
                continue;
            }
            0x55E0A4 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E0A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55bc20(&mut r) { self.gen_bt.push(0x55E0A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E0A9);
                ecx = self.m.r32(esi.wrapping_add(0x12C));
                edx = self.m.r32(esi.wrapping_add(0x130));
                self.m.w32(esi.wrapping_add(0x134), (ecx));
                self.m.w32(esi.wrapping_add(0x138), (edx));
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
            0x55E0CA => {
                fl_a = self.m.r32(esi.wrapping_add(0x78)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55E0D7; continue; }
                pc = 0x55E0D0;
                continue;
            }
            0x55E0D0 => {
                self.m.w32(esi.wrapping_add(0x78), (0x32));
                pc = 0x55E0D7;
                continue;
            }
            0x55E0D7 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD962)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55E0F0; continue; }
                pc = 0x55E0E6;
                continue;
            }
            0x55E0E6 => {
                self.m.w32(eax.wrapping_add(0x5EC), (0));
                pc = 0x55E0F0;
                continue;
            }
            0x55E0F0 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E104);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553bd0(&mut r) { self.gen_bt.push(0x55E104); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E104);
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
            0x55E10D => {
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E114);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55eaf0(&mut r) { self.gen_bt.push(0x55E114); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E114);
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E128);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553bd0(&mut r) { self.gen_bt.push(0x55E128); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E128);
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
            0x55E131 => {
                eax = self.m.r32(esi.wrapping_add(0x12C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55E508; continue; }
                pc = 0x55E13F;
                continue;
            }
            0x55E13F => {
                fl_a = self.m.r32(esi.wrapping_add(0x168)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55E18E; continue; }
                pc = 0x55E148;
                continue;
            }
            0x55E148 => {
                edx = self.m.r32(esi.wrapping_add(0x1F0));
                ecx = self.m.r32(esi.wrapping_add(0x1EC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E160);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f3f0(&mut r) { self.gen_bt.push(0x55E160); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E160);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55E16A; continue; }
                pc = 0x55E164;
                continue;
            }
            0x55E164 => {
                eax = self.m.r32(esi.wrapping_add(0x12C));
                pc = 0x55E16A;
                continue;
            }
            0x55E16A => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0xF0);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7718));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E18E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x55E18E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E18E);
                pc = 0x55E18E;
                continue;
            }
            0x55E18E => {
                edx = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E198);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x55E198); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E198);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E1A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55c300(&mut r) { self.gen_bt.push(0x55E1A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E1A0);
                self.m.w32(esi.wrapping_add(0x14C), (1));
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
            0x55E1B3 => {
                edi = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x12C));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x55E1F3; continue; }
                pc = 0x55E1C5;
                continue;
            }
            0x55E1C5 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E1D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553bd0(&mut r) { self.gen_bt.push(0x55E1D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E1D5);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E1DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55c300(&mut r) { self.gen_bt.push(0x55E1DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E1DD);
                edx = 0xC;
                self.m.w32(esi.wrapping_add(0x14C), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E1F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x55E1F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E1F1);
                pc = 0x55E201;
                continue;
            }
            0x55E1F3 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E201);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553bd0(&mut r) { self.gen_bt.push(0x55E201); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E201);
                pc = 0x55E201;
                continue;
            }
            0x55E201 => {
                ecx = self.m.r32(esi.wrapping_add(0x1F0));
                edx = self.m.r32(esi.wrapping_add(0x1EC));
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E21D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f3f0(&mut r) { self.gen_bt.push(0x55E21D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E21D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55E223; continue; }
                pc = 0x55E221;
                continue;
            }
            0x55E221 => {
                eax = self.m.r32(edi);
                pc = 0x55E223;
                continue;
            }
            0x55E223 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0xF0);
                eax = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7718));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E247);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x55E247); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E247);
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
            0x55E250 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(edx.wrapping_add(0x1C));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edi = eax;
                edi = edi.wrapping_mul(0x1D0);
                let addo = self.m.r32(ecx.wrapping_add(0x510));
                edi = edi.wrapping_add(self.m.r32(ecx.wrapping_add(0x510)));
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E27C; continue; }
                pc = 0x55E26D;
                continue;
            }
            0x55E26D => {
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x173;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55E284; continue; }
                pc = 0x55E27C;
                continue;
            }
            0x55E27C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E281);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55d490(&mut r) { self.gen_bt.push(0x55E281); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E281);
                edx = self.m.r32(ebp.wrapping_add(0x14));
                pc = 0x55E284;
                continue;
            }
            0x55E284 => {
                fl_a = self.m.r32(edi.wrapping_add(0x20)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E2A8; continue; }
                pc = 0x55E28A;
                continue;
            }
            0x55E28A => {
                eax = self.m.r32(esi.wrapping_add(0x12C));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x51C);
                { let v = (self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628)) & 0xFFFFFFF7); self.m.w32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628), v); }
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628)); fl_b = 0;
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628);
                pc = 0x55E2A8;
                continue;
            }
            0x55E2A8 => {
                fl_a = self.m.r32(esi.wrapping_add(0x150)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55E307; continue; }
                pc = 0x55E2B1;
                continue;
            }
            0x55E2B1 => {
                fl_a = self.m.r32(esi.wrapping_add(0x174)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55E307; continue; }
                pc = 0x55E2BA;
                continue;
            }
            0x55E2BA => {
                eax = self.m.r32(edx.wrapping_add(8));
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0xC));
                if fl_a == fl_b { pc = 0x55E307; continue; }
                pc = 0x55E2C2;
                continue;
            }
            0x55E2C2 => {
                fl_a = self.m.r32(edi.wrapping_add(0x20)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E317; continue; }
                pc = 0x55E2C8;
                continue;
            }
            0x55E2C8 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD946)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55E307; continue; }
                pc = 0x55E2D7;
                continue;
            }
            0x55E2D7 => {
                eax = self.m.r32(esi.wrapping_add(0x12C));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x418), (eax));
                eax = esp.wrapping_add(0x418);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x35; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E2FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55E2FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E2FD);
                self.m.w32(esi.wrapping_add(0x150), (1));
                pc = 0x55E307;
                continue;
            }
            0x55E307 => {
                fl_a = self.m.r32(edi.wrapping_add(0x20)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E317; continue; }
                pc = 0x55E30D;
                continue;
            }
            0x55E30D => {
                self.m.w32(esi.wrapping_add(0x168), (1));
                pc = 0x55E317;
                continue;
            }
            0x55E317 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E32B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553bd0(&mut r) { self.gen_bt.push(0x55E32B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E32B);
                fl_a = self.m.r32(edi.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E359; continue; }
                pc = 0x55E331;
                continue;
            }
            0x55E331 => {
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55E349; continue; }
                pc = 0x55E33A;
                continue;
            }
            0x55E33A => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD946)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55E359; continue; }
                pc = 0x55E349;
                continue;
            }
            0x55E349 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(edx.wrapping_add(0x10)); fl_b = 1;
                if fl_a != fl_b { pc = 0x55E359; continue; }
                pc = 0x55E352;
                continue;
            }
            0x55E352 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E359);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546b20(&mut r) { self.gen_bt.push(0x55E359); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E359);
                pc = 0x55E359;
                continue;
            }
            0x55E359 => {
                fl_a = self.m.r32(edi.wrapping_add(0x20)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E369; continue; }
                pc = 0x55E35F;
                continue;
            }
            0x55E35F => {
                self.m.w32(esi.wrapping_add(0x1AC), (1));
                pc = 0x55E369;
                continue;
            }
            0x55E369 => {
                fl_a = self.m.r32(edi.wrapping_add(0x30)); fl_b = 4;
                if fl_a != fl_b { pc = 0x55E508; continue; }
                pc = 0x55E373;
                continue;
            }
            0x55E373 => {
                fl_a = self.m.r32(edi.wrapping_add(0x34)); fl_b = 0xF;
                if fl_a != fl_b { pc = 0x55E508; continue; }
                pc = 0x55E37D;
                continue;
            }
            0x55E37D => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x5EC), (1));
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
            0x55E393 => {
                edi = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(edi.wrapping_add(8));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x1D0);
                let addo = self.m.r32(ecx.wrapping_add(0x510));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x510)));
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E3FA; continue; }
                pc = 0x55E3AE;
                continue;
            }
            0x55E3AE => {
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55E3C3; continue; }
                pc = 0x55E3B7;
                continue;
            }
            0x55E3B7 => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD946)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55E3FA; continue; }
                pc = 0x55E3C3;
                continue;
            }
            0x55E3C3 => {
                self.m.w32(esi.wrapping_add(0x174), (1));
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = 2;
                if fl_a != fl_b { pc = 0x55E3E8; continue; }
                pc = 0x55E3D3;
                continue;
            }
            0x55E3D3 => {
                fl_a = self.m.r32(eax.wrapping_add(0x34)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E3E8; continue; }
                pc = 0x55E3D9;
                continue;
            }
            0x55E3D9 => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x173;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55E3F0; continue; }
                pc = 0x55E3E8;
                continue;
            }
            0x55E3E8 => {
                eax = self.m.r32(edi.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E3F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55d490(&mut r) { self.gen_bt.push(0x55E3F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E3F0);
                pc = 0x55E3F0;
                continue;
            }
            0x55E3F0 => {
                self.m.w32(esi.wrapping_add(0x194), (0));
                pc = 0x55E3FA;
                continue;
            }
            0x55E3FA => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E40B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553bd0(&mut r) { self.gen_bt.push(0x55E40B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E40B);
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
            0x55E414 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55E43F; continue; }
                pc = 0x55E423;
                continue;
            }
            0x55E423 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1A0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E43F; continue; }
                pc = 0x55E42C;
                continue;
            }
            0x55E42C => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB0A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55E43F; continue; }
                pc = 0x55E435;
                continue;
            }
            0x55E435 => {
                self.m.w32(esi.wrapping_add(0x1F4), (0));
                pc = 0x55E43F;
                continue;
            }
            0x55E43F => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E453);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553bd0(&mut r) { self.gen_bt.push(0x55E453); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E453);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E459);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55fda0(&mut r) { self.gen_bt.push(0x55E459); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E459);
                esi = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(esi.wrapping_add(0x5DC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E508; continue; }
                pc = 0x55E469;
                continue;
            }
            0x55E469 => {
                fl_a = self.m.r32(esi.wrapping_add(0x7E48)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55E508; continue; }
                pc = 0x55E476;
                continue;
            }
            0x55E476 => {
                fl_a = self.m.r32(esi.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55E508; continue; }
                pc = 0x55E483;
                continue;
            }
            0x55E483 => {
                eax = self.m.r32(esi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55E508; continue; }
                pc = 0x55E48F;
                continue;
            }
            0x55E48F => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB0A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55E508; continue; }
                pc = 0x55E498;
                continue;
            }
            0x55E498 => {
                self.m.w32(esi.wrapping_add(0x4624), (8));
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
            0x55E4AB => {
                edi = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E4BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553bd0(&mut r) { self.gen_bt.push(0x55E4BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E4BF);
                eax = self.m.r32(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E4C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5611e0(&mut r) { self.gen_bt.push(0x55E4C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E4C8);
                ecx = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E4D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55e5f0(&mut r) { self.gen_bt.push(0x55E4D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E4D0);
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
            0x55E4D9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x174)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E4F4; continue; }
                pc = 0x55E4E2;
                continue;
            }
            0x55E4E2 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1E7;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55E508; continue; }
                pc = 0x55E4F4;
                continue;
            }
            0x55E4F4 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55E4F8;
                continue;
            }
            0x55E4F8 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E508);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_553bd0(&mut r) { self.gen_bt.push(0x55E508); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55DC00, 0x55E508);
                pc = 0x55E508;
                continue;
            }
            0x55E508 => {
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

    /// WA 0x55e5f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55e5f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55E5F0, 0);
        let mut pc = 0x55E5F0u32;
        loop {
            match pc {
            0x55E5F0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1A0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E647; continue; }
                pc = 0x55E5F9;
                continue;
            }
            0x55E5F9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1F4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55E647; continue; }
                pc = 0x55E602;
                continue;
            }
            0x55E602 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55E62E; continue; }
                pc = 0x55E611;
                continue;
            }
            0x55E611 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB0A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55E62E; continue; }
                pc = 0x55E61A;
                continue;
            }
            0x55E61A => {
                self.m.w8(ecx.wrapping_add(0x7E41), (1) as u8);
                self.m.w32(esi.wrapping_add(0x1F4), (0));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55E62E => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E63D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55E63D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E5F0, 0x55E63D);
                self.m.w32(esi.wrapping_add(0x1F4), (0));
                pc = 0x55E647;
                continue;
            }
            0x55E647 => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55e650 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55e650(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55E650, 0);
        let mut pc = 0x55E650u32;
        loop {
            match pc {
            0x55E650 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                ecx = self.m.r32(edx.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0xBB8);
                edx = self.m.r32(ecx.wrapping_add(0x7328));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(0x24));
                eax = (self.m.r8(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                edi = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x730C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E68C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x55E68C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E650, 0x55E68C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                edx = 1;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E6A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x55E6A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E650, 0x55E6A2);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E6B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x55E6B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E650, 0x55E6B1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E6C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x55E6C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E650, 0x55E6C1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E6D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x55E6D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E650, 0x55E6D0);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E6DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55E6DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E650, 0x55E6DE);
                edx = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_sub(1);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E6F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55E6F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E650, 0x55E6F2);
                edx = self.m.r32(esi);
                eax = ebp.wrapping_sub(1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E706);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55E706); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E650, 0x55E706);
                eax = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E71A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55E71A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E650, 0x55E71A);
                eax = self.m.r32(esi);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E729);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55E729); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E650, 0x55E729);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E737);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55E737); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E650, 0x55E737);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E745);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55E745); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E650, 0x55E745);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E752);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55E752); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E650, 0x55E752);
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

    /// WA 0x55e760 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55e760(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55E760, 0);
        let mut pc = 0x55E760u32;
        loop {
            match pc {
            0x55E760 => {
                eax = self.m.r32(ecx.wrapping_add(0x134));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55E7AC; continue; }
                pc = 0x55E76A;
                continue;
            }
            0x55E76A => {
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x51C);
                eax = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x460C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x20C));
                fl_a = esi; fl_b = eax;
                self.m.w32(ecx.wrapping_add(0x210), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55E7AB; continue; }
                pc = 0x55E78B;
                continue;
            }
            0x55E78B => {
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                let addo = 9;
                eax = eax.wrapping_add(9);
                fl_a = eax; fl_b = addo;
                edx = eax;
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
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x20C), (eax));
                pc = 0x55E7AB;
                continue;
            }
            0x55E7AB => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x55E7AC;
                continue;
            }
            0x55E7AC => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55e7b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55e7b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55E7B0, 0);
        let mut pc = 0x55E7B0u32;
        loop {
            match pc {
            0x55E7B0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2BF20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E7C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x55E7C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E7B0, 0x55E7C3);
                { let v = 0xBB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E7D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x55E7D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E7B0, 0x55E7D0);
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E7DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x55E7DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E7B0, 0x55E7DA);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(esp.wrapping_add(0x1C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ebx = eax;
                eax = edx;
                if fl_a == fl_b { pc = 0x55E8A8; continue; }
                pc = 0x55E7EC;
                continue;
            }
            0x55E7EC => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 2;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                if fl_a != fl_b { pc = 0x55E835; continue; }
                pc = 0x55E7FF;
                continue;
            }
            0x55E7FF => {
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E808);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x55E808); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E7B0, 0x55E808);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x32;
                eax = eax.wrapping_add(0x32);
                fl_a = eax; fl_b = addo;
                { let v = 0x320000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edx.wrapping_add(0).wrapping_add((fl_a < fl_b) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E81C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1530(&mut r) { self.gen_bt.push(0x55E81C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E7B0, 0x55E81C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x667B88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E82B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x55E82B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E7B0, 0x55E82B);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x55E835 => {
                fl_a = ecx; fl_b = 3;
                if fl_a != fl_b { pc = 0x55E875; continue; }
                pc = 0x55E83A;
                continue;
            }
            0x55E83A => {
                { let v = 0x3E8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E846);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x55E846); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E7B0, 0x55E846);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x1F4;
                eax = eax.wrapping_add(0x1F4);
                fl_a = eax; fl_b = addo;
                { let v = 0x320000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edx.wrapping_add(0).wrapping_add((fl_a < fl_b) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E85C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1530(&mut r) { self.gen_bt.push(0x55E85C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E7B0, 0x55E85C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x669F38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E86B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x55E86B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E7B0, 0x55E86B);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x55E875 => {
                { let v = 0x2710; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E881);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x55E881); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E7B0, 0x55E881);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x320000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E88F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1530(&mut r) { self.gen_bt.push(0x55E88F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E7B0, 0x55E88F);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x669F4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E89E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x55E89E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E7B0, 0x55E89E);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x55E8A8 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x669F60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E8B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x55E8B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E7B0, 0x55E8B5);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55e8c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55e8c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55E8C0, 0);
        let mut pc = 0x55E8C0u32;
        loop {
            match pc {
            0x55E8C0 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x20));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(0x7648));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x55E8E8; continue; }
                pc = 0x55E8D7;
                continue;
            }
            0x55E8D7 => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ebx = 0x3A0000;
                if fl_a != fl_b { pc = 0x55E8ED; continue; }
                pc = 0x55E8E8;
                continue;
            }
            0x55E8E8 => {
                ebx = 0x260000;
                pc = 0x55E8ED;
                continue;
            }
            0x55E8ED => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x55E921; continue; }
                pc = 0x55E8FB;
                continue;
            }
            0x55E8FB => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55E921; continue; }
                pc = 0x55E907;
                continue;
            }
            0x55E907 => {
                ecx = self.m.r32(esi.wrapping_add(0x2DC));
                edx = self.m.r32(esp.wrapping_add(0x34));
                eax = self.m.r32(esp.wrapping_add(0x30));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E91F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55e7b0(&mut r) { self.gen_bt.push(0x55E91F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E8C0, 0x55E91F);
                pc = 0x55E95D;
                continue;
            }
            0x55E921 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                { let v = 0x2BF20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E930);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x55E930); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E8C0, 0x55E930);
                { let v = 0xBB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E93D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x55E93D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E8C0, 0x55E93D);
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E949);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x55E949); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E8C0, 0x55E949);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x669F60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E95A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x55E95A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E8C0, 0x55E95A);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                pc = 0x55E95D;
                continue;
            }
            0x55E95D => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x34));
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x34));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E98B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x55E98B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E8C0, 0x55E98B);
                ecx = self.m.r32(esp.wrapping_add(0x30));
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x524));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55E9AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x55E9AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E8C0, 0x55E9AF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55e9c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55e9c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55E9C0, 0);
        let mut pc = 0x55E9C0u32;
        loop {
            match pc {
            0x55E9C0 => {
                eax = self.m.r32(esi.wrapping_add(0x234));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                let addo = 0x280000;
                eax = eax.wrapping_add(0x280000);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x34), (edx));
                edx = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EA04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x55EA04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E9C0, 0x55EA04);
                eax = self.m.r32(esi.wrapping_add(0x218));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x28C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EA2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x55EA2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E9C0, 0x55EA2B);
                edx = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx;
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x170000;
                ecx = ecx.wrapping_add(0x170000);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x524));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EA63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x55EA63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E9C0, 0x55EA63);
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x24)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64D674; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EA82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x55EA82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E9C0, 0x55EA82);
                eax = self.m.r32(esi.wrapping_add(0x21C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EAA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x55EAA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E9C0, 0x55EAA6);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx;
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x1F0000);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EADD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x55EADD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55E9C0, 0x55EADD);
                edi = self.m.r32(esp);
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

    /// WA 0x55eaf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55eaf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55EAF0, 0);
        let mut pc = 0x55EAF0u32;
        loop {
            match pc {
            0x55EAF0 => {
                fl_a = esp; fl_b = 0x28;
                esp = esp.wrapping_sub(0x28);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xF344));
                fl_a = edx & edx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(0x77AC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(eax.wrapping_add(0x77B4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                self.m.w32(esp.wrapping_add(0x20), (ebp));
                if (fl_a as i32) <= 0 { pc = 0x55EB68; continue; }
                pc = 0x55EB1A;
                continue;
            }
            0x55EB1A => {
                fl_a = self.m.r32(ecx.wrapping_add(0xEF3C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55EB68; continue; }
                pc = 0x55EB23;
                continue;
            }
            0x55EB23 => {
                eax = self.m.r32(eax.wrapping_add(0x730C));
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD927)) as u32)) & 0xFF);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x22C));
                fl_a = 0; fl_b = (((ecx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | ((0u32.wrapping_sub((ecx & 0xFF))) & 0xFF);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(0x2AE);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esi = edi;
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = ecx & 0xA0000;
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = eax; fl_b = 0x560000;
                eax = eax.wrapping_sub(0x560000);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EB68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55e8c0(&mut r) { self.gen_bt.push(0x55EB68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55EB68);
                pc = 0x55EB68;
                continue;
            }
            0x55EB68 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD988)); fl_b = 0x10000;
                if fl_a == fl_b { pc = 0x55ECA2; continue; }
                pc = 0x55EB7E;
                continue;
            }
            0x55EB7E => {
                fl_a = self.m.r32(eax.wrapping_add(0x7648)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55EB97; continue; }
                pc = 0x55EB87;
                continue;
            }
            0x55EB87 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w8(0x6AF358, (0x35) as u8);
                if fl_a != fl_b { pc = 0x55EB9E; continue; }
                pc = 0x55EB97;
                continue;
            }
            0x55EB97 => {
                self.m.w8(0x6AF358, (0x33) as u8);
                pc = 0x55EB9E;
                continue;
            }
            0x55EB9E => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x7648)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55EBC7; continue; }
                pc = 0x55EBAA;
                continue;
            }
            0x55EBAA => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55EBC7; continue; }
                pc = 0x55EBB6;
                continue;
            }
            0x55EBB6 => {
                eax = ebx;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax;
                eax = 0x3A0000;
                pc = 0x55EBD6;
                continue;
            }
            0x55EBC7 => {
                eax = ebx;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax;
                eax = 0x260000;
                pc = 0x55EBD6;
                continue;
            }
            0x55EBD6 => {
                ebp = self.m.r32(ecx.wrapping_add(0x24));
                { let v = (self.m.r32(ebp.wrapping_add(0xD988)) as i32 as f64); self.fpu.push(v); }
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0xF344)); fl_b = ecx;
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x679780; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = (ecx & !0xFF) | ((((fl_a as i32) <= (fl_b as i32)) as u32) & 0xFF);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = (edx & !0xFF) | (((self.m.r8(ebp.wrapping_add(0xD927)) as u32)) & 0xFF);
                esi = eax;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                ecx = ecx & 0x150000;
                fl_a = ecx; fl_b = 0;
                fl_c = (((esi as i32) >> (1 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (1 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                let addo = 0x150000;
                ecx = ecx.wrapping_add(0x150000);
                fl_a = ecx; fl_b = addo;
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                fl_a = 0; fl_b = (((edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | ((0u32.wrapping_sub((edx & 0xFF))) & 0xFF);
                ebx = edi.wrapping_add(0x2C1);
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                edx = edx & 0xA0000;
                fl_a = edx; fl_b = 0;
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                { let v = 0x6AF354; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esi; fl_b = 0x410000;
                esi = esi.wrapping_sub(0x410000);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EC46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x55EC46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55EC46);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7310));
                eax = self.m.r32(eax.wrapping_add(0x7328));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x230));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EC78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x55EC78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55EC78);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EC9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x55EC9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55EC9E);
                ebp = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x55ECA2;
                continue;
            }
            0x55ECA2 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = ebp;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ecx.wrapping_add(0x8150));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0x7324));
                ebx = eax;
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x214));
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(0x279);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD927)) as u32)) & 0xFF);
                fl_c = (((ebx as i32) >> (1 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (1 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_a = 0; fl_b = (((ecx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | ((0u32.wrapping_sub((ecx & 0xFF))) & 0xFF);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx;
                eax = ebp;
                esi = edi;
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = ecx & 0xA0000;
                fl_a = ecx; fl_b = 0;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_a = edx; fl_b = 0x410000;
                edx = edx.wrapping_sub(0x410000);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55ED01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55e8c0(&mut r) { self.gen_bt.push(0x55ED01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55ED01);
                ecx = self.m.r32(edi.wrapping_add(0x134));
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                if fl_a == 0 { pc = 0x55F336; continue; }
                pc = 0x55ED13;
                continue;
            }
            0x55ED13 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD927)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(0x24), (eax));
                if fl_a == fl_b { pc = 0x55EE11; continue; }
                pc = 0x55ED2A;
                continue;
            }
            0x55ED2A => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55EE11; continue; }
                pc = 0x55ED32;
                continue;
            }
            0x55ED32 => {
                ecx = self.m.r32(edi.wrapping_add(0x190));
                esi = ecx;
                esi = esi.wrapping_mul(0x58);
                eax = ebp;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = esi; fl_b = 0x320000;
                esi = esi.wrapping_sub(0x320000);
                fl_a = self.m.r32(eax.wrapping_add(0x7648)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55ED6E; continue; }
                pc = 0x55ED5B;
                continue;
            }
            0x55ED5B => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55ED6E; continue; }
                pc = 0x55ED68;
                continue;
            }
            0x55ED68 => {
                ecx = ecx.wrapping_add(ecx.wrapping_mul(4));
                esi = esi.wrapping_add(ecx.wrapping_mul(4));
                pc = 0x55ED6E;
                continue;
            }
            0x55ED6E => {
                edx = self.m.r32(edi.wrapping_add(0x20C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = edi.wrapping_add(0x238);
                { let v = 0x669F6C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55ED86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x55ED86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55ED86);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a != fl_b { pc = 0x55ED9C; continue; }
                pc = 0x55ED8F;
                continue;
            }
            0x55ED8F => {
                eax = ebp;
                pc = 0x55ED91;
                continue;
            }
            0x55ED91 => {
                self.m.w8(eax, (0x2D) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a == fl_b { pc = 0x55ED91; continue; }
                pc = 0x55ED9C;
                continue;
            }
            0x55ED9C => {
                ecx = self.m.r32(edi.wrapping_add(0x134));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xBB8);
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x730C));
                eax = self.m.r32(eax.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x228));
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EDE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x55EDE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55EDE3);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x524));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_sub(0x3B0000);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EE09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x55EE09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55EE09);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x55EE11;
                continue;
            }
            0x55EE11 => {
                eax = ebp;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax;
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0x260000;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7648)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55EE93; continue; }
                pc = 0x55EE34;
                continue;
            }
            0x55EE34 => {
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55EE93; continue; }
                pc = 0x55EE40;
                continue;
            }
            0x55EE40 => {
                fl_a = self.m.r32(edi.wrapping_add(0x194)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55EE8B; continue; }
                pc = 0x55EE49;
                continue;
            }
            0x55EE49 => {
                fl_a = self.m.r32(edi.wrapping_add(0x174)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55EE8B; continue; }
                pc = 0x55EE52;
                continue;
            }
            0x55EE52 => {
                fl_a = self.m.r32(edi.wrapping_add(0x178)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55EE8B; continue; }
                pc = 0x55EE5B;
                continue;
            }
            0x55EE5B => {
                eax = self.m.r32(edi.wrapping_add(0x190));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & eax;
                fl_a = edx; fl_b = 0;
                eax = 0x3C0000;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = 0x1E0000;
                ebx = ebx.wrapping_add(0x1E0000);
                fl_a = ebx; fl_b = addo;
                ebp = ebx;
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                pc = 0x55EEB3;
                continue;
            }
            0x55EE8B => {
                let addo = 0xFFE20000;
                ebx = ebx.wrapping_add(0xFFE20000);
                fl_a = ebx; fl_b = addo;
                pc = 0x55EEAD;
                continue;
            }
            0x55EE93 => {
                eax = 0x3C0000;
                { let p = (eax as i32 as i64) * (self.m.r32(edi.wrapping_add(0x190)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = 0x1E0000;
                ebx = ebx.wrapping_add(0x1E0000);
                fl_a = ebx; fl_b = addo;
                pc = 0x55EEAD;
                continue;
            }
            0x55EEAD => {
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                ebp = ebx;
                pc = 0x55EEB3;
                continue;
            }
            0x55EEB3 => {
                ebx = self.m.r32(edi.wrapping_add(0x188));
                fl_a = ebx; fl_b = 0x1388;
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x55EEE1; continue; }
                pc = 0x55EEC5;
                continue;
            }
            0x55EEC5 => {
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x55EEE1; continue; }
                pc = 0x55EEDA;
                continue;
            }
            0x55EEDA => {
                esi = 1;
                pc = 0x55EEE3;
                continue;
            }
            0x55EEE1 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55EEE3;
                continue;
            }
            0x55EEE3 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x55EEED; continue; }
                pc = 0x55EEE7;
                continue;
            }
            0x55EEE7 => {
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                pc = 0x55EF1A;
                continue;
            }
            0x55EEED => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EEF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55f480(&mut r) { self.gen_bt.push(0x55EEF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55EEF4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55EF08; continue; }
                pc = 0x55EEF8;
                continue;
            }
            0x55EEF8 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                let addo = 7;
                ecx = ecx.wrapping_add(7);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                pc = 0x55EF16;
                continue;
            }
            0x55EF08 => {
                fl_a = 0; fl_b = esi;
                esi = 0u32.wrapping_sub(esi);
                esi = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                esi = esi & 0xFFFFFFFA;
                fl_a = esi; fl_b = 0;
                let addo = 6;
                esi = esi.wrapping_add(6);
                fl_a = esi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                pc = 0x55EF16;
                continue;
            }
            0x55EF16 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x55EF1A;
                continue;
            }
            0x55EF1A => {
                fl_a = self.m.r32(edi.wrapping_add(0x2D0)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x55EF3B; continue; }
                pc = 0x55EF22;
                continue;
            }
            0x55EF22 => {
                esi = self.m.r32(edi.wrapping_add(0x234));
                eax = ecx;
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EF31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55e650(&mut r) { self.gen_bt.push(0x55EF31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55EF31);
                edx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(edi.wrapping_add(0x2D0), (edx));
                pc = 0x55EF3B;
                continue;
            }
            0x55EF3B => {
                eax = self.m.r32(edi.wrapping_add(0x234));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EF6D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x55EF6D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55EF6D);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(0x7648));
                let addo = 0x10000;
                edx = edx.wrapping_add(0x10000);
                fl_a = edx; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                ebx = ebp.wrapping_add(0x10000);
                if fl_a == 0 { pc = 0x55EFF8; continue; }
                pc = 0x55EF8E;
                continue;
            }
            0x55EF8E => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55EFF8; continue; }
                pc = 0x55EF9A;
                continue;
            }
            0x55EF9A => {
                fl_a = self.m.r32(edi.wrapping_add(0x12C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55EFF8; continue; }
                pc = 0x55EFA3;
                continue;
            }
            0x55EFA3 => {
                fl_a = self.m.r32(edi.wrapping_add(0x14C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55EFF8; continue; }
                pc = 0x55EFAC;
                continue;
            }
            0x55EFAC => {
                fl_a = self.m.r32(edi.wrapping_add(0x174)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55EFF8; continue; }
                pc = 0x55EFB5;
                continue;
            }
            0x55EFB5 => {
                edx = self.m.r32(edi.wrapping_add(0x178));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x55EFF8; continue; }
                pc = 0x55EFBF;
                continue;
            }
            0x55EFBF => {
                { let v = 0x3E8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EFCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x55EFCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55EFCA);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                ecx = edi.wrapping_add(0x28C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EFDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565ad0(&mut r) { self.gen_bt.push(0x55EFDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55EFDB);
                edx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55EFF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55e9c0(&mut r) { self.gen_bt.push(0x55EFF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55EFF1);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55EFF8 => {
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD928)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55F019; continue; }
                pc = 0x55F004;
                continue;
            }
            0x55F004 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55F1FF; continue; }
                pc = 0x55F00C;
                continue;
            }
            0x55F00C => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55F1FF; continue; }
                pc = 0x55F019;
                continue;
            }
            0x55F019 => {
                fl_a = ecx & ecx; fl_b = 0;
                edx = ebp.wrapping_sub(0x50000);
                self.m.w32(esp.wrapping_add(0x24), (edx));
                if fl_a == 0 { pc = 0x55F03E; continue; }
                pc = 0x55F027;
                continue;
            }
            0x55F027 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55F03E; continue; }
                pc = 0x55F030;
                continue;
            }
            0x55F030 => {
                eax = self.m.r32(edi.wrapping_add(0x184));
                { let v = 0x3E8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55F050;
                continue;
            }
            0x55F03E => {
                ecx = self.m.r32(edi.wrapping_add(0x184));
                { let v = 0x3E8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x3E7;
                ecx = ecx.wrapping_add(0x3E7);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55F050;
                continue;
            }
            0x55F050 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F055);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x55F055); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F055);
                ecx = eax;
                self.m.w32(esp.wrapping_add(0x38), (edx));
                eax = 0x88888889;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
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
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_add(0x29D);
                { let v = 0x669F60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F091);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x55F091); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F091);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(0x184)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55F0A1; continue; }
                pc = 0x55F09D;
                continue;
            }
            0x55F09D => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55F0B1;
                continue;
            }
            0x55F0A1 => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F0A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55f480(&mut r) { self.gen_bt.push(0x55F0A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F0A8);
                ebx = eax;
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                ebx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 7;
                ebx = ebx.wrapping_add(7);
                fl_a = ebx; fl_b = addo;
                pc = 0x55F0B1;
                continue;
            }
            0x55F0B1 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7648)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55F1B0; continue; }
                pc = 0x55F0C1;
                continue;
            }
            0x55F0C1 => {
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55F1B0; continue; }
                pc = 0x55F0D1;
                continue;
            }
            0x55F0D1 => {
                eax = self.m.r32(edi.wrapping_add(0x220));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F0F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x55F0F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F0F2);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x2C));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x524));
                let addo = 0x170000;
                edx = edx.wrapping_add(0x170000);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xA0000;
                ebp = ebp.wrapping_add(0xA0000);
                fl_a = ebp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F130);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x55F130); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F130);
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x30)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64D674; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F14F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x55F14F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F14F);
                eax = self.m.r32(edi.wrapping_add(0x224));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F173);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x55F173); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F173);
                edx = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx;
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x1F0000);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F1AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x55F1AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F1AA);
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x55F1FB;
                continue;
            }
            0x55F1B0 => {
                eax = self.m.r32(edi.wrapping_add(0x220));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F1D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x55F1D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F1D1);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_add(0xA0000);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F1FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x55F1FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F1FB);
                pc = 0x55F1FB;
                continue;
            }
            0x55F1FB => {
                ebx = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x55F1FF;
                continue;
            }
            0x55F1FF => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ecx; fl_b = 0x1F40000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55F291; continue; }
                pc = 0x55F20F;
                continue;
            }
            0x55F20F => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x24));
                edx = (self.m.r16(edx.wrapping_add(0xD932)) as u32);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = ((0x8000) & 0xFFFF);
                eax = 0x7FFFFFFF;
                if fl_a < fl_b { pc = 0x55F231; continue; }
                pc = 0x55F228;
                continue;
            }
            0x55F228 => {
                eax = (edx & 0xFFFF);
                eax = eax.wrapping_mul(0x3E8);
                pc = 0x55F231;
                continue;
            }
            0x55F231 => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let v = 0x3E8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F23E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x55F23E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F23E);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esi = edi.wrapping_add(0x28C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x34), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F251);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565ad0(&mut r) { self.gen_bt.push(0x55F251); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F251);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7648)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55F2EB; continue; }
                pc = 0x55F261;
                continue;
            }
            0x55F261 => {
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55F2EB; continue; }
                pc = 0x55F26D;
                continue;
            }
            0x55F26D => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55F272;
                continue;
            }
            0x55F272 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F28A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55e9c0(&mut r) { self.gen_bt.push(0x55F28A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F28A);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55F291 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7648)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55F2C8; continue; }
                pc = 0x55F29D;
                continue;
            }
            0x55F29D => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55F2C8; continue; }
                pc = 0x55F2A9;
                continue;
            }
            0x55F2A9 => {
                { let v = 0x3E8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F2B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x55F2B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F2B4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                ecx = edi.wrapping_add(0x28C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F2C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565ad0(&mut r) { self.gen_bt.push(0x55F2C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F2C5);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55F272;
                continue;
            }
            0x55F2C8 => {
                let addo = 0x3E7;
                ecx = ecx.wrapping_add(0x3E7);
                fl_a = ecx; fl_b = addo;
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (6 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (6 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                esi = edi.wrapping_add(0x28C);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F2EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565ad0(&mut r) { self.gen_bt.push(0x55F2EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F2EB);
                pc = 0x55F2EB;
                continue;
            }
            0x55F2EB => {
                eax = self.m.r32(edi.wrapping_add(0x218));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x28));
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F310);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x55F310); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F310);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F336);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x55F336); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55EAF0, 0x55F336);
                pc = 0x55F336;
                continue;
            }
            0x55F336 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55f340 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55f340(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55F340, 0);
        let mut pc = 0x55F340u32;
        loop {
            match pc {
            0x55F340 => {
                eax = self.m.r32(esi.wrapping_add(0x134));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = eax & eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x55F419; continue; }
                pc = 0x55F354;
                continue;
            }
            0x55F354 => {
                ecx = self.m.r32(esi.wrapping_add(0x138));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ebp = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x524));
                fl_a = ebp & ebp; fl_b = 0;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x524);
                self.m.w32(eax, (0));
                if fl_a == 0 { pc = 0x55F419; continue; }
                pc = 0x55F38D;
                continue;
            }
            0x55F38D => {
                fl_a = ebp; fl_b = 0xE;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55F39B; continue; }
                pc = 0x55F392;
                continue;
            }
            0x55F392 => {
                eax = ebp.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                pc = 0x55F3A3;
                continue;
            }
            0x55F39B => {
                self.m.w32(esp.wrapping_add(0xC), (0xD));
                pc = 0x55F3A3;
                continue;
            }
            0x55F3A3 => {
                eax = self.m.r32(esi.wrapping_add(0x134));
                edi = self.m.r32(esi.wrapping_add(0x138));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edi = edi.wrapping_mul(0x9C);
                edx = eax;
                eax = eax.wrapping_mul(0xBB8);
                edx = edx.wrapping_mul(0x51C);
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                edx = edi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4108);
                edi = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ebx = (self.m.r8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                eax = self.m.r32(ecx.wrapping_add(0x18));
                let addo = 0x6A4;
                edi = edi.wrapping_add(0x6A4);
                fl_a = edi; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x11;
                ebx = ebx.wrapping_add(0x11);
                fl_a = ebx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F3F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x55F3F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F340, 0x55F3F4);
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 5;
                eax = eax.wrapping_add(5);
                fl_a = eax; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = !eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F40D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5481e0(&mut r) { self.gen_bt.push(0x55F40D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F340, 0x55F40D);
                eax = 1;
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
            0x55F419 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x55f430 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55f430(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55F430, 0);
        let mut pc = 0x55F430u32;
        loop {
            match pc {
            0x55F430 => {
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD943)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55F477; continue; }
                pc = 0x55F43F;
                continue;
            }
            0x55F43F => {
                edx = self.m.r32(eax.wrapping_add(0x12C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edx.wrapping_mul(0x51C);
                esi = self.m.r32(eax.wrapping_add(0x130));
                esi = esi.wrapping_mul(0x9C);
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x55F474; continue; }
                pc = 0x55F465;
                continue;
            }
            0x55F465 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F46A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55f480(&mut r) { self.gen_bt.push(0x55F46A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F430, 0x55F46A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55F474; continue; }
                pc = 0x55F46E;
                continue;
            }
            0x55F46E => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55F474 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55F477 => {
                pc = 0x55F480;
                continue;
            }
            0x55F480 => {
                fl_a = self.m.r32(eax.wrapping_add(0x150)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55F4E3; continue; }
                pc = 0x55F489;
                continue;
            }
            0x55F489 => {
                fl_a = self.m.r32(eax.wrapping_add(0x174)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55F4E3; continue; }
                pc = 0x55F492;
                continue;
            }
            0x55F492 => {
                fl_a = self.m.r32(eax.wrapping_add(0x178)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55F4E3; continue; }
                pc = 0x55F49B;
                continue;
            }
            0x55F49B => {
                ecx = self.m.r32(eax.wrapping_add(0x12C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55F4E3; continue; }
                pc = 0x55F4A5;
                continue;
            }
            0x55F4A5 => {
                fl_a = self.m.r32(eax.wrapping_add(0x164)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55F4E3; continue; }
                pc = 0x55F4AE;
                continue;
            }
            0x55F4AE => {
                edx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(esi.wrapping_add(0xD943)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x55F4DD; continue; }
                pc = 0x55F4BF;
                continue;
            }
            0x55F4BF => {
                eax = self.m.r32(eax.wrapping_add(0x130));
                ecx = ecx.wrapping_mul(0x51C);
                eax = eax.wrapping_mul(0x9C);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55F4E3; continue; }
                pc = 0x55F4DD;
                continue;
            }
            0x55F4DD => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55F4E3 => {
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

    /// WA 0x55f480 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55f480(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55F480, 0);
        let mut pc = 0x55F480u32;
        loop {
            match pc {
            0x55F480 => {
                fl_a = self.m.r32(eax.wrapping_add(0x150)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55F4E3; continue; }
                pc = 0x55F489;
                continue;
            }
            0x55F489 => {
                fl_a = self.m.r32(eax.wrapping_add(0x174)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55F4E3; continue; }
                pc = 0x55F492;
                continue;
            }
            0x55F492 => {
                fl_a = self.m.r32(eax.wrapping_add(0x178)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55F4E3; continue; }
                pc = 0x55F49B;
                continue;
            }
            0x55F49B => {
                ecx = self.m.r32(eax.wrapping_add(0x12C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55F4E3; continue; }
                pc = 0x55F4A5;
                continue;
            }
            0x55F4A5 => {
                fl_a = self.m.r32(eax.wrapping_add(0x164)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55F4E3; continue; }
                pc = 0x55F4AE;
                continue;
            }
            0x55F4AE => {
                edx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(esi.wrapping_add(0xD943)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x55F4DD; continue; }
                pc = 0x55F4BF;
                continue;
            }
            0x55F4BF => {
                eax = self.m.r32(eax.wrapping_add(0x130));
                ecx = ecx.wrapping_mul(0x51C);
                eax = eax.wrapping_mul(0x9C);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55F4E3; continue; }
                pc = 0x55F4DD;
                continue;
            }
            0x55F4DD => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55F4E3 => {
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

    /// WA 0x55f4f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55f4f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55F4F0, 0);
        let mut pc = 0x55F4F0u32;
        loop {
            match pc {
            0x55F4F0 => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ecx = 0x10000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F520);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x55F520); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F4F0, 0x55F520);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// 0x55F530 (stdcall root): headful turn checks
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55f530(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55F530, 0);
        let mut pc = 0x55F530u32;
        loop {
            match pc {
            0x55F530 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(edi.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55F583; continue; }
                pc = 0x55F542;
                continue;
            }
            0x55F542 => {
                fl_a = self.m.r32(edi.wrapping_add(0x98AC)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x55F5ED; continue; }
                pc = 0x55F550;
                continue;
            }
            0x55F550 => {
                edx = (((self.m.r16(edi.wrapping_add(0x777A)) as u32) as u16 as i16 as i32) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55F582; continue; }
                pc = 0x55F55D;
                continue;
            }
            0x55F55D => {
                esi = self.m.r32(ebx.wrapping_add(0x2CC));
                ecx = edi.wrapping_add(0x775A);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55F570;
                continue;
            }
            0x55F570 => {
                ebp = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebp; fl_b = esi;
                if fl_a == fl_b { pc = 0x55F588; continue; }
                pc = 0x55F577;
                continue;
            }
            0x55F577 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55F570; continue; }
                pc = 0x55F581;
                continue;
            }
            0x55F581 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x55F582;
                continue;
            }
            0x55F582 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x55F583;
                continue;
            }
            0x55F583 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55F588 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55F581; continue; }
                pc = 0x55F58C;
                continue;
            }
            0x55F58C => {
                fl_a = self.m.r32(edi.wrapping_add(0x98B0)); fl_b = eax;
                if fl_a != fl_b { pc = 0x55F581; continue; }
                pc = 0x55F594;
                continue;
            }
            0x55F594 => {
                eax = edi;
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x35; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F5A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55F5A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F530, 0x55F5A1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55F581; continue; }
                pc = 0x55F5A5;
                continue;
            }
            0x55F5A5 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x98B0), (1));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(edx.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55F5C7; continue; }
                pc = 0x55F5BB;
                continue;
            }
            0x55F5BB => {
                eax = edx;
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x2C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F5C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55F5C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F530, 0x55F5C7);
                pc = 0x55F5C7;
                continue;
            }
            0x55F5C7 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xD988));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x72DC), (edx));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x72D8), (0x10000));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55F5ED => {
                fl_a = self.m.r32(edi.wrapping_add(0x98A4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55F582; continue; }
                pc = 0x55F5F6;
                continue;
            }
            0x55F5F6 => {
                esi = self.m.r32(ebx.wrapping_add(0x2CC));
                edx = edi.wrapping_add(0x7718);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F607);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525fd0(&mut r) { self.gen_bt.push(0x55F607); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F530, 0x55F607);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55F582; continue; }
                pc = 0x55F60F;
                continue;
            }
            0x55F60F => {
                fl_a = self.m.r32(edi.wrapping_add(0x72E8)); fl_b = eax;
                if fl_a != fl_b { pc = 0x55F582; continue; }
                pc = 0x55F61B;
                continue;
            }
            0x55F61B => {
                ecx = edi;
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x2F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F628);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55F628); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F530, 0x55F628);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55F582; continue; }
                pc = 0x55F630;
                continue;
            }
            0x55F630 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x72E8), (1));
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

    /// WA 0x55f650 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55f650(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55F650, 0);
        let mut pc = 0x55F650u32;
        loop {
            match pc {
            0x55F650 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(edi.wrapping_add(0x1C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55F71F; continue; }
                pc = 0x55F661;
                continue;
            }
            0x55F661 => {
                fl_a = self.m.r32(edi.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55F71F; continue; }
                pc = 0x55F66E;
                continue;
            }
            0x55F66E => {
                fl_a = self.m.r32(edi.wrapping_add(0x98A4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55F71F; continue; }
                pc = 0x55F67B;
                continue;
            }
            0x55F67B => {
                fl_a = self.m.r32(esi.wrapping_add(0x134)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55F71F; continue; }
                pc = 0x55F688;
                continue;
            }
            0x55F688 => {
                eax = edi;
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xD92C)) as u32);
                fl_a = self.m.r32(eax.wrapping_add(0x4628)); fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55F6DA; continue; }
                pc = 0x55F69C;
                continue;
            }
            0x55F69C => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r16(ecx.wrapping_add(0xD92A)) as u32);
                fl_a = self.m.r32(eax.wrapping_add(0x462C)); fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55F6DA; continue; }
                pc = 0x55F6AE;
                continue;
            }
            0x55F6AE => {
                eax = self.m.r32(edi.wrapping_add(0x462C));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55F71F; continue; }
                pc = 0x55F6B8;
                continue;
            }
            0x55F6B8 => {
                fl_a = self.m.r32(edi.wrapping_add(0x72E8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55F6F9; continue; }
                pc = 0x55F6C1;
                continue;
            }
            0x55F6C1 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55F71F; continue; }
                pc = 0x55F6C5;
                continue;
            }
            0x55F6C5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F6CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55cc40(&mut r) { self.gen_bt.push(0x55F6CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F650, 0x55F6CA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55F71F; continue; }
                pc = 0x55F6CE;
                continue;
            }
            0x55F6CE => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD92C)) as u32)) & 0xFF); fl_b = ((0x14) & 0xFF);
                if fl_a >= fl_b { pc = 0x55F71F; continue; }
                pc = 0x55F6DA;
                continue;
            }
            0x55F6DA => {
                fl_a = self.m.r32(edi.wrapping_add(0x72E8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55F6F9; continue; }
                pc = 0x55F6E3;
                continue;
            }
            0x55F6E3 => {
                eax = edi;
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x9898));
                ecx = ecx.wrapping_sub(self.m.r32(eax.wrapping_add(0x9898)));
                fl_a = ecx; fl_b = 0x3E8;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x55F71F; continue; }
                pc = 0x55F6F9;
                continue;
            }
            0x55F6F9 => {
                edx = edi;
                self.m.w32(edx.wrapping_add(0x98A4), (0));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x98A8), (1));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x72E8), (0));
                pc = 0x55F71F;
                continue;
            }
            0x55F71F => {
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

    /// WA 0x55f730 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55f730(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55F730, 0);
        let mut pc = 0x55F730u32;
        loop {
            match pc {
            0x55F730 => {
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0x15;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F741);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x55F741); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F730, 0x55F741);
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0xC));
                ecx = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F758);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55F758); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F730, 0x55F758);
                eax = self.m.r32(esp.wrapping_add(8));
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55f770 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55f770(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55F770, 0);
        let mut pc = 0x55F770u32;
        loop {
            match pc {
            0x55F770 => {
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0xC), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F78A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x55F78A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F770, 0x55F78A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55F7A4; continue; }
                pc = 0x55F78E;
                continue;
            }
            0x55F78E => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F7A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55F7A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F770, 0x55F7A4);
                pc = 0x55F7A4;
                continue;
            }
            0x55F7A4 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edi = self.m.r32(eax.wrapping_add(0x5E0));
                eax = self.m.r32(eax.wrapping_add(0x77C0));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = eax;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                fl_c = (((ecx as i32) >> (1 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (1 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F7C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547e70(&mut r) { self.gen_bt.push(0x55F7C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F770, 0x55F7C8);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xD93D)) as u32);
                edi = 8;
                self.m.w32(esp.wrapping_add(8), (edx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = edi.wrapping_add(0xC);
                self.m.w32(esp.wrapping_add(0x10), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F7ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x55F7ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F770, 0x55F7ED);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55F807; continue; }
                pc = 0x55F7F1;
                continue;
            }
            0x55F7F1 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x59; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F807);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55F807); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F770, 0x55F807);
                pc = 0x55F807;
                continue;
            }
            0x55F807 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0xC), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F816);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x55F816); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F770, 0x55F816);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55F830; continue; }
                pc = 0x55F81A;
                continue;
            }
            0x55F81A => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F830);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55F830); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F770, 0x55F830);
                pc = 0x55F830;
                continue;
            }
            0x55F830 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F844);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x55F844); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F770, 0x55F844);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r16(ecx.wrapping_add(0xD93E)) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                if (fl_a as u16 as i16) <= (fl_b as u16 as i16) { pc = 0x55F8A9; continue; }
                pc = 0x55F854;
                continue;
            }
            0x55F854 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (((self.m.r16(edx.wrapping_add(0xD93E)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(esp.wrapping_add(8), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xA8;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x14), (0));
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(2);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F88F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x55F88F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F770, 0x55F88F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55F8A9; continue; }
                pc = 0x55F893;
                continue;
            }
            0x55F893 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x51; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F8A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55F8A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F770, 0x55F8A9);
                pc = 0x55F8A9;
                continue;
            }
            0x55F8A9 => {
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

    /// WA 0x55f8c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55f8c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55F8C0, 0);
        let mut pc = 0x55F8C0u32;
        loop {
            match pc {
            0x55F8C0 => {
                edx = self.m.r32(esi.wrapping_add(0x12C));
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = ebp;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x55FD90; continue; }
                pc = 0x55F8D9;
                continue;
            }
            0x55F8D9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x55F8F7; continue; }
                pc = 0x55F8E1;
                continue;
            }
            0x55F8E1 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1E4;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55FD90; continue; }
                pc = 0x55F8F7;
                continue;
            }
            0x55F8F7 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x51C);
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                ecx = ecx.wrapping_mul(0x238);
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x6704)); fl_b = ebp;
                ecx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4628);
                if fl_a == fl_b { pc = 0x55F939; continue; }
                pc = 0x55F91D;
                continue;
            }
            0x55F91D => {
                fl_a = self.m.r32(eax.wrapping_add(0x7234)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x55F9D3; continue; }
                pc = 0x55F929;
                continue;
            }
            0x55F929 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7250)); fl_b = 0x1E4;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55F9D3; continue; }
                pc = 0x55F939;
                continue;
            }
            0x55F939 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x1FC0)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x55F9D3; continue; }
                pc = 0x55F945;
                continue;
            }
            0x55F945 => {
                ecx = self.m.r32(eax.wrapping_add(0x510));
                ecx = self.m.r32(ecx.wrapping_add(0x79AC));
                ebx = self.m.r32(eax.wrapping_add(0x24));
                edi = 1;
                edi = edi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edi; fl_b = 0;
                fl_a = (((self.m.r8(ebx.wrapping_add(0xD9AD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4628));
                if fl_a == fl_b { pc = 0x55F96F; continue; }
                pc = 0x55F96B;
                continue;
            }
            0x55F96B => {
                fl_a = edi & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x55F9D3; continue; }
                pc = 0x55F96F;
                continue;
            }
            0x55F96F => {
                ecx = ecx | edi;
                fl_a = ecx; fl_b = 0;
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4628), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9AD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55F99C; continue; }
                pc = 0x55F987;
                continue;
            }
            0x55F987 => {
                ecx = eax.wrapping_add(0x4628);
                eax = self.m.r32(esi.wrapping_add(0x12C));
                { let v = 0x43; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55F99A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522680(&mut r) { self.gen_bt.push(0x55F99A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F8C0, 0x55F99A);
                pc = 0x55F9BC;
                continue;
            }
            0x55F99C => {
                ecx = self.m.r32(esi.wrapping_add(0x12C));
                ecx = ecx.wrapping_mul(0x51C);
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                edx = edx.wrapping_mul(0x238);
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x65E8), (ebp));
                pc = 0x55F9BC;
                continue;
            }
            0x55F9BC => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x548));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x55F9D3; continue; }
                pc = 0x55F9C9;
                continue;
            }
            0x55F9C9 => {
                self.m.w32(eax.wrapping_add(0x1CC), (1));
                pc = 0x55F9D3;
                continue;
            }
            0x55F9D3 => {
                edx = self.m.r32(esi.wrapping_add(0x12C));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x51C);
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                ecx = ecx.wrapping_mul(0x238);
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x6708)); fl_b = ebp;
                ecx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4628);
                if fl_a == fl_b { pc = 0x55FA1B; continue; }
                pc = 0x55F9FF;
                continue;
            }
            0x55F9FF => {
                fl_a = self.m.r32(eax.wrapping_add(0x7234)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x55FAB5; continue; }
                pc = 0x55FA0B;
                continue;
            }
            0x55FA0B => {
                fl_a = self.m.r32(eax.wrapping_add(0x7250)); fl_b = 0x1E4;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55FAB5; continue; }
                pc = 0x55FA1B;
                continue;
            }
            0x55FA1B => {
                fl_a = self.m.r32(ecx.wrapping_add(0x1FC4)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x55FAB5; continue; }
                pc = 0x55FA27;
                continue;
            }
            0x55FA27 => {
                ecx = self.m.r32(eax.wrapping_add(0x510));
                ecx = self.m.r32(ecx.wrapping_add(0x7B7C));
                ebx = self.m.r32(eax.wrapping_add(0x24));
                edi = 1;
                edi = edi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edi; fl_b = 0;
                fl_a = (((self.m.r8(ebx.wrapping_add(0xD9AD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4628));
                if fl_a == fl_b { pc = 0x55FA51; continue; }
                pc = 0x55FA4D;
                continue;
            }
            0x55FA4D => {
                fl_a = edi & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x55FAB5; continue; }
                pc = 0x55FA51;
                continue;
            }
            0x55FA51 => {
                ecx = ecx | edi;
                fl_a = ecx; fl_b = 0;
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4628), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9AD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55FA7E; continue; }
                pc = 0x55FA69;
                continue;
            }
            0x55FA69 => {
                ecx = eax.wrapping_add(0x4628);
                eax = self.m.r32(esi.wrapping_add(0x12C));
                { let v = 0x44; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55FA7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522680(&mut r) { self.gen_bt.push(0x55FA7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F8C0, 0x55FA7C);
                pc = 0x55FA9E;
                continue;
            }
            0x55FA7E => {
                ecx = self.m.r32(esi.wrapping_add(0x12C));
                ecx = ecx.wrapping_mul(0x51C);
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                edx = edx.wrapping_mul(0x238);
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x65EC), (ebp));
                pc = 0x55FA9E;
                continue;
            }
            0x55FA9E => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x548));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x55FAB5; continue; }
                pc = 0x55FAAB;
                continue;
            }
            0x55FAAB => {
                self.m.w32(eax.wrapping_add(0x1CC), (1));
                pc = 0x55FAB5;
                continue;
            }
            0x55FAB5 => {
                ecx = self.m.r32(esi.wrapping_add(0x12C));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                edx = edx.wrapping_mul(0x238);
                fl_a = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x670C)); fl_b = ebp;
                edx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4628);
                if fl_a == fl_b { pc = 0x55FAFD; continue; }
                pc = 0x55FAE1;
                continue;
            }
            0x55FAE1 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7234)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x55FCA4; continue; }
                pc = 0x55FAED;
                continue;
            }
            0x55FAED => {
                fl_a = self.m.r32(eax.wrapping_add(0x7250)); fl_b = 0x1E4;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55FCA4; continue; }
                pc = 0x55FAFD;
                continue;
            }
            0x55FAFD => {
                ebx = self.m.r32(edx.wrapping_add(0x1FC8));
                fl_a = ebx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x55FCA4; continue; }
                pc = 0x55FB0B;
                continue;
            }
            0x55FB0B => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9AD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55FB42; continue; }
                pc = 0x55FB17;
                continue;
            }
            0x55FB17 => {
                ecx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                ecx = ecx.wrapping_mul(0x238);
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x65F0), (ebp));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x548));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x55FB42; continue; }
                pc = 0x55FB38;
                continue;
            }
            0x55FB38 => {
                self.m.w32(eax.wrapping_add(0x1CC), (1));
                pc = 0x55FB42;
                continue;
            }
            0x55FB42 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD9AF)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x55FB61; continue; }
                pc = 0x55FB52;
                continue;
            }
            0x55FB52 => {
                edi = (eax & 0xFF);
                fl_a = self.m.r32(esi.wrapping_add(0x1E4)); fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55FCA4; continue; }
                pc = 0x55FB61;
                continue;
            }
            0x55FB61 => {
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1EE;
                edi = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55FB76; continue; }
                pc = 0x55FB6F;
                continue;
            }
            0x55FB6F => {
                edi = 1;
                pc = 0x55FB94;
                continue;
            }
            0x55FB76 => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x55FB94; continue; }
                pc = 0x55FB7A;
                continue;
            }
            0x55FB7A => {
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55FB8B; continue; }
                pc = 0x55FB7E;
                continue;
            }
            0x55FB7E => {
                ecx = (eax & 0xFF);
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x1E4));
                ecx = ecx.wrapping_sub(self.m.r32(esi.wrapping_add(0x1E4)));
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55FB94; continue; }
                pc = 0x55FB8B;
                continue;
            }
            0x55FB8B => {
                edi = (eax & 0xFF);
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0x1E4));
                edi = edi.wrapping_sub(self.m.r32(esi.wrapping_add(0x1E4)));
                pc = 0x55FB94;
                continue;
            }
            0x55FB94 => {
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x1E4)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x1E4), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1E4)); fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                ebp = self.m.r32(esi.wrapping_add(0x1E4));
                if (fl_a as i32) >= 0 { pc = 0x55FBBB; continue; }
                pc = 0x55FBA5;
                continue;
            }
            0x55FBA5 => {
                fl_a = self.m.r32(esi.wrapping_add(0x178)); fl_b = 0;
                eax = 0x7FFFFFFF;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55FC0B; continue; }
                pc = 0x55FBB3;
                continue;
            }
            0x55FBB3 => {
                self.m.w32(esi.wrapping_add(0x178), (eax));
                pc = 0x55FC0B;
                continue;
            }
            0x55FBBB => {
                edx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xD2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55FBE0; continue; }
                pc = 0x55FBCA;
                continue;
            }
            0x55FBCA => {
                ecx = self.m.r32(esi.wrapping_add(0x178));
                eax = ecx;
                eax = eax.wrapping_mul(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x55FBD6)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x178), (eax));
                pc = 0x55FBE0;
                continue;
            }
            0x55FBE0 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x2B;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55FBFB; continue; }
                pc = 0x55FBEF;
                continue;
            }
            0x55FBEF => {
                fl_a = self.m.r32(esi.wrapping_add(0x188)); fl_b = 0x1F40000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55FC11; continue; }
                pc = 0x55FBFB;
                continue;
            }
            0x55FBFB => {
                ecx = self.m.r32(esi.wrapping_add(0x18C));
                eax = ecx;
                eax = eax.wrapping_mul(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x55FC07)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                pc = 0x55FC0B;
                continue;
            }
            0x55FC0B => {
                self.m.w32(esi.wrapping_add(0x18C), (eax));
                pc = 0x55FC11;
                continue;
            }
            0x55FC11 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1E4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55FC4D; continue; }
                pc = 0x55FC23;
                continue;
            }
            0x55FC23 => {
                edx = self.m.r32(esi.wrapping_add(0x12C));
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = esi;
                self.m.w32(esp.wrapping_add(0x24), (edx));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55FC4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x55FC4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F8C0, 0x55FC4D);
                pc = 0x55FC4D;
                continue;
            }
            0x55FC4D => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = edi.wrapping_sub(1);
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x1E4)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x1E4), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1E4)); fl_b = addo;
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9AD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55FCA2; continue; }
                pc = 0x55FC65;
                continue;
            }
            0x55FC65 => {
                fl_a = ebx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55FCA2; continue; }
                pc = 0x55FC69;
                continue;
            }
            0x55FC69 => {
                ecx = self.m.r32(esi.wrapping_add(0x12C));
                ecx = ecx.wrapping_mul(0x51C);
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                edx = edx.wrapping_mul(0x238);
                fl_a = ebx; fl_b = edi;
                ebx = ebx.wrapping_sub(edi);
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x65F0), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x548));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55FCA2; continue; }
                pc = 0x55FC98;
                continue;
            }
            0x55FC98 => {
                self.m.w32(eax.wrapping_add(0x1CC), (1));
                pc = 0x55FCA2;
                continue;
            }
            0x55FCA2 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55FCA4;
                continue;
            }
            0x55FCA4 => {
                ecx = self.m.r32(esi.wrapping_add(0x12C));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                edx = edx.wrapping_mul(0x238);
                fl_a = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x6710)); fl_b = ebp;
                edx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4628);
                if fl_a == fl_b { pc = 0x55FCEC; continue; }
                pc = 0x55FCD0;
                continue;
            }
            0x55FCD0 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7234)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x55FD90; continue; }
                pc = 0x55FCDC;
                continue;
            }
            0x55FCDC => {
                fl_a = self.m.r32(eax.wrapping_add(0x7250)); fl_b = 0x1E4;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55FD90; continue; }
                pc = 0x55FCEC;
                continue;
            }
            0x55FCEC => {
                fl_a = self.m.r32(edx.wrapping_add(0x1FCC)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x55FD90; continue; }
                pc = 0x55FCF8;
                continue;
            }
            0x55FCF8 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9AD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55FD32; continue; }
                pc = 0x55FD04;
                continue;
            }
            0x55FD04 => {
                ecx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                ecx = ecx.wrapping_mul(0x238);
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x65F4), (ebp));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x548));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x55FD32; continue; }
                pc = 0x55FD25;
                continue;
            }
            0x55FD25 => {
                edx = 1;
                self.m.w32(eax.wrapping_add(0x1CC), (edx));
                pc = 0x55FD37;
                continue;
            }
            0x55FD32 => {
                edx = 1;
                pc = 0x55FD37;
                continue;
            }
            0x55FD37 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1E8)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x55FD90; continue; }
                pc = 0x55FD3F;
                continue;
            }
            0x55FD3F => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x1DC), (ebp));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (self.m.r16(ecx.wrapping_add(0xD968)) as u32);
                self.m.w32(esi.wrapping_add(0x1E0), (ecx));
                self.m.w32(esi.wrapping_add(0x1E8), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9AD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55FD90; continue; }
                pc = 0x55FD6A;
                continue;
            }
            0x55FD6A => {
                ecx = eax.wrapping_add(0x4628);
                eax = self.m.r32(esi.wrapping_add(0x12C));
                { let v = 0x46; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55FD7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522680(&mut r) { self.gen_bt.push(0x55FD7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55F8C0, 0x55FD7D);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x548));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x55FD90; continue; }
                pc = 0x55FD8A;
                continue;
            }
            0x55FD8A => {
                self.m.w32(eax.wrapping_add(0x1CC), (edx));
                pc = 0x55FD90;
                continue;
            }
            0x55FD90 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x55fda0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55fda0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55FDA0, 0);
        let mut pc = 0x55FDA0u32;
        loop {
            match pc {
            0x55FDA0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x414;
                esp = esp.wrapping_sub(0x414);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x14;
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x5D4)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x5D4), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x5D4)); fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55FDC7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55f480(&mut r) { self.gen_bt.push(0x55FDC7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x55FDC7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55FE77; continue; }
                pc = 0x55FDCF;
                continue;
            }
            0x55FDCF => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x18C)); fl_b = edi;
                if fl_a == fl_b { pc = 0x55FE1D; continue; }
                pc = 0x55FDD9;
                continue;
            }
            0x55FDD9 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x108)); fl_b = edi;
                if fl_a != fl_b { pc = 0x55FE00; continue; }
                pc = 0x55FDE1;
                continue;
            }
            0x55FDE1 => {
                eax = self.m.r32(ebx.wrapping_add(0x12C));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0x2D4)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0x2D4), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x2D4)); fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x7EA4)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x7EA4), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x7EA4)); fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x7EA4);
                pc = 0x55FE00;
                continue;
            }
            0x55FE00 => {
                let addo = 0xFFFFFFEC;
                { let v = (self.m.r32(ebx.wrapping_add(0x18C)).wrapping_add(0xFFFFFFEC)); self.m.w32(ebx.wrapping_add(0x18C), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x18C)); fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x18C)); fl_b = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x55FE1D; continue; }
                pc = 0x55FE0F;
                continue;
            }
            0x55FE0F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x18C), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55FE1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55f4f0(&mut r) { self.gen_bt.push(0x55FE1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x55FE1D);
                pc = 0x55FE1D;
                continue;
            }
            0x55FE1D => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x5D8)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x5D8), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x5D8)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x184));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x55FE77; continue; }
                pc = 0x55FE30;
                continue;
            }
            0x55FE30 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x108)); fl_b = edi;
                if fl_a != fl_b { pc = 0x55FE77; continue; }
                pc = 0x55FE38;
                continue;
            }
            0x55FE38 => {
                let addo = 0xFFFFFFEC;
                eax = eax.wrapping_add(0xFFFFFFEC);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edi;
                self.m.w32(ebx.wrapping_add(0x184), (eax));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x55FE77; continue; }
                pc = 0x55FE45;
                continue;
            }
            0x55FE45 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x184), (edi));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD941)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55FE77; continue; }
                pc = 0x55FE5A;
                continue;
            }
            0x55FE5A => {
                esi = self.m.r32(ecx.wrapping_add(0x64D8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55FE65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x55FE65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x55FE65);
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = esi as u64; if d == 0 { return Err(Gap::Insn(0x55FE6C)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x154), (edx));
                pc = 0x55FE77;
                continue;
            }
            0x55FE77 => {
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55FE7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55e760(&mut r) { self.gen_bt.push(0x55FE7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x55FE7E);
                esi = self.m.r32(ebx.wrapping_add(0x18C));
                ecx = self.m.r32(ebx.wrapping_add(0x188));
                fl_a = esi; fl_b = ecx;
                if fl_a == fl_b { pc = 0x55FEB8; continue; }
                pc = 0x55FE8E;
                continue;
            }
            0x55FE8E => {
                eax = esi;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x55FE9C; continue; }
                pc = 0x55FE94;
                continue;
            }
            0x55FE94 => {
                self.m.w32(ebx.wrapping_add(0x188), (esi));
                pc = 0x55FEB8;
                continue;
            }
            0x55FE9C => {
                edx = eax.wrapping_add(9);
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
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x188), (eax));
                pc = 0x55FEB8;
                continue;
            }
            0x55FEB8 => {
                fl_a = esi; fl_b = 0x1388;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55FF8C; continue; }
                pc = 0x55FEC4;
                continue;
            }
            0x55FEC4 => {
                ecx = self.m.r32(ebx.wrapping_add(0x12C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55FF8C; continue; }
                pc = 0x55FED2;
                continue;
            }
            0x55FED2 => {
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (6 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (6 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edi = edx;
                fl_c = (edi >> (31 - 1)) & 1;
                edi = (edi >> (0x1F & 31));
                fl_a = edi; fl_b = 0;
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x16C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55FF1C; continue; }
                pc = 0x55FEEC;
                continue;
            }
            0x55FEEC => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xF0);
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x774C));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55FF10);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x55FF10); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x55FF10);
                self.m.w32(ebx.wrapping_add(0x16C), (1));
                pc = 0x55FF41;
                continue;
            }
            0x55FF1C => {
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(0x180));
                if fl_a == fl_b { pc = 0x55FF41; continue; }
                pc = 0x55FF24;
                continue;
            }
            0x55FF24 => {
                ecx = esi.wrapping_add(0x3E7);
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55FF41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55f4f0(&mut r) { self.gen_bt.push(0x55FF41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x55FF41);
                pc = 0x55FF41;
                continue;
            }
            0x55FF41 => {
                esi = self.m.r32(ebx.wrapping_add(0x18C));
                ecx = esi.wrapping_add(0x3E7);
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                ecx = 0x32;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x666);
                let addo = ecx;
                { let v = (self.m.r32(ebx.wrapping_add(0x198)).wrapping_add(ecx)); self.m.w32(ebx.wrapping_add(0x198), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x198)); fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x180), (edi));
                pc = 0x55FF96;
                continue;
            }
            0x55FF8C => {
                let addo = 0x666;
                { let v = (self.m.r32(ebx.wrapping_add(0x198)).wrapping_add(0x666)); self.m.w32(ebx.wrapping_add(0x198), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x198)); fl_b = addo;
                pc = 0x55FF96;
                continue;
            }
            0x55FF96 => {
                edi = self.m.r32(ebx.wrapping_add(0x194));
                ecx = self.m.r32(ebx.wrapping_add(0x190));
                eax = edi;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0xCCC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55FFD2; continue; }
                pc = 0x55FFB2;
                continue;
            }
            0x55FFB2 => {
                fl_a = ecx; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55FFC4; continue; }
                pc = 0x55FFB6;
                continue;
            }
            0x55FFB6 => {
                let addo = 0xCCC;
                ecx = ecx.wrapping_add(0xCCC);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x190), (ecx));
                pc = 0x55FFD8;
                continue;
            }
            0x55FFC4 => {
                let addo = 0xFFFFF334;
                ecx = ecx.wrapping_add(0xFFFFF334);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x190), (ecx));
                pc = 0x55FFD8;
                continue;
            }
            0x55FFD2 => {
                self.m.w32(ebx.wrapping_add(0x190), (edi));
                pc = 0x55FFD8;
                continue;
            }
            0x55FFD8 => {
                edi = self.m.r32(ebx.wrapping_add(0x12C));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5602CE; continue; }
                pc = 0x55FFE6;
                continue;
            }
            0x55FFE6 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5602CE; continue; }
                pc = 0x55FFEE;
                continue;
            }
            0x55FFEE => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55FFF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55f430(&mut r) { self.gen_bt.push(0x55FFF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x55FFF5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5602CE; continue; }
                pc = 0x55FFFD;
                continue;
            }
            0x55FFFD => {
                eax = self.m.r32(ebx.wrapping_add(0x130));
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x9C);
                edx = edi;
                edx = edx.wrapping_mul(0x51C);
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4090));
                fl_a = ecx; fl_b = 0x64;
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4090);
                if fl_a != fl_b { pc = 0x560199; continue; }
                pc = 0x56002D;
                continue;
            }
            0x56002D => {
                ecx = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56005E; continue; }
                pc = 0x560039;
                continue;
            }
            0x560039 => {
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x53F320; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56004C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f790(&mut r) { self.gen_bt.push(0x56004C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x56004C);
                esi = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esp.wrapping_add(0x10));
                eax = 1;
                pc = 0x5600F6;
                continue;
            }
            0x56005E => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560073);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f630(&mut r) { self.gen_bt.push(0x560073); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560073);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5600EC; continue; }
                pc = 0x560077;
                continue;
            }
            0x560077 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56008C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f630(&mut r) { self.gen_bt.push(0x56008C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x56008C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5600EC; continue; }
                pc = 0x560090;
                continue;
            }
            0x560090 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x777C)); fl_b = eax;
                if fl_a == fl_b { pc = 0x5600B9; continue; }
                pc = 0x56009B;
                continue;
            }
            0x56009B => {
                eax = self.m.r32(ecx.wrapping_add(0x77C0));
                esi = self.m.r32(ecx.wrapping_add(0x5E4));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = eax;
                let addo = 0x40;
                esi = esi.wrapping_add(0x40);
                fl_a = esi; fl_b = addo;
                fl_c = (((edi as i32) >> (1 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (1 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_c = ((esi as u64) >> (32 - 16)) as u32 & 1;
                esi = esi.wrapping_shl(0x10 & 31);
                fl_a = esi; fl_b = 0;
                pc = 0x5600F4;
                continue;
            }
            0x5600B9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5600BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x5600BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5600BE);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(ecx.wrapping_add(0x77C0)) as u64; if d == 0 { return Err(Gap::Insn(0x5600C8)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(ecx.wrapping_add(0x77C4));
                eax = eax.wrapping_mul(0xFFFF0000);
                edi = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                esi = eax;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                fl_c = (((esi as i32) >> (2 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (2 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                pc = 0x5600F4;
                continue;
            }
            0x5600EC => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x5600F4;
                continue;
            }
            0x5600F4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5600F6;
                continue;
            }
            0x5600F6 => {
                ecx = self.m.r32(ebx.wrapping_add(0x12C));
                edx = self.m.r32(ebx.wrapping_add(0x130));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w16(esp.wrapping_add(0x24), ((eax & 0xFFFF)) as u16);
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w16(esp.wrapping_add(0x32), ((eax & 0xFFFF)) as u16);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = ebx;
                self.m.w32(esp.wrapping_add(0x30), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56013F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x56013F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x56013F);
                edx = self.m.r32(ebx.wrapping_add(0x12C));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x26; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = ebx;
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56015E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x56015E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x56015E);
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x27; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560173);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x560173); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560173);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0x5E4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56102B; continue; }
                pc = 0x560186;
                continue;
            }
            0x560186 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560190);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547e70(&mut r) { self.gen_bt.push(0x560190); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560190);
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
            0x560199 => {
                edx = self.m.r32(esi.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9A3)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x560278; continue; }
                pc = 0x5601A9;
                continue;
            }
            0x5601A9 => {
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1E7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5601E2; continue; }
                pc = 0x5601B5;
                continue;
            }
            0x5601B5 => {
                fl_a = ecx; fl_b = 0x87;
                if fl_a != fl_b { pc = 0x5601E2; continue; }
                pc = 0x5601BD;
                continue;
            }
            0x5601BD => {
                edx = ecx.wrapping_sub(0x7B);
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5601C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x5601C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5601C7);
                pc = 0x5601C7;
                continue;
            }
            0x5601C7 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5601C9;
                continue;
            }
            0x5601C9 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5601CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55c300(&mut r) { self.gen_bt.push(0x5601CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5601CF);
                self.m.w32(ebx.wrapping_add(0x14C), (1));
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
            0x5601E2 => {
                self.m.w32(ebx.wrapping_add(0x174), (1));
                ecx = self.m.r32(eax);
                eax = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5601F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516930(&mut r) { self.gen_bt.push(0x5601F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5601F5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x560209; continue; }
                pc = 0x5601F9;
                continue;
            }
            0x5601F9 => {
                fl_a = ecx; fl_b = 0x73;
                if fl_a == fl_b { pc = 0x560209; continue; }
                pc = 0x5601FE;
                continue;
            }
            0x5601FE => {
                ecx = self.m.r32(esi.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD92E)) as u32)) & 0xFF);
                pc = 0x560212;
                continue;
            }
            0x560209 => {
                edx = self.m.r32(esi.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0xD92D)) as u32)) & 0xFF);
                pc = 0x560212;
                continue;
            }
            0x560212 => {
                eax = (eax & 0xFF);
                eax = eax.wrapping_mul(0x3E8);
                self.m.w32(ebx.wrapping_add(0x17C), (eax));
                self.m.w32(ebx.wrapping_add(0x194), (0));
                ecx = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1E5;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56102B; continue; }
                pc = 0x56023E;
                continue;
            }
            0x56023E => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x79; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x15; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560250);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x560250); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560250);
                ecx = self.m.r32(ebx.wrapping_add(0x12C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x79; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(ebx.wrapping_add(0x130));
                ecx = ecx.wrapping_add(self.m.r32(ebx.wrapping_add(0x130)));
                fl_a = ecx; fl_b = addo;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56026F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x56026F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x56026F);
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
            0x560278 => {
                edx = self.m.r32(ebx.wrapping_add(0x1F0));
                eax = self.m.r32(ebx.wrapping_add(0x1EC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56028D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f3f0(&mut r) { self.gen_bt.push(0x56028D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x56028D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x560297; continue; }
                pc = 0x560291;
                continue;
            }
            0x560291 => {
                eax = self.m.r32(ebx.wrapping_add(0x12C));
                pc = 0x560297;
                continue;
            }
            0x560297 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0xF0);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x76FC));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5602BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x5602BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5602BB);
                pc = 0x5602BB;
                continue;
            }
            0x5602BB => {
                edx = 0xC;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5602C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x5602C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5602C7);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5601C9;
                continue;
            }
            0x5602CE => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56030E; continue; }
                pc = 0x5602DA;
                continue;
            }
            0x5602DA => {
                fl_a = self.m.r32(eax.wrapping_add(0x98A4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56030E; continue; }
                pc = 0x5602E3;
                continue;
            }
            0x5602E3 => {
                fl_a = self.m.r32(eax.wrapping_add(0x98A0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56030E; continue; }
                pc = 0x5602EC;
                continue;
            }
            0x5602EC => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x56030E; continue; }
                pc = 0x5602F0;
                continue;
            }
            0x5602F0 => {
                ecx = self.m.r32(ebx.wrapping_add(0x130));
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560303);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5226b0(&mut r) { self.gen_bt.push(0x560303); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560303);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56030E; continue; }
                pc = 0x560307;
                continue;
            }
            0x560307 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56030E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546b20(&mut r) { self.gen_bt.push(0x56030E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x56030E);
                pc = 0x56030E;
                continue;
            }
            0x56030E => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x7D84), (0));
                fl_a = self.m.r32(ebx.wrapping_add(0x12C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5603CF; continue; }
                pc = 0x560328;
                continue;
            }
            0x560328 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56032F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55f8c0(&mut r) { self.gen_bt.push(0x56032F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x56032F);
                eax = self.m.r32(ebx.wrapping_add(0x12C));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x7E6C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x560371; continue; }
                pc = 0x560342;
                continue;
            }
            0x560342 => {
                esi = self.m.r32(ecx.wrapping_add(0x24));
                edx = eax;
                edx = edx.wrapping_mul(0xBB8);
                fl_a = (((self.m.r8(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(0x768)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x560371; continue; }
                pc = 0x560357;
                continue;
            }
            0x560357 => {
                eax = eax.wrapping_mul(0x51C);
                fl_a = (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628)) as u32) & 0x20) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x560371; continue; }
                pc = 0x560367;
                continue;
            }
            0x560367 => {
                self.m.w32(ecx.wrapping_add(0x7D84), (1));
                pc = 0x560371;
                continue;
            }
            0x560371 => {
                ecx = self.m.r32(ebx.wrapping_add(0x12C));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                fl_a = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4628)) as u32) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x560394; continue; }
                pc = 0x56038A;
                continue;
            }
            0x56038A => {
                self.m.w32(eax.wrapping_add(0x5F0), (2));
                pc = 0x560394;
                continue;
            }
            0x560394 => {
                edx = self.m.r32(ebx.wrapping_add(0x12C));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x51C);
                fl_a = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4628)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5603B9; continue; }
                pc = 0x5603AD;
                continue;
            }
            0x5603AD => {
                self.m.w32(eax.wrapping_add(0x5F4), (0x32));
                pc = 0x5603CF;
                continue;
            }
            0x5603B9 => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5603CF; continue; }
                pc = 0x5603C5;
                continue;
            }
            0x5603C5 => {
                self.m.w32(eax.wrapping_add(0x5F4), (0x64));
                pc = 0x5603CF;
                continue;
            }
            0x5603CF => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                edx = self.m.r32(edx.wrapping_add(0xD9A8));
                edx = edx.wrapping_mul(self.m.r32(ecx.wrapping_add(0x5F4)));
                ecx = self.m.r32(ecx.wrapping_add(0x528));
                eax = 0x51EB851F;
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
                self.m.w32(ecx.wrapping_add(0x22C), (eax));
                fl_a = self.m.r32(ebx.wrapping_add(0x12C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x560421; continue; }
                pc = 0x560408;
                continue;
            }
            0x560408 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x150)); fl_b = 0;
                if fl_a != fl_b { pc = 0x560421; continue; }
                pc = 0x560411;
                continue;
            }
            0x560411 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x1E0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x560421; continue; }
                pc = 0x56041A;
                continue;
            }
            0x56041A => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560421);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_561b20(&mut r) { self.gen_bt.push(0x560421); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560421);
                pc = 0x560421;
                continue;
            }
            0x560421 => {
                esi = self.m.r32(ebx.wrapping_add(0x12C));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x560611; continue; }
                pc = 0x56042F;
                continue;
            }
            0x56042F => {
                ecx = self.m.r32(ebx.wrapping_add(0x130));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = ecx;
                eax = eax.wrapping_mul(0x9C);
                edi = esi;
                edi = edi.wrapping_mul(0x51C);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(0x40E4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x560467; continue; }
                pc = 0x560455;
                continue;
            }
            0x560455 => {
                eax = edx.wrapping_add(0x4628);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560463);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5226b0(&mut r) { self.gen_bt.push(0x560463); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560463);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5604C2; continue; }
                pc = 0x560467;
                continue;
            }
            0x560467 => {
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD944)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5604C2; continue; }
                pc = 0x560473;
                continue;
            }
            0x560473 => {
                fl_a = self.m.r32(edx.wrapping_add(0x98A4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x560485; continue; }
                pc = 0x56047C;
                continue;
            }
            0x56047C => {
                fl_a = self.m.r32(edx.wrapping_add(0x98A0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x56048F; continue; }
                pc = 0x560485;
                continue;
            }
            0x560485 => {
                self.m.w32(edx.wrapping_add(0x98A0), (1));
                pc = 0x56048F;
                continue;
            }
            0x56048F => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                esi = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5604AA; continue; }
                pc = 0x5604A4;
                continue;
            }
            0x5604A4 => {
                self.m.w32(eax.wrapping_add(0x5DC), (esi));
                pc = 0x5604AA;
                continue;
            }
            0x5604AA => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5604BB; continue; }
                pc = 0x5604B5;
                continue;
            }
            0x5604B5 => {
                self.m.w32(eax.wrapping_add(0x7E48), (esi));
                pc = 0x5604BB;
                continue;
            }
            0x5604BB => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5601C9;
                continue;
            }
            0x5604C2 => {
                fl_a = self.m.r32(edi.wrapping_add(0x4090)); fl_b = 0x87;
                if fl_a != fl_b { pc = 0x560500; continue; }
                pc = 0x5604CE;
                continue;
            }
            0x5604CE => {
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(edx.wrapping_add(0x5DC)); fl_b = ecx;
                esi = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5604E6; continue; }
                pc = 0x5604E0;
                continue;
            }
            0x5604E0 => {
                self.m.w32(edx.wrapping_add(0x5DC), (esi));
                pc = 0x5604E6;
                continue;
            }
            0x5604E6 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5601C7; continue; }
                pc = 0x5604F5;
                continue;
            }
            0x5604F5 => {
                self.m.w32(eax.wrapping_add(0x7E48), (esi));
                pc = 0x5601C7;
                continue;
            }
            0x560500 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x174)); fl_b = 0;
                if fl_a == fl_b { pc = 0x56057B; continue; }
                pc = 0x560509;
                continue;
            }
            0x560509 => {
                fl_a = self.m.r32(edi.wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56057B; continue; }
                pc = 0x560512;
                continue;
            }
            0x560512 => {
                eax = self.m.r32(ebx.wrapping_add(0x17C));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x174), (0));
                self.m.w32(ebx.wrapping_add(0x170), (0));
                self.m.w32(ebx.wrapping_add(0x178), (eax));
                if (fl_a as i32) > 0 { pc = 0x560540; continue; }
                pc = 0x560536;
                continue;
            }
            0x560536 => {
                self.m.w32(ebx.wrapping_add(0x178), (1));
                pc = 0x560540;
                continue;
            }
            0x560540 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x46; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x15; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560552);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x560552); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560552);
                edx = self.m.r32(ebx.wrapping_add(0x12C));
                eax = self.m.r32(ebx);
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (edx));
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560572);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x560572); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560572);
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
            0x56057B => {
                fl_a = self.m.r32(ebx.wrapping_add(0x178)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5605F3; continue; }
                pc = 0x560584;
                continue;
            }
            0x560584 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x108)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56059F; continue; }
                pc = 0x56058D;
                continue;
            }
            0x56058D => {
                eax = 1;
                let addo = eax;
                { let v = (self.m.r32(ebx.wrapping_add(0x2D8)).wrapping_add(eax)); self.m.w32(ebx.wrapping_add(0x2D8), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x2D8)); fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(edx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x7EBC)).wrapping_add(eax)); self.m.w32(edx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x7EBC), v); }
                fl_a = self.m.r32(edx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x7EBC)); fl_b = addo;
                pc = 0x56059F;
                continue;
            }
            0x56059F => {
                let addo = 0xFFFFFFEC;
                { let v = (self.m.r32(ebx.wrapping_add(0x178)).wrapping_add(0xFFFFFFEC)); self.m.w32(ebx.wrapping_add(0x178), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x178)); fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x178)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5605F3; continue; }
                pc = 0x5605AF;
                continue;
            }
            0x5605AF => {
                eax = self.m.r32(ebx.wrapping_add(0x12C));
                edx = self.m.r32(ebx);
                edx = self.m.r32(edx.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x35; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5605CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5605CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5605CF);
                eax = 1;
                self.m.w32(ebx.wrapping_add(0x170), (eax));
                self.m.w32(ebx.wrapping_add(0x178), (0));
                self.m.w32(ebx.wrapping_add(0x150), (eax));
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
            0x5605F3 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x170)); fl_b = 0;
                if fl_a == fl_b { pc = 0x560611; continue; }
                pc = 0x5605FC;
                continue;
            }
            0x5605FC => {
                ecx = self.m.r32(ebx.wrapping_add(0x12C));
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560609);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55f730(&mut r) { self.gen_bt.push(0x560609); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560609);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5602BB; continue; }
                pc = 0x560611;
                continue;
            }
            0x560611 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560617);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55f530(&mut r) { self.gen_bt.push(0x560617); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560617);
                fl_a = self.m.r32(ebx.wrapping_add(0x1A0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x560636; continue; }
                pc = 0x560620;
                continue;
            }
            0x560620 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x560636; continue; }
                pc = 0x56062C;
                continue;
            }
            0x56062C => {
                self.m.w32(ebx.wrapping_add(0x1A0), (0));
                pc = 0x560636;
                continue;
            }
            0x560636 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x12C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x560646; continue; }
                pc = 0x56063F;
                continue;
            }
            0x56063F => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560646);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5624a0(&mut r) { self.gen_bt.push(0x560646); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560646);
                pc = 0x560646;
                continue;
            }
            0x560646 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56102B; continue; }
                pc = 0x560656;
                continue;
            }
            0x560656 => {
                edi = self.m.r32(ebx.wrapping_add(0x12C));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x56072E; continue; }
                pc = 0x560664;
                continue;
            }
            0x560664 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56066B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55cc40(&mut r) { self.gen_bt.push(0x56066B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x56066B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x560680; continue; }
                pc = 0x56066F;
                continue;
            }
            0x56066F => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560677);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55c300(&mut r) { self.gen_bt.push(0x560677); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560677);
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
            0x560680 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x150)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56071D; continue; }
                pc = 0x56068D;
                continue;
            }
            0x56068D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x174)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56071D; continue; }
                pc = 0x56069A;
                continue;
            }
            0x56069A => {
                fl_a = self.m.r32(ebx.wrapping_add(0x178)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56071D; continue; }
                pc = 0x5606A3;
                continue;
            }
            0x5606A3 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5606AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_552dc0(&mut r) { self.gen_bt.push(0x5606AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5606AA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56071D; continue; }
                pc = 0x5606AE;
                continue;
            }
            0x5606AE => {
                ecx = self.m.r32(ebx.wrapping_add(0x130));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                edx = edi;
                edx = edx.wrapping_mul(0x51C);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56071D; continue; }
                pc = 0x5606D2;
                continue;
            }
            0x5606D2 => {
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xE7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5606F0; continue; }
                pc = 0x5606E1;
                continue;
            }
            0x5606E1 => {
                eax = self.m.r32(ecx.wrapping_add(0x4090));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5606EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516930(&mut r) { self.gen_bt.push(0x5606EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5606EC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56071D; continue; }
                pc = 0x5606F0;
                continue;
            }
            0x5606F0 => {
                edx = self.m.r32(ebx);
                edx = self.m.r32(edx.wrapping_add(8));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x35; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(esp.wrapping_add(0x28), (edi));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56070A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56070A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x56070A);
                self.m.w32(ebx.wrapping_add(0x150), (1));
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
            0x56071D => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x56072E; continue; }
                pc = 0x560721;
                continue;
            }
            0x560721 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x150)); fl_b = 0;
                if fl_a == fl_b { pc = 0x56102B; continue; }
                pc = 0x56072E;
                continue;
            }
            0x56072E => {
                fl_a = self.m.r32(ebx.wrapping_add(0x178)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56102B; continue; }
                pc = 0x56073B;
                continue;
            }
            0x56073B => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560742);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55f650(&mut r) { self.gen_bt.push(0x560742); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560742);
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560749);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55d020(&mut r) { self.gen_bt.push(0x560749); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560749);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56102B; continue; }
                pc = 0x560751;
                continue;
            }
            0x560751 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560756);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55d080(&mut r) { self.gen_bt.push(0x560756); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560756);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56102B; continue; }
                pc = 0x56075E;
                continue;
            }
            0x56075E => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560765);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_552dc0(&mut r) { self.gen_bt.push(0x560765); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560765);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56079E; continue; }
                pc = 0x560769;
                continue;
            }
            0x560769 => {
                eax = 0x10000;
                fl_a = self.m.r32(ebx.wrapping_add(0x70)); fl_b = eax;
                self.m.w32(ebx.wrapping_add(0x74), (eax));
                if fl_a != fl_b { pc = 0x56102B; continue; }
                pc = 0x56077A;
                continue;
            }
            0x56077A => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560781);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_552e20(&mut r) { self.gen_bt.push(0x560781); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560781);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x462C), (eax));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x4628), (eax));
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
            0x56079E => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x530));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x18));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5607AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5607AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5607AE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5607DC; continue; }
                pc = 0x5607B2;
                continue;
            }
            0x5607B2 => {
                eax = 0x10000;
                fl_a = self.m.r32(ebx.wrapping_add(0x70)); fl_b = eax;
                self.m.w32(ebx.wrapping_add(0x74), (eax));
                if fl_a != fl_b { pc = 0x56102B; continue; }
                pc = 0x5607C3;
                continue;
            }
            0x5607C3 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x530));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5607D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5607D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5607D3);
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
            0x5607DC => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5607E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_552b90(&mut r) { self.gen_bt.push(0x5607E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5607E3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x560844; continue; }
                pc = 0x5607E7;
                continue;
            }
            0x5607E7 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x45E8), (eax));
                fl_a = self.m.r32(ebx.wrapping_add(0x12C)); fl_b = eax;
                if fl_a != fl_b { pc = 0x560814; continue; }
                pc = 0x5607FA;
                continue;
            }
            0x5607FA => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x5F0), (1));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x5F4), (0x64));
                pc = 0x560814;
                continue;
            }
            0x560814 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x98A4), (eax));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x462C), (eax));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x4628), (eax));
                self.m.w32(ebx.wrapping_add(0x74), (0x10000));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56083B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_552c00(&mut r) { self.gen_bt.push(0x56083B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x56083B);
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
            0x560844 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x8168));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x816C));
                if fl_a != fl_b { pc = 0x56102B; continue; }
                pc = 0x560859;
                continue;
            }
            0x560859 => {
                eax = self.m.r32(eax.wrapping_add(0x530));
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x20));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560868);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x560868); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560868);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x560896; continue; }
                pc = 0x56086C;
                continue;
            }
            0x56086C => {
                eax = 0x10000;
                fl_a = self.m.r32(ebx.wrapping_add(0x70)); fl_b = eax;
                self.m.w32(ebx.wrapping_add(0x74), (eax));
                if fl_a != fl_b { pc = 0x56102B; continue; }
                pc = 0x56087D;
                continue;
            }
            0x56087D => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x530));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x24));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56088D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56088D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x56088D);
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
            0x560896 => {
                edi = self.m.r32(ebx.wrapping_add(0x144));
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5609DF; continue; }
                pc = 0x5608A4;
                continue;
            }
            0x5608A4 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5608AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55cc40(&mut r) { self.gen_bt.push(0x5608AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5608AB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5609DF; continue; }
                pc = 0x5608B3;
                continue;
            }
            0x5608B3 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x12C)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5608CB; continue; }
                pc = 0x5608BB;
                continue;
            }
            0x5608BB => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5608C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55c300(&mut r) { self.gen_bt.push(0x5608C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5608C2);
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
            0x5608CB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5608D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55f340(&mut r) { self.gen_bt.push(0x5608D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5608D0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56102B; continue; }
                pc = 0x5608D8;
                continue;
            }
            0x5608D8 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5608DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_561040(&mut r) { self.gen_bt.push(0x5608DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5608DF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5608F6; continue; }
                pc = 0x5608E3;
                continue;
            }
            0x5608E3 => {
                edx = 0x32;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5608ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x5608ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5608ED);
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
            0x5608F6 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x148)); fl_b = edi;
                esi = ebx.wrapping_add(0x148);
                if fl_a == fl_b { pc = 0x56094C; continue; }
                pc = 0x560904;
                continue;
            }
            0x560904 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x15; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560914);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x560914); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560914);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                edi = 1;
                fl_a = self.m.r32(edx.wrapping_add(0xD9D4)); fl_b = edi;
                if fl_a != fl_b { pc = 0x560937; continue; }
                pc = 0x560927;
                continue;
            }
            0x560927 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56092F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55d270(&mut r) { self.gen_bt.push(0x56092F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x56092F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56102B; continue; }
                pc = 0x560937;
                continue;
            }
            0x560937 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x144), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560943);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55c590(&mut r) { self.gen_bt.push(0x560943); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560943);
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
            0x56094C => {
                self.m.w32(esi, (1));
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x14C), (edi));
                self.m.w32(ebx.wrapping_add(0x150), (edi));
                eax = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD9D4)); fl_b = 1;
                if fl_a != fl_b { pc = 0x56102B; continue; }
                pc = 0x560971;
                continue;
            }
            0x560971 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560978);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55ce90(&mut r) { self.gen_bt.push(0x560978); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560978);
                fl_a = eax; fl_b = 1;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56102B; continue; }
                pc = 0x560981;
                continue;
            }
            0x560981 => {
                eax = self.m.r32(ebx.wrapping_add(0x13C));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5609AC; continue; }
                pc = 0x56098B;
                continue;
            }
            0x56098B => {
                eax = eax.wrapping_mul(0xF0);
                ecx = self.m.r32(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x76FC));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5609AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x5609AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5609AC);
                pc = 0x5609AC;
                continue;
            }
            0x5609AC => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6A1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5609BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x5609BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5609BD);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5609CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f60(&mut r) { self.gen_bt.push(0x5609CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5609CA);
                edx = 0x96;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5609D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x5609D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5609D6);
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
            0x5609DF => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = esi;
                if fl_a != fl_b { pc = 0x56102B; continue; }
                pc = 0x5609E9;
                continue;
            }
            0x5609E9 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x14C)); fl_b = esi;
                if fl_a == fl_b { pc = 0x560FEC; continue; }
                pc = 0x5609F5;
                continue;
            }
            0x5609F5 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5609FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55f340(&mut r) { self.gen_bt.push(0x5609FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x5609FC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56102B; continue; }
                pc = 0x560A04;
                continue;
            }
            0x560A04 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560A09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55d670(&mut r) { self.gen_bt.push(0x560A09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560A09);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x560A20; continue; }
                pc = 0x560A0D;
                continue;
            }
            0x560A0D => {
                edx = 0x64;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560A17);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x560A17); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560A17);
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
            0x560A20 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                esi = 0;
                fl_a = 0; fl_b = 0;
                eax = 1;
                self.m.w32(ebx.wrapping_add(0x134), (esi));
                self.m.w32(ebx.wrapping_add(0x138), (esi));
                self.m.w32(ecx.wrapping_add(0x5F0), (eax));
                fl_a = self.m.r32(ebx.wrapping_add(0x14C)); fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x560A58; continue; }
                pc = 0x560A44;
                continue;
            }
            0x560A44 => {
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560A58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x560A58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560A58);
                pc = 0x560A58;
                continue;
            }
            0x560A58 => {
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x5C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x560A6E; continue; }
                pc = 0x560A67;
                continue;
            }
            0x560A67 => {
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0x14C)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0x14C), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x14C)); fl_b = addo;
                pc = 0x560A6E;
                continue;
            }
            0x560A6E => {
                fl_a = self.m.r32(ebx.wrapping_add(0x160)); fl_b = esi;
                if fl_a == fl_b { pc = 0x560AB2; continue; }
                pc = 0x560A76;
                continue;
            }
            0x560A76 => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xD778));
                fl_a = edx; fl_b = 0xA8;
                edx = edx.wrapping_sub(0xA8);
                fl_a = edx; fl_b = 0xE0;
                if fl_a >= fl_b { pc = 0x560A95; continue; }
                pc = 0x560A8D;
                continue;
            }
            0x560A8D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x154)); fl_b = esi;
                if fl_a != fl_b { pc = 0x560AB2; continue; }
                pc = 0x560A95;
                continue;
            }
            0x560A95 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560AA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x560AA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560AA3);
                self.m.w32(ebx.wrapping_add(0x160), (esi));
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
            0x560AB2 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x15C)); fl_b = esi;
                if fl_a == fl_b { pc = 0x560B64; continue; }
                pc = 0x560ABE;
                continue;
            }
            0x560ABE => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x79;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x560AD7; continue; }
                pc = 0x560ACA;
                continue;
            }
            0x560ACA => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD93D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x560B64; continue; }
                pc = 0x560AD7;
                continue;
            }
            0x560AD7 => {
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (1));
                eax = self.m.r32(edi.wrapping_add(0x24));
                ecx = (self.m.r8(eax.wrapping_add(0xD93D)) as u32);
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x59; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560B05);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x560B05); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560B05);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x15C), (esi));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = (self.m.r16(ecx.wrapping_add(0xD93E)) as u32);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = (((esi & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) <= (fl_b as u16 as i16) { pc = 0x56102B; continue; }
                pc = 0x560B21;
                continue;
            }
            0x560B21 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD942)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x56102B; continue; }
                pc = 0x560B2E;
                continue;
            }
            0x560B2E => {
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (((eax & 0xFFFF) as u16 as i16 as i32) as u32);
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560B49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x560B49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560B49);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x462C), (esi));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x4628), (esi));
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
            0x560B64 => {
                esi = self.m.r32(ebx.wrapping_add(0x154));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x560D67; continue; }
                pc = 0x560B72;
                continue;
            }
            0x560B72 => {
                eax = edi.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560B7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5228d0(&mut r) { self.gen_bt.push(0x560B7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560B7D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x560D67; continue; }
                pc = 0x560B85;
                continue;
            }
            0x560B85 => {
                eax = esi.wrapping_sub(1);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x154), (eax));
                if (fl_a as i32) > 0 { pc = 0x560D67; continue; }
                pc = 0x560B96;
                continue;
            }
            0x560B96 => {
                edx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xEF38)); fl_b = 0;
                if fl_a == fl_b { pc = 0x560C34; continue; }
                pc = 0x560BA6;
                continue;
            }
            0x560BA6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560BAB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x560BAB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560BAB);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560BC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x560BC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560BC3);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                esi = self.m.r32(ecx.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = 0x72F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560BDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x560BDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560BDC);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x560BE9; continue; }
                pc = 0x560BE5;
                continue;
            }
            0x560BE5 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x560C13;
                continue;
            }
            0x560BE9 => {
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560BF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x560BF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560BF9);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560C01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592300(&mut r) { self.gen_bt.push(0x560C01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560C01);
                ecx = eax;
                eax = 0x779428;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560C0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_439400(&mut r) { self.gen_bt.push(0x560C0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560C0D);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x560C13;
                continue;
            }
            0x560C13 => {
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560C19);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x560C19); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560C19);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560C31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x560C31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560C31);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x560C34;
                continue;
            }
            0x560C34 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560C49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x560C49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560C49);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6A3;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560C5A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x560C5A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560C5A);
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560C68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f60(&mut r) { self.gen_bt.push(0x560C68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560C68);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560C74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x560C74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560C74);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD942)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x560C8E; continue; }
                pc = 0x560C83;
                continue;
            }
            0x560C83 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560C8A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55f770(&mut r) { self.gen_bt.push(0x560C8A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560C8A);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x560CC7;
                continue;
            }
            0x560C8E => {
                eax = (self.m.r16(eax.wrapping_add(0xD93E)) as u32);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = (((esi & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) >= (fl_b as u16 as i16) { pc = 0x560CC7; continue; }
                pc = 0x560C9A;
                continue;
            }
            0x560C9A => {
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (((eax & 0xFFFF) as u16 as i16 as i32) as u32);
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560CB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x560CB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560CB5);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x462C), (esi));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x4628), (esi));
                pc = 0x560CC7;
                continue;
            }
            0x560CC7 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                edx = self.m.r32(eax.wrapping_add(0xD778));
                ecx = 1;
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 3;
                if fl_a >= fl_b { pc = 0x560CF8; continue; }
                pc = 0x560CDF;
                continue;
            }
            0x560CDF => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD940)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x560CF8; continue; }
                pc = 0x560CE8;
                continue;
            }
            0x560CE8 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD925)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x560CF8; continue; }
                pc = 0x560CF1;
                continue;
            }
            0x560CF1 => {
                self.m.w8(eax.wrapping_add(0xD925), (0) as u8);
                pc = 0x560CF8;
                continue;
            }
            0x560CF8 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x154), (esi));
                self.m.w32(ebx.wrapping_add(0x158), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD942)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x560D19; continue; }
                pc = 0x560D13;
                continue;
            }
            0x560D13 => {
                self.m.w32(ebx.wrapping_add(0x15C), (ecx));
                pc = 0x560D19;
                continue;
            }
            0x560D19 => {
                self.m.w32(ebx.wrapping_add(0x160), (ecx));
                self.m.w32(ebx.wrapping_add(0x184), (esi));
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = esi;
                if fl_a == fl_b { pc = 0x560D45; continue; }
                pc = 0x560D2A;
                continue;
            }
            0x560D2A => {
                ecx = self.m.r32(eax.wrapping_add(0x14));
                eax = self.m.r32(eax.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD942)) as u32)) & 0xFF);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 0xD;
                eax = eax.wrapping_add(0xD);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560D45);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x560D45); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560D45);
                pc = 0x560D45;
                continue;
            }
            0x560D45 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = 0x32;
                esi = ebx;
                self.m.w32(eax.wrapping_add(0x7E88), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560D5E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x560D5E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560D5E);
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
            0x560D67 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x19C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x560E31; continue; }
                pc = 0x560D74;
                continue;
            }
            0x560D74 => {
                eax = edi.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560D7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5228d0(&mut r) { self.gen_bt.push(0x560D7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560D7F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x560E31; continue; }
                pc = 0x560D87;
                continue;
            }
            0x560D87 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560D8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55ca70(&mut r) { self.gen_bt.push(0x560D8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560D8E);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x560E31; continue; }
                pc = 0x560D98;
                continue;
            }
            0x560D98 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                esi = (self.m.r8(eax.wrapping_add(0xD9CC)) as u32);
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x560DB4; continue; }
                pc = 0x560DA9;
                continue;
            }
            0x560DA9 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560DB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_561480(&mut r) { self.gen_bt.push(0x560DB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560DB2);
                pc = 0x560DF3;
                continue;
            }
            0x560DB4 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9CD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x560E31; continue; }
                pc = 0x560DBD;
                continue;
            }
            0x560DBD => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((4) & 0xFF);
                self.m.w32(esp.wrapping_add(0x10), (0));
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                self.m.w8(esp.wrapping_add(0x14), ((edx & 0xFF)) as u8);
                pc = 0x560DD3;
                continue;
            }
            0x560DD3 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560DDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_561480(&mut r) { self.gen_bt.push(0x560DDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560DDF);
                { let v = (self.m.r32(esp.wrapping_add(0x10)) | eax); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                fl_a = esi & esi; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x14), (0) as u8);
                if (fl_a as i32) > 0 { pc = 0x560DD3; continue; }
                pc = 0x560DEF;
                continue;
            }
            0x560DEF => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x560DF3;
                continue;
            }
            0x560DF3 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x560E31; continue; }
                pc = 0x560DF7;
                continue;
            }
            0x560DF7 => {
                self.m.w32(ebx.wrapping_add(0x19C), (0));
                self.m.w32(ebx.wrapping_add(0x1A0), (1));
                ebx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ebx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56102B; continue; }
                pc = 0x560E1E;
                continue;
            }
            0x560E1E => {
                self.m.w32(ebx.wrapping_add(0x5F4), (0x64));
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
            0x560E31 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x8168));
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x816C));
                if fl_a != fl_b { pc = 0x56102B; continue; }
                pc = 0x560E46;
                continue;
            }
            0x560E46 => {
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560E50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5228d0(&mut r) { self.gen_bt.push(0x560E50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560E50);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x560E78; continue; }
                pc = 0x560E54;
                continue;
            }
            0x560E54 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560E5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562370(&mut r) { self.gen_bt.push(0x560E5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560E5B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56102B; continue; }
                pc = 0x560E63;
                continue;
            }
            0x560E63 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x208)); fl_b = eax;
                if fl_a == fl_b { pc = 0x560E78; continue; }
                pc = 0x560E6B;
                continue;
            }
            0x560E6B => {
                self.m.w32(ebx.wrapping_add(0x208), (eax));
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560E78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5624a0(&mut r) { self.gen_bt.push(0x560E78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560E78);
                pc = 0x560E78;
                continue;
            }
            0x560E78 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x140)); fl_b = 0;
                if fl_a == fl_b { pc = 0x560EE5; continue; }
                pc = 0x560E81;
                continue;
            }
            0x560E81 => {
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                eax = esi.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560E8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5228d0(&mut r) { self.gen_bt.push(0x560E8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560E8F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x560EE5; continue; }
                pc = 0x560E93;
                continue;
            }
            0x560E93 => {
                eax = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD9D4)); fl_b = 3;
                if fl_a != fl_b { pc = 0x560EBA; continue; }
                pc = 0x560E9F;
                continue;
            }
            0x560E9F => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6C9;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560EAD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x560EAD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560EAD);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560EBA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f60(&mut r) { self.gen_bt.push(0x560EBA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560EBA);
                pc = 0x560EBA;
                continue;
            }
            0x560EBA => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560ECF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x560ECF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560ECF);
                edx = 0x32;
                esi = ebx;
                self.m.w32(ebx.wrapping_add(0x140), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560EE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x560EE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560EE5);
                pc = 0x560EE5;
                continue;
            }
            0x560EE5 => {
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x14C), (0));
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xEF38)); fl_b = 0;
                if fl_a == fl_b { pc = 0x560FAF; continue; }
                pc = 0x560F02;
                continue;
            }
            0x560F02 => {
                eax = edi.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560F0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5228d0(&mut r) { self.gen_bt.push(0x560F0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560F0D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x560FAF; continue; }
                pc = 0x560F15;
                continue;
            }
            0x560F15 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x108)); fl_b = eax;
                if fl_a == fl_b { pc = 0x560FAF; continue; }
                pc = 0x560F21;
                continue;
            }
            0x560F21 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560F26);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x560F26); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560F26);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560F3E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x560F3E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560F3E);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                esi = self.m.r32(eax.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = 0x725; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560F57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x560F57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560F57);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x560F64; continue; }
                pc = 0x560F60;
                continue;
            }
            0x560F60 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x560F8E;
                continue;
            }
            0x560F64 => {
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560F74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x560F74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560F74);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560F7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592300(&mut r) { self.gen_bt.push(0x560F7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560F7C);
                ecx = eax;
                eax = 0x779428;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560F88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_439400(&mut r) { self.gen_bt.push(0x560F88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560F88);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x560F8E;
                continue;
            }
            0x560F8E => {
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560F94);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x560F94); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560F94);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560FAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x560FAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560FAC);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x560FAF;
                continue;
            }
            0x560FAF => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560FB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55c590(&mut r) { self.gen_bt.push(0x560FB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560FB5);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560FBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55cab0(&mut r) { self.gen_bt.push(0x560FBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560FBB);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x560FC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55bdd0(&mut r) { self.gen_bt.push(0x560FC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x560FC3);
                fl_a = self.m.r32(ebx.wrapping_add(0x158)); fl_b = 0;
                eax = 1;
                if fl_a == fl_b { pc = 0x560FD7; continue; }
                pc = 0x560FD1;
                continue;
            }
            0x560FD1 => {
                self.m.w32(ebx.wrapping_add(0x15C), (eax));
                pc = 0x560FD7;
                continue;
            }
            0x560FD7 => {
                self.m.w32(ebx.wrapping_add(0x160), (eax));
                self.m.w32(ebx.wrapping_add(0x19C), (eax));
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
            0x560FEC => {
                fl_a = self.m.r32(ebx.wrapping_add(0x150)); fl_b = esi;
                if fl_a == fl_b { pc = 0x56102B; continue; }
                pc = 0x560FF4;
                continue;
            }
            0x560FF4 => {
                ecx = self.m.r32(ebx.wrapping_add(0x12C));
                edx = self.m.r32(ebx);
                edx = self.m.r32(edx.wrapping_add(8));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x36; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(ebx.wrapping_add(0x150), (esi));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56101A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56101A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55FDA0, 0x56101A);
                ebx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(ebx.wrapping_add(0x98A4)); fl_b = esi;
                if fl_a == fl_b { pc = 0x56102B; continue; }
                pc = 0x561025;
                continue;
            }
            0x561025 => {
                self.m.w32(ebx.wrapping_add(0x98A4), (esi));
                pc = 0x56102B;
                continue;
            }
            0x56102B => {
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

}
