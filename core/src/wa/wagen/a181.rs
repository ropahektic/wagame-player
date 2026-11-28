//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x60503c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_60503c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x60503C, 0);
        let mut pc = 0x60503Cu32;
        loop {
            match pc {
            0x60503C => {
                pc = self.m.r32(0x6AFD14);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x60504c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_60504c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x60504C, 0);
        let mut pc = 0x60504Cu32;
        loop {
            match pc {
            0x60504C => {
                pc = self.m.r32(0x6AFD18);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x6060f4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_6060f4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x6060F4, 0);
        let mut pc = 0x6060F4u32;
        loop {
            match pc {
            0x6060F4 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = self.m.r32(eax.wrapping_add(4)) & 6; fl_b = 0;
                if fl_a != 0 { pc = 0x6061D5; continue; }
                pc = 0x606112;
                continue;
            }
            0x606112 => {
                self.m.w32(ebp.wrapping_sub(8), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = ebp.wrapping_sub(8);
                self.m.w32(ebx.wrapping_sub(4), (eax));
                esi = self.m.r32(ebx.wrapping_add(0xC));
                edi = self.m.r32(ebx.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x60612D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_606960(&mut r) { self.gen_bt.push(0x60612D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x6060F4, 0x60612D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = eax | eax;
                fl_a = eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x6061C7; continue; }
                pc = 0x606138;
                continue;
            }
            0x606138 => {
                fl_a = esi; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x6061CE; continue; }
                pc = 0x606141;
                continue;
            }
            0x606141 => {
                ecx = esi.wrapping_add(esi.wrapping_mul(2));
                eax = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(4));
                eax = eax | eax;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x6061B2; continue; }
                pc = 0x60614C;
                continue;
            }
            0x60614C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ebx.wrapping_add(0x10);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x60615D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x60615D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x6060F4, 0x60615D);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                eax = eax | eax;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x6061B2; continue; }
                pc = 0x606166;
                continue;
            }
            0x606166 => {
                if (fl_a as i32) < 0 { pc = 0x6061C0; continue; }
                pc = 0x606168;
                continue;
            }
            0x606168 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x606172);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_60686b(&mut r) { self.gen_bt.push(0x606172); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x6060F4, 0x606172);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(ebx.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x60617E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d90b4(&mut r) { self.gen_bt.push(0x60617E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x6060F4, 0x60617E);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ebp = ebx.wrapping_add(0x10);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x60618B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9119(&mut r) { self.gen_bt.push(0x60618B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x6060F4, 0x60618B);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                ecx = esi.wrapping_add(esi.wrapping_mul(2));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x60619C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d91c9(&mut r) { self.gen_bt.push(0x60619C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x6060F4, 0x60619C);
                eax = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(4)));
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                eax = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(8));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x6061B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x6061B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x6060F4, 0x6061B2);
                pc = 0x6061B2;
                continue;
            }
            0x6061B2 => {
                edi = self.m.r32(ebx.wrapping_add(8));
                ecx = esi.wrapping_add(esi.wrapping_mul(2));
                esi = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(4)));
                pc = 0x606138;
                continue;
            }
            0x6061C0 => {
                eax = 0;
                pc = 0x6061EA;
                continue;
            }
            0x6061C7 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(eax.wrapping_add(4)) | 8); self.m.w32(eax.wrapping_add(4), v); }
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                pc = 0x6061CE;
                continue;
            }
            0x6061CE => {
                eax = 1;
                pc = 0x6061EA;
                continue;
            }
            0x6061D5 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ebx.wrapping_add(0x10);
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x6061E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9119(&mut r) { self.gen_bt.push(0x6061E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x6060F4, 0x6061E1);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                pc = 0x6061EA;
                continue;
            }
            0x6061EA => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x6062cc (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_6062cc(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x6062CC, 0);
        let mut pc = 0x6062CCu32;
        loop {
            match pc {
            0x6062CC => {
                edx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(edx, (ebp));
                self.m.w32(edx.wrapping_add(4), (ebx));
                self.m.w32(edx.wrapping_add(8), (edi));
                self.m.w32(edx.wrapping_add(0xC), (esi));
                self.m.w32(edx.wrapping_add(0x10), (esp));
                eax = self.m.r32(esp);
                self.m.w32(edx.wrapping_add(0x14), (eax));
                self.m.w32(edx.wrapping_add(0x20), (0x56433230));
                self.m.w32(edx.wrapping_add(0x24), (0));
                eax = 0;
                self.m.w32(edx.wrapping_add(0x18), (eax));
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x606309; continue; }
                pc = 0x606300;
                continue;
            }
            0x606300 => {
                self.m.w32(edx.wrapping_add(0x1C), (0xFFFFFFFF));
                pc = 0x606344;
                continue;
            }
            0x606309 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                ecx = ecx | ecx;
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x60631B; continue; }
                pc = 0x606311;
                continue;
            }
            0x606311 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(edx.wrapping_add(0x24), (eax));
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x606323; continue; }
                pc = 0x60631B;
                continue;
            }
            0x60631B => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(edx.wrapping_add(0x1C), (eax));
                pc = 0x606344;
                continue;
            }
            0x606323 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(edx.wrapping_add(0x1C), (eax));
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x606344; continue; }
                pc = 0x60632D;
                continue;
            }
            0x60632D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x1C);
                edi = edx.wrapping_add(0x28);
                fl_a = ecx; fl_b = 6;
                if fl_a <= fl_b { pc = 0x606340; continue; }
                pc = 0x60633B;
                continue;
            }
            0x60633B => {
                ecx = 6;
                pc = 0x606340;
                continue;
            }
            0x606340 => {
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x606344;
                continue;
            }
            0x606344 => {
                fl_a = eax; fl_b = eax;
                eax = eax.wrapping_sub(eax);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x606730 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_606730(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x606730, 0);
        let mut pc = 0x606730u32;
        loop {
            match pc {
            0x606730 => {
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0x40) & 0xFF);
                if fl_a >= fl_b { pc = 0x60674B; continue; }
                pc = 0x606735;
                continue;
            }
            0x606735 => {
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a >= fl_b { pc = 0x606740; continue; }
                pc = 0x60673A;
                continue;
            }
            0x60673A => {
                { let k = ecx & 31; if k != 0 {
                eax = ((((edx as u64) << 32) | eax as u64) >> k) as u32;
                } }
                edx = (((edx as i32) >> ((ecx & 0xFF) & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x606740 => {
                eax = edx;
                fl_c = (((edx as i32) >> (31 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x1F & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = (ecx & !0xFF) | (((ecx & 0xFF) & 0x1F) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                eax = (((eax as i32) >> ((ecx & 0xFF) & 31)) as u32);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x60674B => {
                fl_c = (((edx as i32) >> (31 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x1F & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x60686b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_60686b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x60686B, 0);
        let mut pc = 0x60686Bu32;
        loop {
            match pc {
            0x60686B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                fl_a = self.m.r32(esi); fl_b = 0xE06D7363;
                if fl_a != fl_b { pc = 0x60689D; continue; }
                pc = 0x606878;
                continue;
            }
            0x606878 => {
                fl_a = self.m.r32(0x61FA60); fl_b = 0;
                if fl_a == fl_b { pc = 0x60689D; continue; }
                pc = 0x606881;
                continue;
            }
            0x606881 => {
                { let v = 0x61FA60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x60688B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e05d0(&mut r) { self.gen_bt.push(0x60688B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x60686B, 0x60688B);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x60689D; continue; }
                pc = 0x606890;
                continue;
            }
            0x606890 => {
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61FA60);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x60689B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x60689B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x60686B, 0x60689B);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x60689D;
                continue;
            }
            0x60689D => {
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

    /// WA 0x6068a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_6068a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x6068A0, 0);
        let mut pc = 0x6068A0u32;
        loop {
            match pc {
            0x6068A0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                eax = 0;
                fl_a = 0; fl_b = 0;
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x606942; continue; }
                pc = 0x6068B5;
                continue;
            }
            0x6068B5 => {
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                esi = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(8));
                ebx = ebp.wrapping_add(ecx.wrapping_mul(4));
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                esi = esi & 0xFFFFF000;
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = edx;
                if fl_a == fl_b { pc = 0x6068F9; continue; }
                pc = 0x6068CC;
                continue;
            }
            0x6068CC => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x6068E0; continue; }
                pc = 0x6068D0;
                continue;
            }
            0x6068D0 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esi; fl_b = ecx;
                if fl_a < fl_b { pc = 0x6068E0; continue; }
                pc = 0x6068D7;
                continue;
            }
            0x6068D7 => {
                edx = self.m.r32(eax.wrapping_add(8));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = esi; fl_b = edx;
                if fl_a < fl_b { pc = 0x6068F7; continue; }
                pc = 0x6068E0;
                continue;
            }
            0x6068E0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x6068E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0580(&mut r) { self.gen_bt.push(0x6068E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x6068A0, 0x6068E7);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x60694B; continue; }
                pc = 0x6068EE;
                continue;
            }
            0x6068EE => {
                fl_a = self.m.r32(eax.wrapping_add(0x24)) & 0x20000000; fl_b = 0;
                if fl_a == 0 { pc = 0x60694B; continue; }
                pc = 0x6068F7;
                continue;
            }
            0x6068F7 => {
                edx = esi;
                pc = 0x6068F9;
                continue;
            }
            0x6068F9 => {
                ecx = self.m.r32(ebx.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x606937; continue; }
                pc = 0x606900;
                continue;
            }
            0x606900 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                ecx = ecx & 0xFFFFF000;
                fl_a = ecx; fl_b = 0;
                esi = ecx;
                fl_a = esi; fl_b = edx;
                if fl_a == fl_b { pc = 0x606937; continue; }
                pc = 0x60690E;
                continue;
            }
            0x60690E => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esi; fl_b = ecx;
                if fl_a < fl_b { pc = 0x60691E; continue; }
                pc = 0x606915;
                continue;
            }
            0x606915 => {
                edx = self.m.r32(eax.wrapping_add(8));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = esi; fl_b = edx;
                if fl_a < fl_b { pc = 0x606935; continue; }
                pc = 0x60691E;
                continue;
            }
            0x60691E => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x606925);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0580(&mut r) { self.gen_bt.push(0x606925); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x6068A0, 0x606925);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x60694B; continue; }
                pc = 0x60692C;
                continue;
            }
            0x60692C => {
                fl_a = self.m.r32(eax.wrapping_add(0x24)) & 0x20000000; fl_b = 0;
                if fl_a == 0 { pc = 0x60694B; continue; }
                pc = 0x606935;
                continue;
            }
            0x606935 => {
                edx = esi;
                pc = 0x606937;
                continue;
            }
            0x606937 => {
                ecx = self.m.r32(ebx);
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x6068B5; continue; }
                pc = 0x606942;
                continue;
            }
            0x606942 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x60694B => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x606960 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_606960(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x606960, 0);
        let mut pc = 0x606960u32;
        loop {
            match pc {
            0x606960 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = 0xFFFFFFFE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x690590; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5D9760; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x30;
                esp = esp.wrapping_sub(0x30);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(0x696330);
                { let v = (self.m.r32(ebp.wrapping_sub(8)) ^ eax); self.m.w32(ebp.wrapping_sub(8), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = 0;
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x10);
                self.m.w32(ebp.wrapping_sub(0x18), (esp));
                esi = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w32(ebp.wrapping_sub(0x1C), (edx));
                fl_a = (((edx & 0xFF) & 3) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x6069B5; continue; }
                pc = 0x6069A1;
                continue;
            }
            0x6069A1 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x6069B5 => {
                eax = 0;
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(ebp.wrapping_sub(0x20), (ecx));
                fl_a = edx; fl_b = ecx;
                if fl_a < fl_b { pc = 0x6069CA; continue; }
                pc = 0x6069C5;
                continue;
            }
            0x6069C5 => {
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(4));
                if fl_a < fl_b { pc = 0x6069A1; continue; }
                pc = 0x6069CA;
                continue;
            }
            0x6069CA => {
                edi = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(ebp.wrapping_sub(0x24), (edi));
                fl_a = edi; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x606CEB; continue; }
                pc = 0x6069D9;
                continue;
            }
            0x6069D9 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = edx;
                pc = 0x6069E0;
                continue;
            }
            0x6069E0 => {
                esi = self.m.r32(ecx);
                fl_a = esi; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x6069EB; continue; }
                pc = 0x6069E7;
                continue;
            }
            0x6069E7 => {
                fl_a = esi; fl_b = eax;
                if fl_a >= fl_b { pc = 0x6069A1; continue; }
                pc = 0x6069EB;
                continue;
            }
            0x6069EB => {
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x6069F6; continue; }
                pc = 0x6069F1;
                continue;
            }
            0x6069F1 => {
                ebx = 1;
                pc = 0x6069F6;
                continue;
            }
            0x6069F6 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0xC;
                ecx = ecx.wrapping_add(0xC);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if fl_a <= fl_b { pc = 0x6069E0; continue; }
                pc = 0x606A00;
                continue;
            }
            0x606A00 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x606A13; continue; }
                pc = 0x606A04;
                continue;
            }
            0x606A04 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ecx.wrapping_sub(8));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0x20));
                if fl_a < fl_b { pc = 0x6069A1; continue; }
                pc = 0x606A0F;
                continue;
            }
            0x606A0F => {
                fl_a = eax; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x6069A1; continue; }
                pc = 0x606A13;
                continue;
            }
            0x606A13 => {
                eax = edx;
                eax = eax & 0xFFFFF000;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                esi = 0;
                fl_a = 0; fl_b = 0;
                eax = self.m.r32(0x8C2ED8);
                pc = 0x606A24;
                continue;
            }
            0x606A24 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x606B6D; continue; }
                pc = 0x606A2C;
                continue;
            }
            0x606A2C => {
                ebx = self.m.r32(esi.wrapping_mul(8).wrapping_add(0x8C2EE0));
                edi = self.m.r32(esi.wrapping_mul(8).wrapping_add(0x8C2EE4));
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_sub(0x20));
                if fl_a != fl_b { pc = 0x606BC1; continue; }
                pc = 0x606A43;
                continue;
            }
            0x606A43 => {
                self.m.w32(ebp.wrapping_sub(4), (0));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x606A50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0550(&mut r) { self.gen_bt.push(0x606A50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x606960, 0x606A50);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x606B63; continue; }
                pc = 0x606A5B;
                continue;
            }
            0x606A5B => {
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_sub(0x24));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x606A67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_6068a0(&mut r) { self.gen_bt.push(0x606A67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x606960, 0x606A67);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x606B63; continue; }
                pc = 0x606A72;
                continue;
            }
            0x606A72 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(ecx.wrapping_add(4));
                fl_a = edx; fl_b = edi;
                edx = edx.wrapping_sub(edi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x606A81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0580(&mut r) { self.gen_bt.push(0x606A81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x606960, 0x606A81);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x606B63; continue; }
                pc = 0x606A8C;
                continue;
            }
            0x606A8C => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x606CEB; continue; }
                pc = 0x606A9B;
                continue;
            }
            0x606A9B => {
                eax = 1;
                ecx = 0x8C2F60;
                { let t1 = self.m.r32(ecx); let t2 = eax;
                self.m.w32(ecx, (t2));
                eax = t1;
                }
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x606CEB; continue; }
                pc = 0x606AAF;
                continue;
            }
            0x606AAF => {
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                fl_a = self.m.r32(esi.wrapping_mul(8).wrapping_add(0x8C2EE0)); fl_b = eax;
                if fl_a == fl_b { pc = 0x606B03; continue; }
                pc = 0x606ABB;
                continue;
            }
            0x606ABB => {
                ecx = self.m.r32(0x8C2ED8);
                esi = ecx.wrapping_sub(1);
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x606AF2; continue; }
                pc = 0x606AC8;
                continue;
            }
            0x606AC8 => {
                pc = 0x606AD0;
                continue;
            }
            0x606AD0 => {
                fl_a = self.m.r32(esi.wrapping_mul(8).wrapping_add(0x8C2EE0)); fl_b = eax;
                if fl_a == fl_b { pc = 0x606AE0; continue; }
                pc = 0x606AD9;
                continue;
            }
            0x606AD9 => {
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x606AD0; continue; }
                pc = 0x606ADE;
                continue;
            }
            0x606ADE => {
                pc = 0x606AEE;
                continue;
            }
            0x606AE0 => {
                ebx = self.m.r32(esi.wrapping_mul(8).wrapping_add(0x8C2EE0));
                edi = self.m.r32(esi.wrapping_mul(8).wrapping_add(0x8C2EE4));
                pc = 0x606AEE;
                continue;
            }
            0x606AEE => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x606B05; continue; }
                pc = 0x606AF2;
                continue;
            }
            0x606AF2 => {
                fl_a = ecx; fl_b = 0x10;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x606B00; continue; }
                pc = 0x606AF7;
                continue;
            }
            0x606AF7 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(0x8C2ED8, (ecx));
                pc = 0x606B00;
                continue;
            }
            0x606B00 => {
                esi = ecx.wrapping_sub(1);
                pc = 0x606B03;
                continue;
            }
            0x606B03 => {
                fl_a = esi & esi; fl_b = 0;
                pc = 0x606B05;
                continue;
            }
            0x606B05 => {
                if (fl_a as i32) <= 0 { pc = 0x606CE2; continue; }
                pc = 0x606B0B;
                continue;
            }
            0x606B0B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x606CE2; continue; }
                pc = 0x606B15;
                continue;
            }
            0x606B15 => {
                pc = 0x606B20;
                continue;
            }
            0x606B20 => {
                ecx = self.m.r32(eax.wrapping_mul(8).wrapping_add(0x8C2EE0));
                edx = self.m.r32(eax.wrapping_mul(8).wrapping_add(0x8C2EE4));
                self.m.w32(eax.wrapping_mul(8).wrapping_add(0x8C2EE0), (ebx));
                self.m.w32(eax.wrapping_mul(8).wrapping_add(0x8C2EE4), (edi));
                ebx = ecx;
                edi = edx;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x606B20; continue; }
                pc = 0x606B47;
                continue;
            }
            0x606B47 => {
                pc = 0x606CE2;
                continue;
            }
            0x606B63 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                edx = self.m.r32(ebp.wrapping_sub(0x1C));
                pc = 0x606B6D;
                continue;
            }
            0x606B6D => {
                { let v = 0x1C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A168);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x606B7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x606B7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x606960, 0x606B7A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x606CEB; continue; }
                pc = 0x606B82;
                continue;
            }
            0x606B82 => {
                eax = self.m.r32(ebp.wrapping_sub(0x28));
                fl_a = eax; fl_b = 0x1000000;
                if fl_a == fl_b { pc = 0x606BF0; continue; }
                pc = 0x606B8C;
                continue;
            }
            0x606B8C => {
                fl_a = eax; fl_b = 0x20000;
                if fl_a != fl_b { pc = 0x606BDB; continue; }
                pc = 0x606B93;
                continue;
            }
            0x606B93 => {
                fl_a = self.m.r32(0x8C2EDC); fl_b = 0;
                if fl_a != fl_b { pc = 0x606BD2; continue; }
                pc = 0x606B9C;
                continue;
            }
            0x606B9C => {
                self.m.w32(0x8C2F68, (0x94));
                { let v = 0x8C2F68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2F8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x606BB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x606BB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x606960, 0x606BB1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x606BC9; continue; }
                pc = 0x606BB5;
                continue;
            }
            0x606BB5 => {
                self.m.w32(0x8C2EDC, (1));
                pc = 0x606BD2;
                continue;
            }
            0x606BC1 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x606A24;
                continue;
            }
            0x606BC9 => {
                fl_a = self.m.r32(0x8C2EDC); fl_b = 0;
                if fl_a == fl_b { pc = 0x606BF0; continue; }
                pc = 0x606BD2;
                continue;
            }
            0x606BD2 => {
                fl_a = self.m.r32(0x8C2F78); fl_b = 1;
                if fl_a == fl_b { pc = 0x606BF0; continue; }
                pc = 0x606BDB;
                continue;
            }
            0x606BDB => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x606BF0 => {
                edi = self.m.r32(ebp.wrapping_sub(0x3C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x606BF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0550(&mut r) { self.gen_bt.push(0x606BF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x606960, 0x606BF9);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x606BDB; continue; }
                pc = 0x606C00;
                continue;
            }
            0x606C00 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x2C)) as u32) & 0xCC) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x606C2A; continue; }
                pc = 0x606C06;
                continue;
            }
            0x606C06 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x1C));
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x606C12);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0580(&mut r) { self.gen_bt.push(0x606C12); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x606960, 0x606C12);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x6069A1; continue; }
                pc = 0x606C1D;
                continue;
            }
            0x606C1D => {
                fl_a = self.m.r32(eax.wrapping_add(0x24)) & 0x80000000; fl_b = 0;
                if fl_a != 0 { pc = 0x6069A1; continue; }
                pc = 0x606C2A;
                continue;
            }
            0x606C2A => {
                edx = self.m.r32(ebp.wrapping_sub(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_sub(0x24));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x606C36);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_6068a0(&mut r) { self.gen_bt.push(0x606C36); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x606960, 0x606C36);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x6069A1; continue; }
                pc = 0x606C41;
                continue;
            }
            0x606C41 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(eax.wrapping_add(4));
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x606C50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0580(&mut r) { self.gen_bt.push(0x606C50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x606960, 0x606C50);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x6069A1; continue; }
                pc = 0x606C5B;
                continue;
            }
            0x606C5B => {
                edx = 1;
                eax = 0x8C2F60;
                { let t1 = self.m.r32(eax); let t2 = edx;
                self.m.w32(eax, (t2));
                edx = t1;
                }
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x606CEB; continue; }
                pc = 0x606C6F;
                continue;
            }
            0x606C6F => {
                esi = self.m.r32(0x8C2ED8);
                eax = esi;
                ecx = self.m.r32(ebp.wrapping_sub(0x20));
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x606C93; continue; }
                pc = 0x606C7E;
                continue;
            }
            0x606C7E => {
                edx = esi.wrapping_mul(8).wrapping_add(0x8C2ED8);
                pc = 0x606C85;
                continue;
            }
            0x606C85 => {
                fl_a = self.m.r32(edx); fl_b = ecx;
                if fl_a == fl_b { pc = 0x606C93; continue; }
                pc = 0x606C89;
                continue;
            }
            0x606C89 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                fl_a = edx; fl_b = 8;
                edx = edx.wrapping_sub(8);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x606C85; continue; }
                pc = 0x606C93;
                continue;
            }
            0x606C93 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x606CD8; continue; }
                pc = 0x606C97;
                continue;
            }
            0x606C97 => {
                fl_a = esi; fl_b = 0xF;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x606CA1; continue; }
                pc = 0x606C9C;
                continue;
            }
            0x606C9C => {
                esi = 0xF;
                pc = 0x606CA1;
                continue;
            }
            0x606CA1 => {
                edx = self.m.r32(ebp.wrapping_sub(0x3C));
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x606CC6; continue; }
                pc = 0x606CA8;
                continue;
            }
            0x606CA8 => {
                eax = 0x8C2EE0;
                ebx = esi.wrapping_add(1);
                pc = 0x606CB0;
                continue;
            }
            0x606CB0 => {
                esi = self.m.r32(eax);
                edi = self.m.r32(eax.wrapping_add(4));
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (edx));
                ecx = esi;
                edx = edi;
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x606CB0; continue; }
                pc = 0x606CC6;
                continue;
            }
            0x606CC6 => {
                fl_a = self.m.r32(0x8C2ED8); fl_b = 0x10;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x606CE2; continue; }
                pc = 0x606CCF;
                continue;
            }
            0x606CCF => {
                let addo = 1;
                { let v = (self.m.r32(0x8C2ED8).wrapping_add(1)); self.m.w32(0x8C2ED8, v); }
                fl_a = self.m.r32(0x8C2ED8); fl_b = addo;
                pc = 0x606CE2;
                continue;
            }
            0x606CD8 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x3C));
                self.m.w32(eax.wrapping_mul(8).wrapping_add(0x8C2EDC), (ecx));
                pc = 0x606CE2;
                continue;
            }
            0x606CE2 => {
                eax = 0x8C2F60;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let t1 = self.m.r32(eax); let t2 = edx;
                self.m.w32(eax, (t2));
                edx = t1;
                }
                pc = 0x606CEB;
                continue;
            }
            0x606CEB => {
                eax = 1;
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x606210: the hand-written shim `sh_cisqrt`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_606210(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_cisqrt(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x606390: the hand-written shim `sh_cilog`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_606390(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_cilog(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x6064e0: the hand-written shim `sh_cipow`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_6064e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_cipow(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x606760: the hand-written shim `sh_aullrem`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_606760(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_aullrem(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x60681c: the hand-written shim `sh_ciexp`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_60681c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_ciexp(r);
        self.gen_sp = sp_save;
        res
    }

}
