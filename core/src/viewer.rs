//! The page's API (plain C exports; web/worker.js calls them). The page hands in files from the
//! WA folder and a .WAgame; the engine starts the game as WA does with a screen, runs WA's main
//! loop, and hands back each picture WA draws as RGBA.
//!
//! - Files: `v_buf` (a buffer for "path\0bytes"), `v_add` (that buffer as a file).
//! - Start: `v_live` (the next start is a live game or a replay), `v_load`: 0 started, 1 files
//!   missing (`v_msg` lists them, one a line: hand them in and call again), 2 stopped (`v_msg`).
//! - Run: `v_tick` (WA's main loop: 0 ok, 1 the replay ended, 2 stopped: `v_msg`).
//! - Input (live): `v_key`, `v_mouse` (0 ok, 2 stopped: `v_msg`).
//! - Picture: `v_picture` (RGBA, `v_width` x `v_height`), `v_frame`, `v_frames`.

use crate::wa::load::Loader;
use crate::wa::maps::MapIn;
use crate::wa::{Gap, Wa};
use crate::wagame::WaGame;

/// The name the page hands the replay in under
const REPLAY: &str = "<replay>";

struct View {
    wa: Option<Wa>,
    /// the replay's frame count
    frames: u32,
    /// a live game: the replay only sets the game up (map, teams, scheme)
    live: bool,
    upload: Vec<u8>,
    rgba: Vec<u8>,
    size: (u32, u32),
    msg: String,
}

static mut VIEW: View = View { wa: None, frames: 0, live: false, upload: Vec::new(), rgba: Vec::new(), size: (0, 0), msg: String::new() };

#[allow(static_mut_refs)]
fn view() -> &'static mut View {
    // wasm32-unknown-unknown: one thread, and the page calls one export at a time
    unsafe { &mut VIEW }
}

/// A Gap as text: the import's name for a host address, the WA function for a memory fault, the
/// return addresses it passed through
fn gap_text(e: &Gap, wa: &Wa) -> String {
    let what = match e {
        Gap::Fn(a) => crate::wa::host::import_name(*a).map(|n| format!(" {n}")).unwrap_or_default(),
        Gap::Mem(_) => format!(" in {:#x}", wa.m.fault_ctx.0),
        Gap::Insn(_) => String::new(),
    };
    format!("{e:x?}{what} via {:x?}", wa.gen_bt)
}

/// A buffer of `len` bytes for the page to write "path\0bytes" into
#[no_mangle]
pub extern "C" fn v_buf(len: usize) -> *mut u8 {
    let v = view();
    v.upload = vec![0; len];
    v.upload.as_mut_ptr()
}

/// The buffer as a file (its path up to the first 0)
#[no_mangle]
pub extern "C" fn v_add() {
    let v = view();
    let b = std::mem::take(&mut v.upload);
    let Some(z) = b.iter().position(|&c| c == 0) else { return };
    let path = String::from_utf8_lossy(&b[..z]).to_string();
    crate::files::add(&path, b[z + 1..].to_vec());
}

/// The next `v_load` starts a live game (1) or plays the replay (0)
#[no_mangle]
pub extern "C" fn v_live(on: u32) {
    view().live = on != 0;
}

/// Start the game of the file handed in as "<replay>" on a `w` x `h` screen
#[no_mangle]
pub extern "C" fn v_load(w: i32, h: i32) -> i32 {
    let v = view();
    v.wa = None;
    v.msg.clear();
    crate::files::clear_missing();
    let r = load(w, h, v.live);
    let missing = crate::files::missing();
    match r {
        Ok((wa, frames)) => {
            v.wa = Some(wa);
            v.frames = frames;
            0
        }
        Err(_) if !missing.is_empty() => {
            v.msg = missing.join("\n");
            1
        }
        Err(e) => {
            v.msg = e;
            2
        }
    }
}

