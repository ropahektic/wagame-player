# x2rs: WA.exe -> Rust

Transliterates WA 3.8.1's functions, instruction by instruction, into `core/src/wa/wagen.rs` and
`core/src/wa/wagen/`. Needs Python 3 with `capstone` and `pefile`, and the WA install (env
`WA_ROOT`, default `C:\GOG Games\Worms Armageddon`).

| File | |
|---|---|
| `x2rs.py` | the generator |
| `spec.json` | what to generate (below) |
| `gen.sh` | regenerate; untranslatable functions listed in `gen_err.txt` |
| `addroots.py` | `--vt 0xADDR...`: add missing functions (and their vtable siblings) |
| `gaploop.sh` | regenerate + build + run the golden check + add the missing function, repeated |

`spec.json`:
- **roots**: entry points, with a note each.
- **extra**: functions only reached indirectly (vtables, function pointers).
- **shims**: WA address -> hand-written Rust (C runtime, Windows, I/O).
- **modules**: DLLs translated too (paths relative to `WA_ROOT`).
- **native**: block -> Rust overrides.
- **header**: the top of `wagen.rs`.

## Model

- Registers are a `Regs` struct, and the stack lives in WA's memory (`mem.rs`).
- Every block of a function is an arm of `match pc` in a loop.
- `call` pushes the return address and calls the generated callee or a shim. An indirect call
  goes through `gen_dispatch`: a binary search over `GEN_TABLE`, then `host_call` for imports.
- The x87 FPU is a `Vec<f64>` stack.

**Flags.** Flags are the operands of the last flag-setting instruction, plus a *kind*: `cmp`,
`test`, `addc`, `sbb`, `shift` (with the carry out), `inc`/`dec`, `zs` (zero/sign only after
mixed paths), and others. Each kind answers only the conditions it knows exactly. Anything else
raises `Unsupported`, so the function isn't generated and shows up in `gen_err.txt`; it is
never guessed.

**Output.** One module per 16 KiB address range. A file is rewritten only when it changes, so
cargo rebuilds just those.
