"""One Archon process per observation. Retain each attempt, including a failed one."""
from datetime import datetime, timezone
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import time
from guests import OUT, WORK, fresh, sha, snapshot

S,U='supervised','unrestricted'
ROWS={
    'scan': ('consumers/parse-kernel', 'scanDigits', 128),
    'generic': ('benchmarks/vm/rif-layout-control', 'genericDispatchControl', 16384),
    'cell': ('consumers/state', 'replaceCell', 4096),
    'fiscal': ('examples/without-reports', 'signedFiscalRoundingBatch', 10000),
    'slots': ('consumers/slotmap', 'churnSlots', 256),
    'enterprise': ('examples/without-reports', 'pricingEnterpriseBatch', 10000),
    'stress': ('examples/without-reports', 'pricingStressBatch', 100000),
}
BENCH=re.compile(r'^\s*BENCH (.+): (\d+) ns/iter \((\d+) measured, (\d+) warmup, (\d+) ns total\) \[([0-9a-f]{32})\]$',re.M)
MARKER=re.compile(r'^BENCH_CONTROL (\w+) (\w+)$',re.M)
ECASE=('fiscal','enterprise','stress')
DIGESTS={}


def timestamp():
    return datetime.now(timezone.utc).isoformat()


def host(tag):
    with (OUT/'host.txt').open('a') as f:
        print(timestamp(),tag,file=f,flush=True)
        for cmd in (['uptime'],['pmset','-g','batt'],['pmset','-g','therm'],['df','-h',str(WORK)]):
            subprocess.run(cmd,stdout=f,stderr=f)


def root_for(run):
    root=WORK/run
    return root if root.is_dir() else fresh(run)


def inventory(label,run):
    root=root_for(run)
    frozen=json.loads((OUT/'guest-inputs.json').read_text())
    current=snapshot(root)
    assert all(current.get(f)==v for f,v in frozen.items() if not f.endswith('Archon.lock'))
    data={str(f.relative_to(root)):sha(f) for f in sorted(root.rglob('*')) if f.is_file()
          and (f.name=='Archon.lock' or (f.suffix=='.telosc' and 'staging' not in f.parts))}
    (OUT/'inventory').mkdir(exist_ok=True)
    (OUT/'inventory'/(label+'-'+run+'.json')).write_text(json.dumps(data,indent=1)+'\n')


def choose(row,kind):
    path,case,items=ROWS[row]
    if kind=='parity':
        path='examples/stress-parity'
    if kind=='full':
        path='examples/ecom'
    return path,case,items


def command(binary,root,row,kind):
    path,case,_=choose(row,kind)
    args=[str(binary),'test' if kind=='test' else 'bench','--toolchain',str(root),
          '--manifest-path',str(root/path/'Archon.toml'),'--lib','--offline','--color','never',
          '--timeout','120' if kind=='test' else '0']
    if kind!='test':
        args+=['--filter',case]
    return args


