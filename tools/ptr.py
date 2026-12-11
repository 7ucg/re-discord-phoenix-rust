#!/usr/bin/env python3
"""Resolve pointer slot (GOT/.data.rel.ro): import name or RELATIVE addend. usage: ptr.py BIN addr..."""
import sys, mmap, numpy as np, os
B = sys.argv[1]; F = open(B,'rb'); mm = mmap.mmap(F.fileno(), 0, access=mmap.ACCESS_READ)
rel = np.frombuffer(mm, dtype='<u8', count=0x1730b68//8, offset=0x6720).reshape(-1, 3)
imp = {}
for l in open(os.path.join(os.path.dirname(__file__), '../raw/imports_got.txt')):
    a, t, n = l.split(); imp[int(a, 16)] = n
for q in sys.argv[2:]:
    a = int(q, 16)
    if a in imp: print(q, 'IMPORT', imp[a]); continue
    h = rel[rel[:, 0] == a]
    print(q, ('RELATIVE -> %#x' % int(h[0, 2])) if len(h) else 'no reloc')
