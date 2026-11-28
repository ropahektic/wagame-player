// The engine thread: the wasm engine (core/src/viewer.rs), the WA folder's files on demand,
// the real-time loop, the pictures drawn straight into the page's canvas.

let ex = null;
let source = null; // { dir: FileSystemDirectoryHandle } or { base: url }
let playing = false;
let speed = 1;
const listings = new Map();
const readErrors = new Map(); // lower-case path -> the browser's reason

async function engine() {
  if (ex) return ex;
  const r = await fetch('wacore.wasm');
  const { instance } = await WebAssembly.instantiate(await r.arrayBuffer(), {});
  ex = instance.exports;
  return ex;
}

function msg() {
  return new TextDecoder().decode(new Uint8Array(ex.memory.buffer, ex.v_msg_ptr(), ex.v_msg_len()));
}

function add(path, bytes) {
  const name = new TextEncoder().encode(path);
  const n = name.length + 1 + bytes.length;
  const p = ex.v_buf(n);
  const u = new Uint8Array(ex.memory.buffer, p, n);
  u.set(name);
  u[name.length] = 0;
  u.set(bytes, name.length + 1);
  ex.v_add();
}

// a directory's entries by lower-case name (cached)
async function entries(dir) {
  if (listings.has(dir)) return listings.get(dir);
  const m = new Map();
  for await (const [name, h] of dir.entries()) m.set(name.toLowerCase(), h);
  listings.set(dir, m);
  return m;
}

// a file of the WA folder by relative path (any case, either slash); null when absent
async function readFile(path) {
  const parts = path.split(/[\\/]/).filter((s) => s);
  if (source.base) {
    const r = await fetch(source.base + parts.map(encodeURIComponent).join('/'));
    return r.ok ? new Uint8Array(await r.arrayBuffer()) : null;
  }
  let d = source.dir;
  for (let i = 0; i < parts.length; i++) {
    let h = (await entries(d)).get(parts[i].toLowerCase());
    if (i === parts.length - 1) {
      try {
        if (!h) h = await d.getFileHandle(parts[i]);
        if (h.kind !== 'file') return null;
        return new Uint8Array(await (await h.getFile()).arrayBuffer());
      } catch (e) {
        readErrors.set(path.toLowerCase(), `${e.name}: ${e.message}`);
        return null;
      }
    }
    if (!h) return null;
    if (h.kind !== 'directory') return null;
    d = h;
  }
  return null;
}

// the files every start reads (the rest are fetched when the engine asks for them)
const FIRST = [
  'WA.exe',
  'Data\\Gfx\\Gfx.dir',
  'Data\\Gfx\\Gfx0.dir',
  'Data\\Gfx\\Water.dir',
  'Data\\Gfx\\FontExt\\sml2.fex',
  'Data\\Gfx\\FontExt\\std2.fex',
  'Data\\Gfx\\FontExt\\med2.fex',
  'Data\\filter.ftr',
  'Data\\User\\Languages\\3.8.1\\English.txt',
];

function status(text) {
  postMessage({ type: 'status', text });
}

async function load(replay, w, h, live) {
  playing = false;
  await engine();
  ex.v_live(live ? 1 : 0);
  const tried = new Set();
  for (const p of FIRST) {
    status('reading ' + p);
    tried.add(p.toLowerCase());
    const b = await readFile(p);
    if (b) add(p, b);
  }
  add('<replay>', replay);
  for (let round = 0; round < 12; round++) {
    status('starting');
    await new Promise((r) => setTimeout(r, 0));
    const rc = ex.v_load(w, h);
    if (rc === 0) {
      // frame 0, then its picture
      if (ex.v_tick(1, 1) === 2) {
        postMessage({ type: 'error', text: msg() });
        return;
      }
      show();
      postMessage({ type: 'loaded', frames: ex.v_frames() });
      return;
    }
    if (rc === 2) {
      postMessage({ type: 'error', text: msg() });
      return;
    }
    let found = false;
    for (const p of msg().split('\n').filter((s) => s)) {
      if (tried.has(p)) continue;
      tried.add(p);
      status('reading ' + p);
      const b = await readFile(p);
      if (b) {
        add(p, b);
        found = true;
      }
    }
    if (!found) {
      const why = msg().split('\n').filter((s) => s).map((p) => p + (readErrors.has(p) ? ` (${readErrors.get(p)})` : ''));
      postMessage({ type: 'error', text: 'not in the WA folder:\n' + why.join('\n') });
      return;
    }
  }
  postMessage({ type: 'error', text: 'could not start' });
}

