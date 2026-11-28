# x2rs: transliterate a set of WA functions (and the direct callees they reach) into Rust.
# Model: the CPU registers as a Regs struct, the stack in memory, flags as the last compare's
# operands; `call` pushes a return address and calls the generated function (or a hand-written
# shim from the shim map); an indirect call goes through the generated dispatcher by address.
# usage: x2rs.py spec.json OUT_DIR > wagen.rs   (see gen.sh; WA.exe from env WA_ROOT)
#   spec: {"roots": {"0xADDR": "doc", ...}, "shims": {"0xADDR": "rust_fn_name", ...},
#          "stop": ["0xADDR", ...]}   (stop: never generated; a call is a Gap)
import os, re, sys, json
import capstone, pefile

WA_ROOT = os.environ.get('WA_ROOT', r'C:\GOG Games\Worms Armageddon')
pe = pefile.PE(os.path.join(WA_ROOT, 'WA.exe'), fast_load=True)
img = pe.get_memory_mapped_image()
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

class Unsupported(Exception):
    pass

def num(s):
    s = s.strip()
    if s.startswith('-'):
        return -num(s[1:])
    return int(s, 16) if s.startswith('0x') else int(s)

# the modules whose code is transliterated: (base, code start, code end, mapped image); WA.exe
# first, the spec's "modules" (DLLs at their preferred bases) added by add_module
MODULES = [(0x400000, 0x401000, 0x61A000, img)]

def add_module(path):
    p2 = pefile.PE(path, fast_load=True)
    b = p2.OPTIONAL_HEADER.ImageBase
    t = [x for x in p2.sections if x.Name.startswith(b'.text')][0]
    MODULES.append((b, b + t.VirtualAddress, b + t.VirtualAddress + t.Misc_VirtualSize, p2.get_memory_mapped_image()))

def is_code(a):
    return any(lo <= a < hi for _, lo, hi, _ in MODULES)

def rbytes(a, n):
    for b, _, _, im in MODULES:
        if b <= a < b + len(im):
            return im[a - b:a - b + n]
    return b''

def r32(a):
    return int.from_bytes(rbytes(a, 4), 'little')

def switch_targets(trail, ins):
    # jmp dword ptr [r*4 + T]: the bound from the last `cmp x, N` (ja past it); a byte index
    # table first (movzx r, byte ptr [x + T2]) sets the count to its largest entry + 1
    m = re.fullmatch(r'dword ptr \[(e[a-z]{2})\*4 \+ (0x[0-9a-f]+)\]', ins.op_str)
    if not m:
        return []
    table = int(m.group(2), 16)
    bound = None
    btable = None
    for p in reversed(trail[-8:]):
        if p.mnemonic == 'movzx':
            mm = re.fullmatch(r'e[a-z]{2}, byte ptr \[e[a-z]{2} \+ (0x[0-9a-f]+)\]', p.op_str)
            if mm:
                btable = int(mm.group(1), 16)
        if p.mnemonic == 'cmp':
            mm = re.fullmatch(r'e[a-z]{2}, (0x[0-9a-f]+|\d+)', p.op_str)
            if mm:
                bound = num(mm.group(1))
                break
    if bound is None:
        # no compare (an index the compiler knew the range of): the table's entries while they
        # are code addresses near the jump; an index past them runs nothing generated (a Gap)
        out = []
        k = 0
        while k < 256:
            t = r32(table + 4 * k)
            if not (ins.address - 0x10000 <= t < ins.address + 0x10000):
                break
            out.append(t)
            k += 1
        if not out:
            raise Unsupported(f'switch bound at {ins.address:#x}')
        return out
    if btable is not None:
        n = max(rbytes(btable + k, 1)[0] for k in range(bound + 1)) + 1
    else:
        n = bound + 1
    return [r32(table + 4 * k) for k in range(n)]

def func(start):
    seen = {}
    todo = [start]
    while todo:
        a = todo.pop()
        trail = []
        while a not in seen and is_code(a):
            try:
                ins = next(md.disasm(rbytes(a, 16), a))
            except StopIteration:
                break
            seen[a] = ins
            trail.append(ins)
            m = ins.mnemonic
            op = ins.op_str
            if m in ('ret', 'retn', 'int3', 'repz ret', 'rep ret'):
                break
            if m == 'jmp':
                if op.startswith('0x'):
                    a = int(op, 16)
                    continue
                todo.extend(switch_targets(trail, ins))
                break
            if (m.startswith('j') or m == 'loop') and op.startswith('0x'):
                todo.append(int(op, 16))
            a += ins.size
    return [seen[k] for k in sorted(seen)]

REGS = ['eax', 'ebx', 'ecx', 'edx', 'esi', 'edi', 'ebp', 'esp']
LOW8 = {'al': 'eax', 'bl': 'ebx', 'cl': 'ecx', 'dl': 'edx'}
HIGH8 = {'ah': 'eax', 'bh': 'ebx', 'ch': 'ecx', 'dh': 'edx'}
LOW16 = {'ax': 'eax', 'bx': 'ebx', 'cx': 'ecx', 'dx': 'edx', 'si': 'esi', 'di': 'edi', 'bp': 'ebp'}

def num(s):
    s = s.strip()
    if s.startswith('-'):
        return -num(s[1:])
    return int(s, 16) if s.startswith('0x') else int(s)

def hx(v):
    v &= 0xFFFFFFFF
    return f'0x{v:X}' if v > 9 else str(v)

def merge_kinds(kinds):
    # one flags kind for a block entered with several: a test leaves fl_b 0, so a compare's
    # conditions of the same width are exact for it too (and an add's for a test)
    if len(kinds) == 1:
        return next(iter(kinds))
    if None in kinds:
        return None
    # a shift's or inc / dec's result mixed with others: zero and sign only (fl_a - fl_b is
    # the result for every one of these; the carry and overflow differ)
    fam = lambda k: next((p for p in ('shift', 'shcl', 'inc', 'dec', 'test', 'cmp', 'zs') if k.startswith(p)), None)
    if any(fam(k) in ('shift', 'shcl', 'inc', 'dec', 'zs') for k in kinds) and all(fam(k) for k in kinds):
        widths = {k[len(fam(k)):] for k in kinds}
        if len(widths) == 1:
            return 'zs' + widths.pop()
        return None
    for w in ('', '8', '16'):
        if kinds <= {'cmp' + w, 'test' + w}:
            return 'cmp' + w
    if kinds <= {'cmp', 'cmp8', 'cmp16', 'test', 'test8', 'test16'}:
        # mixed widths: each kind keeps its operands masked to its width, so equality is exact
        return 'eq'
    if kinds <= {'addc', 'test'}:
        return 'addc'
    if kinds <= {'add', 'addc', 'test'}:
        return 'add'
    return None