def launch(stage,arm,policy,row,pair,pos,kind='bench',run=None):
    binary=WORK/'bin'/('probe' if kind=='probe' else arm)
    if binary not in DIGESTS:
        DIGESTS[binary]=sha(binary)
    root=root_for(run or arm)
    path,case,items=choose(row,kind)
    cmd=['/usr/bin/time','-l',*command(binary,root,row,kind)]
    env={**os.environ,'ARCHON_BENCH_CONTROL':policy,'TELOS_UNIVERSE_ARTIFACT_STRICT':'1'}
    for key in ['TELOS_UNIVERSE_STATE','TELOS_UNIVERSE_ARTIFACT','P1_IDENTITY']:
        env.pop(key,None)
    if kind=='probe':
        env['P1_IDENTITY']=arm
    event=dict(stage=stage,kind=kind,row=row,case=case,arm=arm,policy=policy,pair=pair,position=pos,
               items=items,cmd=cmd,binary=DIGESTS[binary],start=timestamp(),load=os.getloadavg())
    start=time.monotonic_ns()
    try:
        p=subprocess.run(cmd,cwd=root,env=env,capture_output=True,text=True,timeout=360)
        event.update(wall_ns=time.monotonic_ns()-start,status=p.returncode,stdout=p.stdout,stderr=p.stderr)
        for metric,label in [('max_rss_bytes','maximum resident set size'),('peak_bytes','peak memory footprint')]:
            m=re.search(r'^\s*(\d+)\s+'+label+r'\s*$',p.stderr,re.M)
            if m:
                event[metric]=int(m.group(1))
        if p.returncode:
            raise RuntimeError(f'exit {p.returncode}')
        matches=BENCH.findall(p.stdout)
        if kind=='test':
            assert not MARKER.findall(p.stderr) and not matches
            count=81 if row=='enterprise' else 1
            assert f'{count} passed, 0 failed' in p.stdout
            event['passed']=count
        else:
            [(name,per,n,w,d,ident)]=matches
            n,w,d=map(int,(n,w,d))
            assert case+'()' in name and '1 passed, 0 failed' in p.stdout
            assert n==5 and w==3 and d//n==int(per) and d<=event['wall_ns']
            assert MARKER.findall(p.stderr)==[(policy,ident)]
            assert ('[runtime-counters-json]' in p.stderr)==(kind=='probe')
            assert ('[identity-probe]' in p.stderr)==(kind=='probe')
            assert 'opcode histogram:' not in p.stderr
            event.update(name=name,test_id=ident,n=n,warmup=w,total_ns=d,ns=d/n)
        units=sorted((root/path/'.telos/build/debug/dev').rglob('unit-lib-*.telosc'))
        assert len(units)==1,units
        event['unit']=sha(units[0])
        event['unit_bytes']=units[0].stat().st_size
        event['lock']=sha(root/path/'Archon.lock')
        if path.startswith('consumers/'):
            provider=root/'packages'/Path(path).name
            [pkg]=sorted((provider/'.telos/build/debug').glob('*.telosc'))
            event['provider']=sha(pkg)
            event['provider_bytes']=pkg.stat().st_size
        event['validated']=True
    except subprocess.TimeoutExpired as e:
        event.update(wall_ns=time.monotonic_ns()-start,status='timeout',stdout=(e.stdout or b'').decode(errors='replace'),
                     stderr=(e.stderr or b'').decode(errors='replace'))
    except Exception as e:
        event['validation_error']=repr(e)
    finally:
        with (OUT/(stage+'.jsonl')).open('a') as f:
            print(json.dumps(event,separators=(',',':')),file=f)
        print(stage,row,policy,arm,pair,pos,event.get('validated',False),round(event.get('wall_ns',0)/1e9,3),event.get('ns'),flush=True)
        if not event.get('validated'):
            print(event.get('validation_error',''),event.get('stdout','')[-350:],event.get('stderr','')[:750],flush=True)
    return bool(event.get('validated'))


def campaign(stage,kind,selected,mode,repeats,offset=0):
    if not __debug__:
        raise RuntimeError('Validation requires Python assertions')
    if (OUT/(stage+'.jsonl')).exists():
        raise FileExistsError(stage)
    host(stage+' start')
    arms={'aa':['before'],'pairs':['before','after'],'probe':['probe']} .get(kind,[mode])
    if kind=='full':
        arms=['full-'+mode]
    for arm in arms:
        inventory(stage+'-start',arm)
    try:
        if kind in ('pairs','aa'):
            for pair in range(1,repeats+1):
                for k,key in enumerate(selected):
                    for m,policy in enumerate((S,U) if (pair+k+offset)%2 else (U,S)):
                        order=['before','before' if kind=='aa' else 'after']
                        if (pair+k+offset+(policy==U))%2==0:
                            order.reverse()
                        for pos,arm in enumerate(order,1):
                            assert launch(stage,arm,policy,key,pair,pos)
        elif kind=='probe':
            for row in selected:
                for policy in (S,U):
                    for pos,arm in enumerate(('shadow','reuse'),1):
                        assert launch(stage,arm,policy,row,1,pos,'probe','probe')
        elif kind=='full':
            launch(stage,mode,S,'enterprise',0,0,kind,'full-'+mode)
        else:
            for row in selected:
                for policy in ((S,U) if kind=='parity' else (S,)):
                    assert launch(stage,mode,policy,row,0,0,kind)
    finally:
        for arm in arms:
            inventory(stage+'-end',arm)
        host(stage+' end')


if __name__=='__main__':
    cli=argparse.ArgumentParser()
    cli.add_argument('stage')
    cli.add_argument('kind',choices=['test','parity','full','bench','aa','pairs','probe'])
    cli.add_argument('--arm',choices=['before','after'],default='before')
    cli.add_argument('--repeats',type=int,default=1)
    cli.add_argument('--offset',type=int,default=0)
    cli.add_argument('--rows',nargs='+',choices=list(ROWS))
    opt=cli.parse_args()
    default={'test':['generic','scan','cell','slots','enterprise'],'parity':ECASE}
    campaign(opt.stage,opt.kind,opt.rows or default.get(opt.kind,list(ROWS)),opt.arm,opt.repeats,opt.offset)