let canvas = null, ctx = null;

function show() {
  const p = ex.v_picture();
  if (!p) return false;
  const w = ex.v_width(), h = ex.v_height();
  if (canvas.width !== w || canvas.height !== h) {
    canvas.width = w;
    canvas.height = h;
  }
  ctx.putImageData(new ImageData(new Uint8ClampedArray(ex.memory.buffer, p, w * h * 4), w, h), 0, 0);
  postMessage({ type: 'frame', frame: ex.v_frame(), total: ex.v_frames() });
  return true;
}

// real time: the 20 ms ticks due (times the speed), at most 5 s behind; the last one drawn
let perf = { since: 0, pics: 0, ticks: 0, wa: 0, canvas: 0 };

async function play() {
  perf = { since: performance.now(), pics: 0, ticks: 0, wa: 0, canvas: 0 };
  let last = performance.now();
  let owed = 0;
  while (playing) {
    const now = performance.now();
    owed = Math.min(owed + ((now - last) / 20) * speed, 250);
    last = now;
    const n = Math.min(Math.floor(owed), 250);
    if (n === 0) {
      await new Promise((r) => setTimeout(r, Math.max(1, ((1 - owed) * 20) / speed)));
      continue;
    }
    owed -= n;
    const t0 = performance.now();
    const rc = ex.v_tick(n, 1);
    const t1 = performance.now();
    if (rc !== 0) {
      playing = false;
      if (rc === 1) status('end');
      else postMessage({ type: 'error', text: msg() });
    }
    show();
    const t2 = performance.now();
    // timing, once a second (shown with ?dev)
    perf.pics++;
    perf.ticks += n;
    perf.wa += t1 - t0;
    perf.canvas += t2 - t1;
    if (t2 - perf.since >= 1000) {
      const s = (t2 - perf.since) / 1000;
      postMessage({ type: 'perf', text: `${(perf.pics / s).toFixed(0)} fps, ${(perf.ticks / s).toFixed(0)} frames/s | WA ${(perf.wa / perf.pics).toFixed(1)} ms | canvas ${(perf.canvas / perf.pics).toFixed(1)} ms` });
      perf = { since: t2, pics: 0, ticks: 0, wa: 0, canvas: 0 };
    }
    await new Promise((r) => setTimeout(r, 0));
  }
  postMessage({ type: 'paused' });
}

onmessage = async (e) => {
  const m = e.data;
  try {
    if (m.type === 'canvas') {
      canvas = m.canvas;
      ctx = canvas.getContext('2d', { alpha: false });
    } else if (m.type === 'source') {
      source = m.source;
      listings.clear();
    } else if (m.type === 'load') {
      await load(m.replay, m.w, m.h, m.live);
    } else if (m.type === 'play') {
      if (!playing && ex) {
        playing = true;
        play();
      }
    } else if (m.type === 'key') {
      if (ex && ex.v_key(m.vk, m.down ? 1 : 0) === 2) postMessage({ type: 'error', text: msg() });
    } else if (m.type === 'mouse') {
      if (ex && ex.v_mouse(m.dx, m.dy) === 2) postMessage({ type: 'error', text: msg() });
    } else if (m.type === 'pause') {
      playing = false;
    } else if (m.type === 'speed') {
      speed = m.speed;
    } else if (m.type === 'step') {
      if (ex && !playing) {
        if (ex.v_tick(m.n, 1) === 2) postMessage({ type: 'error', text: msg() });
        show();
      }
    }
  } catch (err) {
    postMessage({ type: 'error', text: String(err && err.stack || err) });
  }
};
