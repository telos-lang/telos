"""Construct independent, byte-matched input roots from Priority 0 ledgers."""
import csv
from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import sys

OUT = Path(__file__).resolve().parent
FIRST, PKG = OUT.parent / 'priority-0', OUT.parent / 'packages'
WORK = Path(os.environ['CARGO_TARGET_DIR']).resolve().parent if 'CARGO_TARGET_DIR' in os.environ else None


def sha(path):
    return sha256(path.read_bytes()).hexdigest()


def snapshot(root):
    return {str(p.relative_to(root)): sha(p) for p in sorted(root.rglob('*'))
            if p.is_file() and '.telos' not in p.relative_to(root).parts[:-1]}


def prepare():
    root = WORK / 'guests'
    root.mkdir()
    initial = {row['path']: row['sha256'] for row in csv.DictReader((FIRST / 'guest-inputs.csv').open())}
    cases = json.loads((PKG / 'time-start.json').read_text())
    for path, digest in cases.items():
        if path.startswith(('packages/parse-kernel/', 'packages/state/', 'packages/slotmap/')):
            initial[path] = digest
    for name, checksum in initial.items():
        source = Path(name)
        assert sha(source) == checksum, name
        (root / name).parent.mkdir(parents=True,exist_ok=True)
        shutil.copy2(source,root / name)
    for name in ('parse-kernel','state','slotmap'):
        dest = root / 'consumers' / name
        (dest/'src').mkdir(parents=True)
        ns='check_'+name.replace('-','_')
        (dest/'Archon.toml').write_text(f'[package]\nname = "check-{name}"\nnamespace = "{ns}"\nversion = "0.1.0"\n\n[lib]\n\n[dependencies]\n{name} = {{ path = "../../packages/{name}" }}\n')
        (dest/'src'/'.telos').write_text('expose .probe\n')
        shutil.copy2(PKG/(name+'.telos'),dest/'src/probe.telos')
        for f in (dest/'Archon.toml',dest/'src'/'.telos',dest/'src/probe.telos'):
            assert sha(f)==cases[str(f.relative_to(root))]
    ecom=root/'examples/ecom'
    for kind in ('without-reports','stress-parity'):
        folder=root/'examples'/kind
        (folder/'src').mkdir(parents=True)
        for name in ('Archon.toml','Archon.lock'):
            shutil.copy2(ecom/name,folder/name)
        names={'stress','policies','foundation','catalog','fiscal'}
        for file in (ecom/'src').glob('*.telos'):
            if file.name in ('.telos','report_packs.telos'):
                continue
            if kind=='stress-parity' and file.stem not in names:
                continue
            source = FIRST/'parity.telos' if kind=='stress-parity' and file.stem=='stress' else file
            shutil.copy2(source,folder/'src'/file.name)
        lines=(ecom/'src/.telos').read_text().splitlines(keepends=True)
        if kind=='stress-parity':
            lines=[line for line in lines if not line.startswith(('expose ','export ')) or line.strip().split('.')[-1] in names]
        else:
            lines=[line for line in lines if '.report_packs' not in line]
        (folder/'src/.telos').write_text(''.join(lines))
        expected=list(csv.DictReader((FIRST/(kind+'-inputs.csv')).open()))
        for row in expected:
            if not row['path'].endswith('Archon.lock'):
                assert sha(root/row['path'])==row['sha256'],row
        assert len(expected)==len([f for f in folder.rglob('*') if f.is_file()])
    data=snapshot(root)
    (OUT/'guest-inputs.json').write_text(json.dumps(data,indent=2)+'\n')
    print(len(data), 'frozen files. All workload sources checked against Priority 0.')


def fresh(mode):
    dst=WORK/mode
    assert not dst.exists()
    shutil.copytree(WORK/'guests', dst)
    assert snapshot(dst)==json.loads((OUT/'guest-inputs.json').read_text())
    return dst


if __name__=='__main__':
    if len(sys.argv)==1:
        prepare()
    else:
        for name in sys.argv[1:]:
            print('Copied',fresh(name))
