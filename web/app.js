// The page: the WA folder (File System Access, kept in IndexedDB), the replay list, the
// controls, and in a live game the keyboard and mouse. The engine runs in worker.js.

const W = 1920, H = 1080;
const $ = (id) => document.getElementById(id);
const cv = $('cv');
const worker = new Worker('worker.js');
const off = cv.transferControlToOffscreen();
worker.postMessage({ type: 'canvas', canvas: off }, [off]);
// ?dev: the WA folder and replays from serve.py --dev instead of a picked folder
const dev = new URLSearchParams(location.search).has('dev');
let dir = null, playing = false, loaded = false;

const live = () => $('mode').value === 'live';
function setStatus(t, bad) { const s = $('status'); s.textContent = t; s.className = bad ? 'err' : ''; }
function controls(on) { for (const id of ['play', 'step', 'step50']) $(id).disabled = !on; }
function setPlaying(on) { playing = on; $('play').textContent = on ? 'Pause' : 'Play'; }

worker.onmessage = (e) => {
  const m = e.data;
  if (m.type === 'status') setStatus(m.text);
  else if (m.type === 'error') { setStatus(m.text, true); setPlaying(false); }
  else if (m.type === 'loaded') {
    loaded = true; controls(true); setStatus('');
    if (live()) { setPlaying(true); worker.postMessage({ type: 'play' }); }
  }
  else if (m.type === 'perf') { if (dev) $('perf').textContent = m.text; }
  else if (m.type === 'paused') setPlaying(false);
  else if (m.type === 'frame') {
    $('drop').hidden = true;
    const t = (f) => `${Math.floor(f / 3000)}:${String(Math.floor(f / 50) % 60).padStart(2, '0')}`;
    $('pos').textContent = live() ? t(m.frame) : `${t(m.frame)} / ${t(m.total)}`;
  }
};

