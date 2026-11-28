//! WA's 32-bit address space: blocks of dwords at WA's own addresses (WA.exe's image, the heap
//! the engine hands out, the generated code's stack). Code reads and writes by address exactly
//! as WA does. Blocks are shared (`Arc`) and copied on the first write, so cloning a whole game
//! is cheap.
//!
//! An access outside every block is a port gap, never a zero: the first one is kept in `fault`
//! (with `ctx`, the WA function running) and the engine reports it as `Gap::Mem`.
//!
//! Lookup: the blocks live in slots, an ordered index maps a base to its slot, and a small cache
//! keeps the last blocks hit. In front of it the last block read and the last block written are
//! kept as raw pointers, so most accesses are a range check and a direct load or store (the
//! generated code touches memory in nearly every instruction).

use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::Arc;

/// cached blocks (base, end in bytes, slot); end 0 = empty
const HOT: usize = 4;
type Hot = [(u32, u64, usize); HOT];

#[derive(Default)]
pub struct Mem {
    /// base -> slot
    index: BTreeMap<u32, usize>,
    /// the blocks' dwords by slot (a removed slot holds an empty block until reused)
    slots: Vec<Arc<Vec<u32>>>,
    free: Vec<usize>,
    hot: Cell<Hot>,
    /// the next cache entry to replace
    hot_next: Cell<usize>,
    /// some blocks overlap: the cache is off (the ordered search picks the block with the
    /// highest base, as it always did)
    overlap: bool,
    /// the last block read and the last written: (base, length in bytes, its data's address).
    /// Cleared when the blocks change, when a block is handed out (`block`: it may be shared
    /// then) and when the memory is cloned; the written one is unique (its write made it so)
    rd: Cell<(u32, u32, usize)>,
    wr: Cell<(u32, u32, usize)>,
    /// the first unmapped access (address)
    pub fault: Option<u32>,
    /// the WA function running and the return address of its last call (set by the generated
    /// code), and their values at the fault
    pub ctx: (u32, u32),
    pub fault_ctx: (u32, u32),
}

impl Clone for Mem {
    fn clone(&self) -> Mem {
        // both copies share the blocks now: neither may write through a cached address
        self.forget();
        Mem {
            index: self.index.clone(),
            slots: self.slots.clone(),
            free: self.free.clone(),
            hot: Cell::new([(0, 0, 0); HOT]),
            hot_next: Cell::new(0),
            overlap: self.overlap,
            rd: Cell::new((0, 0, 0)),
            wr: Cell::new((0, 0, 0)),
            fault: self.fault,
            ctx: self.ctx,
            fault_ctx: self.fault_ctx,
        }
    }
}

impl Mem {
    fn forget(&self) {
        self.hot.set([(0, 0, 0); HOT]);
        self.rd.set((0, 0, 0));
        self.wr.set((0, 0, 0));
    }

    /// the cached read block holding [a, a + n): its data's address there
    #[inline(always)]
    fn rd_at(&self, a: u32, n: u32) -> Option<usize> {
        let (b, len, p) = self.rd.get();
        let off = a.wrapping_sub(b);
        (off < len && len - off >= n).then_some(p + off as usize)
    }

    #[inline(always)]
    fn wr_at(&self, a: u32, n: u32) -> Option<usize> {
        let (b, len, p) = self.wr.get();
        let off = a.wrapping_sub(b);
        (off < len && len - off >= n).then_some(p + off as usize)
    }

    /// the block of slot `s` (offset `o` of `a`) as the read cache
    fn cache_rd(&self, a: u32, s: usize, o: usize) {
        if !self.overlap {
            let v = &self.slots[s];
            self.rd.set((a - o as u32, (v.len() * 4) as u32, v.as_ptr() as usize));
        }
    }

    /// slot `s` made unique for a write and cached for writing (and reading, if it was the
    /// read block: its data may have moved)
    fn cache_wr(&mut self, a: u32, s: usize, o: usize) -> usize {
        let base = a - o as u32;
        let v = Arc::make_mut(&mut self.slots[s]);
        let (p, len) = (v.as_mut_ptr() as usize, (v.len() * 4) as u32);
        if !self.overlap {
            self.wr.set((base, len, p));
            if self.rd.get().0 == base {
                self.rd.set((base, len, p));
            }
        } else {
            self.rd.set((0, 0, 0));
        }
        p + o
    }

