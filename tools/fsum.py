#!/usr/bin/env python3
"""Function profile: range via eh_frame_hdr, objdump disasm, rip targets annotated
(String / panic-Location file:line / GOT import / GOT->internal). usage: fsum.py BIN [-a] addr...  (-a = full disasm)"""
import sys, mmap, struct, subprocess, re, os, numpy as np
B = sys.argv[1]; F = open(B, 'rb'); mm = mmap.mmap(F.fileno(), 0, access=mmap.ACCESS_READ)
full = '-a' in sys.argv; args = [x for x in sys.argv[2:] if x != '-a']
ha, ho, hs = 0x76ed52c, 0x76ed52c, 0x61c1fc; h = mm[ho:ho+hs]
cnt = struct.unpack_from('<i', h, 8)[0]
starts = np.unique(np.frombuffer(h, dtype='<i4', count=cnt*2, offset=12).reshape(-1, 2)[:, 0].astype(np.int64) + ha)
rel = np.frombuffer(mm, dtype='<u8', count=0x1730b68//8, offset=0x6720).reshape(-1, 3)
relr = rel[rel[:, 1] == 8]; order = np.argsort(relr[:, 0]); ro_off = relr[order, 0]; ro_add = relr[order, 2]
imp = {int(l.split()[0], 16): l.split()[2] for l in open(os.path.join(os.path.dirname(__file__), '../raw/imports_got.txt'))}
def reloc(a):
    i = np.searchsorted(ro_off, a)
    return int(ro_add[i]) if i < len(ro_off) and ro_off[i] == a else None
def v2o(a):
    if a < 0xa9f4a38: return a
    if 0xa9f5a40 <= a < 0x17f1deb0: return a - 0x1000
    if 0x17f1eeb0 <= a < 0x18c4c9e8: return a - 0x2000
    if 0x18c4d9e8 <= a < 0x18d18758: return a - 0x3000
def s_at(a, n=70):
    o = v2o(a)
    if o is None: return ''
    b = mm[o:o+n]; out = ''
    for c in b:
        if 32 <= c < 127: out += chr(c)
        else: break
    return out
def ann(t):
    if t in imp: return 'IMPORT ' + imp[t]
    r = reloc(t)
    if r is not None:
        s = s_at(r, 160)
        if 'external/' in s or s.endswith('.rs') or '.rs' in s:
            ln, col = struct.unpack_from('<II', mm, v2o(t) + 16)
            p = re.sub(r'.*?libdiscord/|.*?desktop_crates__', '', s.split('.rs')[0] + '.rs'); return f'LOC {p}:{ln}:{col}'
        if 0xa9f5a40 <= r < 0x17f1deb0: return f'PTR->fn {r:#x}'
        st = s_at(r, 50); return f'PTR->{r:#x}' + (f' "{st}"' if len(st) >= 4 else '')
    if t < 0xa9f4a38:
        st = s_at(t);  return f'"{st}"' if len(st) >= 3 else None
    return None
for q in args:
    a = int(q, 16); i = np.searchsorted(starts, a, 'right') - 1; st = int(starts[i]); en = int(starts[i+1])
    if st != a: print(f'# note: {a:#x} lies in FDE function {st:#x}')
    en = min(en, st + int(os.environ.get("FMAX", "0x8000"), 16))
    print(f'=== fn {st:#x}..{en:#x} ({en-st} B)')
    dis = subprocess.run(['objdump', '-d', '--no-show-raw-insn', '-M', 'intel', f'--start-address={st}', f'--stop-address={en}', B], capture_output=True, text=True).stdout
    for l in dis.splitlines():
        m = re.match(r'\s*([0-9a-f]+):\s+(.*)', l)
        if not m: continue
        ins = m.group(2); note = None
        r = re.search(r'#\s*([0-9a-f]+)', ins)
        if r: note = ann(int(r.group(1), 16))
        c = re.match(r'call\s+([0-9a-f]+)', ins)
        if full or note or c or ins.startswith(('ret', 'jmp')):
            print(f'  {m.group(1)}: {re.sub(r"<[^>]*>", "", ins)[:90]}' + (f'   ; {note}' if note else ''))
