//! Shared by the tests: the golden recordings (`gold`) and WA's lockstep state compared with
//! one of them.
#![allow(dead_code)]

pub mod gold;

use gold::Gold;
use wacore::wa::Wa;

/// WA's lockstep state (version 0x1F4): exactly the memory SerializeGameState 0x532330 and the
/// class serializers (vtable slot 0) read, so a match here is a match of WA's sync checksum.
/// Per class (rebased vtable): its own byte ranges; WorldEntities also +0x30..+0xD8 (0x4FF1C0),
/// every serialized entity its class / key bytes +0x18 / +0x1C / +0x20 (0x562710). Classes
/// serializing nothing (0x4260E0: sprite anims, dirt, flames, score / sea bubbles, smoke) are
/// outside the lockstep, with everything below them.
pub fn lockstep_ranges(vt: u32) -> Option<(bool, &'static [(u32, u32)])> {
    // (is a WorldEntity, [start, end) byte ranges)
    Some(match vt {
        0x0066_9F70 => (false, &[(0x38, 0x98), (0xDC, 0x214)]),
        0x0066_9EE4 => (false, &[(0x38, 0x3B0), (0x3EC, 0x3F4), (0x400, 0x40C), (0x410, 0x414)]),
        0x0066_4198 => (true, &[(0xFC, 0x148)]),
        0x0066_42E8 => (true, &[(0xFC, 0x11C)]),
        0x0066_4338 => (true, &[(0xFC, 0x114)]),
        0x0066_4388 => (true, &[(0xFC, 0x10C)]),
        0x0066_43E8 => (true, &[(0xFC, 0x194)]),
        0x0066_4438 => (true, &[(0xFC, 0x3D4)]),
        0x0066_44C8 => (true, &[(0xFC, 0x350)]),
        0x0066_9D38 => (false, &[(0x30, 0x54)]),
        0x0066_9DAC => (false, &[(0x30, 0x94)]),
        0x0066_9DD8 => (false, &[(0x30, 0xA8)]),
        0x0066_9DF4 => (false, &[(0x30, 0x84)]),
        0x0066_9E50 => (false, &[(0x30, 0x68)]),
        0x0066_9EC0 => (false, &[(0x30, 0x204)]),
        _ => return None,
    })
}

pub fn compare_lockstep(wa: &Wa, g: &Gold) -> Vec<(String, String)> {
    compare_lockstep_at(wa, g, false)
}

