//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x422180 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_422180(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x422180, 0);
        let mut pc = 0x422180u32;
        loop {
            match pc {
            0x422180 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x404;
                esp = esp.wrapping_sub(0x404);
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 1;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                if fl_a != fl_b { pc = 0x422209; continue; }
                pc = 0x42219A;
                continue;
            }
            0x42219A => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = edi.wrapping_add(8);
                edx = ecx.wrapping_add(0x40);
                pc = 0x4221A2;
                continue;
            }
            0x4221A2 => {
                fl_a = self.m.r32(eax.wrapping_sub(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4221AB; continue; }
                pc = 0x4221A8;
                continue;
            }
            0x4221A8 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x4221AB;
                continue;
            }
            0x4221AB => {
                fl_a = self.m.r32(eax.wrapping_sub(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4221B4; continue; }
                pc = 0x4221B1;
                continue;
            }
            0x4221B1 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x4221B4;
                continue;
            }
            0x4221B4 => {
                fl_a = self.m.r32(eax); fl_b = 0;
                if fl_a != fl_b { pc = 0x4221BC; continue; }
                pc = 0x4221B9;
                continue;
            }
            0x4221B9 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x4221BC;
                continue;
            }
            0x4221BC => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4221C5; continue; }
                pc = 0x4221C2;
                continue;
            }
            0x4221C2 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x4221C5;
                continue;
            }
            0x4221C5 => {
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x4221A2; continue; }
                pc = 0x4221CD;
                continue;
            }
            0x4221CD => {
                fl_a = ecx; fl_b = 0x100;
                eax = self.m.r32(0x6B2DA8);
                if fl_a != fl_b { pc = 0x4221F3; continue; }
                pc = 0x4221DA;
                continue;
            }
            0x4221DA => {
                fl_a = self.m.r32(eax.wrapping_add(0x1A4)); fl_b = 5;
                esi = ebx;
                edi = esp.wrapping_add(0x10);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                edi = esp.wrapping_add(0x10);
                if fl_a == fl_b { pc = 0x422209; continue; }
                pc = 0x4221EF;
                continue;
            }
            0x4221EF => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x4221FE;
                continue;
            }
            0x4221F3 => {
                fl_a = self.m.r32(eax.wrapping_add(0x1A4)); fl_b = 5;
                if fl_a == fl_b { pc = 0x422209; continue; }
                pc = 0x4221FC;
                continue;
            }
            0x4221FC => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x4221FE;
                continue;
            }
            0x4221FE => {
                esi = eax.wrapping_add(0x164);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x422209);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40ce20(&mut r) { self.gen_bt.push(0x422209); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x422180, 0x422209);
                pc = 0x422209;
                continue;
            }
            0x422209 => {
                { let v = (self.m.r32(ebp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                esi = edi;
                self.m.w32(ebx.wrapping_add(0x100C), (eax));
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp.wrapping_add(0xC), v); }
                self.fpu.pop();
                edx = edi.wrapping_add(5);
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(0xC))) as f64); self.fpu.push(v); }
                self.m.w32(ebx.wrapping_add(0x1008), (0));
                eax = ebx.wrapping_add(2);
                ecx = ebx.wrapping_add(0x40C);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                edi = 0x20;
                pc = 0x42223C;
                continue;
            }
            0x42223C => {
                ebx = (self.m.r8(edx.wrapping_sub(5)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_sub(2)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_sub(4), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(1)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_sub(1)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx, v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(esi.wrapping_mul(1))) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(4), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_sub(2)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC04), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_sub(1)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC08), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC0C), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_sub(1)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(2)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(8), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(3)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_add(1)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(4)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0x10), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(2)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC10), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(3)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC14), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(4)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC18), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_add(3)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                ebx = (self.m.r8(eax.wrapping_add(6)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0x14), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_add(4)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(7)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0x18), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_add(5)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(8)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0x1C), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(6)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC1C), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(7)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC20), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(8)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC24), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_add(7)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(0xA)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0x20), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_add(8)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(0xB)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0x24), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_add(9)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(0xC)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0x28), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(0xA)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC28), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(0xB)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC2C), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(0xC)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC30), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_add(0xB)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(0xE)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0x2C), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_add(0xC)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(0xF)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0x30), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_add(0xD)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(0x10)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0x34), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(0xE)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC34), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(0xF)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC38), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(0x10)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC3C), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_add(0xF)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(0x12)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0x38), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_add(0x10)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(0x13)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0x3C), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_add(0x11)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(0x14)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0x40), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(0x12)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC40), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(0x13)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC44), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_add(0x14)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC48), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_add(0x13)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(0x16)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0x44), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_add(0x14)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_add(0x17)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                let addo = 0x20;
                edx = edx.wrapping_add(0x20);
                fl_a = edx; fl_b = addo;
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                let addo = 0x60;
                ecx = ecx.wrapping_add(0x60);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_sub(0x18), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_sub(0xB)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_sub(8)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_sub(0x14), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_sub(0xA)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xBEC), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_sub(9)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xBF0), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_sub(8)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xBF4), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_sub(9)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_sub(6)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_sub(0x10), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_sub(8)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_sub(5)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_sub(0xC), v); }
                self.fpu.pop();
                ebx = (self.m.r8(edx.wrapping_sub(7)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = (self.m.r8(eax.wrapping_sub(4)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_sub(8), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_sub(6)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xBF8), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_sub(5)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xBFC), v); }
                self.fpu.pop();
                ebx = (self.m.r8(eax.wrapping_sub(4)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(ecx.wrapping_add(0xC00), v); }
                self.fpu.pop();
                if fl_a != fl_b { pc = 0x42223C; continue; }
                pc = 0x4226E3;
                continue;
            }
            0x4226E3 => {
                edi = self.m.r32(ebp.wrapping_add(8));
                { let v = self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 0] = v; }
                self.fpu.pop();
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4226F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a1110(&mut r) { self.gen_bt.push(0x4226F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x422180, 0x4226F2);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4226F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_414c20(&mut r) { self.gen_bt.push(0x4226F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x422180, 0x4226F7);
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

    /// WA 0x422700 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_422700(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x422700, 0);
        let mut pc = 0x422700u32;
        loop {
            match pc {
            0x422700 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0x1008));
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x100C));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x422725; continue; }
                pc = 0x422714;
                continue;
            }
            0x422714 => {
                self.m.w8(0x7A083D, (0) as u8);
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x422725 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(2);
                ecx = edi.wrapping_add(0x1010);
                esi = 0x100;
                pc = 0x422740;
                continue;
            }
            0x422740 => {
                { let v = (f32::from_bits(self.m.r32(ecx.wrapping_sub(0xC08))) as f64); self.fpu.push(v); }
                let addo = 0xC;
                ecx = ecx.wrapping_add(0xC);
                fl_a = ecx; fl_b = addo;
                { let v = self.fpu[self.fpu.len() - 1 - 0] * (self.m.r32(edi.wrapping_add(0x1008)) as i32 as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                self.m.w16(esp.wrapping_add(0xA), 0x27F);
                eax = (self.m.r16(esp.wrapping_add(0xA)) as u32);
                eax = eax | 0xC00;
                fl_a = eax; fl_b = 0;
                { let v = self.fpu[self.fpu.len() - 1 - 0] + (f32::from_bits(self.m.r32(ecx.wrapping_sub(0xC))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                self.m.w32(esp.wrapping_add(0xC), (eax));
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).round_ties_even() as i64 as i32 as u32; self.m.w32(esp.wrapping_add(0xC), v); }
                self.fpu.pop();
                eax = (self.m.r8(esp.wrapping_add(0xC)) as u32);
                self.m.w8(edx.wrapping_sub(6), ((eax & 0xFF)) as u8);
                { let v = (f32::from_bits(self.m.r32(ecx.wrapping_sub(0xC10))) as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] * (self.m.r32(edi.wrapping_add(0x1008)) as i32 as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                self.m.w16(esp.wrapping_add(0xA), 0x27F);
                eax = (self.m.r16(esp.wrapping_add(0xA)) as u32);
                eax = eax | 0xC00;
                fl_a = eax; fl_b = 0;
                { let v = self.fpu[self.fpu.len() - 1 - 0] + (f32::from_bits(self.m.r32(ecx.wrapping_sub(8))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                self.m.w32(esp.wrapping_add(0xC), (eax));
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).round_ties_even() as i64 as i32 as u32; self.m.w32(esp.wrapping_add(0xC), v); }
                self.fpu.pop();
                eax = (self.m.r8(esp.wrapping_add(0xC)) as u32);
                self.m.w8(edx.wrapping_sub(5), ((eax & 0xFF)) as u8);
                { let v = (f32::from_bits(self.m.r32(ecx.wrapping_sub(0xC0C))) as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] * (self.m.r32(edi.wrapping_add(0x1008)) as i32 as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                self.m.w16(esp.wrapping_add(0xA), 0x27F);
                eax = (self.m.r16(esp.wrapping_add(0xA)) as u32);
                eax = eax | 0xC00;
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                { let v = self.fpu[self.fpu.len() - 1 - 0] + (f32::from_bits(self.m.r32(ecx.wrapping_sub(4))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                self.m.w32(esp.wrapping_add(0xC), (eax));
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).round_ties_even() as i64 as i32 as u32; self.m.w32(esp.wrapping_add(0xC), v); }
                self.fpu.pop();
                eax = (self.m.r8(esp.wrapping_add(0xC)) as u32);
                self.m.w8(edx.wrapping_sub(4), ((eax & 0xFF)) as u8);
                if fl_a != fl_b { pc = 0x422740; continue; }
                pc = 0x4227EE;
                continue;
            }
            0x4227EE => {
                let addo = 1;
                { let v = (self.m.r32(edi.wrapping_add(0x1008)).wrapping_add(1)); self.m.w32(edi.wrapping_add(0x1008), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x1008)); fl_b = addo;
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4227FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a1110(&mut r) { self.gen_bt.push(0x4227FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x422700, 0x4227FF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x422804);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_414c20(&mut r) { self.gen_bt.push(0x422804); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x422700, 0x422804);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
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

}
