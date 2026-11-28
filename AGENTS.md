# Working on WA Play (for coding agents and people)

Read `docs/ARCHITECTURE.md` first, and `CONTRIBUTING.md` for the verification every change
needs (the core / shell zones, the corpus run, rules for AI-assisted work). The rules below are
what keep the port exact.

## Rules

- **Byte-exact, no heuristics.** The game is WA's own code. Never approximate a WA function,
  never fill missing state with a guess. A missing piece is a `Gap`, and gaps are fixed by
  translating WA's code, not by working around them.
- **Never edit `core/src/wa/wagen.rs` or `core/src/wa/wagen/`.** They are generated. Change
  `tools/x2rs/spec.json` (roots, shims) or the generator, then run `sh tools/x2rs/gen.sh`.
- **Shims only at the edge.** Hand-written Rust replaces a WA function only where WA talks to
  the outside world: the C runtime (`crt.rs`), Windows and the renderer backend (`host.rs`).
  Game logic always runs generated. Two pre-game parts are still hand ports of WA's code,
  checked against WA: the replay loader (`load.rs`) and the map generator (`landgen.rs`).
  Replacing them with generated code is welcome; growing them is not.
- **The generator refuses rather than guesses.** If an instruction or flag condition is
  unsupported it reports `not generated 0x...: Unsupported: ...` in `tools/x2rs/gen_err.txt`.
  Extend `x2rs.py` exactly (x86 semantics), never with an approximation.
- **Verify with the lockstep check** after any change to the generator, the host layer, the
  loader or the start-up: `core/tests/lockstep.rs` must stay exact on the golden replays.

## Commands

```sh
sh build.sh                                    # core -> web/wacore.wasm (about 4 min)
python web/serve.py                            # http://localhost:8000
python web/serve.py --dev                      # + /?dev: WA folder served, no folder picker

sh tools/x2rs/gen.sh                           # regenerate wagen from spec.json
python tools/x2rs/addroots.py --vt 0x4fe2f0    # a missing WA function (+ its vtable slots)
ONLYS="11.13" sh tools/x2rs/gaploop.sh 6       # close gaps on golden replays automatically

cd core
CARGO_TARGET_DIR=target_hf cargo test --profile fast --test lockstep -- --nocapture
#   env GOLD_DIR (the .WAgame + .wagold pairs), ONLY=<name part> (default: the first replay;
#   ONLY=20 = all), MAXSECS per replay, LIMIT last frame
CARGO_TARGET_DIR=target_hf cargo test --profile fast --test replays -- --nocapture
#   env WA_ROOT (the WA install), N newest replays, FRAMES each
```

Use the `fast` profile and the `target_hf` target directory for native runs. The generated
code is about 500k lines, so `release` (LTO) takes very long to build. The `web` profile is
for the wasm only.

## A Gap at run time

`Fn(addr) via [return addresses]` means WA called a function that isn't generated yet.
- Inside WA.exe's code (0x401000..0x620000): `addroots.py --vt 0xaddr`, then `gen.sh`.
- In the import range (0x7E00_0000 + 4k): a Windows import `host.rs` doesn't answer yet. The
  message names it. Add it to `host_call`.

`Mem(addr)` means an access outside all mapped memory: usually missing setup that WA's
frontend or Windows would have done.

## Where things are decided

| Question | Look at |
|---|---|
| What WA function does X | Ghidra on WA.exe 3.8.1 |
| How a .WAgame becomes GameInfo | `core/src/wa/load.rs` |
| How the game is started | `core/src/wa/start.rs` (`start_game`) |
| How input reaches WA | `viewer.rs` `v_key`/`v_mouse` -> `core/src/wa/input.rs` |
| Windows API behaviour | `core/src/wa/host.rs` `host_call` |
| C runtime behaviour | `core/src/wa/crt.rs` |
| Generator semantics | `tools/x2rs/x2rs.py` (`Fn.cond_` for flag conditions, `Fn.step` for instructions, `merge_kinds`) |
