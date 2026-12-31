"""Profile longer instances in separate processes. All timings here are diagnostic."""
import gzip
from campaign import A, B, BASE, BENCH, BIN, OUT, ROWS, sha, setup, checkpoint
from pathlib import Path
import json
import os
import subprocess
import time
import sys

SCALE = {'scan':48, 'cell':96, 'slots':32}
ROOT = BASE/'profiles'
binary = BIN.parent/'archon-symbols'


def prepare():
    setup('profiles')
    for row,scale in SCALE.items():
        name,_,n = ROWS[row]
        path = ROOT/'consumers'/name/'src/probe.telos'
        text = path.read_text()
        assert text.count(f'run({n})')==1
        path.write_text(text.replace(f'run({n})',f'run({n*scale})'))
        dest = OUT/'profiles'/row
        dest.mkdir(parents=True)
        (dest/'probe.telos').write_text(path.read_text())
    files={str(f.relative_to(ROOT)):sha(f) for f in sorted(ROOT.rglob('*')) if f.is_file()}
    (OUT/'profiles-scaled.json').write_text(json.dumps(files,indent=1)+'\n')


def measure(row, policy, delay):
    name,case,n = ROWS[row]
    folder = OUT/'profiles'/row
    guest = ROOT/'consumers'/name
    assert sha(guest/'src/probe.telos') == sha(folder/'probe.telos')
    args = [str(binary),'bench','--toolchain',str(ROOT),'--manifest-path',str(guest/'Archon.toml'),
            '--lib','--offline','--timeout','0','--filter',case]
    record = dict(row=row,policy=policy,delay=delay,sha256=sha(binary),scale=SCALE[row],items=n*SCALE[row],
                  cmd=args,load=os.getloadavg())
    start=time.monotonic_ns()
    handle = subprocess.Popen(args,cwd=ROOT,env={**os.environ,'ARCHON_BENCH_CONTROL':policy},text=True,
                              stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    prefix=[]
    for line in handle.stderr:
        prefix.append(line)
        if line.startswith('BENCH_CONTROL '):
            break
    marker=time.monotonic_ns()
    temp=ROOT/(row+'-'+policy+'-'+str(handle.pid)+'.txt')
    if prefix and prefix[-1].startswith('BENCH_CONTROL '+policy+' '):
        time.sleep(delay)
        begin=time.monotonic_ns()
        sampler=subprocess.run(['sample',str(handle.pid),'1','1','-file',str(temp)],text=True,capture_output=True)
        finish=time.monotonic_ns()
        record.update(sample_status=sampler.returncode,sample_stdout=sampler.stdout,sample_stderr=sampler.stderr)
    stdout,stderr=handle.communicate(timeout=150)
    end=time.monotonic_ns()
    record.update(status=handle.returncode,stdout=stdout,stderr=''.join(prefix)+stderr,wall_ns=end-start)
    valid=False
    again=None
    if handle.returncode==0 and record.get('sample_status')==0:
        [(reg,_,n,w,d,ident)]=BENCH.findall(stdout)
        assert int(n)==5 and int(w)==3 and case+'()' in reg and '1 passed, 0 failed' in stdout
        assert 'BENCH_CONTROL '+policy+' '+ident in prefix[-1]
        total=int(d)
        record.update(start_after_marker_ns=begin-marker,finish_after_marker_ns=finish-marker,
                      exit_after_marker_ns=end-marker,start_margin_ns=begin-(end-total),end_margin_ns=marker+total-finish,
                      test_id=ident,artifact={str(p.relative_to(ROOT)):sha(p) for root in (guest,ROOT/'packages'/name)
                                             for p in (root/'.telos/build').rglob('*.telosc')})
        valid=min(record['start_margin_ns'],record['end_margin_ns'])>0
        again=round(((end-marker)-(finish-begin))/2e9,3)
    stem=('sample-' if valid else f'excluded-{handle.pid}-')+policy
    assert not (folder/(stem+'.json')).exists()
    (folder/(stem+'.json')).write_text(json.dumps(record,indent=2)+'\n')
    if temp.exists():
        (folder/(stem+'.txt.gz')).write_bytes(gzip.compress(temp.read_bytes(),mtime=0))
    print(row,policy,delay,handle.returncode,valid,record.get('start_margin_ns'),record.get('end_margin_ns'),again,flush=True)
    if not valid and again is None:
        print(stdout[-360:],record['stderr'][:580],flush=True)
    return None if valid else again


if __name__=='__main__':
    if not ROOT.exists():
        prepare()
    for row in (sys.argv[1:] or SCALE):
        for policy in [A,B]:
            if (OUT/'profiles'/row/('sample-'+policy+'.json')).exists():
                continue
            delay=6.65 if row!='slots' else 7.05
            for _ in range(3):
                delay=measure(row,policy,delay)
                if delay is None:
                    break
