#!/usr/bin/env python3
"""Fast string xrefs without aaa: lea/mov rip-rel + RELATIVE relocs (panic location) -> function start via eh_frame_hdr.
usage: xref.py BIN query... (query 'path:' prefix = source path, start reset to 'external/')"""
import sys, mmap, struct, bisect, numpy as np
B = sys.argv[1]; f = open(B, 'rb'); mm = mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ)
# Segments (from readelf -l): (vaddr, off, size)
TEXT = (0xa9f5a40, 0xa9f4a40, 0xd528470); RO_END = 0xa9f4a38
def sec(name):
    import subprocess
    for l in subprocess.check_output(['readelf', '-SW', B], text=True).splitlines():
        p = l.replace('[ ', '[').split()
        if len(p) > 5 and p[1] == name: return int(p[3], 16), int(p[4], 16), int(p[5], 16)
# eh_frame_hdr -> function starts
a, o, s = sec('.eh_frame_hdr'); h = mm[o:o+s]
assert h[0] == 1 and h[3] == 0x3b, 'unexpected eh_frame_hdr encoding'
cnt = struct.unpack_from('<i', h, 8)[0]
tab = np.frombuffer(h, dtype='<i4', count=cnt*2, offset=12).reshape(-1, 2)
starts = np.sort(tab[:, 0].astype(np.int64) + a)
def func(x):
    i = np.searchsorted(starts, x, 'right') - 1
    return int(starts[i]) if i >= 0 else 0
# text scan
tv, to, ts = TEXT; t = np.frombuffer(mm, dtype=np.uint8, count=ts, offset=to)
m = ((t[:-7] & 0xFB) == 0x48) & ((t[1:-6] == 0x8d) | (t[1:-6] == 0x8b)) & ((t[2:-5] & 0xC7) == 0x05)
idx = np.nonzero(m)[0]; del m
d = t[idx+3].astype(np.int64) | (t[idx+4].astype(np.int64) << 8) | (t[idx+5].astype(np.int64) << 16) | (t[idx+6].astype(np.int64) << 24)
d = np.where(d >= 1 << 31, d - (1 << 32), d)
tgt = tv + idx + 7 + d; ins = tv + idx
# Relocs
ra, ro_, rs = sec('.rela.dyn'); rel = np.frombuffer(mm, dtype='<u8', count=rs//8, offset=ro_).reshape(-1, 3)
relative = rel[rel[:, 1] == 8]
def refs_to(addrs):
    addrs = np.array(sorted(set(addrs)), dtype=np.int64)
    hit = np.isin(tgt, addrs); return list(zip(ins[hit].tolist(), tgt[hit].tolist()))
for q in sys.argv[2:]:
    path = q.startswith('path:'); qq = q[5:] if path else q; qb = qq.encode()
    occ = []; p = mm.find(qb, 0, RO_END)
    while p != -1:
        st = p
        if path:
            e = mm.rfind(b'external/', max(0, p-200), p)
            st = e if e != -1 else p
        occ.append(st); p = mm.find(qb, p+1, RO_END)
    slots = relative[np.isin(relative[:, 2].astype(np.int64), occ)][:, 0].astype(np.int64).tolist()
    r = refs_to(occ + slots)
    print(f'## {q}: occ={[hex(x) for x in occ[:6]]} relocslots={len(slots)} refs={len(r)}')
    seen = {}
    for i, tg in r: seen.setdefault(func(i), []).append((i, tg))
    for fn, l in sorted(seen.items()):
        print(f'  fn {fn:#x}: ' + ' '.join(f'{i:#x}->{tg:#x}' for i, tg in l[:5]))