    /// map a block shared with its owner (copied on the first write)
    pub fn map_shared(&mut self, base: u32, words: Arc<Vec<u32>>) {
        self.forget();
        let end = base as u64 + words.len() as u64 * 4;
        if let Some((&b, &s)) = self.index.range(..base).next_back() {
            if b as u64 + self.slots[s].len() as u64 * 4 > base as u64 {
                self.overlap = true;
            }
        }
        if let Some((&b, _)) = self.index.range(base.saturating_add(1)..).next() {
            if (b as u64) < end {
                self.overlap = true;
            }
        }
        if let Some(&s) = self.index.get(&base) {
            self.slots[s] = words;
            return;
        }
        let s = match self.free.pop() {
            Some(s) => {
                self.slots[s] = words;
                s
            }
            None => {
                self.slots.push(words);
                self.slots.len() - 1
            }
        };
        self.index.insert(base, s);
    }

    pub fn map_words(&mut self, base: u32, words: &[u32]) {
        self.map_shared(base, Arc::new(words.to_vec()));
    }

    pub fn block(&self, base: u32) -> Option<&Arc<Vec<u32>>> {
        self.wr.set((0, 0, 0));
        self.index.get(&base).map(|&s| &self.slots[s])
    }

    /// the slot of the block holding [a, a + n) and the byte offset in it
    #[inline]
    fn at(&self, a: u32, n: u32) -> Option<(usize, usize)> {
        let end = a as u64 + n as u64;
        let hot = self.hot.get();
        if !self.overlap {
            for &(base, bend, s) in hot.iter() {
                if a >= base && end <= bend {
                    return Some((s, (a - base) as usize));
                }
            }
        }
        let (&base, &s) = self.index.range(..=a).next_back()?;
        let bend = base as u64 + self.slots[s].len() as u64 * 4;
        if end > bend {
            return None;
        }
        if self.overlap {
            return Some((s, (a - base) as usize));
        }
        let mut hot = hot;
        let k = self.hot_next.get();
        hot[k] = (base, bend, s);
        self.hot.set(hot);
        self.hot_next.set((k + 1) % HOT);
        Some((s, (a - base) as usize))
    }

    fn miss(&mut self, a: u32) {
        if self.fault.is_none() {
            self.fault = Some(a);
            self.fault_ctx = self.ctx;
        }
    }

    #[inline]
    fn byte(v: &[u32], off: usize) -> u8 {
        (v[off / 4] >> ((off % 4) * 8)) as u8
    }

    #[inline(always)]
    pub fn r8(&mut self, a: u32) -> u8 {
        if let Some(p) = self.rd_at(a, 1) {
            return unsafe { *(p as *const u8) };
        }
        self.r8_slow(a)
    }

    #[inline(never)]
    fn r8_slow(&mut self, a: u32) -> u8 {
        match self.at(a, 1) {
            Some((s, o)) => {
                self.cache_rd(a, s, o);
                Self::byte(&self.slots[s], o)
            }
            None => {
                self.miss(a);
                0
            }
        }
    }

    #[inline(always)]
    pub fn r16(&mut self, a: u32) -> u16 {
        if let Some(p) = self.rd_at(a, 2) {
            return unsafe { std::ptr::read_unaligned(p as *const u16) };
        }
        self.r16_slow(a)
    }

    #[inline(never)]
    fn r16_slow(&mut self, a: u32) -> u16 {
        match self.at(a, 2) {
            Some((s, o)) => {
                self.cache_rd(a, s, o);
                let v = &self.slots[s];
                Self::byte(v, o) as u16 | (Self::byte(v, o + 1) as u16) << 8
            }
            None => {
                self.miss(a);
                0
            }
        }
    }

    #[inline(always)]
    pub fn r32(&mut self, a: u32) -> u32 {
        if let Some(p) = self.rd_at(a, 4) {
            return unsafe { std::ptr::read_unaligned(p as *const u32) };
        }
        self.r32_slow(a)
    }

    #[inline(never)]
    fn r32_slow(&mut self, a: u32) -> u32 {
        match self.at(a, 4) {
            Some((s, o)) => {
                self.cache_rd(a, s, o);
                let v = &self.slots[s];
                if o % 4 == 0 {
                    v[o / 4]
                } else {
                    u32::from_le_bytes([Self::byte(v, o), Self::byte(v, o + 1), Self::byte(v, o + 2), Self::byte(v, o + 3)])
                }
            }
            None => {
                self.miss(a);
                0
            }
        }
    }

    pub fn i32(&mut self, a: u32) -> i32 {
        self.r32(a) as i32
    }

    pub fn w16(&mut self, a: u32, x: u16) {
        self.w8(a, x as u8);
        self.w8(a.wrapping_add(1), (x >> 8) as u8);
    }

    #[inline(always)]
    pub fn w8(&mut self, a: u32, x: u8) {
        if let Some(p) = self.wr_at(a, 1) {
            unsafe { *(p as *mut u8) = x };
            return;
        }
        self.w8_slow(a, x)
    }

    #[inline(never)]
    fn w8_slow(&mut self, a: u32, x: u8) {
        match self.at(a, 1) {
            Some((s, o)) => {
                let p = self.cache_wr(a, s, o);
                unsafe { *(p as *mut u8) = x };
            }
            None => self.miss(a),
        }
    }

