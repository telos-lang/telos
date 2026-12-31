"""Verify retained results without compiling Telos. Run at the checkout root."""
from pathlib import Path
from hashlib import sha256
from tempfile import TemporaryDirectory
import csv
import gzip
import json
import os
import re
import shutil
import subprocess
import sys
import urllib.parse

base=Path(__file__).resolve().parent
p=base/'priority-0'
d=base/'packages'
assert __debug__, "run without -O"
def digest(file):
    return sha256(file.read_bytes()).hexdigest()
def load(file):
    return list(map(json.loads,file.read_text().splitlines()))
def run(*args):
    return subprocess.check_output([sys.executable,'-B',*args],text=True)
def matches(file,checksum):
    assert file.is_file() and digest(file)==checksum, str(file)
def live_input_checks():
    edits=list(csv.DictReader((p/'edits.csv').open()))
    for r in edits:
        matches(Path(r['path']),r['current_sha256'])
    for r in csv.DictReader((p/'guest-inputs.csv').open()):
        matches(Path(r['path']),r['sha256'])
    inputs=json.loads((d/'time-start.json').read_text())
    for key,checksum in inputs.items():
        if key.startswith('consumers/'):
            if key.endswith('/probe.telos'):
                matches(d/(key.split('/')[1]+'.telos'),checksum)
        else:
            matches(Path(key),checksum)
    for mode in ('count','mix','profiles','isolated','integration','targeted'):
        candidate=json.loads((d/(mode+'-start.json')).read_text())
        assert all(candidate[k]==v for k,v in inputs.items()),mode
    print(len(edits),'scoped edit hashes, Ecom guest inputs and',len(inputs),'package inputs and templates checked')
    files=[r['path'] for r in edits]
    subprocess.run(['git','diff','--check','HEAD','--',*files],check=True)
    subprocess.run(['git','apply','--reverse','--check','-'],input=gzip.decompress((p/'implementation.patch.gz').read_bytes()),check=True)
    subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true','--check',*[f for f in files if f.endswith('.rs')]],check=True)
    print('Scoped diff, reverse patch check and rustfmt passed')


def receipts():
    for f in base.rglob('*.jsonl'):
        load(f)
    for f in base.rglob('*.json'):
        json.loads(f.read_text())
    bins={}
    for folder,counts in [(p,[16,80,8,8]),(d,[12,60,6,6])]:
        for key,count in zip(('aa','pairs','count','mix'),counts):
            name=('diagnostic-' if folder==d and key in ('count','mix') else '')+key
            rows=load(folder/(name+'.jsonl'))
            assert len(rows)==count
            for r in rows:
                assert r['validated'] and r['status']==0 and r['warmup']==3 and r['n']==5
                assert bins.setdefault(r['mode'],r['binary'])==r['binary']
        print(folder.name,'AA, paired, counter, histogram windows',*counts)
    for mode,checksum in bins.items():
        assert checksum in (p/('build-'+mode+'.txt')).read_text()
        if '--executables' in sys.argv:
            matches(Path(os.environ['CARGO_TARGET_DIR'])/('archon-'+mode),checksum)
        print(mode,checksum)
    assert len(set(bins.values()))==3
    assert sum('81 passed, 0 failed' in r['stdout'] for r in load(p/'suite.jsonl'))==1
    assert sum('9 passed, 0 failed' in r['stdout'] for r in load(p/'test.jsonl'))==1
    assert len(load(p/'parity.jsonl'))==6 and all(r['validated'] for r in load(p/'parity.jsonl'))
    assert [x['status'] for x in load(d/'integration.jsonl')]==[0,1,0]
    assert '0 passed' in load(d/'integration.jsonl')[2]['stdout']
    assert len(load(d/'isolated.jsonl'))==2
    for r in load(d/'isolated.jsonl'):
        assert r['status']==0 and '1 passed, 0 failed' in r['stdout']
        matches(Path(r['source']),r['sha256'])
    first=load(d/'pilot.jsonl')[0]['stderr']
    assert first.count('error[const.body-not-static]')==208
    assert first.count('error[type.generic.constraint_unsatisfied]')==4
    print('Expected failed and zero-selection outcomes kept separate from positive checks')


def regenerate():
    with TemporaryDirectory() as tmp:
        replica=Path(tmp)/'next'
        shutil.copytree(base,replica)
        main=replica/'priority-0'
        other=replica/'packages'
        audit=run(main/'audit.py')
        assert audit==(base/'priority-1/audit.txt').read_text()
        print(audit.strip())
        for name in ('analyze','census','test-coverage'):
            run(main/(name+'.py'))
        for folder in [main,*sorted((other/'profiles').iterdir())]:
            run(main/'stacks.py',folder)
        run(other/'analyze-packages.py')
        run(other/'profile-summary.py')
        current=replica/'priority-1'
        for script in ('observations','analyze','support','validate'):
            log=run(current/(script+'.py'))
        print(log.strip())
        for arm in ('before','after'):
            run(main/'stacks.py',current/'profiles'/arm)
        tables=[*p.glob('*.csv'),*d.rglob('*.csv'),*(base/'priority-1').rglob('*.csv')]
        for table in tables:
            assert table.read_bytes()==(replica/table.relative_to(base)).read_bytes(),table
        print('Replayed Priority 0, package and Priority 1 campaigns and their stack tables in a temporary copy.')
        print('Compared',len(tables),'CSV files byte for byte, including unchanged input ledgers.')


if '--live' in sys.argv:
    live_input_checks()
    print(run(base/'priority-1/validate.py','--live').strip())
receipts()
regenerate()
links=0
errors=[]
for p in base.rglob('*.md'):
    for display,url in re.findall(r'\[([^\]\n]*)\]\(([^ )]+)\)',p.read_text()):
        if url.startswith(('http:', 'https:', 'mailto:')):
            continue
        pl,_,anchor=urllib.parse.unquote(url).partition('#')
        f=(p.parent/pl).resolve() if pl else p
        links+=1
        if not f.exists():
            errors.append((p.name,url,'missing'))
        elif anchor and re.fullmatch('L[0-9]+',anchor) and int(anchor[1:])>len(f.read_text().splitlines()):
            errors.append((p.name,url,'line out of range'))
        elif anchor and not re.fullmatch('L[0-9]+',anchor) and f.suffix=='.md':
            names=[re.sub(r'[^\w -]','',s.lower()).replace(' ','-') for s in re.findall(r'^#{1,6} (.*)',f.read_text(),re.M)]
            if anchor not in names:
                errors.append((p.name,url,'heading'))
print('Internal links',links, 'errors',len(errors))
for err in errors[:12]: print(err)
assert not errors
