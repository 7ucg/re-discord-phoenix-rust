#!/bin/sh
# rizin without bin parsing (416MB otherwise takes >2min to load); segments mapped manually like PT_LOAD.
# usage: rz.sh 'cmds'
B=$(dirname "$0")/../bin/discord-phoenix
exec timeout 300 rizin -n -q -e scr.color=0 -a x86 -b 64 -e io.va=true -e asm.bytes=false \
 -c "om-*; om 3 0x0 0xa9f4a38 0x0 r-- ro; om 3 0xa9f5a40 0xd528470 0xa9f4a40 r-x text; om 3 0x17f1eeb0 0xd2db38 0x17f1ceb0 r-- data; om 3 0x18c4d9e8 0xcad70 0x18c4a9e8 r-- data2; $1" "$B"