class Fn:
    def __init__(self, addr, shims, stop, in_kinds=None, collect=False, ins=None):
        self.addr = addr
        self.ins = ins if ins is not None else func(addr)
        self.shims = shims
        self.stop = stop
        self.out = []
        self.flags = None
        self.callees = set()
        # the shimmed addresses called (their wrappers)
        self.shimmed = set()
        # the flags kind each jump target is entered with by its jumps (previous pass)
        self.in_kinds = in_kinds or {}
        # the kinds this pass's jumps carry, by target
        self.rec = {}
        # a collection pass: an instruction that cannot be transliterated leaves the flags
        # unknown instead of failing the function
        self.collect = collect

    def jumped(self, t):
        self.rec.setdefault(t, set()).add(self.flags)

    def emit(self, s):
        self.out.append('                ' + s)

    def addr_of(self, m):
        m = m.strip()
        mm = re.fullmatch(r'(e[a-z]{2})(?: ([+-]) (0x[0-9a-f]+|\d+))?', m)
        if mm and mm.group(1) in REGS:
            r, sgn, n = mm.groups()
            if n is None:
                return r
            return f'{r}.wrapping_add({hx(num(n))})' if sgn == '+' else f'{r}.wrapping_sub({hx(num(n))})'
        mm = re.fullmatch(r'(e[a-z]{2}) \+ (e[a-z]{2})(?:\*(\d))?(?: ([+-]) (0x[0-9a-f]+|\d+))?', m)
        if mm:
            b, i, sc, sgn, n = mm.groups()
            e = f'{b}.wrapping_add({i}.wrapping_mul({sc or 1}))'
            if n:
                e = f'{e}.wrapping_add({hx(num(n))})' if sgn == '+' else f'{e}.wrapping_sub({hx(num(n))})'
            return e
        mm = re.fullmatch(r'(e[a-z]{2})\*(\d)(?: ([+-]) (0x[0-9a-f]+|\d+))?', m)
        if mm:
            i, sc, sgn, n = mm.groups()
            e = f'{i}.wrapping_mul({sc})'
            if n:
                e = f'{e}.wrapping_add({hx(num(n))})' if sgn == '+' else f'{e}.wrapping_sub({hx(num(n))})'
            return e
        mm = re.fullmatch(r'0x([0-9a-f]+)', m)
        if mm:
            return hx(int(mm.group(1), 16))
        raise Unsupported('addr ' + m)

    def width(self, d):
        d = d.strip()
        if d in REGS:
            return 32
        if d in LOW8 or d in HIGH8:
            return 8
        if d in LOW16:
            return 16
        if d.startswith('dword'):
            return 32
        if d.startswith('word'):
            return 16
        if d.startswith('byte'):
            return 8
        return 32

    def src(self, s):
        s = s.strip()
        if 'fs:[' in s:
            return '0'
        if s in REGS:
            return s
        if s in LOW8:
            return f'({LOW8[s]} & 0xFF)'
        if s in HIGH8:
            return f'(({HIGH8[s]} >> 8) & 0xFF)'
        if s in LOW16:
            return f'({LOW16[s]} & 0xFFFF)'
        if re.fullmatch(r'-?(0x[0-9a-f]+|\d+)', s):
            return hx(num(s))
        mm = re.fullmatch(r'(dword|word|byte) ptr \[(.*)\]', s)
        if mm:
            k, a = mm.groups()
            f = {'dword': 'r32', 'word': 'r16', 'byte': 'r8'}[k]
            e = f'self.m.{f}({self.addr_of(a)})'
            return e if k == 'dword' else f'({e} as u32)'
        raise Unsupported('src ' + s)

    def write(self, d, val):
        d = d.strip()
        if 'fs:[' in d:
            return
        if d in REGS:
            # (mov edi, edi: the hot-patch no-op)
            if val.strip() != d:
                self.emit(f'{d} = {val};')
            return
        if d in LOW8:
            r = LOW8[d]
            self.emit(f'{r} = ({r} & !0xFF) | (({val}) & 0xFF);')
            return
        if d in HIGH8:
            r = HIGH8[d]
            self.emit(f'{r} = ({r} & !0xFF00) | ((({val}) & 0xFF) << 8);')
            return
        if d in LOW16:
            r = LOW16[d]
            self.emit(f'{r} = ({r} & !0xFFFF) | (({val}) & 0xFFFF);')
            return
        mm = re.fullmatch(r'(dword|word|byte) ptr \[(.*)\]', d)
        if mm:
            k, a = mm.groups()
            f, c = {'dword': ('w32', ''), 'word': ('w16', ' as u16'), 'byte': ('w8', ' as u8')}[k]
            if 'self.m' in val:
                self.emit(f'{{ let v = ({val}){c}; self.m.{f}({self.addr_of(a)}, v); }}')
            else:
                self.emit(f'self.m.{f}({self.addr_of(a)}, ({val}){c});')
            return
        raise Unsupported('dst ' + d)

    def mask(self, d, e):
        w = self.width(d)
        return e if w == 32 else f'(({e}) & {"0xFF" if w == 8 else "0xFFFF"})'

    def sext(self, d, e):
        w = self.width(d)
        if w == 32:
            return f'({e} as i32)'
        return f'({e} as u{w} as i{w} as i32)'


    def fmem(self, s):
        mm = re.fullmatch(r'(qword|dword|word|tbyte) ptr \[(.*)\]', s)
        if not mm:
            raise Unsupported('fpu operand ' + s)
        k, a = mm.groups()
        return k, self.addr_of(a)

    def fload(self, s, integer):
        k, a = self.fmem(s)
        if integer:
            if k == 'dword':
                return f'(self.m.r32({a}) as i32 as f64)'
            if k == 'word':
                return f'(self.m.r16({a}) as i16 as f64)'
            if k == 'qword':
                return f'({{ let a = {a}; ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }})'
            raise Unsupported('fild ' + k)
        if k == 'dword':
            return f'(f32::from_bits(self.m.r32({a})) as f64)'
        if k == 'qword':
            return f'({{ let a = {a}; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }})'
        raise Unsupported('fld ' + k)

    def fstore(self, s, val, integer):
        k, a = self.fmem(s)
        if integer:
            if k == 'dword':
                self.emit(f'{{ let v = ({val}).round_ties_even() as i64 as i32 as u32; self.m.w32({a}, v); }}')
                return
            if k == 'word':
                self.emit(f'{{ let v = ({val}).round_ties_even() as i64 as i16 as u16; self.m.w16({a}, v); }}')
                return
            if k == 'qword':
                self.emit(f'{{ let v = ({val}).round_ties_even() as i64 as u64; let a = {a}; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }}')
                return
            raise Unsupported('fist ' + k)
        if k == 'dword':
            self.emit(f'{{ let v = (({val}) as f32).to_bits(); self.m.w32({a}, v); }}')
            return
        if k == 'qword':
            self.emit(f'{{ let v = ({val}).to_bits(); let a = {a}; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }}')
            return
        raise Unsupported('fst ' + k)

    def sti(self, s):
        if s in ('st(0)', 'st'):
            return 0
        mm = re.fullmatch(r'st\((\d)\)', s)
        if mm:
            return int(mm.group(1))
        return None

    def fpu(self, op, ops, args):
        st = lambda i: f'self.fpu[self.fpu.len() - 1 - {i}]'
        if op in ('fld', 'fild'):
            i = self.sti(ops[0]) if op == 'fld' else None
            if i is not None:
                self.emit(f'{{ let v = {st(i)}; self.fpu.push(v); }}')
            else:
                self.emit(f'{{ let v = {self.fload(ops[0], op == "fild")}; self.fpu.push(v); }}')
        elif op in ('fldz', 'fld1', 'fldpi'):
            v = {'fldz': '0.0', 'fld1': '1.0', 'fldpi': 'std::f64::consts::PI'}[op]
            self.emit(f'self.fpu.push({v});')
        elif op in ('fst', 'fstp', 'fist', 'fistp'):
            i = self.sti(ops[0])
            if i is not None:
                self.emit(f'{{ let v = {st(0)}; let n = self.fpu.len(); self.fpu[n - 1 - {i}] = v; }}')
            else:
                self.fstore(ops[0], st(0), op.startswith('fist'))
            if op.endswith('p'):
                self.emit('self.fpu.pop();')
        elif op in ('fadd', 'fsub', 'fmul', 'fdiv', 'fsubr', 'fdivr', 'faddp', 'fsubp', 'fmulp', 'fdivp', 'fsubrp', 'fdivrp', 'fiadd', 'fisub', 'fimul', 'fidiv', 'fisubr', 'fidivr'):
            pop = op in ('faddp', 'fsubp', 'fmulp', 'fdivp', 'fsubrp', 'fdivrp')
            base = op[:-1] if pop else op
            if base.startswith('fi'):
                base = 'f' + base[2:]
            sym = {'fadd': '+', 'fsub': '-', 'fmul': '*', 'fdiv': '/', 'fsubr': '-', 'fdivr': '/'}[base]
            rev = base in ('fsubr', 'fdivr')
            if len(ops) == 1 and self.sti(ops[0]) is None:
                m = self.fload(ops[0], op.startswith('fi'))
                e = f'{m} {sym} {st(0)}' if rev else f'{st(0)} {sym} {m}'
                self.emit(f'{{ let v = {e}; let n = self.fpu.len(); self.fpu[n - 1] = v; }}')
                return
            if not ops:
                ops = ['st(1)', 'st(0)']
            if len(ops) == 1:
                ops = [ops[0], 'st(0)']
            d, s2 = self.sti(ops[0]), self.sti(ops[1])
            if d is None or s2 is None:
                raise Unsupported('fpu ' + op + ' ' + args)
            e = f'{st(s2)} {sym} {st(d)}' if rev else f'{st(d)} {sym} {st(s2)}'
            self.emit(f'{{ let v = {e}; let n = self.fpu.len(); self.fpu[n - 1 - {d}] = v; }}')
            if pop:
                self.emit('self.fpu.pop();')
        elif op == 'fxch':
            i = self.sti(ops[0]) if ops else 1
            self.emit(f'{{ let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - {i}); }}')
        elif op in ('fchs', 'fabs', 'fsqrt', 'fsin', 'fcos', 'frndint'):
            f = {'fchs': '-v', 'fabs': 'v.abs()', 'fsqrt': 'v.sqrt()', 'fsin': 'v.sin()', 'fcos': 'v.cos()', 'frndint': 'v.round_ties_even()'}[op]
            self.emit(f'{{ let n = self.fpu.len(); let v = self.fpu[n - 1]; self.fpu[n - 1] = {f}; }}')
        elif op in ('fcom', 'fcomp', 'fcompp', 'fucom', 'fucomp', 'fucompp', 'ficom', 'ficomp'):
            if ops and self.sti(ops[0]) is None:
                other = self.fload(ops[0], op.startswith('fi'))
            else:
                other = st(self.sti(ops[0]) if ops else 1)
            # the status word's condition bits: C0 (0x100) less, C3 (0x4000) equal, all unordered
            self.emit(f'{{ let a = {st(0)}; let b = {other}; self.fpu_sw = if a > b {{ 0 }} else if a < b {{ 0x100 }} else if a == b {{ 0x4000 }} else {{ 0x4500 }}; }}')
            n = 2 if op.endswith('pp') else (1 if op.endswith('p') else 0)
            for _ in range(n):
                self.emit('self.fpu.pop();')
        elif op in ('fnstsw', 'fstsw'):
            self.write(ops[0], 'self.fpu_sw')
        elif op in ('fnstcw', 'fstcw'):
            k, a = self.fmem(ops[0])
            self.emit(f'self.m.w16({a}, 0x27F);')
        elif op in ('fldcw', 'fninit', 'finit', 'fwait', 'fclex', 'fnclex'):
            pass
        else:
            raise Unsupported('fpu op ' + op + ' ' + args)

    def cond(self, cc):
        try:
            return self.cond_(cc)
        except KeyError:
            raise Unsupported(f'condition {cc} after {self.flags}')

    def cond_(self, cc):
        f = self.flags
        if f is None:
            raise Unsupported('flags unknown for ' + cc)
        if f == 'sahf':
            return {'b': 'fl_a & 1 != 0', 'ae': 'fl_a & 1 == 0', 'e': 'fl_a & 0x40 != 0', 'z': 'fl_a & 0x40 != 0',
                    'ne': 'fl_a & 0x40 == 0', 'nz': 'fl_a & 0x40 == 0', 'be': 'fl_a & 0x41 != 0', 'a': 'fl_a & 0x41 == 0',
                    'p': 'fl_a & 4 != 0', 'np': 'fl_a & 4 == 0'}[cc]
        if f == 'sbb':
            # a - b - c exactly (64-bit), the result's zero / sign from its low 32 bits
            r = 'fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c)'
            sa, sb = '(fl_a as i32 as i64)', '((fl_b as i32 as i64) + fl_c as i64)'
            ua, ub = '(fl_a as u64)', '(fl_b as u64 + fl_c as u64)'
            return {'e': f'{r} == 0', 'z': f'{r} == 0', 'ne': f'{r} != 0', 'nz': f'{r} != 0',
                    's': f'({r} as i32) < 0', 'ns': f'({r} as i32) >= 0',
                    'l': f'{sa} < {sb}', 'ge': f'{sa} >= {sb}', 'g': f'{sa} > {sb}', 'le': f'{sa} <= {sb}',
                    'b': f'{ua} < {ub}', 'ae': f'{ua} >= {ub}', 'a': f'{ua} > {ub}', 'be': f'{ua} <= {ub}',
                    'c': f'{ua} < {ub}', 'nc': f'{ua} >= {ub}'}[cc]
        if f.startswith('shift'):
            w = {'shift': 32, 'shift16': 16, 'shift8': 8}[f]
            if cc in ('b', 'c'):
                return 'fl_c != 0'
            if cc in ('ae', 'nc'):
                return 'fl_c == 0'
            if cc == 'a':
                return '(fl_c == 0 && fl_a != 0)'
            if cc == 'be':
                return '(fl_c != 0 || fl_a == 0)'
            if cc in ('e', 'z', 'ne', 'nz', 's', 'ns'):
                f = {32: 'test', 16: 'test16', 8: 'test8'}[w]
            else:
                raise Unsupported('flags after a shift: ' + cc)
        if f.startswith('zs'):
            t = {'': 'i32', '16': 'i16', '8': 'i8'}[f[2:]]
            u = {'': 'u32', '16': 'u16', '8': 'u8'}[f[2:]]
            r = f'(fl_a.wrapping_sub(fl_b) as {u})'
            c = {'e': f'{r} == 0', 'z': f'{r} == 0', 'ne': f'{r} != 0', 'nz': f'{r} != 0',
                 's': f'({r} as {t}) < 0', 'ns': f'({r} as {t}) >= 0'}
            if cc not in c:
                raise Unsupported('flags after mixed paths: ' + cc)
            return c[cc]
        if f.startswith('shcl'):
            if cc not in ('e', 'z', 'ne', 'nz', 's', 'ns'):
                raise Unsupported('flags after a shift by CL: ' + cc)
            f = 'test' + f[4:]
        if f.startswith('inc') or f.startswith('dec'):
            w = 32 if f in ('inc', 'dec') else int(f[3:])
            t = {32: 'i32', 16: 'i16', 8: 'i8'}[w]
            u = {32: 'u32', 16: 'u16', 8: 'u8'}[w]
            if f.startswith('inc'):
                v = f'((fl_a as {u}).wrapping_sub(1) as {t} as i64 + 1)'
            else:
                v = f'((fl_a as {u}).wrapping_add(1) as {t} as i64 - 1)'
            sg = {'l': '<', 'ge': '>=', 'le': '<=', 'g': '>'}
            if cc in sg:
                return f'{v} {sg[cc]} 0'
            if cc in ('e', 'z', 'ne', 'nz', 's', 'ns'):
                f = {32: 'test', 16: 'test16', 8: 'test8'}[w]
            else:
                raise Unsupported(f'flags after {f[:3]}: ' + cc)
        if f == 'eq':
            return {'e': 'fl_a == fl_b', 'z': 'fl_a == fl_b', 'ne': 'fl_a != fl_b', 'nz': 'fl_a != fl_b'}[cc]
        if f == 'carry':
            return {'b': 'fl_a < fl_b', 'ae': 'fl_a >= fl_b', 'c': 'fl_a < fl_b', 'nc': 'fl_a >= fl_b'}[cc]
        if f == 'mulo':
            return {'o': 'fl_a != 0', 'no': 'fl_a == 0', 'b': 'fl_a != 0', 'ae': 'fl_a == 0'}[cc]
        if f in ('test', 'test8', 'test16') and cc in ('p', 'np'):
            return f'((fl_a as u8).count_ones() % 2 == 0) == {"true" if cc == "p" else "false"}'
        if f == 'addc':
            # a 32-bit add: zero, sign and carry (not overflow)
            return {'e': 'fl_a == 0', 'ne': 'fl_a != 0', 'z': 'fl_a == 0', 'nz': 'fl_a != 0',
                    's': '(fl_a as i32) < 0', 'ns': '(fl_a as i32) >= 0',
                    'b': 'fl_a < fl_b', 'ae': 'fl_a >= fl_b', 'c': 'fl_a < fl_b', 'nc': 'fl_a >= fl_b',
                    'a': '(fl_a >= fl_b && fl_a != 0)', 'be': '(fl_a < fl_b || fl_a == 0)'}[cc]
        if f in ('test', 'add'):
            if f == 'add' and cc not in ('e', 'ne', 'z', 'nz', 's', 'ns'):
                raise Unsupported('flags after add: ' + cc)
            return {'l': '(fl_a as i32) < 0', 'ge': '(fl_a as i32) >= 0', 'le': '(fl_a as i32) <= 0',
                    'g': '(fl_a as i32) > 0', 'e': 'fl_a == 0', 'ne': 'fl_a != 0', 'z': 'fl_a == 0',
                    'nz': 'fl_a != 0', 's': '(fl_a as i32) < 0', 'ns': '(fl_a as i32) >= 0',
                    'be': 'fl_a == 0', 'a': 'fl_a != 0', 'b': 'false', 'ae': 'true'}[cc]
        if f in ('test8', 'test16'):
            t = 'i8' if f == 'test8' else 'i16'
            u = 'u8' if f == 'test8' else 'u16'
            return {'l': f'(fl_a as {u} as {t}) < 0', 'ge': f'(fl_a as {u} as {t}) >= 0', 'le': f'(fl_a as {u} as {t}) <= 0',
                    'g': f'(fl_a as {u} as {t}) > 0', 'e': 'fl_a == 0', 'ne': 'fl_a != 0', 'z': 'fl_a == 0',
                    'nz': 'fl_a != 0', 's': f'(fl_a as {u} as {t}) < 0', 'ns': f'(fl_a as {u} as {t}) >= 0',
                    'be': 'fl_a == 0', 'a': 'fl_a != 0', 'b': 'false', 'ae': 'true'}[cc]
        if f in ('cmp8', 'cmp16'):
            t = 'i8' if f == 'cmp8' else 'i16'
            u = 'u8' if f == 'cmp8' else 'u16'
            sg = {'l': '<', 'ge': '>=', 'le': '<=', 'g': '>'}
            if cc in sg:
                return f'(fl_a as {u} as {t}) {sg[cc]} (fl_b as {u} as {t})'
            if cc in ('s', 'ns'):
                return f'(fl_a.wrapping_sub(fl_b) as {u} as {t}) {"<" if cc == "s" else ">="} 0'
        return {
            'l': '(fl_a as i32) < (fl_b as i32)', 'ge': '(fl_a as i32) >= (fl_b as i32)',
            'le': '(fl_a as i32) <= (fl_b as i32)', 'g': '(fl_a as i32) > (fl_b as i32)',
            'e': 'fl_a == fl_b', 'ne': 'fl_a != fl_b', 'b': 'fl_a < fl_b', 'ae': 'fl_a >= fl_b',
            'be': 'fl_a <= fl_b', 'a': 'fl_a > fl_b', 'z': 'fl_a == fl_b', 'nz': 'fl_a != fl_b',
            's': '(fl_a.wrapping_sub(fl_b) as i32) < 0', 'ns': '(fl_a.wrapping_sub(fl_b) as i32) >= 0',
        }[cc]

    def cmpkind(self, d):
        w = self.width(d)
        return {32: 'cmp', 16: 'cmp16', 8: 'cmp8'}[w]

    def testkind(self, d):
        w = self.width(d)
        return {32: 'test', 16: 'test16', 8: 'test8'}[w]

    def call(self, target, ret_addr):
        # the target (read before the push), the return address pushed, the callee run on the
        # shared registers
        if not target.startswith('0x'):
            self.emit(f'let tgt = {self.src(target)};')
        self.emit(f'esp = esp.wrapping_sub(4); self.m.w32(esp, {hx(ret_addr)});')
        self.emit('{ let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };')
        if target.startswith('0x'):
            t = int(target, 16)
            if f'0x{t:x}' in self.shims:
                self.shimmed.add(t)
                self.emit(f'  if let Err(e) = self.f_{t:x}(&mut r) {{ self.gen_bt.push({hx(ret_addr)}); return Err(e); }}')
            elif f'0x{t:x}' in self.stop:
                self.emit(f'  return Err(Gap::Fn({hx(t)}));')
            else:
                self.callees.add(t)
                self.emit(f'  if let Err(e) = self.f_{t:x}(&mut r) {{ self.gen_bt.push({hx(ret_addr)}); return Err(e); }}')
        else:
            self.emit(f'  if let Err(e) = self.gen_dispatch(tgt, &mut r) {{ self.gen_bt.push({hx(ret_addr)}); return Err(e); }}')
        self.emit('  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }')
        self.emit(f'self.m.ctx = ({hx(self.addr)}, {hx(ret_addr)});')
        self.flags = None

    def run(self):
        targets = set()
        for k, i in enumerate(self.ins):
            if (i.mnemonic.startswith('j') or i.mnemonic == 'loop') and i.op_str.startswith('0x'):
                targets.add(int(i.op_str, 16))
            elif i.mnemonic == 'jmp':
                targets.update(switch_targets(self.ins[max(0, k - 8):k + 1], i))
        ended = True
        newblock = True
        prev_end = None
        for i in self.ins:
            a = i.address
            if a in targets or newblock or (prev_end is not None and a != prev_end):
                if not ended:
                    self.emit(f'pc = {hx(a)};')
                    self.emit('continue;')
                if self.out:
                    self.out.append('            }')
                self.out.append(f'            {hx(a)} => {{')
                if a in NATIVE:
                    # a block replaced by native code (spec "native": an inner loop done on
                    # slices, with the same effects)
                    self.emit(NATIVE[a])
                if a in targets:
                    # entered by jumps (and the fall-through): their flags kind if all agree
                    kinds = set(self.in_kinds.get(a, {None}))
                    if not ended:
                        kinds.add(self.flags)
                    self.flags = merge_kinds(kinds)
            newblock = False
            ended = False
            prev_end = a + i.size
            op, args = i.mnemonic, i.op_str
            if (op.startswith('j') or op == 'loop') and args.startswith('0x'):
                t = int(args, 16)
                self.jumped(t)
                if op == 'jmp':
                    self.emit(f'pc = {hx(t)};')
                    self.emit('continue;')
                    ended = True
                else:
                    if op == 'loop':
                        # ecx - 1, the flags untouched; taken while ecx != 0
                        self.emit('ecx = ecx.wrapping_sub(1);')
                    try:
                        # jecxz / loop test the register, not the flags
                        c = 'ecx == 0' if op == 'jecxz' else 'ecx != 0' if op == 'loop' else self.cond(op[1:])
                    except Unsupported:
                        if not self.collect:
                            raise
                        c = 'false'
                    self.emit(f'if {c} {{ pc = {hx(t)}; continue; }}')
                newblock = True
                continue
            if op == 'jmp':
                for t in switch_targets(self.ins[max(0, self.ins.index(i) - 8):self.ins.index(i) + 1], i):
                    self.jumped(t)
                # an indirect jump (a switch): continue at the address read
                self.emit(f'pc = {self.src(args)};')
                self.emit('continue;')
                ended = True
                newblock = True
                continue
            if op == 'call':
                self.call(args, a + i.size)
                continue
            if op in ('ret', 'retn', 'repz ret', 'rep ret'):
                n = num(args) if args else 0
                self.emit(f'esp = esp.wrapping_add({hx(4 + n)});')
                self.emit('*r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };')
                self.emit('return Ok(());')
                ended = True
                newblock = True
                continue
            if op == 'int3':
                self.emit(f'return Err(Gap::Insn({hx(a)}));')
                ended = True
                newblock = True
                continue
            try:
                self.step(op, args, i)
            except Unsupported:
                if not self.collect:
                    raise
                self.flags = None
        return self.out

    def step(self, op, args, ins):
        ops = [x.strip() for x in re.split(r',(?![^\[]*\])', args)] if args else []
        if op == 'push':
            if re.fullmatch(r'0x[0-9a-f]+', ops[0]) and is_code(int(ops[0], 16)):
                # a code address passed as a callback: reachable through the dispatcher
                self.callees.add(int(ops[0], 16))
            v = self.src(ops[0])
            self.emit(f'{{ let v = {v}; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }}')
        elif op == 'pop':
            self.write(ops[0], 'self.m.r32(esp)') if ops[0] in REGS else None
            if ops[0] not in REGS:
                raise Unsupported('pop mem')
            self.emit('esp = esp.wrapping_add(4);')
        elif op in ('mov', 'movzx'):
            self.write(ops[0], self.src(ops[1]))
        elif op == 'movsx':
            self.write(ops[0], f'({self.sext(ops[1], self.src(ops[1]))} as u32)')
        elif op == 'lea':
            m = re.fullmatch(r'\[(.*)\]', ops[1]).group(1)
            if m.strip() == ops[0]:
                return
            self.write(ops[0], self.addr_of(m))
        elif op == 'xor' and ops[0] == ops[1]:
            self.write(ops[0], '0')
            self.emit('fl_a = 0; fl_b = 0;')
            self.flags = 'test'
        elif op in ('add', 'sub', 'and', 'or', 'xor', 'adc', 'sbb'):
            cur = self.src(ops[0])
            s = self.src(ops[1])
            if op == 'sbb' and ops[0] == ops[1]:
                if self.flags not in ('cmp', 'cmp8', 'cmp16', 'carry', 'addc'):
                    raise Unsupported('sbb flags')
                self.write(ops[0], 'if fl_a < fl_b { 0xFFFF_FFFF } else { 0 }')
                # the carry is unchanged (fl_a / fl_b kept); the other flags are not a compare's
                self.flags = 'carry'
                return
            if op in ('adc', 'sbb'):
                if self.flags not in ('cmp', 'cmp8', 'cmp16', 'carry', 'addc'):
                    raise Unsupported(op + ' flags')
                c = '(fl_a < fl_b) as u32'
                if op == 'adc':
                    self.write(ops[0], f'{cur}.wrapping_add({s}).wrapping_add({c})')
                    self.flags = None
                elif self.width(ops[0]) == 32:
                    # the flags of a - b - borrow: the operands and the borrow kept (fl_c)
                    self.emit(f'{{ let c = {c}; let a = {cur}; let b = {s}; fl_a = a; fl_b = b; fl_c = c; }}')
                    self.write(ops[0], 'fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c)')
                    self.flags = 'sbb'
                else:
                    self.write(ops[0], f'{cur}.wrapping_sub({s}).wrapping_sub({c})')
                    self.flags = None
                return
            if op == 'sub':
                self.emit(f'fl_a = {self.mask(ops[0], cur)}; fl_b = {self.mask(ops[0], s)};')
                self.write(ops[0], f'{cur}.wrapping_sub({s})')
                self.flags = self.cmpkind(ops[0])
            elif op == 'add':
                # fl_b the operand: the carry is result < operand (unsigned)
                self.emit(f'let addo = {self.mask(ops[0], s)};')
                self.write(ops[0], f'{cur}.wrapping_add({s})')
                self.emit(f'fl_a = {self.mask(ops[0], self.src(ops[0]))}; fl_b = addo;')
                self.flags = 'addc' if self.width(ops[0]) == 32 else 'add'
            else:
                sym = {'and': '&', 'or': '|', 'xor': '^'}[op]
                self.write(ops[0], f'{cur} {sym} {s}')
                self.emit(f'fl_a = {self.mask(ops[0], self.src(ops[0]))}; fl_b = 0;')
                self.flags = self.testkind(ops[0])
        elif op in ('cmp', 'test'):
            a1 = self.src(ops[0])
            b1 = self.src(ops[1])
            if op == 'test':
                self.emit(f'fl_a = {self.mask(ops[0], f"{a1} & {b1}")}; fl_b = 0;')
                self.flags = self.testkind(ops[0])
            else:
                self.emit(f'fl_a = {self.mask(ops[0], a1)}; fl_b = {self.mask(ops[0], b1)};')
                self.flags = self.cmpkind(ops[0])
        elif op == 'neg':
            r = ops[0]
            self.emit(f'fl_a = 0; fl_b = {self.mask(r, self.src(r))};')
            self.write(r, f'0u32.wrapping_sub({self.src(r)})')
            self.flags = self.cmpkind(r)
        elif op == 'not':
            self.write(ops[0], f'!{self.src(ops[0])}')
        elif op.startswith('set'):
            self.write(ops[0], f'({self.cond(op[3:])}) as u32')
        elif op.startswith('cmov'):
            self.emit(f'if {self.cond(op[4:])} {{')
            self.write(ops[0], self.src(ops[1]))
            self.emit('}')
        elif op == 'rep movsd':
            # a forward overlap (edi just after esi) replicates as x86 does: element by element
            self.emit('{ let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }')
        elif op == 'rep movsb':
            self.emit('{ let n = ecx; if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r8(esi); self.m.w8(edi, v); esi = esi.wrapping_add(1); edi = edi.wrapping_add(1); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }')
        elif op == 'rep stosd':
            self.emit('while ecx != 0 { self.m.w32(edi, eax); edi = edi.wrapping_add(4); ecx -= 1; }')
        elif op == 'rep stosb':
            self.emit('{ let n = ecx; self.m.fill(edi, eax as u8, n); edi = edi.wrapping_add(n); ecx = 0; }')
        elif op in ('movsd', 'movsw', 'movsb') and ops and 'es:[edi]' in ops[0]:
            n = {'movsd': 4, 'movsw': 2, 'movsb': 1}[op]
            rd, wr = {4: ('r32', 'w32'), 2: ('r16', 'w16'), 1: ('r8', 'w8')}[n]
            self.emit(f'{{ let v = self.m.{rd}(esi); self.m.{wr}(edi, v); esi = esi.wrapping_add({n}); edi = edi.wrapping_add({n}); }}')
        elif op in ('stosd', 'stosw', 'stosb') and ops and 'es:[edi]' in ops[0]:
            n = {'stosd': 4, 'stosw': 2, 'stosb': 1}[op]
            wr, v = {4: ('w32', 'eax'), 2: ('w16', 'eax as u16'), 1: ('w8', 'eax as u8')}[n]
            self.emit(f'{{ self.m.{wr}(edi, {v}); edi = edi.wrapping_add({n}); }}')
        elif op == 'rep stosw':
            self.emit('while ecx != 0 { self.m.w16(edi, eax as u16); edi = edi.wrapping_add(2); ecx -= 1; }')
        elif op == 'bswap':
            self.write(ops[0], f'{self.src(ops[0])}.swap_bytes()')
        elif op in ('bsr', 'bsf'):
            # the highest / lowest set bit's index; ZF when the source is 0 (the destination kept)
            v = self.src(ops[1])
            e = '31 - t.leading_zeros()' if op == 'bsr' else 't.trailing_zeros()'
            self.emit(f'{{ let t = {v}; fl_a = (t == 0) as u32; fl_b = 1; if t != 0 {{')
            self.write(ops[0], e)
            self.emit('} }')
            # fl_a == fl_b exactly when the source was 0
            self.flags = 'eq'
        elif op == 'pushf':
            # the flags as the generator models them: their operands kept for popf
            self.emit('pf_a = fl_a; pf_b = fl_b; pf_c = fl_c; esp = esp.wrapping_sub(4); self.m.w32(esp, 0x202);')
            self.pushf_kind = self.flags
        elif op == 'popf':
            self.emit('fl_a = pf_a; fl_b = pf_b; fl_c = pf_c; esp = esp.wrapping_add(4);')
            self.flags = getattr(self, 'pushf_kind', None)
        elif op == 'lock xadd' or op == 'xadd':
            m, r = ops
            self.emit(f'{{ let t = {self.src(m)}; let n = t.wrapping_add({self.src(r)});')
            self.write(m, 'n')
            self.write(r, 't')
            self.emit('fl_a = n; fl_b = 0; }')
            self.flags = None
        elif op == 'repne scasb':
            # scan for AL while ECX: ZF when found (the compare's flags of the last byte)
            self.emit('while ecx != 0 { let b = self.m.r8(edi); edi = edi.wrapping_add(1); ecx -= 1; fl_a = eax & 0xFF; fl_b = b as u32; if fl_a == fl_b { break; } }')
            self.flags = 'cmp8'
        elif op == 'rep movsw':
            self.emit('while ecx != 0 { let v = self.m.r16(esi); self.m.w16(edi, v); esi = esi.wrapping_add(2); edi = edi.wrapping_add(2); ecx -= 1; }')
        elif op == 'repe cmpsb':
            # compare while equal and ecx != 0; the flags of the last compare (ecx 0 at entry: unchanged)
            self.emit('if ecx != 0 { loop { let a = self.m.r8(esi); let b = self.m.r8(edi); esi = esi.wrapping_add(1); edi = edi.wrapping_add(1); ecx -= 1; fl_a = a as u32; fl_b = b as u32; if a != b || ecx == 0 { break; } } }')
            self.flags = 'cmp8'
        elif op in ('cld', 'wait'):
            # the direction flag is always clear in WA's code; no FPU exceptions are raised
            pass
        elif op == 'stmxcsr':
            k, a = self.fmem(ops[0])
            self.emit(f'self.m.w32({a}, 0x1F80);')
        elif op == 'pushal':
            self.emit('{ let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }')
        elif op == 'popal':
            self.emit('for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }')
        elif op == 'movsd' and not ops:
            self.emit('{ let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }')
        elif op == 'movsb' and not ops:
            self.emit('{ let v = self.m.r8(esi); self.m.w8(edi, v); esi = esi.wrapping_add(1); edi = edi.wrapping_add(1); }')
        elif op == 'cdq':
            self.emit('edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };')
        elif op == 'cwde':
            self.emit('eax = (eax as u16 as i16 as i32) as u32;')
        elif op == 'idiv':
            d = self.src(ops[0])
            self.emit(f'{{ let n = (((edx as u64) << 32) | eax as u64) as i64; let d = {d} as i32 as i64; if d == 0 {{ return Err(Gap::Insn({hx(ins.address)})); }} eax = (n / d) as u32; edx = (n % d) as u32; }}')
            self.flags = None
        elif op == 'div':
            d = self.src(ops[0])
            self.emit(f'{{ let n = ((edx as u64) << 32) | eax as u64; let d = {d} as u64; if d == 0 {{ return Err(Gap::Insn({hx(ins.address)})); }} eax = (n / d) as u32; edx = (n % d) as u32; }}')
            self.flags = None
        elif op == 'imul' and len(ops) == 1:
            self.emit(f'{{ let p = (eax as i32 as i64) * ({self.src(ops[0])} as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }}')
            self.flags = None
        elif op == 'mul' and len(ops) == 1:
            self.emit(f'{{ let p = (eax as u64) * ({self.src(ops[0])} as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }}')
            self.flags = 'mulo'
        elif op == 'imul':
            a1, b1 = (ops[0], ops[1]) if len(ops) == 2 else (ops[1], ops[2])
            self.write(ops[0], f'{self.src(a1)}.wrapping_mul({self.src(b1)})')
            self.flags = None
        elif op in ('inc', 'dec'):
            cur = self.src(ops[0])
            if op == 'dec':
                self.write(ops[0], f'{cur}.wrapping_sub(1)')
            else:
                self.write(ops[0], f'{cur}.wrapping_add(1)')
            self.emit(f'fl_a = {self.mask(ops[0], self.src(ops[0]))}; fl_b = 0;')
            w = self.width(ops[0])
            self.flags = op + ('' if w == 32 else str(w))
        elif op in ('shl', 'sal', 'sar', 'shr', 'rol', 'ror'):
            cur = self.src(ops[0])
            sh = self.src(ops[1]) if len(ops) > 1 else '1'
            w = self.width(ops[0])
            if w != 32 and op in ('rol', 'ror'):
                ty = {8: 'u8', 16: 'u16'}[w]
                k = self.src(ops[1]) if len(ops) > 1 else '1'
                f = 'rotate_left' if op == 'rol' else 'rotate_right'
                self.write(ops[0], f'(({self.src(ops[0])} as {ty}).{f}(({k}) as u32 & 31) as u32)')
                self.flags = None
                return
            if op in ('shl', 'sal'):
                e = f'{cur}.wrapping_shl({sh} & 31)'
            elif op == 'sar':
                e = f'(({self.sext(ops[0], cur)} >> ({sh} & 31)) as u32)'
            elif op == 'shr':
                e = f'({self.mask(ops[0], cur)} >> ({sh} & 31))'
            elif op == 'rol':
                e = f'{cur}.rotate_left({sh} & 31)'
            else:
                e = f'{cur}.rotate_right({sh} & 31)'
            # the carry: the last bit shifted out (a constant count; by CL the count may be 0,
            # which keeps the flags: then no flags are known)
            const = len(ops) == 1 or re.fullmatch(r'0x[0-9a-f]+|\d+', ops[1])
            if const and op != 'rol' and op != 'ror':
                k = (num(ops[1]) if len(ops) > 1 else 1) & 31
                if k == 0:
                    self.write(ops[0], e)
                    return
                if op in ('shl', 'sal'):
                    c = f'(({self.mask(ops[0], cur)} as u64) >> ({w} - {k})) as u32 & 1' if k <= w else '0'
                elif op == 'shr':
                    c = f'({self.mask(ops[0], cur)} >> ({k} - 1)) & 1' if k <= w else '0'
                else:
                    c = f'(({self.sext(ops[0], cur)} >> ({min(k, w)} - 1)) as u32) & 1'
                self.emit(f'fl_c = {c};')
            self.write(ops[0], e)
            self.emit(f'fl_a = {self.mask(ops[0], self.src(ops[0]))}; fl_b = 0;')
            if op in ('rol', 'ror'):
                # a rotate sets only the carry and overflow
                self.flags = None
            elif const:
                self.flags = 'shift' + ('' if w == 32 else str(w))
            else:
                # by CL: zero and sign as a test's (a count of 0 is not handled), no carry
                self.flags = 'shcl' + ('' if w == 32 else str(w))
        elif op in ('shrd', 'shld'):
            d, s2, n = ops
            if not re.fullmatch(r'0x[0-9a-f]+|\d+', n):
                if n != 'cl':
                    raise Unsupported('shrd by register')
                # by CL (mod 32; 0 leaves the operand and the flags alone): the pair as 64 bits
                if op == 'shrd':
                    e = f'(((({self.src(s2)} as u64) << 32) | {self.src(d)} as u64) >> k) as u32'
                else:
                    e = f'(((({self.src(d)} as u64) << 32) | {self.src(s2)} as u64) << k >> 32) as u32'
                self.emit(f'{{ let k = ecx & 31; if k != 0 {{')
                self.write(d, e)
                self.emit('} }')
                self.flags = None
                return
            k = num(n) & 31
            if op == 'shrd':
                e = f'({self.src(d)} >> {k}) | ({self.src(s2)}.wrapping_shl({32 - k}))'
            else:
                e = f'({self.src(d)}.wrapping_shl({k})) | ({self.src(s2)} >> {32 - k})'
            self.write(d, e)
            self.emit(f'fl_a = {self.src(d)}; fl_b = 0;')
            self.flags = 'test'
        elif op == 'xchg':
            a1, b1 = self.src(ops[0]), self.src(ops[1])
            self.emit(f'{{ let t1 = {a1}; let t2 = {b1};')
            self.write(ops[0], 't2')
            self.write(ops[1], 't1')
            self.emit('}')
        elif op == 'sahf':
            # CF = AH bit 0 (C0), ZF = AH bit 6 (C3), PF = AH bit 2 (C2)
            self.emit('fl_a = (eax >> 8) & 0xFF; fl_b = 0;')
            self.flags = 'sahf'
        elif op.startswith('f'):
            self.fpu(op, ops, args)
        elif op == 'nop':
            pass
        elif op == 'leave':
            self.emit('esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);')
        else:
            raise Unsupported(f'op {op} {args}')