/// `compare_lockstep` with `compacted`: our state is past the frame's end (the collision
/// lists compacted, 0x4FD300), so a recorded list slot counts only the live entries before it
pub fn compare_lockstep_at(wa: &Wa, g: &Gold, compacted: bool) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    fn cmp_r(out: &mut Vec<(String, String)>, kind: &str, base: u32, got: Option<&[u32]>, want: &[u32], lo: u32, hi: u32) {
        let got = got.unwrap_or(&[]);
        for k in (lo / 4)..(hi / 4).min(want.len() as u32) {
            let w = want[k as usize];
            let v = got.get(k as usize).copied().unwrap_or(0);
            if v != w {
                out.push((format!("{kind}+{:x}", k * 4), format!("{kind} {base:x}+{:x}: {v:x} want {w:x}", k * 4)));
            }
        }
    }
    // the world: +0x5C8..+0x600, the draw-order table, +0x360C..+0x4628, the team arena
    // (+0x2C10, and +0x18 more from version 0x12D without GameInfo +0x44B)
    let gi = g.world.get(0x24 / 4).copied().unwrap_or(0);
    let gib = |o: usize| (g.gameinfo.get(o / 4).copied().unwrap_or(0) >> ((o % 4) * 8)) & 0xFF;
    let arena_end = if gib(0x44B) == 0 { 0x7250 } else { 0x7238 };
    for (lo, hi) in [(0x5C8, 0x600), (0x600, 0x360C), (0x360C, arena_end)] {
        cmp_r(&mut out, "world", wa.world, wa.m.words(wa.world), &g.world, lo, hi);
    }
    // our GameInfo where our world points (the recording's address carries WA's load offset)
    let wgi = wa.m.words(wa.world).and_then(|w| w.get(0x24 / 4).copied()).unwrap_or(gi);
    let gw: Vec<u32> = match wa.m.words(wgi) {
        Some(w) => w.to_vec(),
        None => {
            // inside a larger block (the native start maps WA's image whole)
            let mut m = wa.m.clone();
            (0..0xD98C / 4).map(|k| m.r32(wgi + k * 4)).collect()
        }
    };
    cmp_r(&mut out, "gameinfo", wgi, Some(&gw), &g.gameinfo, 0xD988, 0xD98C);
    cmp_r(&mut out, "cm", wa.cm, wa.m.words(wa.cm), &g.cmgr, 0x228, 0x240);
    // the entity trees side by side in serialization order (holes and unserialized classes
    // skipped): WA's serialized state holds no addresses, so neither does this comparison
    let ser = |vt: u32| lockstep_ranges(vt).is_some();
    let gkids = |p: u32| -> Vec<u32> {
        g.kids.get(&p).map(|k| k.iter().copied().filter(|&c| c != 0 && g.ents.get(&c).is_some_and(|x| ser(x.vt))).collect()).unwrap_or_default()
    };
    let wvt = |p: u32| wa.m.words(p).and_then(|x| x.first().copied()).unwrap_or(0);
    let wkids = |p: u32| -> Vec<u32> {
        let Some(e) = wa.m.words(p) else { return vec![] };
        let n = e.get(0x10 / 4).copied().unwrap_or(0) as usize;
        let arr = e.get(0x14 / 4).copied().unwrap_or(0);
        wa.m.words(arr).map(|a| a.iter().take(n).copied().filter(|&c| c != 0 && ser(wvt(c))).collect()).unwrap_or_default()
    };
    // a list's slot index of an entity (0x4FDD20), on each side
    let gidx = |l: usize, p: u32| {
        g.lists.get(l).and_then(|v| v.iter().position(|&x| x == p).map(|i| if compacted { v[..i].iter().filter(|&&x| x != 0).count() } else { i })).map_or(-1, |i| i as i32)
    };
    let widx = |l: usize, p: u32| {
        let head = if l == 32 { 0x18 } else { 0x28 + l as u32 * 0x10 };
        let n = wa.m.words(wa.cm).and_then(|c| c.get(head as usize / 4 + 2)).copied().unwrap_or(0) as usize;
        let data = wa.m.words(wa.cm).and_then(|c| c.get(head as usize / 4 + 3)).copied().unwrap_or(0);
        wa.m.words(data).and_then(|v| v.iter().take(n).position(|&x| x == p)).map_or(-1, |i| i as i32)
    };
    let groot = g.order.first().copied().unwrap_or(wa.root);
    let mut stack = vec![(groot, wa.root, String::from("root"))];
    while let Some((gp, wp, path)) = stack.pop() {
        let Some(e) = g.ents.get(&gp) else { continue };
        let Some((world_ent, ranges)) = lockstep_ranges(e.vt) else { continue };
        if wvt(wp) != e.vt {
            out.push(("class".into(), format!("{path}: class {:x} want {:x}", wvt(wp), e.vt)));
            continue;
        }
        let kind = format!("ent {:x}", e.vt);
        let got = wa.m.words(wp);
        for o in [0x18u32, 0x1C, 0x20] {
            let w = e.words.get(o as usize / 4).copied().unwrap_or(0) & 0xFF;
            let v = got.and_then(|x| x.get(o as usize / 4)).copied().unwrap_or(0) & 0xFF;
            if v != w {
                out.push((format!("{kind}+{o:x}"), format!("{path} {kind}+{o:x}: {v:x} want {w:x}")));
            }
        }
        if world_ent {
            cmp_r(&mut out, &format!("{path} {kind}"), wp, got, &e.words, 0x30, 0xD8);
            let layer = e.words.get(0x30 / 4).copied().unwrap_or(0) as usize;
            for l in [32usize, layer] {
                let (a, b) = (widx(l, wp), gidx(l, gp));
                if a != b {
                    out.push(("list index".into(), format!("{path}: list {l} slot {a} want {b}")));
                }
            }
            if e.words.get(0xBC / 4).copied().unwrap_or(0) != 0 {
                let n = e.words.get(0xD0 / 4).copied().unwrap_or(0).min(0x40);
                let wbuf = got.and_then(|x| x.get(0xE4 / 4)).copied().unwrap_or(0);
                if let Some(w) = g.ropes.get(&gp) {
                    cmp_r(&mut out, &format!("{path} rope"), wbuf, wa.m.words(wbuf), w, 0, n * 8);
                }
            }
        }
        for &(lo, hi) in ranges {
            cmp_r(&mut out, &format!("{path} {kind}"), wp, got, &e.words, lo, hi);
        }
        if e.vt == 0x0066_44C8 {
            let ga = e.words.get(0x368 / 4).copied().unwrap_or(0);
            let wa_ = got.and_then(|x| x.get(0x368 / 4)).copied().unwrap_or(0);
            if let Some(w) = g.subs.get(&ga) {
                cmp_r(&mut out, &format!("{path} anim"), wa_, wa.m.words(wa_), w, 8, 0x24 + 16 * 0x14);
            }
        }
        let (gk, wk) = (gkids(gp), wkids(wp));
        if gk.len() != wk.len() {
            out.push(("children".into(), format!("{path}: {} serialized children want {}", wk.len(), gk.len())));
        }
        for (i, (&c, &d)) in gk.iter().zip(wk.iter()).enumerate().rev() {
            stack.push((c, d, format!("{path}/{i}")));
        }
    }
    // the landscape grid (the recordings leave out trailing zero words)
    let mut m = wa.m.clone();
    let l = m.r32(wa.world + 0x20);
    let grid = m.r32(l + 0x914);
    let (stride, lh, data) = (m.r32(grid + 0x10) as usize, m.r32(grid + 0x18) as usize, m.r32(grid + 8));
    let land: Vec<u32> = (0..(stride * lh / 4) as u32).map(|k| m.r32(data + k * 4)).collect();
    let n = land.len().max(g.land.len());
    let diffs: Vec<usize> = (0..n).filter(|&k| land.get(k).copied().unwrap_or(0) != g.land.get(k).copied().unwrap_or(0)).collect();
    if let Some(&k) = diffs.first() {
        let at = |k: usize| ((k * 4) % stride.max(1) * 8, (k * 4) / stride.max(1));
        out.push(("land".into(), format!("land grid differs: {} words, first (x, y) {:?}", diffs.len(), at(k))));
    }
    out
}