    #[inline(always)]
    pub fn w32(&mut self, a: u32, x: u32) {
        if let Some(p) = self.wr_at(a, 4) {
            unsafe { std::ptr::write_unaligned(p as *mut u32, x) };
            return;
        }
        self.w32_slow(a, x)
    }

    #[inline(never)]
    fn w32_slow(&mut self, a: u32, x: u32) {
        match self.at(a, 4) {
            Some((s, o)) => {
                let p = self.cache_wr(a, s, o);
                unsafe { std::ptr::write_unaligned(p as *mut u32, x) };
            }
            None => self.miss(a),
        }
    }

    /// memmove: `n` bytes from `src` to `dst` (overlap-safe); one block each: a slice copy,
    /// else byte by byte as the accessors do it
    pub fn copy(&mut self, dst: u32, src: u32, n: u32) {
        if n == 0 {
            return;
        }
        if let (Some((ss, so)), Some((ds, d_o))) = (self.at(src, n), self.at(dst, n)) {
            let dp = Arc::make_mut(&mut self.slots[ds]).as_mut_ptr() as *mut u8;
            let sp = if ss == ds { dp as *const u8 } else { self.slots[ss].as_ptr() as *const u8 };
            unsafe { std::ptr::copy(sp.add(so), dp.add(d_o), n as usize) };
            // the written block may have moved (made unique)
            self.rd.set((0, 0, 0));
            self.wr.set((0, 0, 0));
            return;
        }
        let bytes: Vec<u8> = (0..n).map(|k| self.r8(src.wrapping_add(k))).collect();
        for (k, b) in bytes.into_iter().enumerate() {
            self.w8(dst.wrapping_add(k as u32), b);
        }
    }

    /// `rows` rows of `w` bytes from `src` (row pitch `spitch`) to `dst` (pitch `dpitch`), a
    /// byte equal to `key` left out (WA's colour-keyed blit): a row inside one block each is a
    /// slice loop, else byte by byte as the accessors do it
    pub fn blit_key(&mut self, dst: u32, dpitch: u32, src: u32, spitch: u32, w: i32, rows: u32, key: u32) {
        if w <= 0 {
            return;
        }
        let n = w as u32;
        for y in 0..rows {
            let (d, s) = (dst.wrapping_add(dpitch.wrapping_mul(y)), src.wrapping_add(spitch.wrapping_mul(y)));
            if let (Some((ss, so)), Some((ds, d_o))) = (self.at(s, n), self.at(d, n)) {
                if ss != ds {
                    let dp = Arc::make_mut(&mut self.slots[ds]).as_mut_ptr() as *mut u8;
                    let sp = self.slots[ss].as_ptr() as *const u8;
                    let (srow, drow) = unsafe { (std::slice::from_raw_parts(sp.add(so), n as usize), std::slice::from_raw_parts_mut(dp.add(d_o), n as usize)) };
                    for (o, &b) in drow.iter_mut().zip(srow) {
                        if b as u32 != key {
                            *o = b;
                        }
                    }
                    self.rd.set((0, 0, 0));
                    self.wr.set((0, 0, 0));
                    continue;
                }
            }
            for x in 0..n {
                let b = self.r8(s.wrapping_add(x));
                if b as u32 != key {
                    self.w8(d.wrapping_add(x), b);
                }
            }
        }
    }

    /// `n` bytes at `a` (one block: a slice copy, else byte by byte as `r8` does)
    pub fn bytes(&mut self, a: u32, n: u32) -> Vec<u8> {
        if let Some((s, o)) = self.at(a, n) {
            let p = self.slots[s].as_ptr() as *const u8;
            return unsafe { std::slice::from_raw_parts(p.add(o), n as usize) }.to_vec();
        }
        (0..n).map(|k| self.r8(a.wrapping_add(k))).collect()
    }

    /// memset: `n` bytes at `dst` set to `v`
    pub fn fill(&mut self, dst: u32, v: u8, n: u32) {
        if n == 0 {
            return;
        }
        if let Some((ds, d_o)) = self.at(dst, n) {
            let dp = Arc::make_mut(&mut self.slots[ds]).as_mut_ptr() as *mut u8;
            unsafe { std::ptr::write_bytes(dp.add(d_o), v, n as usize) };
            self.rd.set((0, 0, 0));
            self.wr.set((0, 0, 0));
            return;
        }
        for k in 0..n {
            self.w8(dst.wrapping_add(k), v);
        }
    }

    pub fn wi(&mut self, a: u32, v: i32) {
        self.w32(a, v as u32)
    }

    /// a block's dwords (the tests compare them with recordings)
    pub fn words(&self, base: u32) -> Option<&[u32]> {
        self.block(base).map(|v| v.as_slice())
    }
}
