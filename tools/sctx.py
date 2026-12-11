#!/usr/bin/env python3
"""Byte string search with context (bypass ugrep limits). usage: sctx.py BIN needle [before after max]"""
import sys, mmap
F = open(sys.argv[1], 'rb'); mm = mmap.mmap(F.fileno(), 0, access=mmap.ACCESS_READ)
n = sys.argv[2].encode(); b, a, mx = (int(x) for x in (sys.argv[3:6] + ['60', '100', '10'][len(sys.argv[3:6]):]))
p = mm.find(n, 0, 0xa9f4a38); k = 0
while p != -1 and k < mx:
    s = mm[max(0, p-b):p+len(n)+a]; print(f'{p:#x}: ' + ''.join(chr(c) if 32 <= c < 127 else '.' for c in s)); k += 1
    p = mm.find(n, p+1, 0xa9f4a38)