def gen(spec):
    shims = {k.lower(): v for k, v in spec.get('shims', {}).items()}
    stop = set(k.lower() for k in spec.get('stop', []))
    docs = {int(k, 16): v for k, v in spec['roots'].items()}
    extra = [int(k, 16) for k in spec.get('extra', [])]
    todo = list(docs) + extra
    done = {}
    failed = {}
    while todo:
        a = todo.pop()
        if a in done or a in failed or (f'0x{a:x}' in shims and a not in DUAL) or f'0x{a:x}' in stop:
            continue
        if not is_code(a):
            failed[a] = 'not code'
            continue
        try:
            ins = func(a)
            if not ins:
                raise Unsupported('no instructions')
            kinds = {}
            for _ in range(6):
                p = Fn(a, shims, stop, kinds, collect=True, ins=ins)
                p.run()
                if p.rec == kinds:
                    break
                kinds = p.rec
            f = Fn(a, shims, stop, kinds, ins=ins)
            f.run()
        except (Unsupported, IndexError, KeyError) as e:
            failed[a] = f'{type(e).__name__}: {e}'
            continue
        done[a] = f
        todo.extend(f.callees)
    out = []
    for a in sorted(done):
        f = done[a]
        doc = docs.get(a, f'WA {a:#x} (transliterated)')
        out.append(f'    /// {doc}')
        out.append('    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]')
        name = 'g' if (a in DUAL and f'0x{a:x}' in shims) else 'f'
        out.append(f'    pub(super) fn {name}_{a:x}(&mut self, r: &mut Regs) -> Result<(), Gap> {{')
        out.append('        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;')
        out.append('        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);')
        out.append(f'        self.m.ctx = ({hx(a)}, 0);')
        out.append(f'        let mut pc = {hx(a)}u32;')
        out.append('        loop {')
        out.append('            match pc {')
        out.extend(f.out)
        out.append('            }')
        # a jump out of the function (an indirect tail call: jmp eax): the target runs on the
        # current registers and returns to this function's caller
        out.append('            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }')
        out.append('            }')
        out.append('        }')
        out.append('    }')
        out.append('')
    # failed callees become Gaps through the dispatcher (no f_ function)
    # the dispatcher: a sorted table searched by address (a table of function pointers compiles
    # in moments where a match of thousands of arms took LLVM minutes on every change)
    entries = {a: f'Wa::f_{a:x}' for a in done if not (a in DUAL and f'0x{a:x}' in shims)}
    for k in shims:
        entries[int(k, 16)] = f'Wa::f_{int(k, 16):x}'
    disp = ['    /// The generated functions and shims by address, sorted',
            '    const GEN_TABLE: &\'static [(u32, fn(&mut Wa, &mut Regs) -> Result<(), Gap>)] = &[']
    for a in sorted(entries):
        disp.append(f'        ({hx(a)}, {entries[a]}),')
    disp += ['    ];',
             '',
             '    /// A call by address: the generated function, a shim, or the host (host.rs)',
             '    pub(super) fn gen_dispatch(&mut self, a: u32, r: &mut Regs) -> Result<(), Gap> {',
             '        match Self::GEN_TABLE.binary_search_by_key(&a, |e| e.0) {',
             '            Ok(k) => (Self::GEN_TABLE[k].1)(self, r),',
             '            Err(_) => self.host_call(a, r),',
             '        }',
             '    }']
    # callers that reference a failed function: make them stubs that return the gap
    stubs = []
    for k, v in sorted(shims.items()):
        a = int(k, 16)
        stubs.append(f'    /// WA {a:#x}: the hand-written shim `{v}`, below the caller\'s stack (it may enter')
        stubs.append('    /// transliterated code again)')
        stubs.append(f'    fn f_{a:x}(&mut self, r: &mut Regs) -> Result<(), Gap> {{')
        stubs.append('        let sp_save = self.gen_sp;')
        stubs.append('        self.gen_sp = r.esp;')
        stubs.append(f'        let res = self.{v}(r);')
        stubs.append('        self.gen_sp = sp_save;')
        stubs.append('        res')
        stubs.append('    }')
        stubs.append('')
    referenced = set()
    for f in done.values():
        referenced |= f.callees
    shim_addrs = {int(k, 16) for k in shims}
    for a in sorted(referenced - set(done) - shim_addrs):
        stubs.append(f'    /// WA {a:#x}: not transliterated ({failed.get(a, "excluded")})')
        stubs.append(f'    fn f_{a:x}(&mut self, _r: &mut Regs) -> Result<(), Gap> {{')
        stubs.append(f'        Err(Gap::Fn({hx(a)}))')
        stubs.append('    }')
        stubs.append('')
    return out + stubs + disp, done, failed

