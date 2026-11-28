//! Reader of the golden stream (`<replay>.wagold`, written by WFbot's gold.rs while WA plays a
//! replay): WA's memory three times a frame. Lines are applied in order; at each stage marker the
//! state is WA's exact memory at that point:
//!   `A` just before message 1 (input messages and the per-render messages done),
//!   `B` just after message 1 (the physics pass),
//!   `F` after message 2 (the frame's logic).
//!
//! Format (numbers hex unless noted): I off=val (GameInfo) · M frame(dec) msg(dec) size(dec) data · A/B/F
//! frame(dec) · N ptr vtable size · X ptr · D ptr off=val .. · W off=val (world) · K off=val
//! (CollisionManager) · O ptrs (tree) · Y list(dec) ptrs (CM lists: 0..31 layers, 32 entities) ·
//! T ptr children · H base size / E base off=val (sub-objects) · SI sprite info · R ptr off=val (rope buffer) · S shape · LH w h stride bpp clip l t r b · L off=val (landscape).

use std::collections::HashMap;
use std::sync::Arc;

/// A message that entered the game (WorldRootEntity::HandleMessage), with its data dwords.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Msg {
    pub frame: i32,
    pub id: i32,
    pub size: i32,
    pub data: Vec<u32>,
    /// sent while message 1 / 2 ran (MI): the frame's own traffic, not an input
    pub inner: bool,
    /// the last stage marker before it ('B': an input between messages 1 and 2)
    pub after: char,
}

/// One recorded entity: its vtable (WA VA) and its struct as dwords.
#[derive(Clone, Debug)]
pub struct Ent {
    pub vt: u32,
    pub words: Arc<Vec<u32>>,
}

impl Ent {
    pub fn i32(&self, off: usize) -> i32 {
        self.words.get(off / 4).copied().unwrap_or(0) as i32
    }
}

/// A collision shape (PC_CollisionMask): kind 1 = sprite with 32 pre-shifted 1-bpp copies,
/// kind 0 = the landscape's grid.
#[derive(Clone, Debug, Default)]
pub struct Shape {
    pub kind: i32,
    pub w: i32,
    pub h: i32,
    pub cx: i32,
    pub cy: i32,
    /// copies[k] = (width, height, stride bytes, dwords): the sprite shifted right by k bits
    pub copies: Vec<(i32, i32, i32, Vec<u32>)>,
}

#[derive(Default)]
pub struct Gold {
    /// GameInfo (world +0x24, 0xF490 bytes: the scheme around +0xD700, ...)
    pub gameinfo: Arc<Vec<u32>>,
    /// the frame (world +0x5CC) of the last marker
    pub frame: i32,
    /// the last marker: 'A', 'B' or 'F'
    pub stage: char,
    /// GameWorld from 0 (0x9000 bytes)
    pub world: Arc<Vec<u32>>,
    pub ents: HashMap<u32, Ent>,
    /// the entity tree from the root, pre-order (WA's logic order)
    pub order: Vec<u32>,
    /// messages since the previous frame's F (the input of the frame being read)
    pub msgs: Vec<Msg>,
    /// D lines for entities never declared (a recorder / reader bug if non-zero)
    pub unknown: u64,
    /// the CollisionManager struct (world+0x528, 0x264 bytes)
    pub cmgr: Vec<u32>,
    /// the CollisionManager's 32 layer lists, then (index 32) its entities list (data[0..count],
    /// holes 0)
    pub lists: Vec<Vec<u32>>,
    pub shapes: Arc<HashMap<u32, Shape>>,
    /// rope segment buffers by owner
    pub ropes: HashMap<u32, Arc<Vec<u32>>>,
    /// landscape collision grid: [w, h, stride, bpp, clip l, t, r, b] and its dwords
    pub land_head: [i32; 8],
    pub land: Arc<Vec<u32>>,
    /// children arrays (BaseEntity +0x14[0..+0x10], holes 0) by entity
    pub kids: HashMap<u32, Vec<u32>>,
    /// the display image (Landscape +0x910): [data, w, h, stride, bpp, clip l, t, r, b]; its
    /// pixels are the sub-object at `data`
    pub land_colour_head: [u32; 9],
    /// sub-object blocks by base: worm animation / buffer, the weapon table
    pub subs: HashMap<u32, Arc<Vec<u32>>>,
    /// the sprite table: id -> (result, out2, out3, out4) of the display's info lookup 0x523500
    pub sprites: Arc<HashMap<u32, [u32; 4]>>,
    /// localized strings by id (LS lines: LocalizedStringCache__Resolve 0x53EA30's output)
    pub texts: Arc<HashMap<u32, Vec<u8>>>,
    /// the split forms (LA lines: __ResolveSplitArray 0x53EC70's parts)
    pub splits: Arc<HashMap<u32, Vec<Vec<u8>>>>,
    /// constant snapshots by base (G lines: WA.exe's .rdata / .data, heap chunks as first seen)
    pub consts: Arc<std::collections::BTreeMap<u32, Arc<Vec<u32>>>>,
    clear_msgs: bool,
    /// the allocations (size, address) WA made since the previous stage marker, in order
    pub allocs: Vec<(u32, u32)>,
    pending_allocs: Vec<(u32, u32)>,
}

