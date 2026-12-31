"""Retain the arm64 LTO object while rustc links. No changes to timing binaries."""
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import time
root=Path(os.environ['CARGO_TARGET_DIR']).resolve()
base=root.parent
arm=sys.argv[1]
dest=base/(arm+'.o')
exe=base/'bin'/arm
symbols=base/'bin'/(arm+'-symbols')
start=time.monotonic()
if not dest.exists():
    while not exe.exists() and time.monotonic()-start<2400:
        for item in (root/'release/deps').glob('archon-*.rcgu.o'):
            # archon also builds a library. Only retain the object's binary target.
            dep=item.with_name(item.name.split('.')[0]+'.d')
            if not dep.is_file() or 'archon/src/main.rs' not in dep.read_text():
                continue
            try:
                os.link(item,dest)
                print('Linked',item,dest,flush=True)
                break
            except FileNotFoundError:
                pass
        if dest.exists():
            break
        time.sleep(.15 if list((root/'release/deps').glob('archon-*.d')) else 1.0)
while not exe.exists() and time.monotonic()-start<2500:
    time.sleep(1)
assert exe.exists() and dest.exists()
libs=list((root/'release/build').glob('blake3-*/out/libblake3_neon.a'))
assert libs
lib=max(libs,key=lambda f:f.stat().st_size)
cmd=['xcrun','clang','-arch','arm64','-mmacosx-version-min=11.0',str(dest),str(lib),'-Wl,-dead_strip','-framework','CoreFoundation','-liconv','-o',str(symbols)]
print(' '.join(cmd),flush=True)
subprocess.run(cmd,check=True)
for name in (exe,dest,lib,symbols):
    print(hashlib.sha256(name.read_bytes()).hexdigest(),name)
for binary in [exe,symbols]:
    raw=subprocess.check_output(['otool','-l',binary],text=True).split('sectname __text')[1]
    print(binary,raw.split('align')[0])
