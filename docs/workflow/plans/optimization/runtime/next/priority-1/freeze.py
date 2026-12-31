"""Copy actual workspace members into a dedicated scratch tree for both builds."""
import sys, tomllib, shutil, hashlib, csv
from pathlib import Path
root=Path(sys.argv[1]).resolve()
out=Path(__file__).resolve().parent
def checksum(f):
    return hashlib.sha256(f.read_bytes()).hexdigest()
def inventory(filename):
    with (out/filename).open('w') as dest:
        writer=csv.writer(dest,lineterminator='\n')
        writer.writerow(['path','sha256'])
        for p in sorted(root.rglob('*')):
            if p.is_file() and '.telos' not in p.relative_to(root).parts[:-1]:
                writer.writerow([p.relative_to(root),checksum(p)])
if len(sys.argv)==2:
    for d in [*tomllib.loads(Path('Cargo.toml').read_text())['workspace']['members'],'.cargo','packages/universe/src']:
        shutil.copytree(d,root/d,ignore=lambda parent,names: [x for x in names if x in ['.git','target','node_modules','.telos'] and (Path(parent)/x).is_dir()])
    for name in ['Cargo.toml','Cargo.lock','rust-toolchain.toml','toolchain.toml','artifacts/universe.telosc','packages/universe/Archon.toml','rustfmt.toml']:
        if Path(name).is_file():
            (root/name).parent.mkdir(exist_ok=True,parents=True)
            shutil.copy2(name,root/name)
inventory('inputs-'+(sys.argv[2] if len(sys.argv)>2 else 'before')+'.csv')