fn load(w: i32, h: i32, live: bool) -> Result<(Wa, u32), String> {
    let exe = crate::files::read("WA.exe").ok_or("WA.exe")?;
    let file = crate::files::read(REPLAY).ok_or("no replay")?;
    let g = WaGame::parse(&file).map_err(|e| format!("replay: {e:?}"))?;
    let mut l = Loader::new(&exe)?;
    l.load_replay(&g).map_err(|e| format!("replay: {e:?}"))?;
    if live {
        l.live();
    }
    let (ld, im);
    let map = match g.map_type() {
        2 => {
            ld = crate::wa::maps::land_for(&mut l, &g).ok_or("map: the generated map could not be made")?;
            MapIn::Generated(&ld)
        }
        3 => {
            im = crate::wa::mapimg::decode(g.map_payload.get(4..).unwrap_or(&[])).map_err(|e| format!("map: {e}"))?;
            MapIn::Image(&im)
        }
        1 => MapIn::Drawn(g.map_payload.get(4..).unwrap_or(&[])),
        t => return Err(format!("map: type {t} not supported")),
    };
    let mut wa = Wa::start_partial(l, map, &file, w, h);
    if let Some(e) = wa.boot_error {
        return Err(format!("start: {}", gap_text(&e, &wa)));
    }
    if live {
        wa.activate_window().map_err(|e| format!("window: {}", gap_text(&e, &wa)))?;
    }
    let frames = wa.replay_frames(&file).map_err(|e| format!("inputs: {}", gap_text(&e, &wa)))?.len() as u32;
    Ok((wa, frames))
}

/// `n` ticks of WA's main loop (20 ms each), the last one drawn when `draw`
#[no_mangle]
pub extern "C" fn v_tick(n: u32, draw: u32) -> i32 {
    let v = view();
    let Some(wa) = v.wa.as_mut() else { return 2 };
    for k in 0..n {
        wa.gen_bt.clear();
        if let Err(e) = wa.tick(20, draw != 0 && k + 1 == n) {
            v.msg = format!("frame {}: {}", wa.m.r32(wa.world + 0x5CC), gap_text(&e, wa));
            return 2;
        }
        if !v.live && wa.m.r32(wa.world + 0x5CC) >= v.frames {
            return 1;
        }
    }
    0
}

/// A key or mouse button down (1) or up (0) in a live game (`vk`: the Windows virtual-key code;
/// 1 / 2 / 4 the left / right / middle button)
#[no_mangle]
pub extern "C" fn v_key(vk: u32, down: u32) -> i32 {
    let v = view();
    let Some(wa) = v.wa.as_mut() else { return 0 };
    wa.gen_bt.clear();
    match wa.key(vk, down != 0) {
        Ok(()) => 0,
        Err(e) => {
            v.msg = format!("key {vk:#x}: {}", gap_text(&e, wa));
            2
        }
    }
}

/// The mouse moved by (`dx`, `dy`) pixels in a live game
#[no_mangle]
pub extern "C" fn v_mouse(dx: i32, dy: i32) -> i32 {
    let v = view();
    let Some(wa) = v.wa.as_mut() else { return 0 };
    wa.gen_bt.clear();
    match wa.mouse_move(dx, dy) {
        Ok(()) => 0,
        Err(e) => {
            v.msg = format!("mouse: {}", gap_text(&e, wa));
            2
        }
    }
}

/// The last picture WA presented, as RGBA (`v_width` x `v_height`); null before the first
#[no_mangle]
pub extern "C" fn v_picture() -> *const u8 {
    let v = view();
    let Some(wa) = v.wa.as_mut() else { return std::ptr::null() };
    let Some((w, h, px)) = wa.frame.clone() else { return std::ptr::null() };
    // the palette as little-endian RGBA words: one store a pixel
    let pal: Vec<u32> = wa.display_palette().iter().map(|c| u32::from_le_bytes([c[0], c[1], c[2], 255])).collect();
    let n = (w * h) as usize;
    v.rgba.resize(n * 4, 0);
    let out = unsafe { std::slice::from_raw_parts_mut(v.rgba.as_mut_ptr() as *mut u32, n) };
    for (o, &i) in out.iter_mut().zip(px.iter()) {
        *o = pal[i as usize];
    }
    v.size = (w, h);
    v.rgba.as_ptr()
}

#[no_mangle]
pub extern "C" fn v_width() -> u32 {
    view().size.0
}

#[no_mangle]
pub extern "C" fn v_height() -> u32 {
    view().size.1
}

/// The game's frame (world +0x5CC)
#[no_mangle]
pub extern "C" fn v_frame() -> u32 {
    view().wa.as_mut().map_or(0, |wa| wa.m.r32(wa.world + 0x5CC))
}

/// The replay's frame count
#[no_mangle]
pub extern "C" fn v_frames() -> u32 {
    view().frames
}

#[no_mangle]
pub extern "C" fn v_msg_ptr() -> *const u8 {
    view().msg.as_ptr()
}

#[no_mangle]
pub extern "C" fn v_msg_len() -> usize {
    view().msg.len()
}
