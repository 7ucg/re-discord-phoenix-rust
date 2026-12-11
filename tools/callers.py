#!/usr/bin/env python3
"""Find callers: direct call/jmp rel32 + pointer slots (GOT/.data.rel.ro RELATIVE) + call [rip+slot]. usage: callers.py BIN addr..."""
import sys, mmap, struct, numpy as np
B = sys.argv[1]; F = open(B, 'rb'); mm = mmap.mmap(F.fileno(), 0, access=mmap.ACCESS_READ)
tv, to, ts = 0xa9f5a40, 0xa9f4a40, 0xd528470
t = np.frombuffer(mm, dtype=np.uint8, count=ts, offset=to)
h = mm[0x76ed52c:0x76ed52c+0x61c1fc]; cnt = struct.unpack_from('<i', h, 8)[0]
starts = np.unique(np.frombuffer(h, dtype='<i4', count=cnt*2, offset=12).reshape(-1, 2)[:, 0].astype(np.int64) + 0x76ed52c)
fn = lambda x: int(starts[np.searchsorted(starts, x, 'right') - 1])
def i32(ix): 
    d = t[ix].astype(np.int64) | (t[ix+1].astype(np.int64) << 8) | (t[ix+2].astype(np.int64) << 16) | (t[ix+3].astype(np.int64) << 24)
    return np.where(d >= 1 << 31, d - (1 << 32), d)
e = np.nonzero((t[:-5] == 0xe8) | (t[:-5] == 0xe9))[0]; etg = tv + e + 5 + i32(e + 1)
# call/jmp [rip+d]: ff 15 / ff 25 ; mov reg,[rip+d]: 48/4c 8b xx
c = np.nonzero((t[:-6] == 0xff) & ((t[1:-5] == 0x15) | (t[1:-5] == 0x25)))[0]; ctg = tv + c + 6 + i32(c + 2)
m = np.nonzero(((t[:-7] & 0xFB) == 0x48) & ((t[1:-6] == 0x8b) | (t[1:-6] == 0x8d)) & ((t[2:-5] & 0xC7) == 0x05))[0]; mtg = tv + m + 7 + i32(m + 3)
rel = np.frombuffer(mm, dtype='<u8', count=0x1730b68//8, offset=0x6720).reshape(-1, 3); rel = rel[rel[:, 1] == 8]
for q in sys.argv[2:]:
    a = int(q, 16); out = []
    for i in (tv + e[etg == a]).tolist(): out.append(f'direct {i:#x} in fn {fn(i):#x}')
    slots = rel[rel[:, 2] == a][:, 0].astype(np.int64)
    for s in slots.tolist():
        for i in (tv + c[ctg == s]).tolist(): out.append(f'via slot {s:#x}: call {i:#x} in fn {fn(i):#x}')
        for i in (tv + m[mtg == s]).tolist(): out.append(f'via slot {s:#x}: load {i:#x} in fn {fn(i):#x}')
        if not ((ctg == s).any() or (mtg == s).any()): out.append(f'slot {s:#x} (vtable/data, no direct load)')
    print(f'## {q}: {len(out)}'); print('\n'.join('  ' + x for x in out[:25]))
