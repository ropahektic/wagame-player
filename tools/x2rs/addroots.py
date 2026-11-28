# Add WA functions to spec.json's extra roots: addroots.py [--vt] 0xADDR...
# --vt: also every slot of each vtable (in .rdata) that holds the address (its siblings are
# reached the same way). WA.exe from env WA_ROOT.
import json, os, sys, struct
import pefile

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = os.path.join(HERE, 'spec.json')
WA_EXE = os.path.join(os.environ.get('WA_ROOT', r'C:\GOG Games\Worms Armageddon'), 'WA.exe')

args = [a for a in sys.argv[1:] if not a.startswith('--')]
vt = '--vt' in sys.argv
s = json.load(open(SPEC))
ex = s.setdefault('extra', [])
shims = set(k.lower() for k in s.get('shims', {}))
add = [int(a, 16) for a in args]
if vt:
    pe = pefile.PE(WA_EXE, fast_load=True)
    img = pe.get_memory_mapped_image()
    r = lambda a: struct.unpack('<I', img[a - 0x400000:a - 0x400000 + 4])[0]
    code = lambda v: 0x401000 <= v < 0x620000
    lo, hi = 0x660000, 0x6B0000
    for a in list(add):
        pat = struct.pack('<I', a)
        i = img.find(pat, lo - 0x400000, hi - 0x400000)
        while i >= 0:
            p = i + 0x400000
            if p % 4 == 0:
                st = p
                while code(r(st - 4)) and p - st < 0x200:
                    st -= 4
                e = st
                while code(r(e)) and e - st < 0x200:
                    add.append(r(e))
                    e += 4
            i = img.find(pat, i + 4, hi - 0x400000)
n = 0
for a in add:
    h = f'0x{a:x}'
    if h not in ex and h not in shims:
        ex.append(h)
        n += 1
json.dump(s, open(SPEC, 'w'), indent=1)
print(f'added {n}')