fn hx(s: &str) -> u32 {
    u32::from_str_radix(s, 16).unwrap_or(0)
}

fn apply_arc(words: &mut Arc<Vec<u32>>, pairs: &str) {
    apply(Arc::make_mut(words), pairs)
}

fn apply(words: &mut Vec<u32>, pairs: &str) {
    for p in pairs.split_whitespace() {
        if let Some((o, v)) = p.split_once('=') {
            let i = hx(o) as usize / 4;
            if words.len() <= i {
                words.resize(i + 1, 0);
            }
            words[i] = hx(v);
        }
    }
}

impl Gold {
    pub fn world_i32(&self, off: usize) -> i32 {
        self.world.get(off / 4).copied().unwrap_or(0) as i32
    }

    /// Read lines up to the next stage marker; None at the end of the stream.
    pub fn next_stage(&mut self, lines: &mut dyn Iterator<Item = String>) -> Option<char> {
        if self.clear_msgs {
            self.clear_msgs = false;
            self.msgs.clear();
        }
        for l in lines {
            if let Some(st) = self.line(&l) {
                self.stage = st;
                if st == 'F' {
                    self.clear_msgs = true;
                }
                return Some(st);
            }
        }
        None
    }

    /// Read up to the end of the next frame (its F marker).
    pub fn next_frame(&mut self, lines: &mut dyn Iterator<Item = String>) -> bool {
        while let Some(st) = self.next_stage(lines) {
            if st == 'F' {
                return true;
            }
        }
        false
    }

