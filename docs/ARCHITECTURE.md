# Architecture

WA Play runs Worms Armageddon 3.8.1 in the browser by running **WA's own code**. Every game
function is WA.exe's machine code transliterated to Rust by a generator. The Rust code is
compiled to WebAssembly and fed the user's own WA install. Nothing of WA ships with the page:
the user picks their WA folder, and the page reads WA.exe, Gfx.dir and the rest from it.

## The pieces

```
web/                     the page
  index.html, app.js     UI: folder, replay list, Watch / Play, keyboard and mouse
  worker.js              engine thread: files on demand, the real-time loop, the canvas
  serve.py               local server (http is needed for the worker and the wasm)
core/                    the engine (Rust -> wacore.wasm)
  src/viewer.rs          the page's API (v_load, v_tick, v_key, v_mouse, v_picture, ...)
  src/files.rs           the WA folder's files (handed in by the page; natively from disk)
  src/wagame.rs          the .WAgame file format
  src/wa/                WA itself
    wagen.rs, wagen/     GENERATED: WA functions as Rust (do not edit; tools/x2rs)
    call.rs              calling generated code from Rust (Regs, gen_call)
    mem.rs               WA's 32-bit address space (blocks at WA's own addresses)
    host.rs              Windows as WA sees it (imports: clock, keyboard, mouse, cursor),
                         the renderer backend, the LEADTOOLS kernel and row callback
    crt.rs               the C runtime: memory, strings, files, math, 64-bit division
    load.rs              WA.exe's static image + the .WAgame -> GameInfo (WA's loader)
    lang.rs              WA's localized texts and its string cache
    maps.rs              the map -> data\land.dat (generated, image, drawn)
    landgen.rs, fixed.rs WA's landscape generator (hand port) and its fixed-point math
    mapimg.rs, assets.rs image maps (PNG + waLV); .dir archives and .img images
    start.rs             the game start with a screen, the main loop (tick, render)
    input.rs             a live game's keys and mouse as window messages
  tests/                 lockstep.rs (golden check), replays.rs (real replays, live input)
tools/x2rs/              the generator: x2rs.py + spec.json (which functions, which shims)
```

## How a game runs

1. **Load** (`viewer::v_load`). `load.rs` maps WA.exe's sections and replays WA's
   ReplayLoader. That builds GameInfo (0x87D438), the struct WA's game reads everything from.
2. **Map** (`maps.rs`): three cases.
   - Type 2, generated: `landgen.rs` runs WA's generator.
   - Type 3, image: `mapimg.rs` decodes the PNG.
   - Type 1, drawn: the LEADTOOLS filter `lflmb10N.dll` (transliterated like WA.exe, its file
     embedded) decodes the mask.

   Each case ends as the `data\land.dat` file WA's world constructor loads.
3. **Start** (`start.rs`). The same objects WA's frontend creates before a game: the
   RenderContext with a fake backend, DisplayGfx, the keyboard, the cursor, the network
   wrapper, the session. Then WA's own GameRuntime constructor, InitReplay, GameWorld
   constructor and InitGameState, all generated.
4. **Tick** (`Wa::tick`, 20 ms of WA's clock). This is GameSession::AdvanceFrame:
   - WA plays the game frames that are due;
   - in Watch mode it reads the replay's inputs itself, from the file InitReplay opened;
   - then RenderFrame draws into WA's 8-bit framebuffer, and the backend hands it to the page.
5. **Live play** (`viewer::v_live`, `Loader::live`). GameInfo +0xDB08 = 0, so WA reads no file, and every
   team is owned by this machine (hot seat). Keys and
   mouse arrive (`input.rs`) as window messages to WA's window procedure 0x572660 (WM_KEYDOWN/UP,
   WM_MOUSEMOVE, buttons), as Windows would deliver them between frames.

## The generator (tools/x2rs)

`x2rs.py` disassembles WA functions with capstone and writes one Rust function per WA function.
- Registers are a `Regs` struct, and the stack lives in WA's memory.
- A jump is a `pc` match inside a loop.
- Flags are kept lazily as the operands of the last flag-setting instruction, plus a "kind" that
  says how to evaluate each condition. Any condition the kind can't answer exactly is refused at
  generation time, never guessed.
- A call goes to the generated callee, to a hand-written shim (spec.json "shims": C runtime,
  host), or through the dispatcher by address (`gen_dispatch`, for virtual calls).
- An address with no generated function is a `Gap::Fn(addr)` at run time. Fix it by adding
  the function as a root (`tools/x2rs/addroots.py --vt 0x...`) and regenerating.

The output is split into modules by address (`wagen/aNNN.rs`), and only changed files are
rewritten, so a rebuild after adding a function is quick.

`spec.json` lists:
- **roots**: entry points and the functions only reached through vtables.
- **shims**: WA address -> Rust function.
- **modules**: DLLs translated too.
- **native**: per-block overrides.

## Exactness

The lockstep state is everything WA serializes for network sync: the world, the entity tree,
the collision lists and the landscape. It must equal WA's at every frame. `core/tests/lockstep.rs`
runs WA's loop on replays recorded from real WA (`.wagold`: WA's memory after each frame's
message 2, made by the WFbot recorder) and compares after every frame.

Rendering, sound, the camera and the HUD are outside the lockstep. They run WA's own code too,
but they are checked by eye.

## Not there yet

- No frontend: a game is set up from a replay's map, teams and scheme.
- No sound.
- No CPU teams: WA's AI runs as a coroutine (setjmp/longjmp stack switching, 0x5646D0).
- No online play.
- Custom WormKit themes (wkTerrainSync) are not supported.