// the folder handle between visits
function db() {
  return new Promise((ok, bad) => {
    const r = indexedDB.open('wa-viewer', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('kv');
    r.onsuccess = () => ok(r.result);
    r.onerror = () => bad(r.error);
  });
}
async function kv(key, val) {
  const d = await db();
  return new Promise((ok, bad) => {
    const s = d.transaction('kv', val === undefined ? 'readonly' : 'readwrite').objectStore('kv');
    const r = val === undefined ? s.get(key) : s.put(val, key);
    r.onsuccess = () => ok(r.result);
    r.onerror = () => bad(r.error);
  });
}

async function child(d, name) {
  for await (const [n, h] of d.entries()) if (n.toLowerCase() === name.toLowerCase()) return h;
  return null;
}

async function useFolder(h) {
  dir = h;
  worker.postMessage({ type: 'source', source: { dir: h } });
  $('again').hidden = true;
  await listReplays();
}

// User\Games, newest first
async function listReplays() {
  const list = $('list');
  list.innerHTML = '';
  let names = [];
  let games = null;
  if (dev) {
    names = await (await fetch('/wa-list')).json();
  } else {
    const user = await child(dir, 'User');
    games = user && await child(user, 'Games');
    if (games) for await (const [n, h] of games.entries()) if (h.kind === 'file' && /\.wagame$/i.test(n)) names.push(n);
  }
  names.sort().reverse();
  if (!names.length) list.innerHTML = '<div class="hint">No replays in User\\Games.</div>';
  for (const n of names) {
    const el = document.createElement('div');
    el.className = 'item';
    el.textContent = n.replace(/\.wagame$/i, '');
    el.title = n;
    el.onclick = async () => {
      for (const x of list.children) x.classList.remove('on');
      el.classList.add('on');
      const bytes = dev
        ? new Uint8Array(await (await fetch('/replay/' + encodeURIComponent(n))).arrayBuffer())
        : new Uint8Array(await (await (await child(games, n)).getFile()).arrayBuffer());
      load(bytes, n);
    };
    list.appendChild(el);
  }
}

function load(bytes, name) {
  if (!dir && !dev) { setStatus('Pick your WA folder first.', true); return; }
  loaded = false; controls(false); setPlaying(false);
  setStatus('loading ' + name);
  worker.postMessage({ type: 'load', replay: bytes, w: W, h: H, live: live() }, [bytes.buffer]);
}

// a live game's keyboard: KeyboardEvent.code -> Windows virtual-key code(s)
const VK = {
  Backspace: 0x08, Tab: 0x09, Enter: 0x0D, NumpadEnter: 0x0D, Pause: 0x13, CapsLock: 0x14, Escape: 0x1B, Space: 0x20,
  PageUp: 0x21, PageDown: 0x22, End: 0x23, Home: 0x24, ArrowLeft: 0x25, ArrowUp: 0x26, ArrowRight: 0x27, ArrowDown: 0x28,
  Insert: 0x2D, Delete: 0x2E, ScrollLock: 0x91, Semicolon: 0xBA, Equal: 0xBB, Comma: 0xBC, Minus: 0xBD, Period: 0xBE,
  Slash: 0xBF, Backquote: 0xC0, BracketLeft: 0xDB, Backslash: 0xDC, BracketRight: 0xDD, Quote: 0xDE,
  NumpadMultiply: 0x6A, NumpadAdd: 0x6B, NumpadSubtract: 0x6D, NumpadDecimal: 0x6E, NumpadDivide: 0x6F,
  ShiftLeft: [0x10, 0xA0], ShiftRight: [0x10, 0xA1], ControlLeft: [0x11, 0xA2], ControlRight: [0x11, 0xA3],
  AltLeft: [0x12, 0xA4], AltRight: [0x12, 0xA5],
};
for (let i = 0; i < 26; i++) VK['Key' + String.fromCharCode(65 + i)] = 0x41 + i;
for (let i = 0; i < 10; i++) { VK['Digit' + i] = 0x30 + i; VK['Numpad' + i] = 0x60 + i; }
for (let i = 1; i <= 12; i++) VK['F' + i] = 0x6F + i;

const held = new Set();
function key(e, down) {
  if (!live() || !loaded) return;
  const v = VK[e.code];
  if (v === undefined) return;
  e.preventDefault();
  if (down && held.has(e.code)) return;
  if (down) held.add(e.code); else held.delete(e.code);
  for (const vk of [].concat(v)) worker.postMessage({ type: 'key', vk, down });
}
document.addEventListener('keydown', (e) => key(e, true));
document.addEventListener('keyup', (e) => key(e, false));
window.addEventListener('blur', () => {
  for (const c of held) for (const vk of [].concat(VK[c])) worker.postMessage({ type: 'key', vk, down: false });
  held.clear();
});

// the mouse: captured by a click (WA draws its own cursor); buttons as VK 1 / 4 / 2, movement
// as deltas (WA recentres the cursor and reads how far it moved)
const BUTTON_VK = [0x01, 0x04, 0x02];
cv.addEventListener('mousedown', (e) => {
  if (!live() || !loaded) return;
  if (document.pointerLockElement !== cv) { cv.requestPointerLock(); return; }
  worker.postMessage({ type: 'key', vk: BUTTON_VK[e.button] || 0x01, down: true });
});
cv.addEventListener('mouseup', (e) => {
  if (!live() || !loaded || document.pointerLockElement !== cv) return;
  worker.postMessage({ type: 'key', vk: BUTTON_VK[e.button] || 0x01, down: false });
});
cv.addEventListener('contextmenu', (e) => { if (live()) e.preventDefault(); });
cv.addEventListener('mousemove', (e) => {
  if (!live() || !loaded) return;
  if (e.movementX || e.movementY) worker.postMessage({ type: 'mouse', dx: e.movementX, dy: e.movementY });
});

$('pick').onclick = async () => {
  if (!window.showDirectoryPicker) { setStatus('Needs Chrome or Edge.', true); return; }
  const h = await window.showDirectoryPicker({ id: 'wa', mode: 'read' });
  await kv('dir', h);
  await useFolder(h);
};
$('again').onclick = async () => {
  const h = await kv('dir');
  if (h && (await h.requestPermission({ mode: 'read' })) === 'granted') await useFolder(h);
};
$('open').onclick = () => $('file').click();
$('file').onchange = async () => { const f = $('file').files[0]; if (f) load(new Uint8Array(await f.arrayBuffer()), f.name); };
document.addEventListener('dragover', (e) => e.preventDefault());
document.addEventListener('drop', async (e) => {
  e.preventDefault();
  const f = e.dataTransfer.files[0];
  if (f) load(new Uint8Array(await f.arrayBuffer()), f.name);
});
$('play').onclick = () => {
  if (!loaded) return;
  setPlaying(!playing);
  worker.postMessage({ type: playing ? 'play' : 'pause' });
};
$('step').onclick = () => worker.postMessage({ type: 'step', n: 1 });
$('step50').onclick = () => worker.postMessage({ type: 'step', n: 50 });
$('speed').onchange = () => worker.postMessage({ type: 'speed', speed: +$('speed').value });

(async () => {
  if (dev) {
    worker.postMessage({ type: 'source', source: { base: '/wa/' } });
    $('pick').hidden = true;
    await listReplays();
    return;
  }
  try {
    const h = await kv('dir');
    if (h) {
      if ((await h.queryPermission({ mode: 'read' })) === 'granted') await useFolder(h);
      else $('again').hidden = false;
    }
  } catch (_) {}
})();