NATIVE = {}
DUAL = set()

if __name__ == '__main__':
    spec = json.load(open(sys.argv[1]))
    NATIVE.update({int(k, 16): v for k, v in spec.get('native', {}).items()})
    DUAL.update(int(k, 16) for k in spec.get('dual', []))
    for m in spec.get('modules', []):
        add_module(m if os.path.isabs(m) else os.path.join(WA_ROOT, m))
    body, done, failed = gen(spec)
    if len(sys.argv) > 2:
        # the output split into modules by fixed address ranges (wagen/pNN.rs): a function
        # added changes one module only, and a module is written only when its text changed, so
        # cargo rebuilds just that one. wagen.rs declares them; the functions are visible
        # crate::wa wide.
        import os, re as _re
        out_dir = sys.argv[2]
        os.makedirs(out_dir, exist_ok=True)
        lines = '\n'.join(body).split('\n')
        if lines and lines[0].strip() == 'impl Wa {':
            lines = lines[1:]
        funcs, cur = [], []
        for ln in lines:
            if _re.match(r'    (///|#\[)', ln) and cur and not _re.match(r'    (///|#\[)', cur[-1]):
                funcs.append(cur)
                cur = []
            cur.append(ln)
        if cur:
            funcs.append(cur)
        # bucket: the function's address (f_xxxxxx) in 0x4000-byte ranges; others (the
        # dispatcher, stubs) in their own module
        buckets = {}
        for f in funcs:
            m = None
            for ln in f:
                m = _re.search(r'fn f_([0-9a-f]+)\(', ln)
                if m:
                    break
            if m and not any('Err(Gap::Fn(' in ln and ln.strip().startswith('Err(') for ln in f[-3:]):
                key = f'a{int(m.group(1), 16) >> 14:03x}'
            elif m:
                key = 'stubs'
            else:
                key = 'misc'
            buckets.setdefault(key, []).append(f)
        names = sorted(buckets)
        # the spec's DLLs themselves (wagen/modfiles.rs, the bytes beside it): their code is
        # transliterated above, but the module's data and import table are mapped from the file
        # (headful.rs map_dll), and a browser will not hand a page a .dll from the user's folder
        mf = ['//! Part of wagen.rs (generated: do not edit): the transliterated DLLs\' files.', '',
              '/// (lower-case file name, bytes)', 'pub(in crate::wa) static MODULE_FILES: &[(&str, &[u8])] = &[']
        for m in spec.get('modules', []):
            fname = os.path.basename(m).lower()
            data = open(m if os.path.isabs(m) else os.path.join(WA_ROOT, m), 'rb').read()
            bpath = os.path.join(out_dir, fname + '.bin')
            if not os.path.exists(bpath) or open(bpath, 'rb').read() != data:
                open(bpath, 'wb').write(data)
            mf.append(f'    ("{fname}", include_bytes!("{fname}.bin")),')
        mf.append('];')
        buckets['modfiles'] = None
        names = sorted(buckets)
        mf_text = '\n'.join(mf) + '\n'
        mf_path = os.path.join(out_dir, 'modfiles.rs')
        if not os.path.exists(mf_path) or open(mf_path, encoding='utf-8').read() != mf_text:
            open(mf_path, 'w', encoding='utf-8', newline='\n').write(mf_text)
        for key in names:
            if key == 'modfiles':
                continue
            text = ['//! Part of wagen.rs (generated: do not edit).', '', 'use crate::wa::call::Regs;', 'use crate::wa::{Gap, Wa};', '', 'impl Wa {']
            for f in buckets[key]:
                for ln in f:
                    ln = ln.replace('    pub(super) fn ', '    pub(in crate::wa) fn ', 1)
                    if ln.startswith('    fn '):
                        ln = '    pub(in crate::wa) ' + ln[4:]
                    text.append(ln)
            text.append('}')
            body_text = '\n'.join(text) + '\n'
            path = os.path.join(out_dir, f'{key}.rs')
            old = open(path, encoding='utf-8').read() if os.path.exists(path) else None
            if old != body_text:
                open(path, 'w', encoding='utf-8', newline='\n').write(body_text)
        for fn in os.listdir(out_dir):
            if fn.endswith('.rs') and fn[:-3] not in names:
                os.remove(os.path.join(out_dir, fn))
        head = spec.get('header', '').split('use super::')[0]
        print(head.rstrip())
        print()
        for key in names:
            print(f'mod {key};')
        print('pub(in crate::wa) use modfiles::MODULE_FILES;')
    else:
        print(spec.get('header', ''))
        print('\n'.join(body))
        print('}')
    sys.stderr.write(f'generated {len(done)} functions, {sum(len(f.ins) for f in done.values())} instructions\n')
    for a, e in sorted(failed.items()):
        sys.stderr.write(f'  not generated {a:#x}: {e}\n')