    /// One line; Some(stage) at a marker.
    fn line(&mut self, l: &str) -> Option<char> {
        let (k, rest) = l.split_at(l.find(' ').unwrap_or(l.len()));
        let rest = rest.trim_start();
        match k {
            "A" | "B" | "F" => {
                self.frame = rest.trim().parse().unwrap_or(0);
                self.allocs = std::mem::take(&mut self.pending_allocs);
                return k.chars().next();
            }
            "I" => apply_arc(&mut self.gameinfo, rest),
            "Q" => {
                let mut it = rest.split_whitespace();
                let size = hx(it.next().unwrap_or("0"));
                let addr = hx(it.next().unwrap_or("0"));
                self.pending_allocs.push((size, addr));
            }
            "M" | "MI" => {
                let mut it = rest.split_whitespace();
                let frame = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                let id = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                let size = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                self.msgs.push(Msg { frame, id, size, data: it.map(hx).collect(), inner: k == "MI", after: self.stage });
            }
            "W" => apply_arc(&mut self.world, rest),
            "K" => apply(&mut self.cmgr, rest),
            "N" => {
                let mut it = rest.split_whitespace();
                let p = hx(it.next().unwrap_or("0"));
                let vt = hx(it.next().unwrap_or("0"));
                let size = hx(it.next().unwrap_or("0")) as usize;
                self.ents.insert(p, Ent { vt, words: Arc::new(vec![0; size / 4]) });
            }
            "X" => {
                let p = hx(rest.trim());
                self.ents.remove(&p);
                self.ropes.remove(&p);
                self.kids.remove(&p);
            }
            "D" => {
                let (p, pairs) = rest.split_once(' ').unwrap_or((rest, ""));
                match self.ents.get_mut(&hx(p)) {
                    Some(e) => apply_arc(&mut e.words, pairs),
                    None => self.unknown += 1,
                }
            }
            "O" => self.order = rest.split_whitespace().map(hx).collect(),
            "Y" => {
                let mut it = rest.split_whitespace();
                let l: usize = it.next().and_then(|v| v.parse().ok()).unwrap_or(0).min(32);
                if self.lists.len() < 33 {
                    self.lists.resize(33, Vec::new());
                }
                self.lists[l] = it.map(hx).collect();
            }
            "T" => {
                let mut it = rest.split_whitespace();
                let p = hx(it.next().unwrap_or("0"));
                self.kids.insert(p, it.map(hx).collect());
            }
            "R" => {
                let (p, pairs) = rest.split_once(' ').unwrap_or((rest, ""));
                apply_arc(self.ropes.entry(hx(p)).or_default(), pairs);
            }
            "S" => {
                let mut parts = rest.split('|');
                let head: Vec<u32> = parts.next().unwrap_or("").split_whitespace().map(hx).collect();
                if head.len() >= 6 {
                    let copies = parts
                        .map(|c| {
                            let v: Vec<u32> = c.split_whitespace().map(hx).collect();
                            let g = |i: usize| v.get(i).copied().unwrap_or(0) as i32;
                            (g(0), g(1), g(2), v.get(3..).map_or(Vec::new(), |d| d.to_vec()))
                        })
                        .collect();
                    let sh = Shape { kind: head[1] as i32, w: head[2] as i32, h: head[3] as i32, cx: head[4] as i32, cy: head[5] as i32, copies };
                    Arc::make_mut(&mut self.shapes).insert(head[0], sh);
                }
            }
            "H" => {
                let mut it = rest.split_whitespace();
                let base = hx(it.next().unwrap_or("0"));
                let size = hx(it.next().unwrap_or("0")) as usize;
                self.subs.insert(base, Arc::new(vec![0; size / 4]));
            }
            "E" => {
                let (p, pairs) = rest.split_once(' ').unwrap_or((rest, ""));
                if let Some(w) = self.subs.get_mut(&hx(p)) {
                    apply_arc(w, pairs);
                } else {
                    self.unknown += 1;
                }
            }
            "G" => {
                let (b, h) = rest.split_once(' ').unwrap_or((rest, ""));
                let words: Vec<u32> = (0..h.len() / 8).filter_map(|k| u32::from_str_radix(&h[k * 8..k * 8 + 8], 16).ok()).collect();
                Arc::make_mut(&mut self.consts).insert(hx(b), Arc::new(words));
            }
            "LA" => {
                let (id, h) = rest.split_once(' ').unwrap_or((rest, ""));
                let unhex = |h: &str| -> Vec<u8> { (0..h.len() / 2).filter_map(|k| u8::from_str_radix(&h[k * 2..k * 2 + 2], 16).ok()).collect() };
                let parts: Vec<Vec<u8>> = if h.is_empty() { Vec::new() } else { h.split(',').map(unhex).collect() };
                Arc::make_mut(&mut self.splits).insert(hx(id), parts);
            }
            "LS" => {
                let mut it = rest.split_whitespace();
                if let Some(id) = it.next() {
                    let h = it.next().unwrap_or("");
                    let b: Vec<u8> = (0..h.len() / 2).filter_map(|k| u8::from_str_radix(&h[k * 2..k * 2 + 2], 16).ok()).collect();
                    Arc::make_mut(&mut self.texts).insert(hx(id), b);
                }
            }
            "SI" => {
                let v: Vec<u32> = rest.split_whitespace().map(hx).collect();
                if v.len() >= 5 {
                    Arc::make_mut(&mut self.sprites).insert(v[0], [v[1], v[2], v[3], v[4]]);
                }
            }
            "LH" => {
                for (k, t) in rest.split_whitespace().take(8).enumerate() {
                    self.land_head[k] = hx(t) as i32;
                }
            }
            "L" => apply_arc(&mut self.land, rest),
            "LC" => {
                for (k, t) in rest.split_whitespace().take(9).enumerate() {
                    self.land_colour_head[k] = hx(t);
                }
            }
            _ => {}
        }
        None
    }
}
