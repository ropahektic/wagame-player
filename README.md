# WA Play

- **Watch** any `.WAgame` replay with WA's graphics: generated, image and drawn maps.
- **Play** a hot-seat game with a replay's map, teams and scheme, using WA's controls.

Nothing of WA is included. The page reads your own WA 3.8.1 install, from a folder you pick in
Chrome or Edge, and the files never leave your computer.

## Run

Needs Rust (with the `wasm32-unknown-unknown` target) and Python 3.

```sh
sh build.sh             # core -> web/wacore.wasm
python web/serve.py     # http://localhost:8000
```

Open the page, click **WA folder**, pick your Worms Armageddon folder, then a replay from the
list. In **Play** mode, click the game to capture the mouse; Esc releases it.

