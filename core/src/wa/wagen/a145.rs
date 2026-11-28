//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x514050 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_514050(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x514050, 0);
        let mut pc = 0x514050u32;
        loop {
            match pc {
            0x514050 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x3E4)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x514066; continue; }
                pc = 0x51405A;
                continue;
            }
            0x51405A => {
                let addo = 0xFFFFF334;
                { let v = (self.m.r32(ecx.wrapping_add(0x1E8)).wrapping_add(0xFFFFF334)); self.m.w32(ecx.wrapping_add(0x1E8), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x1E8)); fl_b = addo;
                pc = 0x514079;
                continue;
            }
            0x514066 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x3E8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x514079; continue; }
                pc = 0x51406F;
                continue;
            }
            0x51406F => {
                let addo = 0xCCC;
                { let v = (self.m.r32(ecx.wrapping_add(0x1E8)).wrapping_add(0xCCC)); self.m.w32(ecx.wrapping_add(0x1E8), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x1E8)); fl_b = addo;
                pc = 0x514079;
                continue;
            }
            0x514079 => {
                esi = self.m.r32(ecx.wrapping_add(0xC8));
                edx = self.m.r32(ecx.wrapping_add(0x1E4));
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                eax = 0x1B4E81B5;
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
                let addo = eax;
                { let v = (self.m.r32(ecx.wrapping_add(0x1E8)).wrapping_add(eax)); self.m.w32(ecx.wrapping_add(0x1E8), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x1E8)); fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x1E8));
                fl_a = eax; fl_b = 0xFFFC0000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5140B2; continue; }
                pc = 0x5140AB;
                continue;
            }
            0x5140AB => {
                eax = 0xFFFC0000;
                pc = 0x5140BE;
                continue;
            }
            0x5140B2 => {
                fl_a = eax; fl_b = 0x40000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5140BE; continue; }
                pc = 0x5140B9;
                continue;
            }
            0x5140B9 => {
                eax = 0x40000;
                pc = 0x5140BE;
                continue;
            }
            0x5140BE => {
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x1E8), (eax));
                { let p = (eax as i32 as i64) * (self.m.r32(edx.wrapping_add(0x8150)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5140DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500d00(&mut r) { self.gen_bt.push(0x5140DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514050, 0x5140DE);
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

    /// WA 0x5140e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5140e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5140E0, 0);
        let mut pc = 0x5140E0u32;
        loop {
            match pc {
            0x5140E0 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                ebp = self.m.r32(esi.wrapping_add(0x1E0));
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = ebp; fl_b = self.m.r32(esi.wrapping_add(0x1DC));
                ebp = ebp.wrapping_sub(self.m.r32(esi.wrapping_add(0x1DC)));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51410C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51410C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x51410C);
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x66;
                eax = self.m.r32(esi.wrapping_add(0x84));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if fl_a == fl_b { pc = 0x514131; continue; }
                pc = 0x51412A;
                continue;
            }
            0x51412A => {
                ebx = (ebx & !0xFF) | ((1) & 0xFF);
                pc = 0x514253;
                continue;
            }
            0x514131 => {
                fl_a = ebp; fl_b = self.m.r32(esi.wrapping_add(0x334));
                edi = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x30;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x514150; continue; }
                pc = 0x514149;
                continue;
            }
            0x514149 => {
                ebx = (ebx & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                pc = 0x514253;
                continue;
            }
            0x514150 => {
                fl_a = self.m.r32(esi.wrapping_add(0x330)); fl_b = 0;
                if fl_a == fl_b { pc = 0x514166; continue; }
                pc = 0x514159;
                continue;
            }
            0x514159 => {
                edx = self.m.r32(esi.wrapping_add(0x328));
                edx = edx ^ ebp;
                fl_a = edx; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                pc = 0x51416F;
                continue;
            }
            0x514166 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1A8)); fl_b = ebp;
                ebx = (ebx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                pc = 0x51416F;
                continue;
            }
            0x51416F => {
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x514253; continue; }
                pc = 0x514177;
                continue;
            }
            0x514177 => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x514253; continue; }
                pc = 0x51417F;
                continue;
            }
            0x51417F => {
                fl_a = self.m.r32(eax.wrapping_add(0xEF38)); fl_b = 0;
                if fl_a == fl_b { pc = 0x514253; continue; }
                pc = 0x51418C;
                continue;
            }
            0x51418C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514191);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x514191); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x514191);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5141A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5141A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x5141A9);
                eax = self.m.r32(esi.wrapping_add(0xFC));
                edi = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5141BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f190(&mut r) { self.gen_bt.push(0x5141BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x5141BA);
                { let v = 0x6FC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5141C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x5141C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x5141C4);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                edi = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644A4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5141EA; continue; }
                pc = 0x5141DE;
                continue;
            }
            0x5141DE => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5141E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5141E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x5141E5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x514253;
                continue;
            }
            0x5141EA => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5141FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x5141FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x5141FB);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x514217; continue; }
                pc = 0x514207;
                continue;
            }
            0x514207 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51420D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51420D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x51420D);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514212);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x514212); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x514212);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x514217;
                continue;
            }
            0x514217 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x514244; continue; }
                pc = 0x514225;
                continue;
            }
            0x514225 => {
                pc = 0x514230;
                continue;
            }
            0x514230 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x514230; continue; }
                pc = 0x514244;
                continue;
            }
            0x514244 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514250);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x514250); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x514250);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x514253;
                continue;
            }
            0x514253 => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x66;
                self.m.w32(esi.wrapping_add(0x334), (ebp));
                if fl_a != fl_b { pc = 0x514263; continue; }
                pc = 0x51425F;
                continue;
            }
            0x51425F => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5142E1; continue; }
                pc = 0x514263;
                continue;
            }
            0x514263 => {
                edi = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD971)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) >= (fl_b as u8 as i8) { pc = 0x5142B3; continue; }
                pc = 0x514272;
                continue;
            }
            0x514272 => {
                eax = self.m.r32(esi.wrapping_add(0x328));
                ecx = eax;
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5142B3; continue; }
                pc = 0x51427E;
                continue;
            }
            0x51427E => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                ecx = ecx.wrapping_mul(0x32);
                let addo = 0x1AFFFF;
                ecx = ecx.wrapping_add(0x1AFFFF);
                fl_a = ecx; fl_b = addo;
                eax = 0x4BDA12F7;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(edi.wrapping_add(0x5CC));
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x32C));
                ecx = ecx.wrapping_sub(self.m.r32(esi.wrapping_add(0x32C)));
                fl_c = (((edx as i32) >> (19 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x13 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51449B; continue; }
                pc = 0x5142B3;
                continue;
            }
            0x5142B3 => {
                edx = self.m.r32(edi.wrapping_add(0x5CC));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x32C), (edx));
                self.m.w32(esi.wrapping_add(0x328), (eax));
                self.m.w32(esi.wrapping_add(0x1F4), (ecx));
                self.m.w32(esi.wrapping_add(0x1EC), (0xFFFFFFFF));
                self.m.w32(esi.wrapping_add(0x1F0), (eax));
                pc = 0x5142E1;
                continue;
            }
            0x5142E1 => {
                fl_a = self.m.r32(esi.wrapping_add(0x330)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5142F7; continue; }
                pc = 0x5142EA;
                continue;
            }
            0x5142EA => {
                self.m.w32(esi.wrapping_add(0x1A8), (ebp));
                self.m.w8(esi.wrapping_add(0x338), (0) as u8);
                pc = 0x5142F7;
                continue;
            }
            0x5142F7 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51449B; continue; }
                pc = 0x514304;
                continue;
            }
            0x514304 => {
                eax = self.m.r32(esi.wrapping_add(0x1F0));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                edx = eax;
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x6A9518));
                ecx = ecx.wrapping_mul(ebp);
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x10));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x10)));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = self.m.r32(esi.wrapping_add(0x1F4));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(0x1F4)));
                fl_a = ecx; fl_b = addo;
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51433E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500100(&mut r) { self.gen_bt.push(0x51433E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x51433E);
                ebx = eax;
                fl_a = ebx; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5143AA; continue; }
                pc = 0x514345;
                continue;
            }
            0x514345 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                ecx = ebp;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514363);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500100(&mut r) { self.gen_bt.push(0x514363); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x514363);
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5143A3; continue; }
                pc = 0x514367;
                continue;
            }
            0x514367 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x7E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514372);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x514372); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x514372);
                pc = 0x514372;
                continue;
            }
            0x514372 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x65;
                if fl_a == fl_b { pc = 0x5143CD; continue; }
                pc = 0x51437A;
                continue;
            }
            0x51437A => {
                fl_a = eax; fl_b = 0x8B;
                if fl_a == fl_b { pc = 0x5143CD; continue; }
                pc = 0x514381;
                continue;
            }
            0x514381 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0x1F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5143C2; continue; }
                pc = 0x514392;
                continue;
            }
            0x514392 => {
                fl_a = eax; fl_b = 0x20;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51439C; continue; }
                pc = 0x514397;
                continue;
            }
            0x514397 => {
                fl_a = ebx; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5143C2; continue; }
                pc = 0x51439C;
                continue;
            }
            0x51439C => {
                { let v = 0x88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5143C4;
                continue;
            }
            0x5143A3 => {
                ebx = 1;
                pc = 0x5143AF;
                continue;
            }
            0x5143AA => {
                fl_a = ebx; fl_b = 1;
                if fl_a != fl_b { pc = 0x514372; continue; }
                pc = 0x5143AF;
                continue;
            }
            0x5143AF => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x66;
                if fl_a == fl_b { pc = 0x5143CD; continue; }
                pc = 0x5143B5;
                continue;
            }
            0x5143B5 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x66; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5143C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5143C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x5143C0);
                pc = 0x5143CD;
                continue;
            }
            0x5143C2 => {
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5143C4;
                continue;
            }
            0x5143C4 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5143CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5143CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x5143CD);
                pc = 0x5143CD;
                continue;
            }
            0x5143CD => {
                ebp = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5143DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x5143DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x5143DB);
                eax = ebp;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                self.m.w32(esi.wrapping_add(0x19C), (1));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x328)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x328), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x328)); fl_b = addo;
                fl_a = ebx; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5143FD; continue; }
                pc = 0x5143F6;
                continue;
            }
            0x5143F6 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5143FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_519f60(&mut r) { self.gen_bt.push(0x5143FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x5143FD);
                pc = 0x5143FD;
                continue;
            }
            0x5143FD => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x66;
                if fl_a != fl_b { pc = 0x51449B; continue; }
                pc = 0x514407;
                continue;
            }
            0x514407 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 0x89;
                if fl_a != fl_b { pc = 0x51449B; continue; }
                pc = 0x514415;
                continue;
            }
            0x514415 => {
                ecx = self.m.r32(esi.wrapping_add(0x1F0));
                ebx = self.m.r32(esi.wrapping_add(0x1F0));
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                let addo = 0xF5C;
                ebx = ebx.wrapping_add(0xF5C);
                fl_a = ebx; fl_b = addo;
                fl_a = ecx; fl_b = 0x8000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x514455; continue; }
                pc = 0x514435;
                continue;
            }
            0x514435 => {
                edx = ebx;
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = 0x8000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x514455; continue; }
                pc = 0x514445;
                continue;
            }
            0x514445 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514455);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x514455); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x514455);
                pc = 0x514455;
                continue;
            }
            0x514455 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                self.m.w32(esi.wrapping_add(0x1F0), (ebx));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514469);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x514469); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x514469);
                eax = (((self.m.r16(esi.wrapping_add(0x1F2)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1EC));
                if fl_a == fl_b { pc = 0x51449B; continue; }
                pc = 0x514478;
                continue;
            }
            0x514478 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514488);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x514488); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5140E0, 0x514488);
                ecx = (((self.m.r16(esi.wrapping_add(0x1F2)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(esi.wrapping_add(0x1F4), (ebp));
                self.m.w32(esi.wrapping_add(0x1EC), (ecx));
                pc = 0x51449B;
                continue;
            }
            0x51449B => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5144b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5144b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5144B0, 0);
        let mut pc = 0x5144B0u32;
        loop {
            match pc {
            0x5144B0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x218));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x214)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x214), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x214)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x214));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x84));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0x10000;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x514591; continue; }
                pc = 0x5144F0;
                continue;
            }
            0x5144F0 => {
                let addo = 0x80000;
                ecx = ecx.wrapping_add(0x80000);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                pc = 0x5144FA;
                continue;
            }
            0x5144FA => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(esi.wrapping_add(0x214)).wrapping_add(0xFFFF0000)); self.m.w32(esi.wrapping_add(0x214), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x214)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x10), (0xDFFFF));
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0x20), (edi));
                self.m.w32(esp.wrapping_add(0x24), (edi));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                self.m.w32(esp.wrapping_add(0x2C), (0x84));
                self.m.w32(esp.wrapping_add(0x30), (edi));
                self.m.w32(esp.wrapping_add(0x34), (edx));
                self.m.w32(esp.wrapping_add(0x38), (0xA3D));
                eax = self.m.r32(ecx.wrapping_add(0x68));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x514585; continue; }
                pc = 0x51454A;
                continue;
            }
            0x51454A => {
                pc = 0x514550;
                continue;
            }
            0x514550 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0x1A;
                if fl_a != fl_b { pc = 0x51455B; continue; }
                pc = 0x514556;
                continue;
            }
            0x514556 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x514563; continue; }
                pc = 0x51455B;
                continue;
            }
            0x51455B => {
                eax = self.m.r32(eax);
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x514550; continue; }
                pc = 0x514561;
                continue;
            }
            0x514561 => {
                pc = 0x514585;
                continue;
            }
            0x514563 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x514585; continue; }
                pc = 0x51456A;
                continue;
            }
            0x51456A => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x56; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514580);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x514580); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5144B0, 0x514580);
                edx = 0x10000;
                pc = 0x514585;
                continue;
            }
            0x514585 => {
                fl_a = self.m.r32(esi.wrapping_add(0x214)); fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5144FA; continue; }
                pc = 0x514591;
                continue;
            }
            0x514591 => {
                let addo = 0xFFFFF334;
                { let v = (self.m.r32(esi.wrapping_add(0x218)).wrapping_add(0xFFFFF334)); self.m.w32(esi.wrapping_add(0x218), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x218)); fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x5145A3; continue; }
                pc = 0x51459D;
                continue;
            }
            0x51459D => {
                self.m.w32(esi.wrapping_add(0x218), (edi));
                pc = 0x5145A3;
                continue;
            }
            0x5145A3 => {
                edi = self.m.r32(esp);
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

    /// WA 0x5145b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5145b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5145B0, 0);
        let mut pc = 0x5145B0u32;
        loop {
            match pc {
            0x5145B0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x210));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x20C)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x20C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x20C)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x20C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x84));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5146A0; continue; }
                pc = 0x5145F2;
                continue;
            }
            0x5145F2 => {
                let addo = 0x70000;
                ecx = ecx.wrapping_add(0x70000);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                pc = 0x5145FC;
                continue;
            }
            0x5145FC => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(esi.wrapping_add(0x210));
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(esi.wrapping_add(0x20C)).wrapping_add(0xFFFF0000)); self.m.w32(esi.wrapping_add(0x20C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x20C)); fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x34), (ecx));
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x10), (0xE0000));
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0x20), (edi));
                self.m.w32(esp.wrapping_add(0x24), (edi));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                self.m.w32(esp.wrapping_add(0x2C), (0x1FB));
                self.m.w32(esp.wrapping_add(0x30), (edi));
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                eax = self.m.r32(edx.wrapping_add(0x68));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x514690; continue; }
                pc = 0x51465F;
                continue;
            }
            0x51465F => {
                pc = 0x514660;
                continue;
            }
            0x514660 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0x1A;
                if fl_a != fl_b { pc = 0x51466B; continue; }
                pc = 0x514666;
                continue;
            }
            0x514666 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x514673; continue; }
                pc = 0x51466B;
                continue;
            }
            0x51466B => {
                eax = self.m.r32(eax);
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x514660; continue; }
                pc = 0x514671;
                continue;
            }
            0x514671 => {
                pc = 0x514690;
                continue;
            }
            0x514673 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x514690; continue; }
                pc = 0x51467A;
                continue;
            }
            0x51467A => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x56; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514690);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x514690); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5145B0, 0x514690);
                pc = 0x514690;
                continue;
            }
            0x514690 => {
                fl_a = self.m.r32(esi.wrapping_add(0x20C)); fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5145FC; continue; }
                pc = 0x5146A0;
                continue;
            }
            0x5146A0 => {
                eax = self.m.r32(esi.wrapping_add(0x210));
                fl_a = eax; fl_b = 0x1999;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5146BE; continue; }
                pc = 0x5146AD;
                continue;
            }
            0x5146AD => {
                let addo = 0xFFFFE667;
                eax = eax.wrapping_add(0xFFFFE667);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x210), (eax));
                edi = self.m.r32(esp);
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
            0x5146BE => {
                self.m.w32(esi.wrapping_add(0x210), (edi));
                edi = self.m.r32(esp);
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

    /// WA 0x5146d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5146d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5146D0, 0);
        let mut pc = 0x5146D0u32;
        loop {
            match pc {
            0x5146D0 => {
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                eax = self.m.r32(esi.wrapping_add(0x84));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esp, (eax));
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x83;
                eax = eax.wrapping_sub(0x83);
                if fl_a == fl_b { pc = 0x5146F5; continue; }
                pc = 0x5146EC;
                continue;
            }
            0x5146EC => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x5147B0; continue; }
                pc = 0x5146F5;
                continue;
            }
            0x5146F5 => {
                let addo = 0x4000;
                { let v = (self.m.r32(esi.wrapping_add(0x21C)).wrapping_add(0x4000)); self.m.w32(esi.wrapping_add(0x21C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x21C)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x21C));
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5147B0; continue; }
                pc = 0x514710;
                continue;
            }
            0x514710 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ecx.wrapping_sub(0x50000);
                pc = 0x514720;
                continue;
            }
            0x514720 => {
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(esi.wrapping_add(0x21C)).wrapping_add(0xFFFF0000)); self.m.w32(esi.wrapping_add(0x21C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x21C)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45F0), (eax));
                edx = self.m.r32(esi.wrapping_add(0x1A8));
                ecx = self.m.r32(esp.wrapping_add(8));
                edx = edx.wrapping_mul(0x30000);
                edi = edx.wrapping_add(ecx.wrapping_mul(1));
                ecx = self.m.r32(esi.wrapping_add(0x24));
                ecx = self.m.r32(ecx.wrapping_add(0x60));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x514773; continue; }
                pc = 0x514761;
                continue;
            }
            0x514761 => {
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0x18;
                if fl_a != fl_b { pc = 0x51476D; continue; }
                pc = 0x514767;
                continue;
            }
            0x514767 => {
                fl_a = self.m.r32(ecx.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5147B4; continue; }
                pc = 0x51476D;
                continue;
            }
            0x51476D => {
                ecx = self.m.r32(ecx);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x514761; continue; }
                pc = 0x514773;
                continue;
            }
            0x514773 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x514775;
                continue;
            }
            0x514775 => {
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (edi));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                self.m.w32(esp.wrapping_add(0x20), (0));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51479E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5471b0(&mut r) { self.gen_bt.push(0x51479E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5146D0, 0x51479E);
                fl_a = self.m.r32(esi.wrapping_add(0x21C)); fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x514720; continue; }
                pc = 0x5147AE;
                continue;
            }
            0x5147AE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5147B0;
                continue;
            }
            0x5147B0 => {
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5147B4 => {
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                pc = 0x514775;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5147c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5147c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5147C0, 0);
        let mut pc = 0x5147C0u32;
        loop {
            match pc {
            0x5147C0 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x184)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x514824; continue; }
                pc = 0x5147CC;
                continue;
            }
            0x5147CC => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                edx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = edx;
                esi = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5147E7; continue; }
                pc = 0x5147E1;
                continue;
            }
            0x5147E1 => {
                self.m.w32(eax.wrapping_add(0x5DC), (esi));
                pc = 0x5147E7;
                continue;
            }
            0x5147E7 => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5147F8; continue; }
                pc = 0x5147F2;
                continue;
            }
            0x5147F2 => {
                self.m.w32(eax.wrapping_add(0x7E48), (esi));
                pc = 0x5147F8;
                continue;
            }
            0x5147F8 => {
                let addo = 0x395;
                { let v = (self.m.r32(ecx.wrapping_add(0x180)).wrapping_add(0x395)); self.m.w32(ecx.wrapping_add(0x180), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x180)); fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0x180)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51485C; continue; }
                pc = 0x51480E;
                continue;
            }
            0x51480E => {
                self.m.w32(ecx.wrapping_add(0x180), (0));
                self.m.w32(ecx.wrapping_add(0x184), (0));
                pc = 0x51485C;
                continue;
            }
            0x514824 => {
                eax = self.m.r32(ecx.wrapping_add(0xFC));
                edx = self.m.r32(ecx.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = edx.wrapping_mul(0x9C);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x40EC));
                edx = (((self.m.r16(ecx.wrapping_add(0x17A)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51485C; continue; }
                pc = 0x514853;
                continue;
            }
            0x514853 => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x17C), (eax));
                pc = 0x51485C;
                continue;
            }
            0x51485C => {
                edi = self.m.r32(ecx.wrapping_add(0x178));
                esi = self.m.r32(ecx.wrapping_add(0x17C));
                fl_a = edi; fl_b = esi;
                if fl_a == fl_b { pc = 0x5148D9; continue; }
                pc = 0x51486C;
                continue;
            }
            0x51486C => {
                eax = esi;
                edx = 0x1999;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edi;
                edx = 0xE666;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = ebx.wrapping_add(eax.wrapping_mul(1));
                eax = esi;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(ecx.wrapping_add(0x178), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5148AD; continue; }
                pc = 0x5148A7;
                continue;
            }
            0x5148A7 => {
                self.m.w32(ecx.wrapping_add(0x178), (esi));
                pc = 0x5148AD;
                continue;
            }
            0x5148AD => {
                eax = (((self.m.r16(ecx.wrapping_add(0x17A)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = 0x270F;
                if fl_a <= fl_b { pc = 0x5148CD; continue; }
                pc = 0x5148BB;
                continue;
            }
            0x5148BB => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0x270F;
                fl_a = edx; fl_b = 0;
                eax = edx;
                pc = 0x5148CD;
                continue;
            }
            0x5148CD => {
                let addo = 0x312;
                ecx = ecx.wrapping_add(0x312);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5148D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565ad0(&mut r) { self.gen_bt.push(0x5148D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5147C0, 0x5148D9);
                pc = 0x5148D9;
                continue;
            }
            0x5148D9 => {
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

    /// WA 0x5148e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5148e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5148E0, 0);
        let mut pc = 0x5148E0u32;
        loop {
            match pc {
            0x5148E0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x104)); fl_b = ebx;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x514A2A; continue; }
                pc = 0x5148F4;
                continue;
            }
            0x5148F4 => {
                eax = self.m.r32(0x7A0884);
                ecx = self.m.r32(eax.wrapping_add(0xA0));
                eax = self.m.r32(ecx.wrapping_add(0x40));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(0x1C), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(eax.wrapping_add(0x20), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(eax.wrapping_add(0x24), (edx));
                pc = 0x514922;
                continue;
            }
            0x514922 => {
                eax = self.m.r32(0x7A0884);
                ecx = self.m.r32(eax.wrapping_add(0xA0));
                eax = self.m.r32(ecx.wrapping_add(0x40));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x514A0A; continue; }
                pc = 0x51493B;
                continue;
            }
            0x51493B => {
                esi = self.m.r32(ecx);
                edx = ecx.wrapping_add(8);
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x514A0A; continue; }
                pc = 0x514948;
                continue;
            }
            0x514948 => {
                fl_a = esi; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x514A0A; continue; }
                pc = 0x514954;
                continue;
            }
            0x514954 => {
                ecx = self.m.r32(ecx.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                edx = self.m.r32(edx);
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                if fl_a != 0 { pc = 0x514965; continue; }
                pc = 0x514960;
                continue;
            }
            0x514960 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                pc = 0x514967;
                continue;
            }
            0x514965 => {
                fl_a = ecx; fl_b = self.m.r32(eax);
                ecx = ecx.wrapping_sub(self.m.r32(eax));
                pc = 0x514967;
                continue;
            }
            0x514967 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x18), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                eax = edx.wrapping_sub(2);
                fl_a = eax; fl_b = 0x60;
                if fl_a > fl_b { pc = 0x514922; continue; }
                pc = 0x514976;
                continue;
            }
            0x514976 => {
                edx = (self.m.r8(eax.wrapping_add(0x514A50)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x514A34));
                continue;
            }
            0x514984 => {
                ebx = 1;
                pc = 0x514922;
                continue;
            }
            0x51498B => {
                ebp = 1;
                pc = 0x514922;
                continue;
            }
            0x514992 => {
                self.m.w32(esp.wrapping_add(0xC), (1));
                pc = 0x514922;
                continue;
            }
            0x51499C => {
                self.m.w32(esp.wrapping_add(0x10), (1));
                pc = 0x514922;
                continue;
            }
            0x5149A9 => {
                self.m.w32(esp.wrapping_add(0x14), (1));
                pc = 0x514922;
                continue;
            }
            0x5149B6 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(edi.wrapping_add(0x3F4), (edx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                self.m.w32(edi.wrapping_add(0x3E4), (eax));
                self.m.w32(edi.wrapping_add(0x3E8), (ecx));
                self.m.w32(edi.wrapping_add(0x3EC), (ebx));
                self.m.w32(edi.wrapping_add(0x3F0), (ebp));
                if fl_a == fl_b { pc = 0x5149F6; continue; }
                pc = 0x5149E6;
                continue;
            }
            0x5149E6 => {
                fl_a = ebp; fl_b = edx;
                if fl_a == fl_b { pc = 0x5149F6; continue; }
                pc = 0x5149EA;
                continue;
            }
            0x5149EA => {
                self.m.w32(edi.wrapping_add(0x3F0), (edx));
                self.m.w32(edi.wrapping_add(0x3EC), (edx));
                pc = 0x5149F6;
                continue;
            }
            0x5149F6 => {
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x514A0A; continue; }
                pc = 0x5149FA;
                continue;
            }
            0x5149FA => {
                fl_a = ecx; fl_b = edx;
                if fl_a == fl_b { pc = 0x514A0A; continue; }
                pc = 0x5149FE;
                continue;
            }
            0x5149FE => {
                self.m.w32(edi.wrapping_add(0x3E8), (edx));
                self.m.w32(edi.wrapping_add(0x3E4), (edx));
                pc = 0x514A0A;
                continue;
            }
            0x514A0A => {
                eax = self.m.r32(0x7A0884);
                ecx = self.m.r32(eax.wrapping_add(0xA0));
                eax = self.m.r32(ecx.wrapping_add(0x40));
                edx = self.m.r32(eax.wrapping_add(0x1C));
                self.m.w32(eax.wrapping_add(0xC), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x24));
                self.m.w32(eax.wrapping_add(0x18), (edx));
                pc = 0x514A2A;
                continue;
            }
            0x514A2A => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x514ac0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_514ac0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x514AC0, 0);
        let mut pc = 0x514AC0u32;
        loop {
            match pc {
            0x514AC0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x1DC)); fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x514AE5; continue; }
                pc = 0x514AD1;
                continue;
            }
            0x514AD1 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1E0)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x514AE5; continue; }
                pc = 0x514AD9;
                continue;
            }
            0x514AD9 => {
                self.m.w32(esi.wrapping_add(0x1E0), (ebx));
                self.m.w32(esi.wrapping_add(0x1DC), (ebx));
                pc = 0x514AE5;
                continue;
            }
            0x514AE5 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1D4)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x514B01; continue; }
                pc = 0x514AED;
                continue;
            }
            0x514AED => {
                fl_a = self.m.r32(esi.wrapping_add(0x1D8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x514B01; continue; }
                pc = 0x514AF5;
                continue;
            }
            0x514AF5 => {
                self.m.w32(esi.wrapping_add(0x1D8), (ebx));
                self.m.w32(esi.wrapping_add(0x1D4), (ebx));
                pc = 0x514B01;
                continue;
            }
            0x514B01 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                ecx = self.m.r32(esi.wrapping_add(0x1D4));
                edx = self.m.r32(esi.wrapping_add(0x1D8));
                edi = self.m.r32(esi.wrapping_add(0x1DC));
                ebp = self.m.r32(esi.wrapping_add(0x1E0));
                let addo = 0xFFFFFF88;
                eax = eax.wrapping_add(0xFFFFFF88);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 5;
                self.m.w32(esi.wrapping_add(0x3E4), (ecx));
                self.m.w32(esi.wrapping_add(0x3E8), (edx));
                self.m.w32(esi.wrapping_add(0x3EC), (edi));
                self.m.w32(esi.wrapping_add(0x3F0), (ebp));
                if fl_a > fl_b { pc = 0x514B6D; continue; }
                pc = 0x514B3C;
                continue;
            }
            0x514B3C => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x514D84));
                continue;
            }
            0x514B43 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514B48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_513d90(&mut r) { self.gen_bt.push(0x514B48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514AC0, 0x514B48);
                pc = 0x514D5E;
                continue;
            }
            0x514B4D => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514B54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_513eb0(&mut r) { self.gen_bt.push(0x514B54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514AC0, 0x514B54);
                pc = 0x514D5E;
                continue;
            }
            0x514B59 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514B5E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_513ff0(&mut r) { self.gen_bt.push(0x514B5E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514AC0, 0x514B5E);
                pc = 0x514D5E;
                continue;
            }
            0x514B63 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514B68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_513f00(&mut r) { self.gen_bt.push(0x514B68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514AC0, 0x514B68);
                pc = 0x514D5E;
                continue;
            }
            0x514B6D => {
                eax = self.m.r32(esi.wrapping_add(0x1B4));
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x514B80; continue; }
                pc = 0x514B77;
                continue;
            }
            0x514B77 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x1B4), (eax));
                pc = 0x514B80;
                continue;
            }
            0x514B80 => {
                eax = self.m.r32(esi.wrapping_add(0x1B8));
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x514B93; continue; }
                pc = 0x514B8A;
                continue;
            }
            0x514B8A => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x1B8), (eax));
                pc = 0x514B93;
                continue;
            }
            0x514B93 => {
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x514BA5; continue; }
                pc = 0x514B97;
                continue;
            }
            0x514B97 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1B4)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x514BA5; continue; }
                pc = 0x514B9F;
                continue;
            }
            0x514B9F => {
                self.m.w32(esi.wrapping_add(0x1B4), (ebx));
                pc = 0x514BA5;
                continue;
            }
            0x514BA5 => {
                fl_a = edx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x514BB7; continue; }
                pc = 0x514BA9;
                continue;
            }
            0x514BA9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1B8)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x514BB7; continue; }
                pc = 0x514BB1;
                continue;
            }
            0x514BB1 => {
                self.m.w32(esi.wrapping_add(0x1B8), (ebx));
                pc = 0x514BB7;
                continue;
            }
            0x514BB7 => {
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x514C9E; continue; }
                pc = 0x514BBF;
                continue;
            }
            0x514BBF => {
                fl_a = ebp; fl_b = ebx;
                if fl_a != fl_b { pc = 0x514C9E; continue; }
                pc = 0x514BC7;
                continue;
            }
            0x514BC7 => {
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x514BE9; continue; }
                pc = 0x514BCB;
                continue;
            }
            0x514BCB => {
                fl_a = edx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x514BE9; continue; }
                pc = 0x514BCF;
                continue;
            }
            0x514BCF => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x66;
                if fl_a != fl_b { pc = 0x514D5E; continue; }
                pc = 0x514BD9;
                continue;
            }
            0x514BD9 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514BE4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x514BE4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514AC0, 0x514BE4);
                pc = 0x514D5E;
                continue;
            }
            0x514BE9 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x514C41; continue; }
                pc = 0x514BF4;
                continue;
            }
            0x514BF4 => {
                eax = (self.m.r8(eax.wrapping_add(0x514DA8)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x514D9C));
                continue;
            }
            0x514C02 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514C0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x514C0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514AC0, 0x514C0D);
                pc = 0x514C0D;
                continue;
            }
            0x514C0D => {
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                edx = self.m.r32(esi.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x514D5E; continue; }
                pc = 0x514C37;
                continue;
            }
            0x514C37 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514C3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51d100(&mut r) { self.gen_bt.push(0x514C3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514AC0, 0x514C3C);
                pc = 0x514D5E;
                continue;
            }
            0x514C41 => {
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                edx = self.m.r32(esi.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x514D5E; continue; }
                pc = 0x514C6B;
                continue;
            }
            0x514C6B => {
                eax = self.m.r32(esi.wrapping_add(0x36C));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x514D5E; continue; }
                pc = 0x514C79;
                continue;
            }
            0x514C79 => {
                ecx = self.m.r32(eax.wrapping_add(0x30));
                fl_a = ecx; fl_b = 1;
                if fl_a == fl_b { pc = 0x514C94; continue; }
                pc = 0x514C81;
                continue;
            }
            0x514C81 => {
                fl_a = ecx; fl_b = 4;
                if fl_a != fl_b { pc = 0x514D5E; continue; }
                pc = 0x514C8A;
                continue;
            }
            0x514C8A => {
                fl_a = self.m.r32(eax.wrapping_add(0x34)); fl_b = 0xB;
                if fl_a != fl_b { pc = 0x514D5E; continue; }
                pc = 0x514C94;
                continue;
            }
            0x514C94 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514C99);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51d100(&mut r) { self.gen_bt.push(0x514C99); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514AC0, 0x514C99);
                pc = 0x514D5E;
                continue;
            }
            0x514C9E => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x98;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x514CBC; continue; }
                pc = 0x514CB0;
                continue;
            }
            0x514CB0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x258)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x514D5E; continue; }
                pc = 0x514CBC;
                continue;
            }
            0x514CBC => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x514D5E; continue; }
                pc = 0x514CCB;
                continue;
            }
            0x514CCB => {
                eax = (self.m.r8(eax.wrapping_add(0x514DD8)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x514DD0));
                continue;
            }
            0x514CD9 => {
                ecx = self.m.r32(esi.wrapping_add(0x1F8));
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x1FC)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x1FC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1FC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x1FC));
                edi = 0xFFFF0000;
                fl_a = edi & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x514D1A; continue; }
                pc = 0x514CF4;
                continue;
            }
            0x514CF4 => {
                ebp = 0x66;
                pc = 0x514D00;
                continue;
            }
            0x514D00 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514D07);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5140e0(&mut r) { self.gen_bt.push(0x514D07); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514AC0, 0x514D07);
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x514D1A; continue; }
                pc = 0x514D0C;
                continue;
            }
            0x514D0C => {
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x1FC)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x1FC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1FC)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x1FC)) & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x514D00; continue; }
                pc = 0x514D1A;
                continue;
            }
            0x514D1A => {
                edx = self.m.r32(esi.wrapping_add(0xFC));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x51C);
                fl_a = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4628)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x514D5E; continue; }
                pc = 0x514D33;
                continue;
            }
            0x514D33 => {
                eax = self.m.r32(esi.wrapping_add(0x1F8));
                let addo = 0x7AE;
                eax = eax.wrapping_add(0x7AE);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x514D4C; continue; }
                pc = 0x514D45;
                continue;
            }
            0x514D45 => {
                eax = 0x10000;
                pc = 0x514D58;
                continue;
            }
            0x514D4C => {
                fl_a = eax; fl_b = 0x20000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x514D58; continue; }
                pc = 0x514D53;
                continue;
            }
            0x514D53 => {
                eax = 0x20000;
                pc = 0x514D58;
                continue;
            }
            0x514D58 => {
                self.m.w32(esi.wrapping_add(0x1F8), (eax));
                pc = 0x514D5E;
                continue;
            }
            0x514D5E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x1D4), (ebx));
                self.m.w32(esi.wrapping_add(0x1D8), (ebx));
                self.m.w32(esi.wrapping_add(0x1DC), (ebx));
                self.m.w32(esi.wrapping_add(0x1E0), (ebx));
                self.m.w32(esi.wrapping_add(0x330), (ebx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x514e00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_514e00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x514E00, 0);
        let mut pc = 0x514E00u32;
        loop {
            match pc {
            0x514E00 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514E09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515180(&mut r) { self.gen_bt.push(0x514E09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514E00, 0x514E09);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514E0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515130(&mut r) { self.gen_bt.push(0x514E0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514E00, 0x514E0E);
                edx = self.m.r32(esi.wrapping_add(0x3A8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = edi;
                if fl_a == fl_b { pc = 0x514E4D; continue; }
                pc = 0x514E1A;
                continue;
            }
            0x514E1A => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x514E4D; continue; }
                pc = 0x514E22;
                continue;
            }
            0x514E22 => {
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x514E4D; continue; }
                pc = 0x514E26;
                continue;
            }
            0x514E26 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x514E3E; continue; }
                pc = 0x514E2E;
                continue;
            }
            0x514E2E => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514E3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x514E3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514E00, 0x514E3C);
                pc = 0x514E4D;
                continue;
            }
            0x514E3E => {
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(ebx.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514E4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x514E4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514E00, 0x514E4C);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x514E4D;
                continue;
            }
            0x514E4D => {
                edx = self.m.r32(esi.wrapping_add(0x3AC));
                fl_a = edx; fl_b = edi;
                self.m.w32(esi.wrapping_add(0x3A8), (edi));
                if fl_a == fl_b { pc = 0x514E93; continue; }
                pc = 0x514E5D;
                continue;
            }
            0x514E5D => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x514E93; continue; }
                pc = 0x514E65;
                continue;
            }
            0x514E65 => {
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x514E93; continue; }
                pc = 0x514E69;
                continue;
            }
            0x514E69 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x514E88; continue; }
                pc = 0x514E71;
                continue;
            }
            0x514E71 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514E7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x514E7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514E00, 0x514E7F);
                self.m.w32(esi.wrapping_add(0x3AC), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x514E88 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x28));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514E93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x514E93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514E00, 0x514E93);
                pc = 0x514E93;
                continue;
            }
            0x514E93 => {
                self.m.w32(esi.wrapping_add(0x3AC), (edi));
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

    /// WA 0x514ea0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_514ea0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x514EA0, 0);
        let mut pc = 0x514EA0u32;
        loop {
            match pc {
            0x514EA0 => {
                edx = self.m.r32(esi.wrapping_add(0x3B0));
                fl_a = edx & edx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x514F0E; continue; }
                pc = 0x514EAB;
                continue;
            }
            0x514EAB => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x68;
                eax = eax.wrapping_sub(0x68);
                fl_a = eax; fl_b = 0x22;
                if fl_a > fl_b { pc = 0x514ECC; continue; }
                pc = 0x514EB6;
                continue;
            }
            0x514EB6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514EBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e800(&mut r) { self.gen_bt.push(0x514EBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514EA0, 0x514EBB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x514ECC; continue; }
                pc = 0x514EBF;
                continue;
            }
            0x514EBF => {
                eax = edx;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514EC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546cd0(&mut r) { self.gen_bt.push(0x514EC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514EA0, 0x514EC8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x514F0E; continue; }
                pc = 0x514ECC;
                continue;
            }
            0x514ECC => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x3B0));
                if fl_a == fl_b { pc = 0x514F04; continue; }
                pc = 0x514EDB;
                continue;
            }
            0x514EDB => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x514F04; continue; }
                pc = 0x514EDF;
                continue;
            }
            0x514EDF => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x514EF7; continue; }
                pc = 0x514EE7;
                continue;
            }
            0x514EE7 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514EF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x514EF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514EA0, 0x514EF5);
                pc = 0x514F04;
                continue;
            }
            0x514EF7 => {
                eax = self.m.r32(eax.wrapping_add(8));
                ebx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(ebx.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514F04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x514F04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514EA0, 0x514F04);
                pc = 0x514F04;
                continue;
            }
            0x514F04 => {
                self.m.w32(esi.wrapping_add(0x3B0), (0));
                pc = 0x514F0E;
                continue;
            }
            0x514F0E => {
                eax = self.m.r32(esi.wrapping_add(0x3B4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x514F6F; continue; }
                pc = 0x514F18;
                continue;
            }
            0x514F18 => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514F1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546cd0(&mut r) { self.gen_bt.push(0x514F1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514EA0, 0x514F1F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x514F6F; continue; }
                pc = 0x514F23;
                continue;
            }
            0x514F23 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x3B4));
                if fl_a == fl_b { pc = 0x514F65; continue; }
                pc = 0x514F32;
                continue;
            }
            0x514F32 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x514F65; continue; }
                pc = 0x514F36;
                continue;
            }
            0x514F36 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x514F58; continue; }
                pc = 0x514F3E;
                continue;
            }
            0x514F3E => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514F4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x514F4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514EA0, 0x514F4C);
                self.m.w32(esi.wrapping_add(0x3B4), (0));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x514F58 => {
                eax = self.m.r32(eax.wrapping_add(8));
                ebx = self.m.r32(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0x28));
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514F65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x514F65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514EA0, 0x514F65);
                pc = 0x514F65;
                continue;
            }
            0x514F65 => {
                self.m.w32(esi.wrapping_add(0x3B4), (0));
                pc = 0x514F6F;
                continue;
            }
            0x514F6F => {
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

    /// WA 0x514f80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_514f80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x514F80, 0);
        let mut pc = 0x514F80u32;
        loop {
            match pc {
            0x514F80 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x7E4C)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x514FC2; continue; }
                pc = 0x514F8D;
                continue;
            }
            0x514F8D => {
                eax = ecx;
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                edx = self.m.r32(eax.wrapping_add(0x7E4C));
                if fl_a == fl_b { pc = 0x514FC2; continue; }
                pc = 0x514F9B;
                continue;
            }
            0x514F9B => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x514FC2; continue; }
                pc = 0x514F9F;
                continue;
            }
            0x514F9F => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x514FB7; continue; }
                pc = 0x514FA7;
                continue;
            }
            0x514FA7 => {
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514FB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x514FB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514F80, 0x514FB5);
                pc = 0x514FC2;
                continue;
            }
            0x514FB7 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x28));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514FC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x514FC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514F80, 0x514FC2);
                pc = 0x514FC2;
                continue;
            }
            0x514FC2 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x62; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514FD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546b50(&mut r) { self.gen_bt.push(0x514FD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514F80, 0x514FD2);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x7E4C), (eax));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6CC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514FEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x514FEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514F80, 0x514FEC);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x514FF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f60(&mut r) { self.gen_bt.push(0x514FF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514F80, 0x514FF9);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515004);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x515004); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514F80, 0x515004);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x515018; continue; }
                pc = 0x515008;
                continue;
            }
            0x515008 => {
                edx = self.m.r32(eax);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x19; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515018);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515018); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x514F80, 0x515018);
                pc = 0x515018;
                continue;
            }
            0x515018 => {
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

    /// WA 0x515020 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_515020(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x515020, 0);
        let mut pc = 0x515020u32;
        loop {
            match pc {
            0x515020 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x3B4));
                fl_a = edx & edx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x515068; continue; }
                pc = 0x515036;
                continue;
            }
            0x515036 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x515068; continue; }
                pc = 0x51503F;
                continue;
            }
            0x51503F => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x515068; continue; }
                pc = 0x515043;
                continue;
            }
            0x515043 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x51505B; continue; }
                pc = 0x51504B;
                continue;
            }
            0x51504B => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515059);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x515059); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515020, 0x515059);
                pc = 0x515068;
                continue;
            }
            0x51505B => {
                eax = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515068);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515068); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515020, 0x515068);
                pc = 0x515068;
                continue;
            }
            0x515068 => {
                fl_a = self.m.r32(edi.wrapping_add(0x88)); fl_b = 0xD8F00000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5150A1; continue; }
                pc = 0x515074;
                continue;
            }
            0x515074 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0x36;
                if fl_a != fl_b { pc = 0x5150A1; continue; }
                pc = 0x51507B;
                continue;
            }
            0x51507B => {
                ecx = self.m.r32(edi.wrapping_add(0x2E4));
                edx = self.m.r32(edi.wrapping_add(0x2E0));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x36; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515094);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546bb0(&mut r) { self.gen_bt.push(0x515094); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515020, 0x515094);
                self.m.w32(edi.wrapping_add(0x3B4), (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5150A1 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_add(0xE8);
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5150B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c20(&mut r) { self.gen_bt.push(0x5150B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515020, 0x5150B5);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0x3B4), (eax));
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

    /// WA 0x5150d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5150d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5150D0, 0);
        let mut pc = 0x5150D0u32;
        loop {
            match pc {
            0x5150D0 => {
                edx = self.m.r32(edi.wrapping_add(0x3B0));
                fl_a = edx & edx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x51510D; continue; }
                pc = 0x5150DB;
                continue;
            }
            0x5150DB => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51510D; continue; }
                pc = 0x5150E4;
                continue;
            }
            0x5150E4 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x51510D; continue; }
                pc = 0x5150E8;
                continue;
            }
            0x5150E8 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x515100; continue; }
                pc = 0x5150F0;
                continue;
            }
            0x5150F0 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5150FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x5150FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5150D0, 0x5150FE);
                pc = 0x51510D;
                continue;
            }
            0x515100 => {
                eax = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51510D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51510D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5150D0, 0x51510D);
                pc = 0x51510D;
                continue;
            }
            0x51510D => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_add(0xE8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515126);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c20(&mut r) { self.gen_bt.push(0x515126); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5150D0, 0x515126);
                self.m.w32(edi.wrapping_add(0x3B0), (eax));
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

    /// WA 0x515130 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_515130(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x515130, 0);
        let mut pc = 0x515130u32;
        loop {
            match pc {
            0x515130 => {
                edx = self.m.r32(esi.wrapping_add(0x3B4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = edi;
                if fl_a == fl_b { pc = 0x515172; continue; }
                pc = 0x51513D;
                continue;
            }
            0x51513D => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x515172; continue; }
                pc = 0x515145;
                continue;
            }
            0x515145 => {
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x515172; continue; }
                pc = 0x515149;
                continue;
            }
            0x515149 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x515167; continue; }
                pc = 0x515151;
                continue;
            }
            0x515151 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51515F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x51515F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515130, 0x51515F);
                self.m.w32(esi.wrapping_add(0x3B4), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x515167 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x28));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515172);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515172); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515130, 0x515172);
                pc = 0x515172;
                continue;
            }
            0x515172 => {
                self.m.w32(esi.wrapping_add(0x3B4), (edi));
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

    /// WA 0x515180 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_515180(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x515180, 0);
        let mut pc = 0x515180u32;
        loop {
            match pc {
            0x515180 => {
                edx = self.m.r32(esi.wrapping_add(0x3B0));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = edi;
                if fl_a == fl_b { pc = 0x5151C2; continue; }
                pc = 0x51518D;
                continue;
            }
            0x51518D => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5151C2; continue; }
                pc = 0x515195;
                continue;
            }
            0x515195 => {
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5151C2; continue; }
                pc = 0x515199;
                continue;
            }
            0x515199 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5151B7; continue; }
                pc = 0x5151A1;
                continue;
            }
            0x5151A1 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5151AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x5151AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515180, 0x5151AF);
                self.m.w32(esi.wrapping_add(0x3B0), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5151B7 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x28));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5151C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5151C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515180, 0x5151C2);
                pc = 0x5151C2;
                continue;
            }
            0x5151C2 => {
                self.m.w32(esi.wrapping_add(0x3B0), (edi));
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

    /// WA 0x5151d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5151d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5151D0, 0);
        let mut pc = 0x5151D0u32;
        loop {
            match pc {
            0x5151D0 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x170)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51523A; continue; }
                pc = 0x5151D9;
                continue;
            }
            0x5151D9 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x28C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51523A; continue; }
                pc = 0x5151E2;
                continue;
            }
            0x5151E2 => {
                eax = self.m.r32(ecx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x65;
                if fl_a == fl_b { pc = 0x5151F1; continue; }
                pc = 0x5151EA;
                continue;
            }
            0x5151EA => {
                fl_a = eax; fl_b = 0x8B;
                if fl_a != fl_b { pc = 0x51523A; continue; }
                pc = 0x5151F1;
                continue;
            }
            0x5151F1 => {
                eax = self.m.r32(ecx.wrapping_add(0xFC));
                edx = self.m.r32(ecx.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = edx.wrapping_mul(0x9C);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51523A; continue; }
                pc = 0x515218;
                continue;
            }
            0x515218 => {
                eax = self.m.r32(ecx.wrapping_add(0x36C));
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = 4;
                if fl_a != fl_b { pc = 0x515231; continue; }
                pc = 0x515224;
                continue;
            }
            0x515224 => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                fl_a = eax; fl_b = 7;
                if fl_a == fl_b { pc = 0x51523A; continue; }
                pc = 0x51522C;
                continue;
            }
            0x51522C => {
                fl_a = eax; fl_b = 0xC;
                if fl_a == fl_b { pc = 0x51523A; continue; }
                pc = 0x515231;
                continue;
            }
            0x515231 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51523A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51523A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5151D0, 0x51523A);
                pc = 0x51523A;
                continue;
            }
            0x51523A => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x515240 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_515240(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x515240, 0);
        let mut pc = 0x515240u32;
        loop {
            match pc {
            0x515240 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60D328; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515276);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515276); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x515276);
                fl_a = self.m.r32(ebx.wrapping_add(0x104)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51550E; continue; }
                pc = 0x515283;
                continue;
            }
            0x515283 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x108)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51550E; continue; }
                pc = 0x515290;
                continue;
            }
            0x515290 => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x65;
                if fl_a == fl_b { pc = 0x5152A3; continue; }
                pc = 0x515298;
                continue;
            }
            0x515298 => {
                fl_a = eax; fl_b = 0x8B;
                if fl_a != fl_b { pc = 0x51550E; continue; }
                pc = 0x5152A3;
                continue;
            }
            0x5152A3 => {
                eax = self.m.r32(esp.wrapping_add(0x34));
                fl_a = eax; fl_b = 0xB3;
                eax = eax.wrapping_sub(0xB3);
                if fl_a == fl_b { pc = 0x5152BC; continue; }
                pc = 0x5152AE;
                continue;
            }
            0x5152AE => {
                fl_a = eax; fl_b = 6;
                eax = eax.wrapping_sub(6);
                if fl_a == fl_b { pc = 0x5152BC; continue; }
                pc = 0x5152B3;
                continue;
            }
            0x5152B3 => {
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                if fl_a != fl_b { pc = 0x51550E; continue; }
                pc = 0x5152BC;
                continue;
            }
            0x5152BC => {
                eax = self.m.r32(ebx.wrapping_add(0x2B4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5152E3; continue; }
                pc = 0x5152C6;
                continue;
            }
            0x5152C6 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x2B4), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5152E3 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                edx = 0x10000;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_a = edx; fl_b = 0x1999;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x51550E; continue; }
                pc = 0x515300;
                continue;
            }
            0x515300 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515308);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x515308); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x515308);
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0x64;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x515314)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = ecx.wrapping_sub(0x44);
                esi = esp.wrapping_add(0x18);
                let addo = 0xC8;
                edx = edx.wrapping_add(0xC8);
                fl_a = edx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x2B4), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51532E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541920(&mut r) { self.gen_bt.push(0x51532E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x51532E);
                self.m.w32(esp.wrapping_add(0x2C), (0));
                eax = self.m.r32(esp.wrapping_add(0x34));
                fl_a = eax; fl_b = 0xB3;
                eax = eax.wrapping_sub(0xB3);
                if fl_a == fl_b { pc = 0x51544F; continue; }
                pc = 0x515345;
                continue;
            }
            0x515345 => {
                fl_a = eax; fl_b = 6;
                eax = eax.wrapping_sub(6);
                if fl_a != fl_b { pc = 0x515468; continue; }
                pc = 0x51534E;
                continue;
            }
            0x51534E => {
                eax = self.m.r32(ebx.wrapping_add(0x204));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x515386; continue; }
                pc = 0x515358;
                continue;
            }
            0x515358 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 0x19;
                edx = (edx & !0xFF) | ((((fl_a as i32) <= (fl_b as i32)) as u32) & 0xFF);
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0xFFFFFFE9;
                fl_a = edx; fl_b = 0;
                let addo = 0xE5;
                edx = edx.wrapping_add(0xE5);
                fl_a = edx; fl_b = addo;
                edi = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515377);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x515377); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x515377);
                self.m.w32(ebx.wrapping_add(0x204), (0));
                pc = 0x515468;
                continue;
            }
            0x515386 => {
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xBF;
                eax = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515396);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x515396); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x515396);
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xC2;
                eax = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5153A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x5153A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x5153A6);
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xC5;
                eax = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5153B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x5153B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x5153B6);
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xC8;
                eax = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5153C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x5153C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x5153C6);
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xCB;
                eax = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5153D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x5153D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x5153D6);
                { let v = 0x1E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xD1;
                eax = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5153E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x5153E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x5153E6);
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xD4;
                eax = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5153F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x5153F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x5153F6);
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xD7;
                eax = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515406);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x515406); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x515406);
                { let v = 0x1E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xE2;
                eax = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515416);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x515416); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x515416);
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xEB;
                eax = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515426);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x515426); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x515426);
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xE8;
                eax = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515436);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x515436); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x515436);
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xEE;
                eax = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515446);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x515446); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x515446);
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xDA;
                pc = 0x51545F;
                continue;
            }
            0x51544F => {
                fl_a = self.m.r32(ebx.wrapping_add(0x148)); fl_b = 0;
                if fl_a == fl_b { pc = 0x515468; continue; }
                pc = 0x515458;
                continue;
            }
            0x515458 => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xB6;
                pc = 0x51545F;
                continue;
            }
            0x51545F => {
                eax = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515468);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x515468); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x515468);
                pc = 0x515468;
                continue;
            }
            0x515468 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = esp.wrapping_add(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515475);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x515475); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x515475);
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515483);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5419c0(&mut r) { self.gen_bt.push(0x515483); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x515483);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x515501; continue; }
                pc = 0x515487;
                continue;
            }
            0x515487 => {
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x14);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515497);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516da0(&mut r) { self.gen_bt.push(0x515497); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x515497);
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(esp.wrapping_add(0x34));
                edx = self.m.r32(edx.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5154A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5154A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x5154A9);
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5154BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5154BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x5154BB);
                ecx = self.m.r32(ebx.wrapping_add(0x158));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5154CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x5154CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x5154CF);
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = 0xB6;
                if fl_a != fl_b { pc = 0x515501; continue; }
                pc = 0x5154D9;
                continue;
            }
            0x5154D9 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5154E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x5154E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x5154E8);
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                ecx = 6;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x5154F4)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edi = ebx;
                let addo = 0xE;
                edx = edx.wrapping_add(0xE);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515501);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x515501); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x515501);
                pc = 0x515501;
                continue;
            }
            0x515501 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51550B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x51550B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515240, 0x51550B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x51550E;
                continue;
            }
            0x51550E => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x515530 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_515530(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x515530, 0);
        let mut pc = 0x515530u32;
        loop {
            match pc {
            0x515530 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(esi.wrapping_add(0x154)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x515548; continue; }
                pc = 0x515541;
                continue;
            }
            0x515541 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x515548 => {
                eax = self.m.r32(esi.wrapping_add(0x100));
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51555F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501340(&mut r) { self.gen_bt.push(0x51555F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515530, 0x51555F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x515592; continue; }
                pc = 0x515563;
                continue;
            }
            0x515563 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1B2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x515592; continue; }
                pc = 0x515578;
                continue;
            }
            0x515578 => {
                ecx = self.m.r32(esi.wrapping_add(0x100));
                edx = self.m.r32(esi.wrapping_add(0xFC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51558E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501340(&mut r) { self.gen_bt.push(0x51558E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515530, 0x51558E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x515563; continue; }
                pc = 0x515592;
                continue;
            }
            0x515592 => {
                eax = edi;
                edi = self.m.r32(esp);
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

    /// WA 0x5155a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5155a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5155A0, 0);
        let mut pc = 0x5155A0u32;
        loop {
            match pc {
            0x5155A0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x7E4C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x515602; continue; }
                pc = 0x5155B2;
                continue;
            }
            0x5155B2 => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5155B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546cd0(&mut r) { self.gen_bt.push(0x5155B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5155A0, 0x5155B9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x515602; continue; }
                pc = 0x5155BD;
                continue;
            }
            0x5155BD => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                edx = self.m.r32(eax.wrapping_add(0x7E4C));
                if fl_a == fl_b { pc = 0x5155F5; continue; }
                pc = 0x5155CC;
                continue;
            }
            0x5155CC => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5155F5; continue; }
                pc = 0x5155D0;
                continue;
            }
            0x5155D0 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5155E8; continue; }
                pc = 0x5155D8;
                continue;
            }
            0x5155D8 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5155E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x5155E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5155A0, 0x5155E6);
                pc = 0x5155F5;
                continue;
            }
            0x5155E8 => {
                eax = self.m.r32(eax.wrapping_add(8));
                ebx = self.m.r32(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0x28));
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5155F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5155F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5155A0, 0x5155F5);
                pc = 0x5155F5;
                continue;
            }
            0x5155F5 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x7E4C), (0));
                pc = 0x515602;
                continue;
            }
            0x515602 => {
                fl_a = self.m.r32(esi.wrapping_add(0x2DC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51563D; continue; }
                pc = 0x51560B;
                continue;
            }
            0x51560B => {
                eax = self.m.r32(esi.wrapping_add(0x84));
                fl_a = eax; fl_b = 0xFF800000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51562E; continue; }
                pc = 0x515618;
                continue;
            }
            0x515618 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x77C0));
                let addo = 0x80;
                edx = edx.wrapping_add(0x80);
                fl_a = edx; fl_b = addo;
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51563D; continue; }
                pc = 0x51562E;
                continue;
            }
            0x51562E => {
                self.m.w32(esi.wrapping_add(0x2DC), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51563D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_514f80(&mut r) { self.gen_bt.push(0x51563D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5155A0, 0x51563D);
                pc = 0x51563D;
                continue;
            }
            0x51563D => {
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

    /// WA 0x515650 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_515650(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x515650, 0);
        let mut pc = 0x515650u32;
        loop {
            match pc {
            0x515650 => {
                fl_a = esp; fl_b = 0x418;
                esp = esp.wrapping_sub(0x418);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x424));
                eax = self.m.r32(ebp.wrapping_add(0x94));
                ebx = self.m.r32(ebp.wrapping_add(0x84));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x88));
                ecx = ebp;
                self.m.w32(esp.wrapping_add(0x10), (edi));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515682);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5147c0(&mut r) { self.gen_bt.push(0x515682); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515682);
                ecx = self.m.r32(ebp.wrapping_add(0x1A8));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_add(0x1B0);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x28F;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51569D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546a90(&mut r) { self.gen_bt.push(0x51569D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x51569D);
                fl_a = self.m.r32(ebp.wrapping_add(0x90)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5156CE; continue; }
                pc = 0x5156A6;
                continue;
            }
            0x5156A6 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x94)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5156CE; continue; }
                pc = 0x5156AF;
                continue;
            }
            0x5156AF => {
                fl_a = self.m.r32(ebp.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5156CE; continue; }
                pc = 0x5156B8;
                continue;
            }
            0x5156B8 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xB4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5156CE; continue; }
                pc = 0x5156C1;
                continue;
            }
            0x5156C1 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xB8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x515766; continue; }
                pc = 0x5156CE;
                continue;
            }
            0x5156CE => {
                fl_a = ebx & ebx; fl_b = 0;
                esi = self.m.r32(ebp.wrapping_add(0x2C));
                if (fl_a as i32) >= 0 { pc = 0x5156DE; continue; }
                pc = 0x5156D5;
                continue;
            }
            0x5156D5 => {
                eax = ebx;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                pc = 0x5156F4;
                continue;
            }
            0x5156DE => {
                ecx = self.m.r32(esi.wrapping_add(0x77C0));
                eax = ecx;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x515726; continue; }
                pc = 0x5156ED;
                continue;
            }
            0x5156ED => {
                eax = ebx;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                pc = 0x5156F4;
                continue;
            }
            0x5156F4 => {
                ecx = self.m.r32(ebp.wrapping_add(0xFC));
                edx = self.m.r32(ebp.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                edx = edx.wrapping_mul(0x9C);
                let addo = 0x4628;
                esi = esi.wrapping_add(0x4628);
                fl_a = esi; fl_b = addo;
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x56C));
                ecx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x56C);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x515726; continue; }
                pc = 0x515724;
                continue;
            }
            0x515724 => {
                self.m.w32(ecx, (eax));
                pc = 0x515726;
                continue;
            }
            0x515726 => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x515766; continue; }
                pc = 0x51572A;
                continue;
            }
            0x51572A => {
                ecx = self.m.r32(ebp.wrapping_add(0xFC));
                edx = self.m.r32(ebp.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                esi = self.m.r32(ebp.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                let addo = 0x4628;
                esi = esi.wrapping_add(0x4628);
                fl_a = esi; fl_b = addo;
                eax = edi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x570));
                ecx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x570);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x515766; continue; }
                pc = 0x515764;
                continue;
            }
            0x515764 => {
                self.m.w32(ecx, (eax));
                pc = 0x515766;
                continue;
            }
            0x515766 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x170)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51579D; continue; }
                pc = 0x51576F;
                continue;
            }
            0x51576F => {
                ecx = self.m.r32(ebp.wrapping_add(0xFC));
                edx = self.m.r32(ebp.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x40EC)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x51579D; continue; }
                pc = 0x515796;
                continue;
            }
            0x515796 => {
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51579D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e790(&mut r) { self.gen_bt.push(0x51579D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x51579D);
                pc = 0x51579D;
                continue;
            }
            0x51579D => {
                eax = self.m.r32(ebp.wrapping_add(0xFC));
                edx = self.m.r32(ebp.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x40EC)); fl_b = 0;
                esi = edx.wrapping_add(ecx.wrapping_mul(1));
                if fl_a == fl_b { pc = 0x5157EE; continue; }
                pc = 0x5157C7;
                continue;
            }
            0x5157C7 => {
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5157EE; continue; }
                pc = 0x5157D1;
                continue;
            }
            0x5157D1 => {
                ecx = self.m.r32(ecx.wrapping_add(0x5D8));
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
                self.m.w32(esi.wrapping_add(0x409C), (eax));
                pc = 0x5157EE;
                continue;
            }
            0x5157EE => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0xA4)); fl_b = eax;
                if fl_a != fl_b { pc = 0x51580E; continue; }
                pc = 0x5157F8;
                continue;
            }
            0x5157F8 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xB0)); fl_b = eax;
                if fl_a != fl_b { pc = 0x51580E; continue; }
                pc = 0x515800;
                continue;
            }
            0x515800 => {
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515807);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5145b0(&mut r) { self.gen_bt.push(0x515807); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515807);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51580C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5144b0(&mut r) { self.gen_bt.push(0x51580C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x51580C);
                pc = 0x51581A;
                continue;
            }
            0x51580E => {
                self.m.w32(ebp.wrapping_add(0x20C), (eax));
                self.m.w32(ebp.wrapping_add(0x214), (eax));
                pc = 0x51581A;
                continue;
            }
            0x51581A => {
                edi = ebp;
                self.m.w32(ebp.wrapping_add(0x160), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51582B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_513b40(&mut r) { self.gen_bt.push(0x51582B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x51582B);
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515832);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5146d0(&mut r) { self.gen_bt.push(0x515832); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515832);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515837);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_514ea0(&mut r) { self.gen_bt.push(0x515837); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515837);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51583C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51cfc0(&mut r) { self.gen_bt.push(0x51583C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x51583C);
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515843);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_519a60(&mut r) { self.gen_bt.push(0x515843); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515843);
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51584A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f240(&mut r) { self.gen_bt.push(0x51584A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x51584A);
                eax = self.m.r32(ebp.wrapping_add(0x1C4));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x515873; continue; }
                pc = 0x515855;
                continue;
            }
            0x515855 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x51588B; continue; }
                pc = 0x51585A;
                continue;
            }
            0x51585A => {
                eax = self.m.r32(ebp.wrapping_add(0x1C8));
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x515880; continue; }
                pc = 0x515867;
                continue;
            }
            0x515867 => {
                self.m.w32(ebp.wrapping_add(0x1C4), (0));
                pc = 0x51588B;
                continue;
            }
            0x515873 => {
                eax = self.m.r32(ebp.wrapping_add(0x1C8));
                fl_a = eax; fl_b = 0xB333;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51588B; continue; }
                pc = 0x515880;
                continue;
            }
            0x515880 => {
                let addo = 0x51E;
                eax = eax.wrapping_add(0x51E);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x1C8), (eax));
                pc = 0x51588B;
                continue;
            }
            0x51588B => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515892);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5155a0(&mut r) { self.gen_bt.push(0x515892); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515892);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515897);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515530(&mut r) { self.gen_bt.push(0x515897); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515897);
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x104)); fl_b = edi;
                if fl_a != fl_b { pc = 0x515912; continue; }
                pc = 0x5158A1;
                continue;
            }
            0x5158A1 => {
                esi = self.m.r32(ebp.wrapping_add(0x44));
                fl_a = esi; fl_b = 0x65;
                if fl_a == fl_b { pc = 0x51591A; continue; }
                pc = 0x5158A9;
                continue;
            }
            0x5158A9 => {
                fl_a = esi; fl_b = 0x8B;
                if fl_a == fl_b { pc = 0x51591A; continue; }
                pc = 0x5158B1;
                continue;
            }
            0x5158B1 => {
                fl_a = esi; fl_b = 0x86;
                if fl_a != fl_b { pc = 0x5158D6; continue; }
                pc = 0x5158B9;
                continue;
            }
            0x5158B9 => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x13B;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5158D6; continue; }
                pc = 0x5158CB;
                continue;
            }
            0x5158CB => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5158D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x5158D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5158D2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51591A; continue; }
                pc = 0x5158D6;
                continue;
            }
            0x5158D6 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x188)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5158EA; continue; }
                pc = 0x5158DE;
                continue;
            }
            0x5158DE => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E2D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x51591A; continue; }
                pc = 0x5158EA;
                continue;
            }
            0x5158EA => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7E40)) as u32)) & 0xFF); fl_b = ((0xA) & 0xFF);
                if fl_a < fl_b { pc = 0x515920; continue; }
                pc = 0x5158F6;
                continue;
            }
            0x5158F6 => {
                fl_a = esi; fl_b = 0x78;
                if fl_a == fl_b { pc = 0x515905; continue; }
                pc = 0x5158FB;
                continue;
            }
            0x5158FB => {
                let addo = 0xFFFFFF85;
                esi = esi.wrapping_add(0xFFFFFF85);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 1;
                if fl_a > fl_b { pc = 0x515920; continue; }
                pc = 0x515903;
                continue;
            }
            0x515903 => {
                pc = 0x51591A;
                continue;
            }
            0x515905 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51590C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x51590C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x51590C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x515920; continue; }
                pc = 0x515910;
                continue;
            }
            0x515910 => {
                pc = 0x51591A;
                continue;
            }
            0x515912 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x188)); fl_b = edi;
                if fl_a == fl_b { pc = 0x515920; continue; }
                pc = 0x51591A;
                continue;
            }
            0x51591A => {
                self.m.w32(ebp.wrapping_add(0x154), (edi));
                pc = 0x515920;
                continue;
            }
            0x515920 => {
                ecx = self.m.r32(ebp.wrapping_add(0x170));
                fl_a = ecx; fl_b = edi;
                if fl_a == fl_b { pc = 0x51599D; continue; }
                pc = 0x51592A;
                continue;
            }
            0x51592A => {
                eax = self.m.r32(ebp.wrapping_add(0x44));
                let addo = 0xFFFFFF99;
                eax = eax.wrapping_add(0xFFFFFF99);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x16;
                if fl_a > fl_b { pc = 0x51599D; continue; }
                pc = 0x515935;
                continue;
            }
            0x515935 => {
                edx = (self.m.r8(eax.wrapping_add(0x516624)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x516614));
                continue;
            }
            0x515943 => {
                eax = self.m.r32(ebp.wrapping_add(0x36C));
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = 4;
                if fl_a != fl_b { pc = 0x51599D; continue; }
                pc = 0x51594F;
                continue;
            }
            0x51594F => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFB;
                eax = eax.wrapping_add(0xFFFFFFFB);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x13;
                if fl_a > fl_b { pc = 0x51599D; continue; }
                pc = 0x51595A;
                continue;
            }
            0x51595A => {
                eax = (self.m.r8(eax.wrapping_add(0x516644)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51663C));
                continue;
            }
            0x515968 => {
                eax = 1;
                pc = 0x515974;
                continue;
            }
            0x51596F => {
                eax = 2;
                pc = 0x515974;
                continue;
            }
            0x515974 => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x144));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x374)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x515995; continue; }
                pc = 0x515989;
                continue;
            }
            0x515989 => {
                self.m.w32(ebp.wrapping_add(0x374), (ecx));
                self.m.w32(ebp.wrapping_add(0x398), (edi));
                pc = 0x515995;
                continue;
            }
            0x515995 => {
                self.m.w32(ebp.wrapping_add(0x39C), (eax));
                pc = 0x5159AF;
                continue;
            }
            0x51599D => {
                self.m.w32(ebp.wrapping_add(0x39C), (edi));
                self.m.w32(ebp.wrapping_add(0x398), (edi));
                self.m.w32(ebp.wrapping_add(0x374), (edi));
                pc = 0x5159AF;
                continue;
            }
            0x5159AF => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5159B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e5e0(&mut r) { self.gen_bt.push(0x5159B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5159B6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5159D1; continue; }
                pc = 0x5159BA;
                continue;
            }
            0x5159BA => {
                let addo = 1;
                { let v = (self.m.r32(ebp.wrapping_add(0x164)).wrapping_add(1)); self.m.w32(ebp.wrapping_add(0x164), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x164)); fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_add(0x164)); fl_b = 0x19;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5159D1; continue; }
                pc = 0x5159CA;
                continue;
            }
            0x5159CA => {
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5159D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5151d0(&mut r) { self.gen_bt.push(0x5159D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5159D1);
                pc = 0x5159D1;
                continue;
            }
            0x5159D1 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x3A0)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5159E6; continue; }
                pc = 0x5159D9;
                continue;
            }
            0x5159D9 => {
                esi = ebp;
                self.m.w32(ebp.wrapping_add(0x3A0), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5159E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x5159E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5159E6);
                pc = 0x5159E6;
                continue;
            }
            0x5159E6 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5159EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515240(&mut r) { self.gen_bt.push(0x5159EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5159EC);
                ecx = self.m.r32(ebp.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x51E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5159FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5159FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5159FE);
                eax = self.m.r32(ebp.wrapping_add(0x1A0));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x515A11; continue; }
                pc = 0x515A08;
                continue;
            }
            0x515A08 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x1A0), (eax));
                pc = 0x515A11;
                continue;
            }
            0x515A11 => {
                edi = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = edi;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x5E4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x515B7B; continue; }
                pc = 0x515A29;
                continue;
            }
            0x515A29 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xE0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x515A86; continue; }
                pc = 0x515A38;
                continue;
            }
            0x515A38 => {
                ecx = self.m.r32(ebp.wrapping_add(0x100));
                edx = self.m.r32(ebp.wrapping_add(0xFC));
                ecx = ecx.wrapping_mul(0x9C);
                edx = edx.wrapping_mul(0x51C);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x40EC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x515A68; continue; }
                pc = 0x515A5D;
                continue;
            }
            0x515A5D => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515A68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50f580(&mut r) { self.gen_bt.push(0x515A68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515A68);
                pc = 0x515A68;
                continue;
            }
            0x515A68 => {
                eax = ebp.wrapping_add(0x31B);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x188));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515A7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565ad0(&mut r) { self.gen_bt.push(0x515A7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515A7A);
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                edi = self.m.r32(eax.wrapping_add(0x5E4));
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                pc = 0x515A86;
                continue;
            }
            0x515A86 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x188)); fl_b = 0;
                if fl_a == fl_b { pc = 0x515AEB; continue; }
                pc = 0x515A8F;
                continue;
            }
            0x515A8F => {
                ecx = self.m.r32(ebp.wrapping_add(0x158));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x515AAF; continue; }
                pc = 0x515A99;
                continue;
            }
            0x515A99 => {
                ecx = self.m.r32(eax.wrapping_add(0x3608));
                fl_a = ecx; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x515AB6; continue; }
                pc = 0x515AA7;
                continue;
            }
            0x515AA7 => {
                ecx = self.m.r32(eax.wrapping_add(0x3604));
                pc = 0x515AB6;
                continue;
            }
            0x515AAF => {
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2600));
                pc = 0x515AB6;
                continue;
            }
            0x515AB6 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0xF380)); fl_b = eax;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ecx = ebp.wrapping_add(0x31B);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x10C));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                edx = ecx.wrapping_add(eax.wrapping_mul(2));
                eax = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x6A9020));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515AEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547230(&mut r) { self.gen_bt.push(0x515AEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515AEB);
                pc = 0x515AEB;
                continue;
            }
            0x515AEB => {
                ecx = self.m.r32(ebp.wrapping_add(0xFC));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xBB8);
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x515B32; continue; }
                pc = 0x515B07;
                continue;
            }
            0x515B07 => {
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6A2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515B15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x515B15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515B15);
                ecx = self.m.r32(ebp.wrapping_add(0x10C));
                edx = ebp.wrapping_add(0x2F0);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x11;
                ecx = ecx.wrapping_add(0x11);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0xFFFFFFFB;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515B32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5480f0(&mut r) { self.gen_bt.push(0x515B32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515B32);
                pc = 0x515B32;
                continue;
            }
            0x515B32 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515B3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x515B3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515B3D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x515B51; continue; }
                pc = 0x515B41;
                continue;
            }
            0x515B41 => {
                edx = self.m.r32(eax);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515B51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515B51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515B51);
                pc = 0x515B51;
                continue;
            }
            0x515B51 => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x87; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515B60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515B60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515B60);
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515B6C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515B6C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515B6C);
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
                let addo = 0x418;
                esp = esp.wrapping_add(0x418);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x515B7B => {
                fl_a = self.m.r32(ebp.wrapping_add(0x104)); fl_b = 0;
                if fl_a != fl_b { pc = 0x515C0A; continue; }
                pc = 0x515B88;
                continue;
            }
            0x515B88 => {
                ecx = self.m.r32(ebp.wrapping_add(0x100));
                edx = self.m.r32(ebp.wrapping_add(0xFC));
                ecx = ecx.wrapping_mul(0x9C);
                edx = edx.wrapping_mul(0x51C);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x40EC)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x515C0A; continue; }
                pc = 0x515BAC;
                continue;
            }
            0x515BAC => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(ecx.wrapping_add(0xD778));
                fl_a = ecx; fl_b = 0x1E7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x515BED; continue; }
                pc = 0x515BBD;
                continue;
            }
            0x515BBD => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E40)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x515C0A; continue; }
                pc = 0x515BC6;
                continue;
            }
            0x515BC6 => {
                eax = self.m.r32(ebp.wrapping_add(0x44));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515BCE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516930(&mut r) { self.gen_bt.push(0x515BCE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515BCE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x515C0A; continue; }
                pc = 0x515BD2;
                continue;
            }
            0x515BD2 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515BD9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x515BD9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515BD9);
                edx = self.m.r32(ebp);
                fl_a = eax & eax; fl_b = 0;
                eax = self.m.r32(edx.wrapping_add(0x38));
                ecx = ebp;
                if fl_a != 0 { pc = 0x515BE9; continue; }
                pc = 0x515BE5;
                continue;
            }
            0x515BE5 => {
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x515C08;
                continue;
            }
            0x515BE9 => {
                { let v = 0x7E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x515C08;
                continue;
            }
            0x515BED => {
                fl_a = ecx; fl_b = 0x1E4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x515C0A; continue; }
                pc = 0x515BF5;
                continue;
            }
            0x515BF5 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xBC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x515C0A; continue; }
                pc = 0x515BFE;
                continue;
            }
            0x515BFE => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x73; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                pc = 0x515C08;
                continue;
            }
            0x515C08 => {
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515C0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515C0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515C0A);
                pc = 0x515C0A;
                continue;
            }
            0x515C0A => {
                esi = self.m.r32(ebp.wrapping_add(0x280));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x515C6A; continue; }
                pc = 0x515C14;
                continue;
            }
            0x515C14 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515C1B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x515C1B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515C1B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x515C6A; continue; }
                pc = 0x515C1F;
                continue;
            }
            0x515C1F => {
                eax = self.m.r32(ebp.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x65;
                eax = eax.wrapping_sub(0x65);
                if fl_a == fl_b { pc = 0x515C31; continue; }
                pc = 0x515C27;
                continue;
            }
            0x515C27 => {
                fl_a = eax; fl_b = 0x21;
                eax = eax.wrapping_sub(0x21);
                if fl_a == fl_b { pc = 0x515C31; continue; }
                pc = 0x515C2C;
                continue;
            }
            0x515C2C => {
                fl_a = eax; fl_b = 5;
                eax = eax.wrapping_sub(5);
                if fl_a != fl_b { pc = 0x515C6A; continue; }
                pc = 0x515C31;
                continue;
            }
            0x515C31 => {
                fl_a = esi; fl_b = 2;
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0x38));
                ecx = ebp;
                if fl_a != fl_b { pc = 0x515C45; continue; }
                pc = 0x515C3E;
                continue;
            }
            0x515C3E => {
                { let v = 0x84; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x515C4A;
                continue;
            }
            0x515C45 => {
                { let v = 0x82; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x515C4A;
                continue;
            }
            0x515C4A => {
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515C4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515C4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515C4C);
                ecx = self.m.r32(ebp.wrapping_add(0x158));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515C60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x515C60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515C60);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515C6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547e70(&mut r) { self.gen_bt.push(0x515C6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515C6A);
                pc = 0x515C6A;
                continue;
            }
            0x515C6A => {
                ecx = self.m.r32(ebp.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515C81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515C81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515C81);
                eax = self.m.r32(ebp.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x82;
                eax = eax.wrapping_sub(0x82);
                ecx = 0xFFFFFFF4;
                edx = ecx.wrapping_add(0x18);
                if fl_a == fl_b { pc = 0x516504; continue; }
                pc = 0x515C97;
                continue;
            }
            0x515C97 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x51647B; continue; }
                pc = 0x515CA0;
                continue;
            }
            0x515CA0 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x515CC7; continue; }
                pc = 0x515CA5;
                continue;
            }
            0x515CA5 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x515CB6; continue; }
                pc = 0x515CB0;
                continue;
            }
            0x515CB0 => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x515CB6;
                continue;
            }
            0x515CB6 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x515CC7; continue; }
                pc = 0x515CC1;
                continue;
            }
            0x515CC1 => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x515CC7;
                continue;
            }
            0x515CC7 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xB0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x515CE8; continue; }
                pc = 0x515CD0;
                continue;
            }
            0x515CD0 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x44)); fl_b = 0x85;
                if fl_a == fl_b { pc = 0x515CE8; continue; }
                pc = 0x515CD9;
                continue;
            }
            0x515CD9 => {
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x85; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515CE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515CE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515CE8);
                pc = 0x515CE8;
                continue;
            }
            0x515CE8 => {
                eax = self.m.r32(ebp.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x66;
                if fl_a == fl_b { pc = 0x515D04; continue; }
                pc = 0x515CF0;
                continue;
            }
            0x515CF0 => {
                self.m.w32(ebp.wrapping_add(0x1F8), (0x10000));
                self.m.w32(ebp.wrapping_add(0x1FC), (0));
                pc = 0x515D04;
                continue;
            }
            0x515D04 => {
                let addo = 0xFFFFFF94;
                eax = eax.wrapping_add(0xFFFFFF94);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x13;
                if fl_a > fl_b { pc = 0x515D53; continue; }
                pc = 0x515D0C;
                continue;
            }
            0x515D0C => {
                eax = (self.m.r8(eax.wrapping_add(0x516660)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x516658));
                continue;
            }
            0x515D1A => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 0x80000;
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (self.m.r8(edx.wrapping_add(0xD926)) as u32);
                self.m.w32(ebp.wrapping_add(0x15C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x515D53; continue; }
                pc = 0x515D37;
                continue;
            }
            0x515D37 => {
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515D3E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51a540(&mut r) { self.gen_bt.push(0x515D3E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515D3E);
                fl_a = self.m.r32(ebp.wrapping_add(0x44)); fl_b = 0x7D;
                if fl_a == fl_b { pc = 0x515D53; continue; }
                pc = 0x515D44;
                continue;
            }
            0x515D44 => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515D53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515D53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515D53);
                pc = 0x515D53;
                continue;
            }
            0x515D53 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515D5A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_514ac0(&mut r) { self.gen_bt.push(0x515D5A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515D5A);
                eax = self.m.r32(ebp.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x65;
                ecx = self.m.r32(ebp.wrapping_add(0x84));
                edx = self.m.r32(ebp.wrapping_add(0x8C));
                ebx = self.m.r32(ebp.wrapping_add(0x88));
                esi = self.m.r32(ebp.wrapping_add(0x90));
                edi = self.m.r32(ebp.wrapping_add(0x94));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if fl_a != fl_b { pc = 0x515D8F; continue; }
                pc = 0x515D84;
                continue;
            }
            0x515D84 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515D8A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516e90(&mut r) { self.gen_bt.push(0x515D8A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515D8A);
                pc = 0x516163;
                continue;
            }
            0x515D8F => {
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x516163; continue; }
                pc = 0x515D9B;
                continue;
            }
            0x515D9B => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x516674));
                continue;
            }
            0x515DA2 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x258)); fl_b = 0;
                if fl_a != fl_b { pc = 0x516163; continue; }
                pc = 0x515DAF;
                continue;
            }
            0x515DAF => {
                fl_a = self.m.r32(ebp.wrapping_add(0x170)); fl_b = 0;
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0x38));
                ecx = ebp;
                if fl_a == fl_b { pc = 0x515DC7; continue; }
                pc = 0x515DC0;
                continue;
            }
            0x515DC0 => {
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x516161;
                continue;
            }
            0x515DC7 => {
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x516161;
                continue;
            }
            0x515DCE => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x5DC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x516163; continue; }
                pc = 0x515DDE;
                continue;
            }
            0x515DDE => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515DEA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515DEA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515DEA);
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515DF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x515DF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515DF1);
                pc = 0x516163;
                continue;
            }
            0x515DF6 => {
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515DFD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_517790(&mut r) { self.gen_bt.push(0x515DFD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515DFD);
                pc = 0x516163;
                continue;
            }
            0x515E02 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515E09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_517be0(&mut r) { self.gen_bt.push(0x515E09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515E09);
                pc = 0x516163;
                continue;
            }
            0x515E0E => {
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515E15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5180e0(&mut r) { self.gen_bt.push(0x515E15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515E15);
                pc = 0x516163;
                continue;
            }
            0x515E1A => {
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515E21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_518280(&mut r) { self.gen_bt.push(0x515E21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515E21);
                pc = 0x516163;
                continue;
            }
            0x515E26 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515E2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5183c0(&mut r) { self.gen_bt.push(0x515E2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515E2D);
                pc = 0x516163;
                continue;
            }
            0x515E32 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515E38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_519140(&mut r) { self.gen_bt.push(0x515E38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515E38);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x516163; continue; }
                pc = 0x515E40;
                continue;
            }
            0x515E40 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x418;
                esp = esp.wrapping_add(0x418);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x515E4D => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515E53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_518c10(&mut r) { self.gen_bt.push(0x515E53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515E53);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x516163; continue; }
                pc = 0x515E5B;
                continue;
            }
            0x515E5B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x418;
                esp = esp.wrapping_add(0x418);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x515E68 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515E6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_518770(&mut r) { self.gen_bt.push(0x515E6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515E6F);
                pc = 0x516163;
                continue;
            }
            0x515E74 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515E7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x515E7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515E7B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x515E9A; continue; }
                pc = 0x515E7F;
                continue;
            }
            0x515E7F => {
                fl_a = self.m.r32(ebp.wrapping_add(0x30)); fl_b = 7;
                if fl_a == fl_b { pc = 0x515EA9; continue; }
                pc = 0x515E85;
                continue;
            }
            0x515E85 => {
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515E8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502410(&mut r) { self.gen_bt.push(0x515E8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515E8E);
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515E95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516b90(&mut r) { self.gen_bt.push(0x515E95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515E95);
                pc = 0x516163;
                continue;
            }
            0x515E9A => {
                fl_a = self.m.r32(ebp.wrapping_add(0x30)); fl_b = 6;
                if fl_a == fl_b { pc = 0x515EA9; continue; }
                pc = 0x515EA0;
                continue;
            }
            0x515EA0 => {
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515EA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502410(&mut r) { self.gen_bt.push(0x515EA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515EA9);
                pc = 0x515EA9;
                continue;
            }
            0x515EA9 => {
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515EB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516b90(&mut r) { self.gen_bt.push(0x515EB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515EB0);
                pc = 0x516163;
                continue;
            }
            0x515EB5 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515EBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_519740(&mut r) { self.gen_bt.push(0x515EBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515EBC);
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x5F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x516163; continue; }
                pc = 0x515ECF;
                continue;
            }
            0x515ECF => {
                eax = self.m.r32(ebp.wrapping_add(0x84));
                ebx = self.m.r32(ebp.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x516163;
                continue;
            }
            0x515EE4 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515EEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51ad10(&mut r) { self.gen_bt.push(0x515EEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515EEB);
                pc = 0x516163;
                continue;
            }
            0x515EF0 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                ecx = ecx & 0xFFFF0000;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x516163; continue; }
                pc = 0x515F06;
                continue;
            }
            0x515F06 => {
                eax = self.m.r32(ebp.wrapping_add(0x29C));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x515F44; continue; }
                pc = 0x515F10;
                continue;
            }
            0x515F10 => {
                eax = 0x2AAA;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515F1A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5756b0(&mut r) { self.gen_bt.push(0x515F1A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515F1A);
                esi = self.m.r32(ebp);
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x1A8));
                edx = edx.wrapping_mul(eax);
                eax = self.m.r32(esi.wrapping_add(0x44));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515F33);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515F33); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515F33);
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x79; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515F3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515F3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515F3F);
                pc = 0x516163;
                continue;
            }
            0x515F44 => {
                if (fl_a as i32) >= 0 { pc = 0x515F4D; continue; }
                pc = 0x515F46;
                continue;
            }
            0x515F46 => {
                eax = 0x38E3;
                pc = 0x515FA0;
                continue;
            }
            0x515F4D => {
                fl_a = self.m.r32(ebp.wrapping_add(0x2A0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x515F9B; continue; }
                pc = 0x515F56;
                continue;
            }
            0x515F56 => {
                eax = 0x3D70;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515F60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5756b0(&mut r) { self.gen_bt.push(0x515F60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515F60);
                ecx = self.m.r32(ebp.wrapping_add(0x1A8));
                esi = eax;
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                ecx = ecx.wrapping_mul(esi);
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                edi = self.m.r32(ebp);
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx.wrapping_mul(4);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(edi.wrapping_add(0x44));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x515FBC;
                continue;
            }
            0x515F9B => {
                eax = 0x4000;
                pc = 0x515FA0;
                continue;
            }
            0x515FA0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515FA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5756b0(&mut r) { self.gen_bt.push(0x515FA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515FA5);
                ecx = self.m.r32(ebp.wrapping_add(0x1A8));
                esi = self.m.r32(ebp);
                ecx = ecx.wrapping_mul(eax);
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x44));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x515FBC;
                continue;
            }
            0x515FBC => {
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515FC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515FC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515FC0);
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x79; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515FCC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515FCC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515FCC);
                pc = 0x516163;
                continue;
            }
            0x515FD1 => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0x1FC;
                if fl_a != fl_b { pc = 0x516163; continue; }
                pc = 0x515FDF;
                continue;
            }
            0x515FDF => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x516163; continue; }
                pc = 0x515FE7;
                continue;
            }
            0x515FE7 => {
                ecx = self.m.r32(ebp.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x116; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x515FF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x515FF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x515FF9);
                ecx = self.m.r32(ebp.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x1FD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51600B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51600B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x51600B);
                pc = 0x516163;
                continue;
            }
            0x516010 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516017);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x516017); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516017);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x516163; continue; }
                pc = 0x51601F;
                continue;
            }
            0x51601F => {
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x76; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51602B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51602B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x51602B);
                pc = 0x516163;
                continue;
            }
            0x516030 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x23C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51605D; continue; }
                pc = 0x516039;
                continue;
            }
            0x516039 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0xAC68;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51605D; continue; }
                pc = 0x516043;
                continue;
            }
            0x516043 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x36; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516053);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x516053); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516053);
                self.m.w32(ebp.wrapping_add(0x23C), (0));
                pc = 0x51605D;
                continue;
            }
            0x51605D => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x516163; continue; }
                pc = 0x51606B;
                continue;
            }
            0x51606B => {
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516077);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516077); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516077);
                pc = 0x516163;
                continue;
            }
            0x51607C => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0x94;
                if fl_a != fl_b { pc = 0x516163; continue; }
                pc = 0x51608A;
                continue;
            }
            0x51608A => {
                ecx = self.m.r32(ebp.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_mul(self.m.r32(ebp.wrapping_add(0x1A8)));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x10));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5160A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5160A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5160A5);
                pc = 0x516163;
                continue;
            }
            0x5160AA => {
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5160B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51a400(&mut r) { self.gen_bt.push(0x5160B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5160B1);
                pc = 0x516163;
                continue;
            }
            0x5160B6 => {
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5160BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_519f00(&mut r) { self.gen_bt.push(0x5160BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5160BD);
                pc = 0x516163;
                continue;
            }
            0x5160C2 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5160D8; continue; }
                pc = 0x5160CB;
                continue;
            }
            0x5160CB => {
                fl_a = self.m.r32(ebp.wrapping_add(0x108)); fl_b = 0;
                if fl_a == fl_b { pc = 0x516163; continue; }
                pc = 0x5160D8;
                continue;
            }
            0x5160D8 => {
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5160E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5160E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5160E4);
                pc = 0x516163;
                continue;
            }
            0x5160E6 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5160ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51a8f0(&mut r) { self.gen_bt.push(0x5160ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5160ED);
                pc = 0x516163;
                continue;
            }
            0x5160EF => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5160F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_513c50(&mut r) { self.gen_bt.push(0x5160F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5160F6);
                pc = 0x516163;
                continue;
            }
            0x5160F8 => {
                fl_a = esi; fl_b = 0xFFFF999A;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51610A; continue; }
                pc = 0x516100;
                continue;
            }
            0x516100 => {
                self.m.w32(ebp.wrapping_add(0x1A8), (0xFFFFFFFF));
                pc = 0x51610A;
                continue;
            }
            0x51610A => {
                fl_a = esi; fl_b = 0x6666;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51611C; continue; }
                pc = 0x516112;
                continue;
            }
            0x516112 => {
                self.m.w32(ebp.wrapping_add(0x1A8), (1));
                pc = 0x51611C;
                continue;
            }
            0x51611C => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0x95;
                if fl_a != fl_b { pc = 0x516163; continue; }
                pc = 0x516126;
                continue;
            }
            0x516126 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x51612E; continue; }
                pc = 0x51612A;
                continue;
            }
            0x51612A => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x516163; continue; }
                pc = 0x51612E;
                continue;
            }
            0x51612E => {
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516135);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x516135); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516135);
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x516147; continue; }
                pc = 0x51613E;
                continue;
            }
            0x51613E => {
                ecx = 0x20000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = ecx;
                pc = 0x516147;
                continue;
            }
            0x516147 => {
                ecx = self.m.r32(ebp.wrapping_add(0x368));
                esi = self.m.r32(ecx);
                edx = 0xFFFF;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x10));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x516161;
                continue;
            }
            0x516161 => {
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516163);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516163); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516163);
                pc = 0x516163;
                continue;
            }
            0x516163 => {
                eax = self.m.r32(ebp.wrapping_add(0x44));
                let addo = 0xFFFFFF94;
                eax = eax.wrapping_add(0xFFFFFF94);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x1D;
                if fl_a > fl_b { pc = 0x5161C0; continue; }
                pc = 0x51616E;
                continue;
            }
            0x51616E => {
                ecx = (self.m.r8(eax.wrapping_add(0x51671C)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x516710));
                continue;
            }
            0x51617C => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516183);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x516183); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516183);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5161D7; continue; }
                pc = 0x516187;
                continue;
            }
            0x516187 => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516193);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516193); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516193);
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0x2C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5161D7; continue; }
                pc = 0x5161A4;
                continue;
            }
            0x5161A4 => {
                fl_a = eax; fl_b = 0x1EE;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5161B4; continue; }
                pc = 0x5161AB;
                continue;
            }
            0x5161AB => {
                fl_a = self.m.r32(ebp.wrapping_add(0x258)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5161D7; continue; }
                pc = 0x5161B4;
                continue;
            }
            0x5161B4 => {
                self.m.w32(ebp.wrapping_add(0x250), (0));
                pc = 0x5161D7;
                continue;
            }
            0x5161C0 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5161C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x5161C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5161C7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5161D7; continue; }
                pc = 0x5161CB;
                continue;
            }
            0x5161CB => {
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x7E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5161D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5161D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5161D7);
                pc = 0x5161D7;
                continue;
            }
            0x5161D7 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x19C)); fl_b = edi;
                if fl_a == fl_b { pc = 0x51621E; continue; }
                pc = 0x5161E1;
                continue;
            }
            0x5161E1 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5161E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x5161E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5161E8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51621E; continue; }
                pc = 0x5161EC;
                continue;
            }
            0x5161EC => {
                esi = self.m.r32(esp.wrapping_add(0x10));
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516200);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500230(&mut r) { self.gen_bt.push(0x516200); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516200);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x516216; continue; }
                pc = 0x516204;
                continue;
            }
            0x516204 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(ebp.wrapping_add(0x198), (ecx));
                self.m.w32(ebp.wrapping_add(0x19C), (edi));
                pc = 0x516222;
                continue;
            }
            0x516216 => {
                self.m.w32(ebp.wrapping_add(0x198), (edi));
                pc = 0x516222;
                continue;
            }
            0x51621E => {
                esi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x516222;
                continue;
            }
            0x516222 => {
                eax = self.m.r32(ebp.wrapping_add(0x198));
                ecx = self.m.r32(ebp.wrapping_add(0x1AC));
                eax = eax.wrapping_mul(self.m.r32(ebp.wrapping_add(0x1A8)));
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x51626D; continue; }
                pc = 0x51623A;
                continue;
            }
            0x51623A => {
                fl_a = ecx; fl_b = edi;
                if fl_a == fl_b { pc = 0x516249; continue; }
                pc = 0x51623E;
                continue;
            }
            0x51623E => {
                fl_a = ecx; fl_b = 1;
                if fl_a != fl_b { pc = 0x516277; continue; }
                pc = 0x516243;
                continue;
            }
            0x516243 => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x516277; continue; }
                pc = 0x516247;
                continue;
            }
            0x516247 => {
                pc = 0x516271;
                continue;
            }
            0x516249 => {
                fl_a = eax; fl_b = 0x547A;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51625A; continue; }
                pc = 0x516250;
                continue;
            }
            0x516250 => {
                self.m.w32(ebp.wrapping_add(0x1AC), (1));
                pc = 0x51625A;
                continue;
            }
            0x51625A => {
                fl_a = eax; fl_b = 0xFFFFAB86;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x516277; continue; }
                pc = 0x516261;
                continue;
            }
            0x516261 => {
                self.m.w32(ebp.wrapping_add(0x1AC), (0xFFFFFFFF));
                pc = 0x516277;
                continue;
            }
            0x51626D => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x516277; continue; }
                pc = 0x516271;
                continue;
            }
            0x516271 => {
                self.m.w32(ebp.wrapping_add(0x1AC), (edi));
                pc = 0x516277;
                continue;
            }
            0x516277 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x779C));
                fl_a = edx; fl_b = 0x80000;
                edx = edx.wrapping_sub(0x80000);
                fl_a = esi; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5162A2; continue; }
                pc = 0x51628A;
                continue;
            }
            0x51628A => {
                ecx = self.m.r32(eax.wrapping_add(0x77A0));
                let addo = 0x80000;
                ecx = ecx.wrapping_add(0x80000);
                fl_a = ecx; fl_b = addo;
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5162A2; continue; }
                pc = 0x51629A;
                continue;
            }
            0x51629A => {
                self.m.w32(ebp.wrapping_add(0x2A8), (edi));
                pc = 0x5162F4;
                continue;
            }
            0x5162A2 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x2A8)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5162CC; continue; }
                pc = 0x5162AA;
                continue;
            }
            0x5162AA => {
                edx = self.m.r32(ebp.wrapping_add(0xFC));
                edx = edx.wrapping_mul(0xF0);
                eax = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7774));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5162CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x5162CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5162CC);
                pc = 0x5162CC;
                continue;
            }
            0x5162CC => {
                eax = self.m.r32(ebp.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x78;
                if fl_a == fl_b { pc = 0x5162DE; continue; }
                pc = 0x5162D4;
                continue;
            }
            0x5162D4 => {
                fl_a = eax; fl_b = 0x7A;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5162EA; continue; }
                pc = 0x5162D9;
                continue;
            }
            0x5162D9 => {
                fl_a = eax; fl_b = 0x7D;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5162EA; continue; }
                pc = 0x5162DE;
                continue;
            }
            0x5162DE => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5162EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5162EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5162EA);
                pc = 0x5162EA;
                continue;
            }
            0x5162EA => {
                self.m.w32(ebp.wrapping_add(0x2A8), (1));
                pc = 0x5162F4;
                continue;
            }
            0x5162F4 => {
                esi = self.m.r32(ebp.wrapping_add(0x44));
                eax = esi.wrapping_sub(0x64);
                fl_a = eax; fl_b = 0x27;
                if fl_a > fl_b { pc = 0x5163AD; continue; }
                pc = 0x516303;
                continue;
            }
            0x516303 => {
                ecx = (self.m.r8(eax.wrapping_add(0x516750)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x51673C));
                continue;
            }
            0x516311 => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0x7E40)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x516333; continue; }
                pc = 0x51631E;
                continue;
            }
            0x51631E => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((7) & 0xFF);
                if fl_a < fl_b { pc = 0x5163F4; continue; }
                pc = 0x516326;
                continue;
            }
            0x516326 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5163F4; continue; }
                pc = 0x516333;
                continue;
            }
            0x516333 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51633A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x51633A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x51633A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5163F4; continue; }
                pc = 0x516342;
                continue;
            }
            0x516342 => {
                edx = 0xC;
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51634E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x51634E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x51634E);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516353);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x516353); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516353);
                pc = 0x5163F4;
                continue;
            }
            0x516358 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ebx = (ebx & !0xFF) | (((self.m.r8(eax.wrapping_add(0x7E40)) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5163AD; continue; }
                pc = 0x516365;
                continue;
            }
            0x516365 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51636C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x51636C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x51636C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5163AD; continue; }
                pc = 0x516370;
                continue;
            }
            0x516370 => {
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((6) & 0xFF);
                if fl_a >= fl_b { pc = 0x5163F4; continue; }
                pc = 0x516375;
                continue;
            }
            0x516375 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x104)); fl_b = eax;
                if fl_a != fl_b { pc = 0x5163AD; continue; }
                pc = 0x51637D;
                continue;
            }
            0x51637D => {
                eax = esi.wrapping_sub(0x68);
                fl_a = eax; fl_b = 0x22;
                if fl_a > fl_b { pc = 0x51638E; continue; }
                pc = 0x516385;
                continue;
            }
            0x516385 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51638A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e800(&mut r) { self.gen_bt.push(0x51638A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x51638A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x516395; continue; }
                pc = 0x51638E;
                continue;
            }
            0x51638E => {
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516395);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x516395); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516395);
                pc = 0x516395;
                continue;
            }
            0x516395 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = 0xFFFFFFF4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5163F4; continue; }
                pc = 0x5163A1;
                continue;
            }
            0x5163A1 => {
                self.m.w32(eax.wrapping_add(0x5DC), (0xC));
                pc = 0x5163F4;
                continue;
            }
            0x5163AD => {
                eax = esi.wrapping_sub(0x68);
                fl_a = eax; fl_b = 0x22;
                if fl_a > fl_b { pc = 0x5163BE; continue; }
                pc = 0x5163B5;
                continue;
            }
            0x5163B5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5163BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e800(&mut r) { self.gen_bt.push(0x5163BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5163BA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5163C5; continue; }
                pc = 0x5163BE;
                continue;
            }
            0x5163BE => {
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5163C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x5163C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5163C5);
                pc = 0x5163C5;
                continue;
            }
            0x5163C5 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5163DF; continue; }
                pc = 0x5163D5;
                continue;
            }
            0x5163D5 => {
                self.m.w32(eax.wrapping_add(0x5DC), (0xC));
                pc = 0x5163DF;
                continue;
            }
            0x5163DF => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5163F4; continue; }
                pc = 0x5163EA;
                continue;
            }
            0x5163EA => {
                self.m.w32(eax.wrapping_add(0x7E48), (0xC));
                pc = 0x5163F4;
                continue;
            }
            0x5163F4 => {
                edx = self.m.r32(ebp.wrapping_add(0x44));
                eax = edx.wrapping_sub(0x68);
                fl_a = eax; fl_b = 0x22;
                if fl_a > fl_b { pc = 0x516419; continue; }
                pc = 0x5163FF;
                continue;
            }
            0x5163FF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516404);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e800(&mut r) { self.gen_bt.push(0x516404); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516404);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x516419; continue; }
                pc = 0x516408;
                continue;
            }
            0x516408 => {
                fl_a = edx; fl_b = 0x74;
                if fl_a == fl_b { pc = 0x516419; continue; }
                pc = 0x51640D;
                continue;
            }
            0x51640D => {
                edx = 0xC;
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516419);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x516419); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516419);
                pc = 0x516419;
                continue;
            }
            0x516419 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516420);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x516420); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516420);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x516438; continue; }
                pc = 0x516424;
                continue;
            }
            0x516424 => {
                ecx = self.m.r32(ebp.wrapping_add(0x158));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516438);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x516438); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516438);
                pc = 0x516438;
                continue;
            }
            0x516438 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x516469; continue; }
                pc = 0x516441;
                continue;
            }
            0x516441 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x44)); fl_b = 0x86;
                if fl_a != fl_b { pc = 0x516469; continue; }
                pc = 0x51644A;
                continue;
            }
            0x51644A => {
                edx = self.m.r32(ebp.wrapping_add(0xFC));
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = ebp;
                self.m.w32(esp.wrapping_add(0x34), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516469);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x516469); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516469);
                pc = 0x516469;
                continue;
            }
            0x516469 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x418;
                esp = esp.wrapping_add(0x418);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51647B => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51648C; continue; }
                pc = 0x516486;
                continue;
            }
            0x516486 => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x51648C;
                continue;
            }
            0x51648C => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51649D; continue; }
                pc = 0x516497;
                continue;
            }
            0x516497 => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x51649D;
                continue;
            }
            0x51649D => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0x280;
                if fl_a != fl_b { pc = 0x516469; continue; }
                pc = 0x5164A7;
                continue;
            }
            0x5164A7 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xA4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5164C2; continue; }
                pc = 0x5164B0;
                continue;
            }
            0x5164B0 => {
                let addo = 0xCCCC;
                edi = edi.wrapping_add(0xCCCC);
                fl_a = edi; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5164BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x5164BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5164BE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x516469; continue; }
                pc = 0x5164C2;
                continue;
            }
            0x5164C2 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5164C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_513810(&mut r) { self.gen_bt.push(0x5164C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5164C9);
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x87; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5164D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5164D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5164D8);
                ecx = self.m.r32(ebp.wrapping_add(0xFC));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xBB8);
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5165F6; continue; }
                pc = 0x5164F8;
                continue;
            }
            0x5164F8 => {
                { let v = 0xFFFFFFFB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6A2;
                pc = 0x5165E1;
                continue;
            }
            0x516504 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x516515; continue; }
                pc = 0x51650F;
                continue;
            }
            0x51650F => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x516515;
                continue;
            }
            0x516515 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x516526; continue; }
                pc = 0x516520;
                continue;
            }
            0x516520 => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x516526;
                continue;
            }
            0x516526 => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0x1FA;
                if fl_a != fl_b { pc = 0x516469; continue; }
                pc = 0x516534;
                continue;
            }
            0x516534 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = 0x435E;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x516598; continue; }
                pc = 0x51653F;
                continue;
            }
            0x51653F => {
                fl_a = self.m.r32(ebp.wrapping_add(0x200)); fl_b = 0;
                if fl_a != fl_b { pc = 0x516598; continue; }
                pc = 0x516548;
                continue;
            }
            0x516548 => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516550);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x516550); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516550);
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = eax & 0x10000; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0xFC));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                if fl_a == 0 { pc = 0x516573; continue; }
                pc = 0x516564;
                continue;
            }
            0x516564 => {
                eax = eax.wrapping_mul(0xF0);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x770C));
                pc = 0x516580;
                continue;
            }
            0x516573 => {
                eax = eax.wrapping_mul(0xF0);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7778));
                pc = 0x516580;
                continue;
            }
            0x516580 => {
                eax = 0x10000;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51658D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x51658D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x51658D);
                let addo = 1;
                { let v = (self.m.r32(ebp.wrapping_add(0x200)).wrapping_add(1)); self.m.w32(ebp.wrapping_add(0x200), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x200)); fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x516598;
                continue;
            }
            0x516598 => {
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x516469; continue; }
                pc = 0x5165A8;
                continue;
            }
            0x5165A8 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5165AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_513810(&mut r) { self.gen_bt.push(0x5165AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5165AF);
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x87; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5165BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5165BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5165BE);
                ecx = self.m.r32(ebp.wrapping_add(0xFC));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xBB8);
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5165F6; continue; }
                pc = 0x5165DA;
                continue;
            }
            0x5165DA => {
                { let v = 0xFFFFFFFD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x69F;
                pc = 0x5165E1;
                continue;
            }
            0x5165E1 => {
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5165EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x5165EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5165EB);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5165F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d540(&mut r) { self.gen_bt.push(0x5165F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x5165F6);
                pc = 0x5165F6;
                continue;
            }
            0x5165F6 => {
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516602);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516602); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x515650, 0x516602);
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
                let addo = 0x418;
                esp = esp.wrapping_add(0x418);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x516780 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_516780(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x516780, 0);
        let mut pc = 0x516780u32;
        loop {
            match pc {
            0x516780 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(esp.wrapping_add(0xC));
                eax = ecx.wrapping_sub(0x7D0);
                fl_a = eax; fl_b = 4;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x5168CE; continue; }
                pc = 0x516798;
                continue;
            }
            0x516798 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5168D8));
                continue;
            }
            0x51679F => {
                fl_a = ecx; fl_b = 0x7D2;
                eax = self.m.r32(esi.wrapping_add(0x34));
                edx = self.m.r32(esi.wrapping_add(0x190));
                self.m.w32(esp.wrapping_add(8), (eax));
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x34), (edx));
                if fl_a != fl_b { pc = 0x5167F3; continue; }
                pc = 0x5167BC;
                continue;
            }
            0x5167BC => {
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(eax);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x528));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5167DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9a0(&mut r) { self.gen_bt.push(0x5167DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516780, 0x5167DA);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                ebx = eax;
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                ebx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                eax = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x34), (ecx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5167F3 => {
                edi = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(eax);
                edx = self.m.r32(esi.wrapping_add(0x88));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x84));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516815);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x516815); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516780, 0x516815);
                edi = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                self.m.w32(esi.wrapping_add(0x34), (2));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516828);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x516828); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516780, 0x516828);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x34), (ecx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x516839 => {
                edx = self.m.r32(esi.wrapping_add(0xFC));
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(eax, (edx));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                self.m.w32(eax.wrapping_add(4), (ecx));
                edx = self.m.r32(esi.wrapping_add(0x44));
                self.m.w32(eax.wrapping_add(8), (edx));
                ecx = self.m.r32(esi.wrapping_add(0x24C));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                edx = self.m.r32(esi.wrapping_add(0x248));
                self.m.w32(eax.wrapping_add(0x10), (edx));
                ecx = self.m.r32(esi.wrapping_add(0x284));
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                edx = self.m.r32(esi.wrapping_add(0x288));
                self.m.w32(eax.wrapping_add(0x18), (edx));
                ecx = self.m.r32(esi.wrapping_add(0x250));
                self.m.w32(eax.wrapping_add(0x1C), (ecx));
                edx = self.m.r32(esi.wrapping_add(0x258));
                self.m.w32(eax.wrapping_add(0x20), (edx));
                ecx = self.m.r32(esi.wrapping_add(0x150));
                self.m.w32(eax.wrapping_add(0x24), (ecx));
                let addo = 0x110;
                esi = esi.wrapping_add(0x110);
                fl_a = esi; fl_b = addo;
                edi = eax.wrapping_add(0x28);
                ecx = 0xA;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5168AE => {
                eax = self.m.r32(esi.wrapping_add(0x88));
                edx = self.m.r32(esi.wrapping_add(0x84));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(4), (eax));
                self.m.w32(ecx, (edx));
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5168CE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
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

    /// WA 0x5168f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5168f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5168F0, 0);
        let mut pc = 0x5168F0u32;
        loop {
            match pc {
            0x5168F0 => {
                eax = self.m.r32(ecx.wrapping_add(0xFC));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x516900 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_516900(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x516900, 0);
        let mut pc = 0x516900u32;
        loop {
            match pc {
            0x516900 => {
                fl_a = self.m.r32(ecx.wrapping_add(0xBC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x516912; continue; }
                pc = 0x516909;
                continue;
            }
            0x516909 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x73; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516912);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516912); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516900, 0x516912);
                pc = 0x516912;
                continue;
            }
            0x516912 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x516920 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_516920(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x516920, 0);
        let mut pc = 0x516920u32;
        loop {
            match pc {
            0x516920 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x44)); fl_b = 0x7C;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x516930 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_516930(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x516930, 0);
        let mut pc = 0x516930u32;
        loop {
            match pc {
            0x516930 => {
                fl_a = eax; fl_b = 0x78;
                if fl_a == fl_b { pc = 0x516942; continue; }
                pc = 0x516935;
                continue;
            }
            0x516935 => {
                fl_a = eax; fl_b = 0x7A;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51693F; continue; }
                pc = 0x51693A;
                continue;
            }
            0x51693A => {
                fl_a = eax; fl_b = 0x7D;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x516942; continue; }
                pc = 0x51693F;
                continue;
            }
            0x51693F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x516942 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x516950 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_516950(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x516950, 0);
        let mut pc = 0x516950u32;
        loop {
            match pc {
            0x516950 => {
                let addo = 0xFFFFFF8A;
                eax = eax.wrapping_add(0xFFFFFF8A);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 8;
                if fl_a > fl_b { pc = 0x51696C; continue; }
                pc = 0x516958;
                continue;
            }
            0x516958 => {
                eax = (self.m.r8(eax.wrapping_add(0x516978)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x516970));
                continue;
            }
            0x516966 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51696C => {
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

    /// WA 0x516a90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_516a90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x516A90, 0);
        let mut pc = 0x516A90u32;
        loop {
            match pc {
            0x516A90 => {
                eax = self.m.r32(edx.wrapping_add(0x30));
                fl_a = eax; fl_b = 0xB;
                if fl_a == fl_b { pc = 0x516B0C; continue; }
                pc = 0x516A98;
                continue;
            }
            0x516A98 => {
                fl_a = eax; fl_b = 0xC;
                if fl_a == fl_b { pc = 0x516B0C; continue; }
                pc = 0x516A9D;
                continue;
            }
            0x516A9D => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516AA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501a20(&mut r) { self.gen_bt.push(0x516AA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516A90, 0x516AA5);
                fl_a = self.m.r32(esi.wrapping_add(0x2D8)); fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x90));
                edi = self.m.r32(esi.wrapping_add(0x94));
                if fl_a == fl_b { pc = 0x516B0B; continue; }
                pc = 0x516ABA;
                continue;
            }
            0x516ABA => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x2D;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x516AE5; continue; }
                pc = 0x516AC9;
                continue;
            }
            0x516AC9 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 0x100000;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x516B0B; continue; }
                pc = 0x516AE5;
                continue;
            }
            0x516AE5 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x44));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516AF2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516AF2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516A90, 0x516AF2);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD97C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x516B0B; continue; }
                pc = 0x516B01;
                continue;
            }
            0x516B01 => {
                self.m.w32(esi.wrapping_add(0x2D8), (0));
                pc = 0x516B0B;
                continue;
            }
            0x516B0B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x516B0C;
                continue;
            }
            0x516B0C => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x516b10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_516b10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x516B10, 0);
        let mut pc = 0x516B10u32;
        loop {
            match pc {
            0x516B10 => {
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x528));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0xDC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516B32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x516B32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516B10, 0x516B32);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x516b40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_516b40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x516B40, 0);
        let mut pc = 0x516B40u32;
        loop {
            match pc {
            0x516B40 => {
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0x1D5;
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                if fl_a == fl_b { pc = 0x516B66; continue; }
                pc = 0x516B52;
                continue;
            }
            0x516B52 => {
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516B57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516B57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516B40, 0x516B57);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                { let v = 0x1DB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x516B6B;
                continue;
            }
            0x516B66 => {
                { let v = 0x1D8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x516B6B;
                continue;
            }
            0x516B6B => {
                edx = self.m.r32(eax.wrapping_add(0x1C));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516B70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516B70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516B40, 0x516B70);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(4), (0x1E1));
                pc = edx;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x516b90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_516b90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x516B90, 0);
        let mut pc = 0x516B90u32;
        loop {
            match pc {
            0x516B90 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                edx = esp.wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516BAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516BAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516B90, 0x516BAA);
                fl_a = self.m.r32(esp); fl_b = 0x1E1;
                if fl_a != fl_b { pc = 0x516C95; continue; }
                pc = 0x516BB7;
                continue;
            }
            0x516BB7 => {
                eax = self.m.r32(esi.wrapping_add(0x2B4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x516BCE; continue; }
                pc = 0x516BC1;
                continue;
            }
            0x516BC1 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x2B4), (eax));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x516BCE => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                ecx = ecx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = ecx; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (ecx));
                eax = (ecx & 0xFFFF);
                ecx = 0x64;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x516BF9)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = self.m.r32(esi.wrapping_add(0x368));
                let addo = 0xC8;
                edx = edx.wrapping_add(0xC8);
                fl_a = edx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x2B4), (edx));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516C14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516C14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516B90, 0x516C14);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                ecx = 3;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x516C3E)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_sub(0);
                if fl_a == fl_b { pc = 0x516C5D; continue; }
                pc = 0x516C45;
                continue;
            }
            0x516C45 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x516C56; continue; }
                pc = 0x516C4A;
                continue;
            }
            0x516C4A => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x516C6F; continue; }
                pc = 0x516C4F;
                continue;
            }
            0x516C4F => {
                { let v = 0x1DF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x516C62;
                continue;
            }
            0x516C56 => {
                { let v = 0x1E0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x516C62;
                continue;
            }
            0x516C5D => {
                { let v = 0x1DE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x516C62;
                continue;
            }
            0x516C62 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516C6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516C6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516B90, 0x516C6F);
                pc = 0x516C6F;
                continue;
            }
            0x516C6F => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1E1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516C81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516C81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516B90, 0x516C81);
                ecx = self.m.r32(esi.wrapping_add(0x158));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516C95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x516C95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516B90, 0x516C95);
                pc = 0x516C95;
                continue;
            }
            0x516C95 => {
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

    /// WA 0x516ca0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_516ca0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x516CA0, 0);
        let mut pc = 0x516CA0u32;
        loop {
            match pc {
            0x516CA0 => {
                eax = self.m.r32(edi.wrapping_add(0xFC));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = eax;
                edx = edx.wrapping_mul(0x51C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x23C), (ebx));
                self.m.w32(edi.wrapping_add(0x150), (ebx));
                self.m.w32(edi.wrapping_add(0x240), (ebx));
                self.m.w32(edi.wrapping_add(0x244), (ebx));
                self.m.w32(edi.wrapping_add(0x15C), (ebx));
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = ebx;
                edx = self.m.r32(esp.wrapping_add(8));
                if fl_a == fl_b { pc = 0x516CF7; continue; }
                pc = 0x516CDF;
                continue;
            }
            0x516CDF => {
                fl_a = edx; fl_b = 0xF2;
                if fl_a == fl_b { pc = 0x516D98; continue; }
                pc = 0x516CEB;
                continue;
            }
            0x516CEB => {
                fl_a = edx; fl_b = 0x1C0;
                if fl_a == fl_b { pc = 0x516D98; continue; }
                pc = 0x516CF7;
                continue;
            }
            0x516CF7 => {
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                eax = eax.wrapping_mul(0xBB8);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(eax.wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x516D24; continue; }
                pc = 0x516D0A;
                continue;
            }
            0x516D0A => {
                eax = (self.m.r8(eax.wrapping_sub(0x767)) as u32);
                ecx = eax.wrapping_add(0xF5);
                fl_a = edx; fl_b = ecx;
                if fl_a == fl_b { pc = 0x516D98; continue; }
                pc = 0x516D1B;
                continue;
            }
            0x516D1B => {
                let addo = 0x1C3;
                eax = eax.wrapping_add(0x1C3);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = eax;
                if fl_a == fl_b { pc = 0x516D98; continue; }
                pc = 0x516D24;
                continue;
            }
            0x516D24 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6A9218); fl_b = ebx;
                if fl_a == fl_b { pc = 0x516D97; continue; }
                pc = 0x516D2F;
                continue;
            }
            0x516D2F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6A9218;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x516D37;
                continue;
            }
            0x516D37 => {
                fl_a = self.m.r32(eax); fl_b = edx;
                if fl_a != fl_b { pc = 0x516D7D; continue; }
                pc = 0x516D3B;
                continue;
            }
            0x516D3B => {
                eax = self.m.r32(esi.wrapping_add(0x6A9220));
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x516D7D; continue; }
                pc = 0x516D45;
                continue;
            }
            0x516D45 => {
                fl_a = (((eax & 0xFF) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x516D58; continue; }
                pc = 0x516D49;
                continue;
            }
            0x516D49 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x5F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x516D7D; continue; }
                pc = 0x516D58;
                continue;
            }
            0x516D58 => {
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516D65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516D65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516CA0, 0x516D65);
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(esi.wrapping_add(0x6A921C));
                edx = self.m.r32(edx.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516D79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516D79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516CA0, 0x516D79);
                edx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x516D7D;
                continue;
            }
            0x516D7D => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                esi = ebp.wrapping_add(ebp.wrapping_mul(2));
                let addo = esi;
                esi = esi.wrapping_add(esi);
                fl_a = esi; fl_b = addo;
                let addo = esi;
                esi = esi.wrapping_add(esi);
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x6A9218)); fl_b = ebx;
                eax = esi.wrapping_add(0x6A9218);
                if fl_a != fl_b { pc = 0x516D37; continue; }
                pc = 0x516D96;
                continue;
            }
            0x516D96 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x516D97;
                continue;
            }
            0x516D97 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x516D98;
                continue;
            }
            0x516D98 => {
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

    /// WA 0x516da0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_516da0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x516DA0, 0);
        let mut pc = 0x516DA0u32;
        loop {
            match pc {
            0x516DA0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(ebx, (0));
                fl_a = self.m.r32(eax.wrapping_add(0x14C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x516DBE; continue; }
                pc = 0x516DB4;
                continue;
            }
            0x516DB4 => {
                self.m.w32(edi, (0xF1));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x516DBE => {
                edx = self.m.r32(eax.wrapping_add(0xFC));
                ecx = edx;
                ecx = ecx.wrapping_mul(0x51C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x2C));
                fl_a = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = 0;
                if fl_a == fl_b { pc = 0x516DEB; continue; }
                pc = 0x516DDA;
                continue;
            }
            0x516DDA => {
                self.m.w32(ebx, (0x1C0));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi, (0xF2));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x516DEB => {
                edx = edx.wrapping_mul(0xBB8);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(ebp.wrapping_mul(1)).wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x516E48; continue; }
                pc = 0x516E00;
                continue;
            }
            0x516E00 => {
                ecx = self.m.r32(eax.wrapping_add(0xFC));
                ecx = ecx.wrapping_mul(0xBB8);
                edx = esi;
                edx = self.m.r32(edx.wrapping_add(0x24));
                ecx = (self.m.r8(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                let addo = 0x1C3;
                ecx = ecx.wrapping_add(0x1C3);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebx, (ecx));
                edx = self.m.r32(eax.wrapping_add(0xFC));
                eax = self.m.r32(eax.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0xBB8);
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                let addo = 0xF5;
                edx = edx.wrapping_add(0xF5);
                fl_a = edx; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi, (edx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x516E48 => {
                fl_a = self.m.r32(eax.wrapping_add(0x148)); fl_b = 0;
                if fl_a == fl_b { pc = 0x516E62; continue; }
                pc = 0x516E51;
                continue;
            }
            0x516E51 => {
                self.m.w32(ebx, (0x12D));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi, (0xB3));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x516E62 => {
                eax = self.m.r32(eax.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x9C);
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x40EC)); fl_b = 0x1E;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0xFFFFFFFD;
                fl_a = edx; fl_b = 0;
                let addo = 0xBC;
                edx = edx.wrapping_add(0xBC);
                fl_a = edx; fl_b = addo;
                self.m.w32(edi, (edx));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x516e90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_516e90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x516E90, 0);
        let mut pc = 0x516E90u32;
        loop {
            match pc {
            0x516E90 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ebp.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516EB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516EB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516E90, 0x516EB2);
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x18);
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516EC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516da0(&mut r) { self.gen_bt.push(0x516EC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516E90, 0x516EC2);
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax & eax; fl_b = 0;
                edi = self.m.r32(esp.wrapping_add(0x18));
                if fl_a == 0 { pc = 0x516ED6; continue; }
                pc = 0x516ECE;
                continue;
            }
            0x516ECE => {
                fl_a = edi; fl_b = eax;
                if fl_a == fl_b { pc = 0x5170AA; continue; }
                pc = 0x516ED6;
                continue;
            }
            0x516ED6 => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edi; fl_b = esi;
                if fl_a == fl_b { pc = 0x5170AA; continue; }
                pc = 0x516EE2;
                continue;
            }
            0x516EE2 => {
                ecx = self.m.r32(0x6A9218);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                ebx = edx.wrapping_add(0x5F);
                if fl_a == 0 { pc = 0x516F2D; continue; }
                pc = 0x516EF1;
                continue;
            }
            0x516EF1 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x516EF3;
                continue;
            }
            0x516EF3 => {
                fl_a = self.m.r32(eax.wrapping_add(0x6A921C)); fl_b = edi;
                if fl_a != fl_b { pc = 0x516F1A; continue; }
                pc = 0x516EFB;
                continue;
            }
            0x516EFB => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x6A9220)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x516FD5; continue; }
                pc = 0x516F08;
                continue;
            }
            0x516F08 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x516FD5; continue; }
                pc = 0x516F1A;
                continue;
            }
            0x516F1A => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                eax = edx.wrapping_add(edx.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x6A9218)); fl_b = 0;
                if fl_a != fl_b { pc = 0x516EF3; continue; }
                pc = 0x516F2D;
                continue;
            }
            0x516F2D => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x516F74; continue; }
                pc = 0x516F33;
                continue;
            }
            0x516F33 => {
                edx = ecx;
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x516F37;
                continue;
            }
            0x516F37 => {
                fl_a = edx; fl_b = edi;
                if fl_a != fl_b { pc = 0x516F5F; continue; }
                pc = 0x516F3B;
                continue;
            }
            0x516F3B => {
                eax = self.m.r32(eax.wrapping_add(0x6A9220));
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x516F5F; continue; }
                pc = 0x516F45;
                continue;
            }
            0x516F45 => {
                fl_a = (((eax & 0xFF) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x517003; continue; }
                pc = 0x516F4D;
                continue;
            }
            0x516F4D => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x517003; continue; }
                pc = 0x516F5F;
                continue;
            }
            0x516F5F => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                eax = esi.wrapping_add(esi.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x6A9218));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x516F37; continue; }
                pc = 0x516F74;
                continue;
            }
            0x516F74 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x516FB8; continue; }
                pc = 0x516F7A;
                continue;
            }
            0x516F7A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x516F80;
                continue;
            }
            0x516F80 => {
                fl_a = ecx; fl_b = edi;
                if fl_a != fl_b { pc = 0x516FA3; continue; }
                pc = 0x516F84;
                continue;
            }
            0x516F84 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x6A9220)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5170AA; continue; }
                pc = 0x516F91;
                continue;
            }
            0x516F91 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5170AA; continue; }
                pc = 0x516FA3;
                continue;
            }
            0x516FA3 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                eax = edx.wrapping_add(edx.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x6A9218));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x516F80; continue; }
                pc = 0x516FB8;
                continue;
            }
            0x516FB8 => {
                eax = edi.wrapping_sub(0xB6);
                fl_a = eax; fl_b = 0x38;
                if fl_a > fl_b { pc = 0x517075; continue; }
                pc = 0x516FC7;
                continue;
            }
            0x516FC7 => {
                edx = (self.m.r8(eax.wrapping_add(0x5170BC)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x5170B4));
                continue;
            }
            0x516FD5 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                ecx = ecx & 0xFFFF0000;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5170AA; continue; }
                pc = 0x516FEB;
                continue;
            }
            0x516FEB => {
                ecx = self.m.r32(ebp.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516FF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516FF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516E90, 0x516FF9);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x517003 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ecx; fl_b = 0x8000;
                if fl_a == fl_b { pc = 0x517069; continue; }
                pc = 0x51700F;
                continue;
            }
            0x51700F => {
                eax = ecx.wrapping_sub(0x8000);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x71C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x517028; continue; }
                pc = 0x517021;
                continue;
            }
            0x517021 => {
                esi = 0x8000;
                pc = 0x51704D;
                continue;
            }
            0x517028 => {
                eax = 0xB333;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                esi = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0x4CCC;
                ecx = 0x8000;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                pc = 0x51704D;
                continue;
            }
            0x51704D => {
                ecx = self.m.r32(ebp.wrapping_add(0x368));
                self.m.w32(esp.wrapping_add(0x20), (esi));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51705F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51705F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516E90, 0x51705F);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x517069 => {
                eax = esi.wrapping_add(esi.wrapping_mul(2));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A921C));
                pc = 0x51709C;
                continue;
            }
            0x517075 => {
                ecx = self.m.r32(ebp.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517082);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517082); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516E90, 0x517082);
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x517098; continue; }
                pc = 0x51708A;
                continue;
            }
            0x51708A => {
                ecx = self.m.r32(ebp.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x1C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517098);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517098); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516E90, 0x517098);
                pc = 0x517098;
                continue;
            }
            0x517098 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x51709C;
                continue;
            }
            0x51709C => {
                ecx = self.m.r32(ebp.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5170AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5170AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x516E90, 0x5170AA);
                pc = 0x5170AA;
                continue;
            }
            0x5170AA => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x517100 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_517100(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x517100, 0);
        let mut pc = 0x517100u32;
        loop {
            match pc {
            0x517100 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = 0x6B;
                self.m.w32(esi.wrapping_add(0x248), (ebx));
                if fl_a == fl_b { pc = 0x5175C4; continue; }
                pc = 0x517112;
                continue;
            }
            0x517112 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517120);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517120); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x517120);
                eax = self.m.r32(esi.wrapping_add(0x36C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51712C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c060(&mut r) { self.gen_bt.push(0x51712C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x51712C);
                fl_a = edi; fl_b = 0x65;
                self.m.w32(esi.wrapping_add(0x26C), (ebx));
                ebp = eax;
                ebx = 1;
                if fl_a == fl_b { pc = 0x517152; continue; }
                pc = 0x51713E;
                continue;
            }
            0x51713E => {
                fl_a = edi; fl_b = 0x8B;
                if fl_a == fl_b { pc = 0x517152; continue; }
                pc = 0x517146;
                continue;
            }
            0x517146 => {
                fl_a = edi; fl_b = 0x88;
                if fl_a != fl_b { pc = 0x51744C; continue; }
                pc = 0x517152;
                continue;
            }
            0x517152 => {
                fl_a = ebp; fl_b = 0x204;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x517217; continue; }
                pc = 0x51715E;
                continue;
            }
            0x51715E => {
                if fl_a == fl_b { pc = 0x5171D9; continue; }
                pc = 0x517160;
                continue;
            }
            0x517160 => {
                eax = ebp.wrapping_sub(0x8F);
                fl_a = eax; fl_b = 0x7B;
                if fl_a > fl_b { pc = 0x51744C; continue; }
                pc = 0x51716F;
                continue;
            }
            0x51716F => {
                eax = (self.m.r8(eax.wrapping_add(0x5175DC)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5175C8));
                continue;
            }
            0x51717D => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x130; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51718F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51718F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x51718F);
                pc = 0x51744C;
                continue;
            }
            0x517194 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1C0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5171A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5171A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x5171A6);
                pc = 0x51744C;
                continue;
            }
            0x5171AB => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x187; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5171BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5171BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x5171BD);
                pc = 0x51744C;
                continue;
            }
            0x5171C2 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x18A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5171D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5171D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x5171D4);
                pc = 0x51744C;
                continue;
            }
            0x5171D9 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1EE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5171EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5171EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x5171EB);
                eax = self.m.r32(esi.wrapping_add(0x24C));
                fl_a = eax; fl_b = 0x4000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x517202; continue; }
                pc = 0x5171F8;
                continue;
            }
            0x5171F8 => {
                eax = 0x4000;
                pc = 0x517446;
                continue;
            }
            0x517202 => {
                fl_a = eax; fl_b = 0xC000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x517446; continue; }
                pc = 0x51720D;
                continue;
            }
            0x51720D => {
                eax = 0xC000;
                pc = 0x517446;
                continue;
            }
            0x517217 => {
                eax = ebp.wrapping_sub(0x207);
                fl_a = eax; fl_b = 0xA9;
                if fl_a > fl_b { pc = 0x51744C; continue; }
                pc = 0x517228;
                continue;
            }
            0x517228 => {
                ecx = (self.m.r8(eax.wrapping_add(0x5176A0)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x517658));
                continue;
            }
            0x517236 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1B7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517248);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517248); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x517248);
                pc = 0x51744C;
                continue;
            }
            0x51724D => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1B4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51725F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51725F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x51725F);
                pc = 0x51744C;
                continue;
            }
            0x517264 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1BA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517276);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517276); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x517276);
                pc = 0x51744C;
                continue;
            }
            0x51727B => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1BD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51728D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51728D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x51728D);
                pc = 0x51744C;
                continue;
            }
            0x517292 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x2B3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5172A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5172A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x5172A4);
                pc = 0x51744C;
                continue;
            }
            0x5172A9 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x2B6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5172BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5172BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x5172BB);
                pc = 0x51744C;
                continue;
            }
            0x5172C0 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1EB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5172D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5172D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x5172D2);
                pc = 0x51744C;
                continue;
            }
            0x5172D7 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1F4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5172E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5172E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x5172E9);
                pc = 0x51744C;
                continue;
            }
            0x5172EE => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1E8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517300);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517300); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x517300);
                pc = 0x51744C;
                continue;
            }
            0x517305 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1F7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517317);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517317); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x517317);
                pc = 0x51744C;
                continue;
            }
            0x51731C => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x139; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51732E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51732E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x51732E);
                pc = 0x51744C;
                continue;
            }
            0x517333 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x13C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517345);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517345); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x517345);
                pc = 0x51744C;
                continue;
            }
            0x51734A => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x13F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51735C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51735C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x51735C);
                pc = 0x51744C;
                continue;
            }
            0x517361 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x142; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517373);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517373); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x517373);
                pc = 0x51744C;
                continue;
            }
            0x517378 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x145; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51738A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51738A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x51738A);
                pc = 0x51744C;
                continue;
            }
            0x51738F => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1AE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5173A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5173A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x5173A1);
                eax = self.m.r32(esi.wrapping_add(0x24C));
                fl_a = eax; fl_b = 0x8000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5173B5; continue; }
                pc = 0x5173AE;
                continue;
            }
            0x5173AE => {
                eax = 0x8000;
                pc = 0x517434;
                continue;
            }
            0x5173B5 => {
                fl_a = eax; fl_b = 0xD999;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x517434; continue; }
                pc = 0x5173BC;
                continue;
            }
            0x5173BC => {
                eax = 0xD999;
                pc = 0x517434;
                continue;
            }
            0x5173C3 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1E2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5173D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5173D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x5173D5);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x510));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0x434A)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5173FC; continue; }
                pc = 0x5173E8;
                continue;
            }
            0x5173E8 => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                fl_a = eax; fl_b = 0x3333;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x517422; continue; }
                pc = 0x5173F5;
                continue;
            }
            0x5173F5 => {
                eax = 0x3333;
                pc = 0x51742E;
                continue;
            }
            0x5173FC => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                eax = self.m.r32(esi.wrapping_add(0x24C));
                if fl_a != fl_b { pc = 0x517414; continue; }
                pc = 0x517406;
                continue;
            }
            0x517406 => {
                fl_a = eax; fl_b = 0x8000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x517422; continue; }
                pc = 0x51740D;
                continue;
            }
            0x51740D => {
                eax = 0x8000;
                pc = 0x51742E;
                continue;
            }
            0x517414 => {
                fl_a = eax; fl_b = 0xC000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x517422; continue; }
                pc = 0x51741B;
                continue;
            }
            0x51741B => {
                eax = 0xC000;
                pc = 0x51742E;
                continue;
            }
            0x517422 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51742E; continue; }
                pc = 0x517429;
                continue;
            }
            0x517429 => {
                eax = 0x10000;
                pc = 0x51742E;
                continue;
            }
            0x51742E => {
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                pc = 0x517434;
                continue;
            }
            0x517434 => {
                fl_c = ((eax as u64) >> (32 - 7)) as u32 & 1;
                eax = eax.wrapping_shl(7 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (7 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (7 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                pc = 0x517446;
                continue;
            }
            0x517446 => {
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                pc = 0x51744C;
                continue;
            }
            0x51744C => {
                eax = self.m.r32(esi.wrapping_add(0x36C));
                self.m.w32(esi.wrapping_add(0x268), (0));
                ecx = self.m.r32(eax.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                if fl_a > fl_b { pc = 0x517553; continue; }
                pc = 0x51746B;
                continue;
            }
            0x51746B => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x51774C));
                continue;
            }
            0x517472 => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x517553; continue; }
                pc = 0x517481;
                continue;
            }
            0x517481 => {
                eax = (self.m.r8(eax.wrapping_add(0x517770)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51775C));
                continue;
            }
            0x51748F => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                eax = eax.wrapping_mul(4).wrapping_add(0x8000);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x268), (2));
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                pc = 0x517553;
                continue;
            }
            0x5174C0 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(esi.wrapping_add(0x24C));
                self.m.w32(esi.wrapping_add(0x268), (ebx));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x38;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51750F; continue; }
                pc = 0x5174DB;
                continue;
            }
            0x5174DB => {
                eax = eax.wrapping_mul(8).wrapping_add(0x8000);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = eax.wrapping_sub(3);
                fl_a = ecx; fl_b = 2;
                if fl_a <= fl_b { pc = 0x5174FB; continue; }
                pc = 0x5174ED;
                continue;
            }
            0x5174ED => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 3;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(3);
                eax = edx;
                pc = 0x5174FB;
                continue;
            }
            0x5174FB => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                pc = 0x517553;
                continue;
            }
            0x51750F => {
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x8000);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = eax.wrapping_sub(2);
                fl_a = ecx; fl_b = 2;
                if fl_a <= fl_b { pc = 0x517532; continue; }
                pc = 0x517524;
                continue;
            }
            0x517524 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 2;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(2);
                eax = edx;
                pc = 0x517532;
                continue;
            }
            0x517532 => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = 0x2AAAAAAB;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                pc = 0x517553;
                continue;
            }
            0x51754D => {
                self.m.w32(esi.wrapping_add(0x268), (ebx));
                pc = 0x517553;
                continue;
            }
            0x517553 => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                ecx = self.m.r32(esi.wrapping_add(0x368));
                fl_c = ((eax as u64) >> (32 - 7)) as u32 & 1;
                eax = eax.wrapping_shl(7 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (7 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (7 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x268)); fl_b = ebx;
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                edx = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x51758E; continue; }
                pc = 0x517581;
                continue;
            }
            0x517581 => {
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = 0x8000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51758C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51758C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x51758C);
                pc = 0x517594;
                continue;
            }
            0x51758E => {
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517594);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517594); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517100, 0x517594);
                pc = 0x517594;
                continue;
            }
            0x517594 => {
                fl_a = self.m.r32(esi.wrapping_add(0x170)); fl_b = 3;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5175C4; continue; }
                pc = 0x51759E;
                continue;
            }
            0x51759E => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5175B2; continue; }
                pc = 0x5175A8;
                continue;
            }
            0x5175A8 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5175B2 => {
                fl_a = eax; fl_b = 0xFC00;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5175BE; continue; }
                pc = 0x5175B9;
                continue;
            }
            0x5175B9 => {
                eax = 0xFC00;
                pc = 0x5175BE;
                continue;
            }
            0x5175BE => {
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                pc = 0x5175C4;
                continue;
            }
            0x5175C4 => {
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

    /// WA 0x517790 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_517790(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x517790, 0);
        let mut pc = 0x517790u32;
        loop {
            match pc {
            0x517790 => {
                edx = self.m.r32(ecx.wrapping_add(0x36C));
                eax = self.m.r32(edx.wrapping_add(0x30));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5177C2; continue; }
                pc = 0x51779F;
                continue;
            }
            0x51779F => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0x339)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5177C4; continue; }
                pc = 0x5177A7;
                continue;
            }
            0x5177A7 => {
                let addo = 0xFFFFFC97;
                { let v = (self.m.r32(ecx.wrapping_add(0x248)).wrapping_add(0xFFFFFC97)); self.m.w32(ecx.wrapping_add(0x248), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x248)); fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x5177C2; continue; }
                pc = 0x5177B3;
                continue;
            }
            0x5177B3 => {
                self.m.w32(ecx.wrapping_add(0x248), (eax));
                pc = 0x5177B9;
                continue;
            }
            0x5177B9 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x69; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5177C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5177C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517790, 0x5177C2);
                pc = 0x5177C2;
                continue;
            }
            0x5177C2 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5177C4 => {
                let addo = 0x369;
                { let v = (self.m.r32(ecx.wrapping_add(0x248)).wrapping_add(0x369)); self.m.w32(ecx.wrapping_add(0x248), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x248)); fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x248));
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5177C2; continue; }
                pc = 0x5177DB;
                continue;
            }
            0x5177DB => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x248), (0x10000));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD960)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5177B9; continue; }
                pc = 0x5177F4;
                continue;
            }
            0x5177F4 => {
                self.m.w8(ecx.wrapping_add(0x339), (1) as u8);
                eax = self.m.r32(edx.wrapping_add(0x34));
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xA;
                if fl_a > fl_b { pc = 0x5177C2; continue; }
                pc = 0x517806;
                continue;
            }
            0x517806 => {
                edx = (self.m.r8(eax.wrapping_add(0x517840)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x517834));
                continue;
            }
            0x517814 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517822);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5150d0(&mut r) { self.gen_bt.push(0x517822); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517790, 0x517822);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x517824 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517832);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5150d0(&mut r) { self.gen_bt.push(0x517832); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517790, 0x517832);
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

    /// WA 0x517850 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_517850(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x517850, 0);
        let mut pc = 0x517850u32;
        loop {
            match pc {
            0x517850 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (edx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD95F)) as u32)) & 0xFF);
                eax = self.m.r32(edi.wrapping_add(0x36C));
                ebx = 1;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(edi.wrapping_add(0x33A), ((edx & 0xFF)) as u8);
                self.m.w32(edi.wrapping_add(0x2A4), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51787E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c060(&mut r) { self.gen_bt.push(0x51787E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x51787E);
                ecx = self.m.r32(edi.wrapping_add(0x368));
                esi = eax;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = esi;
                if fl_a == fl_b { pc = 0x5178AA; continue; }
                pc = 0x51788C;
                continue;
            }
            0x51788C => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517893);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517893); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517893);
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(edi.wrapping_add(0x24C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5178A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5178A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x5178A8);
                pc = 0x5178B8;
                continue;
            }
            0x5178AA => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edi.wrapping_add(0x24C));
                edx = self.m.r32(edx.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5178B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5178B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x5178B8);
                pc = 0x5178B8;
                continue;
            }
            0x5178B8 => {
                eax = self.m.r32(edi.wrapping_add(0x36C));
                esi = self.m.r32(edi.wrapping_add(0x24C));
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x298), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                if fl_a > fl_b { pc = 0x517B87; continue; }
                pc = 0x5178DB;
                continue;
            }
            0x5178DB => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x517B90));
                continue;
            }
            0x5178E2 => {
                fl_a = self.m.r32(eax.wrapping_add(0x38)); fl_b = 2;
                if fl_a != fl_b { pc = 0x5178F1; continue; }
                pc = 0x5178E8;
                continue;
            }
            0x5178E8 => {
                ecx = self.m.r32(eax.wrapping_add(0x40));
                self.m.w32(edi.wrapping_add(0x298), (ecx));
                pc = 0x5178F1;
                continue;
            }
            0x5178F1 => {
                fl_a = self.m.r32(eax.wrapping_add(0x34)); fl_b = 5;
                if fl_a != fl_b { pc = 0x517B87; continue; }
                pc = 0x5178FB;
                continue;
            }
            0x5178FB => {
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x222; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51790E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51790E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x51790E);
                self.m.w32(edi.wrapping_add(0x2A4), (0x14));
                self.m.w32(edi.wrapping_add(0x2B8), (ebx));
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
            0x517924 => {
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x19F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517936);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517936); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517936);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                ecx = ecx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (ecx));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = ecx & 0x10000; fl_b = 0;
                ecx = self.m.r32(edi.wrapping_add(0xFC));
                if fl_a == 0 { pc = 0x51798A; continue; }
                pc = 0x517968;
                continue;
            }
            0x517968 => {
                ecx = ecx.wrapping_mul(0xF0);
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7754));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517984);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x517984); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517984);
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
            0x51798A => {
                ecx = ecx.wrapping_mul(0xF0);
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x779C));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5179A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x5179A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x5179A6);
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
            0x5179AC => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x517B87; continue; }
                pc = 0x5179BB;
                continue;
            }
            0x5179BB => {
                ecx = (self.m.r8(eax.wrapping_add(0x517BC4)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x517BA0));
                continue;
            }
            0x5179C9 => {
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5179D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5179D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x5179D6);
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x17A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5179E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5179E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x5179E8);
                ecx = self.m.r32(edi.wrapping_add(0xFC));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xF0);
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7730));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517A0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x517A0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517A0D);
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
            0x517A13 => {
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517A20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517A20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517A20);
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x118; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517A32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517A32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517A32);
                ecx = self.m.r32(edi.wrapping_add(0xFC));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xF0);
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x771C));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517A57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x517A57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517A57);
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
            0x517A5D => {
                ecx = self.m.r32(edi.wrapping_add(0x368));
                self.m.w32(edi.wrapping_add(0x268), (edx));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517A70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517A70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517A70);
                { let v = 0x173; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x517A75;
                continue;
            }
            0x517A75 => {
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517A82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517A82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517A82);
                ecx = self.m.r32(edi.wrapping_add(0xFC));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xF0);
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7764));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517AA7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x517AA7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517AA7);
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
            0x517AAD => {
                ecx = self.m.r32(edi.wrapping_add(0x368));
                self.m.w32(edi.wrapping_add(0x268), (edx));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517AC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517AC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517AC0);
                { let v = 0x177; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x517A75;
                continue;
            }
            0x517AC7 => {
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x16D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517AD9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517AD9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517AD9);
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
            0x517ADF => {
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517AEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517AEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517AEC);
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1A5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517AFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517AFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517AFE);
                fl_a = self.m.r32(edi.wrapping_add(0x88)); fl_b = 0xD8F00000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x517B3E; continue; }
                pc = 0x517B0A;
                continue;
            }
            0x517B0A => {
                esi = self.m.r32(edi.wrapping_add(0x2E4));
                ebx = self.m.r32(edi.wrapping_add(0x2E0));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x44; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517B2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x517B2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517B2B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x517B87; continue; }
                pc = 0x517B2F;
                continue;
            }
            0x517B2F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517B38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546eb0(&mut r) { self.gen_bt.push(0x517B38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517B38);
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
            0x517B3E => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x44; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517B4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x517B4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517B4E);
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
            0x517B54 => {
                ecx = self.m.r32(edi.wrapping_add(0x368));
                self.m.w32(edi.wrapping_add(0x268), (edx));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517B67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517B67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517B67);
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x14B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517B79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517B79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517B79);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517B87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x517B87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517850, 0x517B87);
                pc = 0x517B87;
                continue;
            }
            0x517B87 => {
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

    /// WA 0x517be0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_517be0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x517BE0, 0);
        let mut pc = 0x517BE0u32;
        loop {
            match pc {
            0x517BE0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x36C));
                eax = self.m.r32(eax.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 3;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x517C8E; continue; }
                pc = 0x517BFD;
                continue;
            }
            0x517BFD => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x517EA0));
                continue;
            }
            0x517C04 => {
                fl_a = self.m.r32(esi.wrapping_add(0x2B8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x517C29; continue; }
                pc = 0x517C0D;
                continue;
            }
            0x517C0D => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x51; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517C1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x517C1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517BE0, 0x517C1F);
                self.m.w32(esi.wrapping_add(0x2B8), (0));
                pc = 0x517C29;
                continue;
            }
            0x517C29 => {
                ecx = self.m.r32(esi.wrapping_add(0x36C));
                fl_a = self.m.r32(ecx.wrapping_add(0x34)); fl_b = 5;
                if fl_a != fl_b { pc = 0x517C8E; continue; }
                pc = 0x517C35;
                continue;
            }
            0x517C35 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517C4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517C4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517BE0, 0x517C4C);
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0x222;
                if fl_a != fl_b { pc = 0x517C8E; continue; }
                pc = 0x517C56;
                continue;
            }
            0x517C56 => {
                eax = self.m.r32(esi.wrapping_add(0x2A4));
                fl_a = eax & eax; fl_b = 0;
                ecx = eax.wrapping_sub(1);
                self.m.w32(esi.wrapping_add(0x2A4), (ecx));
                if fl_a != 0 { pc = 0x517E96; continue; }
                pc = 0x517C6D;
                continue;
            }
            0x517C6D => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x21F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517C84);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517C84); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517BE0, 0x517C84);
                self.m.w32(esi.wrapping_add(0x2A4), (0x19));
                pc = 0x517C8E;
                continue;
            }
            0x517C8E => {
                eax = self.m.r32(esi.wrapping_add(0x2A4));
                fl_a = eax & eax; fl_b = 0;
                ecx = eax.wrapping_sub(1);
                self.m.w32(esi.wrapping_add(0x2A4), (ecx));
                if fl_a != 0 { pc = 0x517E96; continue; }
                pc = 0x517CA5;
                continue;
            }
            0x517CA5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517CAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c390(&mut r) { self.gen_bt.push(0x517CAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517BE0, 0x517CAA);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517CB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f1c0(&mut r) { self.gen_bt.push(0x517CB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517BE0, 0x517CB1);
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x69;
                if fl_a == fl_b { pc = 0x517CC4; continue; }
                pc = 0x517CB9;
                continue;
            }
            0x517CB9 => {
                fl_a = eax; fl_b = 0x8A;
                if fl_a != fl_b { pc = 0x517E96; continue; }
                pc = 0x517CC4;
                continue;
            }
            0x517CC4 => {
                eax = self.m.r32(esi.wrapping_add(0x36C));
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = 4;
                if fl_a != fl_b { pc = 0x517E8B; continue; }
                pc = 0x517CD4;
                continue;
            }
            0x517CD4 => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x16;
                if fl_a > fl_b { pc = 0x517E8B; continue; }
                pc = 0x517CE3;
                continue;
            }
            0x517CE3 => {
                edx = (self.m.r8(eax.wrapping_add(0x517EB8)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x517EB0));
                continue;
            }
            0x517CF1 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                edx = esp.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517D08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517D08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517BE0, 0x517D08);
                pc = 0x517D08;
                continue;
            }
            0x517D08 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x517E96; continue; }
                pc = 0x517D16;
                continue;
            }
            0x517D16 => {
                pc = 0x517C8E;
                continue;
            }
            0x517D1B => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517D32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517D32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517BE0, 0x517D32);
                eax = self.m.r32(esi.wrapping_add(0x36C));
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x517C8E; continue; }
                pc = 0x517D47;
                continue;
            }
            0x517D47 => {
                ecx = (self.m.r8(eax.wrapping_add(0x517EE8)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x517ED0));
                continue;
            }
            0x517D55 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x517E96; continue; }
                pc = 0x517D63;
                continue;
            }
            0x517D63 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0x173;
                if fl_a != fl_b { pc = 0x517C8E; continue; }
                pc = 0x517D71;
                continue;
            }
            0x517D71 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x176; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517D83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517D83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517BE0, 0x517D83);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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
            0x517D8A => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x517E96; continue; }
                pc = 0x517D98;
                continue;
            }
            0x517D98 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0xAF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x517C8E; continue; }
                pc = 0x517DAF;
                continue;
            }
            0x517DAF => {
                fl_a = eax; fl_b = 0x1F;
                eax = (eax & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                edi = esi.wrapping_add(0x2E4);
                ebx = esi.wrapping_add(0x2E0);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517DC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f510(&mut r) { self.gen_bt.push(0x517DC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517BE0, 0x517DC9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x517C8E; continue; }
                pc = 0x517DD1;
                continue;
            }
            0x517DD1 => {
                ecx = self.m.r32(edi);
                edx = self.m.r32(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517DE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546db0(&mut r) { self.gen_bt.push(0x517DE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517BE0, 0x517DE2);
                ecx = self.m.r32(esi.wrapping_add(0x44));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x284)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x284), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x284)); fl_b = addo;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                fl_a = ecx; fl_b = 0x8A;
                ecx = ecx.wrapping_sub(0x8A);
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = ecx & 3;
                fl_a = ecx; fl_b = 0;
                let addo = 0x64;
                ecx = ecx.wrapping_add(0x64);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517E06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517E06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517BE0, 0x517E06);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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
            0x517E0D => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(ecx.wrapping_add(0xD778));
                fl_a = ecx; fl_b = 0xAF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x517C8E; continue; }
                pc = 0x517E25;
                continue;
            }
            0x517E25 => {
                eax = self.m.r32(esi.wrapping_add(0x2EC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x517E3B; continue; }
                pc = 0x517E2F;
                continue;
            }
            0x517E2F => {
                fl_a = ecx; fl_b = 0x15E;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x517C8E; continue; }
                pc = 0x517E3B;
                continue;
            }
            0x517E3B => {
                edx = (((self.m.r16(esi.wrapping_add(0x2E6)) as u32) as u16 as i16 as i32) as u32);
                ecx = (((self.m.r16(esi.wrapping_add(0x2E2)) as u32) as u16 as i16 as i32) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517E51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f350(&mut r) { self.gen_bt.push(0x517E51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517BE0, 0x517E51);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x517C8E; continue; }
                pc = 0x517E59;
                continue;
            }
            0x517E59 => {
                edx = self.m.r32(esi.wrapping_add(0x2E4));
                eax = self.m.r32(esi.wrapping_add(0x2E0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517E72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546db0(&mut r) { self.gen_bt.push(0x517E72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517BE0, 0x517E72);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x284)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x284), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x284)); fl_b = addo;
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517E84);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517E84); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517BE0, 0x517E84);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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
            0x517E8B => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x6A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517E96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517E96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517BE0, 0x517E96);
                pc = 0x517E96;
                continue;
            }
            0x517E96 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x517f00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_517f00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x517F00, 0);
        let mut pc = 0x517F00u32;
        loop {
            match pc {
            0x517F00 => {
                eax = self.m.r32(esi.wrapping_add(0x36C));
                self.m.w32(esi.wrapping_add(0x2A4), (0));
                ecx = self.m.r32(eax.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                if fl_a > fl_b { pc = 0x51807C; continue; }
                pc = 0x517F1F;
                continue;
            }
            0x517F1F => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x518080));
                continue;
            }
            0x517F26 => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 5;
                if fl_a > fl_b { pc = 0x51807C; continue; }
                pc = 0x517F35;
                continue;
            }
            0x517F35 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x518090));
                continue;
            }
            0x517F3C => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x23D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517F4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517F4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517F00, 0x517F4F);
                pc = 0x517F4F;
                continue;
            }
            0x517F4F => {
                self.m.w32(esi.wrapping_add(0x2A4), (0));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x517F5A => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x237; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517F6D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517F6D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517F00, 0x517F6D);
                self.m.w32(esi.wrapping_add(0x2A4), (2));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x517F78 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x225; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517F8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517F8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517F00, 0x517F8B);
                self.m.w32(esi.wrapping_add(0x2A4), (0xA));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x517F96 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x231; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517FA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517FA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517F00, 0x517FA9);
                self.m.w32(esi.wrapping_add(0x2A4), (2));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x517FB4 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xBD;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x517FD3; continue; }
                pc = 0x517FC6;
                continue;
            }
            0x517FC6 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517FD3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517FD3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517F00, 0x517FD3);
                pc = 0x517FD3;
                continue;
            }
            0x517FD3 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x24F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517FE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517FE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517F00, 0x517FE6);
                self.m.w32(esi.wrapping_add(0x2A4), (5));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x517FF1 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x517FFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x517FFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517F00, 0x517FFE);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = 0x8000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x24F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518015);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x518015); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517F00, 0x518015);
                self.m.w32(esi.wrapping_add(0x2A4), (5));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x518020 => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x51807C; continue; }
                pc = 0x51802B;
                continue;
            }
            0x51802B => {
                ecx = (self.m.r8(eax.wrapping_add(0x5180BC)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x5180A8));
                continue;
            }
            0x518039 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x17D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51804B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51804B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517F00, 0x51804B);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51804C => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x11C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51805E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51805E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517F00, 0x51805E);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51805F => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518072);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x518072); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x517F00, 0x518072);
                self.m.w32(esi.wrapping_add(0x2A4), (0x19));
                pc = 0x51807C;
                continue;
            }
            0x51807C => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
