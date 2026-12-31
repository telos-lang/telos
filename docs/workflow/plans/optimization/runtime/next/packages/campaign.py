"""External consumer experiments. Never write to a repository package."""
from pathlib import Path
from datetime import datetime, timezone
import csv
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import time

OUT = Path(__file__).resolve().parent
BIN = Path(os.environ['CARGO_TARGET_DIR']).resolve()
BASE = BIN.parent / "workloads"
ROWS = {
    "uri64": ("uri","parseURI64Bytes",64),
    "uri1024": ("uri","parseURI1024Bytes",1024),
    "uri4096": ("uri","parseURI4096Bytes",4096),
    "utf8": ("uri","encodeDenseUTF8Text",1),
    "decode": ("uri","decodePercentHeavyText",1),
    "scan": ("parse-kernel","scanDigits",128),
    "cell": ("state","replaceCell",4096),
    "slots": ("slotmap","churnSlots",256),
    "stats": ("numerics","descriptiveStats",128),
}
A, B = "supervised", "unrestricted"
BENCH = re.compile(r"^\s*BENCH (.+): (\d+) ns/iter \((\d+) measured, (\d+) warmup, (\d+) ns total\) \[([0-9a-f]{32})\]$",re.M)


def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def checkpoint(mode, suffix):
    root = BASE / mode
    files = {str(f.relative_to(root)):sha(f) for f in sorted(root.rglob('*')) if f.is_file() and
             ('.telos' not in f.relative_to(root).parts[:-1] or f.suffix == '.telosc')}
    path = OUT / (mode+'-'+suffix+'.json')
    if suffix!='start':
        orig = json.loads((OUT/(mode+'-start.json')).read_text())
        assert all(files[f]==v for f,v in orig.items() if not f.endswith('Archon.lock'))
    path.write_text(json.dumps(files,indent=1)+'\n')


def setup(mode):
    root = BASE / mode
    root.mkdir(parents=True)
    (root/'artifacts').mkdir()
    for name in ['toolchain.toml','artifacts/universe.telosc']:
        shutil.copy2(name,root/name)
    for name in sorted({p for p,_,_ in ROWS.values()}|{'hypothesis','measure'}):
        src = Path('packages')/name
        dst = root/src
        for sub in ('src','tests','examples'):
            if (src/sub).is_dir():
                shutil.copytree(src/sub,dst/sub,ignore=lambda d,l: [s for s in l if s=='.telos' and (Path(d)/s).is_dir()])
        for f in ['Archon.toml','Archon.lock']:
            if (src/f).exists():
                shutil.copy2(src/f,dst/f)
        if name in ('uri','hypothesis','measure'):
            continue
        probe=root/'consumers'/name
        (probe/'src').mkdir(parents=True)
        ns="check_"+name.replace('-','_')
        (probe/'Archon.toml').write_text(f'[package]\nname = "check-{name}"\nnamespace = "{ns}"\nversion = "0.1.0"\n\n[lib]\n\n[dependencies]\n{name} = {{ path = "../../packages/{name}" }}\n')
        (probe/'src'/'.telos').write_text('expose .probe\n')
        shutil.copy2(OUT/(name+'.telos'),probe/'src'/'probe.telos')
    codec(root)
    checkpoint(mode,'start')


def codec(root):
    old=root/'packages'/'uri'
    dst=root/'packages'/'uri-codec'
    (dst/'src').mkdir(parents=True)
    shutil.copy2(old/'Archon.toml', dst/'Archon.toml')
    for name in ('lexical','encoding','errors'):
        shutil.copy2(old/'src'/(name+'.telos'),dst/'src'/(name+'.telos'))
    (dst/'src'/'.telos').write_text('expose .encoding\nexpose .errors\n')


