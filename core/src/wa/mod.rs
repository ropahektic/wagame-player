//! WA 3.8.1 itself: its memory (`mem`), its functions generated from WA.exe (`wagen`, by
//! tools/x2rs; `call` calls them), what its process provides around them (`host`: Windows and
//! the renderer backend; `crt`: the C runtime), the loader that turns a .WAgame into WA's
//! GameInfo (`load`, `lang`), the map (`maps`, with `landgen`, `mapimg`), the game start and
//! main loop as WA runs them with a screen (`start`) and a live game's input (`input`).

pub mod assets;
pub mod call;
pub mod crt;
pub mod fixed;
pub mod host;
pub mod input;
pub mod landgen;
pub mod lang;
pub mod load;
pub mod maps;
pub mod mapimg;
pub mod mem;
pub mod start;
pub mod wagen;

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use mem::Mem;

/// Why WA's code could not go on: always a missing piece of the port, never a guess
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gap {
    /// a WA function not generated yet, or a Windows import the host does not answer (VA)
    Fn(u32),
    /// an access outside every mapped block (the address)
    Mem(u32),
    /// a generated instruction that cannot run: a division by zero, a jump to an address the
    /// transliteration has no block for (VA)
    Insn(u32),
}

/// Where the engine's own heap starts (WA's heap addresses never reach it)
pub const HEAP: u32 = 0x4000_0000;

/// A running WA: its address space and the host state around it
#[derive(Clone, Default)]
pub struct Wa {
    pub m: Mem,
    /// the GameWorld, its WorldRootEntity (the entity tree's top) and CollisionManager
    pub world: u32,
    pub root: u32,
    pub cm: u32,
    /// the GameRuntime
    pub runtime: u32,
    /// the next free heap address (`malloc`)
    pub heap: u32,
    /// where the start stopped (`start_partial`)
    pub boot_error: Option<Gap>,
    /// the return addresses a Gap passed through (innermost first)
    pub gen_bt: Vec<u32>,
    /// the generated code's stack pointer (0 = no stack yet) and x87 stack (top last), status
    pub gen_sp: u32,
    pub fpu: Vec<f64>,
    pub fpu_sw: u32,
    /// the C runtime's open files by FILE (host.rs)
    pub files: BTreeMap<u32, crt::OpenFile>,
    /// files the engine provides itself (replay, land.dat, LEADTOOLS input), before the WA folder
    pub vfs: Arc<BTreeMap<String, Arc<Vec<u8>>>>,
    /// the last frame WA presented (width, height, 8 bpp pixels)
    pub frame: Option<(u32, u32, Arc<Vec<u8>>)>,
    /// the C runtime's per-thread data block, fprintf's buffer (host.rs)
    pub ptd: u32,
    pub fmt_buf: u32,
    /// the rows the LEADTOOLS decoder handed back (row, packed bits)
    pub lt_rows: Vec<(u32, Vec<u8>)>,
    /// localized strings by resource id (lang.rs), for the string cache shims
    pub texts: Arc<HashMap<u32, Vec<u8>>>,
    /// WA's clock (GetTickCount, ms)
    pub clock: u32,
    /// the keyboard as Windows keeps it (by virtual key: bit 7 down, bit 0 toggled; empty =
    /// nothing pressed) and the cursor (screen pixels)
    pub keys: Vec<u8>,
    pub cursor: (i32, i32),
}

impl Wa {
    /// wa_malloc 0x5C0AE3 (and the C runtime's): fresh zeroed memory from the engine's heap
    pub fn malloc(&mut self, size: u32) -> Result<u32, Gap> {
        let a = self.heap;
        if a == 0 {
            return Err(Gap::Fn(0x005C_0AE3));
        }
        self.heap = a.wrapping_add((size + 0x1F) & !0xF);
        self.m.map_words(a, &vec![0; (size as usize + 3) / 4]);
        Ok(a)
    }

    /// The first access outside mapped memory since the last check, as a Gap
    pub fn take_fault(&mut self) -> Result<(), Gap> {
        match self.m.fault.take() {
            Some(a) => Err(Gap::Mem(a)),
            None => Ok(()),
        }
    }
}