def run(stage, row, mode, policy, pair=0, pos=0, test=False):
    root=BASE/mode
    name, case, items=ROWS[row]
    guest=root/('packages' if name=='uri' else 'consumers')/name
    if row in ('utf8','decode'):
        guest=root/'packages'/'uri-codec'
    binary=BIN/('archon-'+mode)
    argv=[str(binary),'test' if test else 'bench','--toolchain',str(root),'--manifest-path',str(guest/'Archon.toml'),
          '--lib','--offline','--color','never','--timeout','120' if test else '0']
    if not test:
        argv+=['--filter',case]
    env={**os.environ,'TELOS_UNIVERSE_ARTIFACT_STRICT':'1','ARCHON_BENCH_CONTROL':policy}
    record=dict(stage=stage,row=row,package=name,case=case,items=items,mode=mode,policy=policy,
                pair=pair,position=pos,cmd=argv,binary=sha(binary),load=os.getloadavg(),start=datetime.now(timezone.utc).isoformat())
    start=time.monotonic_ns()
    try:
        proc=subprocess.run(argv,cwd=root,env=env,text=True,capture_output=True,timeout=180)
        record.update(status=proc.returncode,wall_ns=time.monotonic_ns()-start,stdout=proc.stdout,stderr=proc.stderr)
        assert proc.returncode==0
        assert '1 passed, 0 failed' in proc.stdout
        if test:
            assert 'BENCH_CONTROL' not in proc.stderr
        else:
            [(reg,ns,n,warm,total,ident)]=BENCH.findall(proc.stdout)
            assert case+'()' in reg and int(total)//int(n)==int(ns) and int(n)>=5 and int(warm)==3
            assert f'BENCH_CONTROL {policy} {ident}' in proc.stderr.splitlines()
            assert ('[runtime-counters-json]' in proc.stderr)==(mode=='count')
            assert ('statically-adjacent opcode pairs' in proc.stderr)==(mode=='mix')
            record.update(name=reg,test_id=ident,n=int(n),warmup=int(warm),total_ns=int(total),ns=int(total)/int(n))
        units=sorted((guest/'.telos/build/debug/dev').rglob('unit-lib-*.telosc'))
        if name!='uri':
            provider=sorted((root/'packages'/name/'.telos/build/debug').glob('*.telosc'))
            record['provider']={str(p.relative_to(root)):sha(p) for p in provider}
            assert len(provider)==1
        record['units']={str(p.relative_to(guest)):sha(p) for p in units}
        assert units
        record['validated']=True
    except subprocess.TimeoutExpired as ex:
        record.update(status='timeout',wall_ns=time.monotonic_ns()-start,stdout=(ex.stdout or b'').decode(errors='replace'),
                      stderr=(ex.stderr or b'').decode(errors='replace'))
    except (ValueError, AssertionError) as ex:
        record['validation_error']=repr(ex)
    finally:
        with (OUT/(stage+'.jsonl')).open('a') as f:
            print(json.dumps(record,separators=(',',':')),file=f)
    ok=record.get('validated',False)
    print(stage,row,mode,policy,pair,pos,ok,round(record['wall_ns']/1e9,2),record.get('ns'),flush=True)
    if not ok:
        print(record.get('validation_error',''),record['stdout'][-360:],record['stderr'][:440],flush=True)
    return ok


if __name__=="__main__":
    stage,mode,*names=sys.argv[1:]
    if stage=='setup':
        setup(mode)
        sys.exit()
    assert not (OUT/(stage+'.jsonl')).exists()
    checkpoint(mode,stage+'-before')
    for pair in range(1, {'aa':2,'pairs':10}.get(stage,1)+1):
        for i,row in enumerate(names):
            order=([A,A] if stage=='aa' else [A,B]) if stage in ('aa','pairs','diagnostic-count','diagnostic-mix') else [A]
            if stage in ('aa','pairs') and (pair+i)%2==0:
                order.reverse()
            for pos,policy in enumerate(order,1):
                ok=run(stage,row,mode,policy,pair,pos,test=stage.startswith('tests'))
                if not ok and stage in ('aa','pairs','diagnostic-count','diagnostic-mix'):
                    sys.exit(1)
    checkpoint(mode,stage+'-after')
