"""Sample the same long scanner as Priority 0. Exclude these relinks from timing."""
import gzip
import json
import os
from pathlib import Path
import subprocess
import sys
import time
from guests import OUT, WORK, PKG, FIRST, fresh, sha
from run import command, BENCH, MARKER, S, U, timestamp


def collect(arm, policy, delay):
    root = WORK/('profile-'+arm)
    template = PKG/'profiles/scan/probe.telos'
    path = root/'consumers/parse-kernel/src/probe.telos'
    if not root.exists():
        fresh('profile-'+arm)
        assert path.read_text().replace('run(128)','run(6144)')==template.read_text()
        path.write_bytes(template.read_bytes())
    assert sha(path)==sha(template)
    binary = WORK/'bin'/(arm+'-symbols')
    args = command(binary,root,'scan','bench')
    dest = OUT/'profiles'/arm
    dest.mkdir(exist_ok=True,parents=True)
    record = dict(arm=arm,policy=policy,delay=delay,sha256=sha(binary),guest=sha(template),items=6144,
                  cmd=args,load=os.getloadavg(),start=timestamp())
    env = {**os.environ, 'ARCHON_BENCH_CONTROL':policy,'TELOS_UNIVERSE_ARTIFACT_STRICT':'1'}
    for key in ('TELOS_UNIVERSE_ARTIFACT','TELOS_UNIVERSE_STATE'):
        env.pop(key,None)
    start = time.monotonic_ns()
    handle = subprocess.Popen(args,cwd=root,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    prefix=[]
    for line in handle.stderr:
        prefix.append(line)
        if line.startswith('BENCH_CONTROL '):
            break
    marker=time.monotonic_ns()
    temp=root/(str(handle.pid)+'.txt')
    if prefix and prefix[-1].startswith('BENCH_CONTROL '+policy+' '):
        time.sleep(delay)
        begin=time.monotonic_ns()
        sampler=subprocess.run(['sample',str(handle.pid),'1','1','-file',str(temp)],text=True,capture_output=True)
        finish=time.monotonic_ns()
        record.update(sample_status=sampler.returncode,sample_stdout=sampler.stdout,sample_stderr=sampler.stderr)
    stdout,stderr=handle.communicate(timeout=180)
    end=time.monotonic_ns()
    record.update(status=handle.returncode,stdout=stdout,stderr=''.join(prefix)+stderr,wall_ns=end-start)
    valid=False
    again=None
    if handle.returncode==0 and record.get('sample_status')==0:
        [(reg,_,n,w,d,ident)]=BENCH.findall(stdout)
        assert int(n)==5 and int(w)==3 and 'scanDigits()' in reg and '1 passed, 0 failed' in stdout
        assert MARKER.findall(record['stderr'])==[(policy,ident)]
        total=int(d)
        record.update(start_after_marker_ns=begin-marker,finish_after_marker_ns=finish-marker,
                      exit_after_marker_ns=end-marker,start_margin_ns=begin-(end-total),end_margin_ns=marker+total-finish,
                      test_id=ident,artifact={str(p.relative_to(root)):sha(p)
                      for r in (root/'consumers/parse-kernel',root/'packages/parse-kernel')
                      for p in (r/'.telos/build').rglob('*.telosc')})
        valid=min(record['start_margin_ns'],record['end_margin_ns'])>0
        again=round(((end-marker)-(finish-begin))/2e9,3)
    stem=('sample-' if valid else f'excluded-{handle.pid}-')+policy
    assert not (dest/(stem+'.json')).exists()
    (dest/(stem+'.json')).write_text(json.dumps(record,indent=2)+'\n')
    if temp.exists():
        (dest/(stem+'.txt.gz')).write_bytes(gzip.compress(temp.read_bytes(),mtime=0))
    print(arm,policy,delay,handle.returncode,valid,record.get('start_margin_ns'),record.get('end_margin_ns'),again,flush=True)
    if not valid and again is None:
        raise RuntimeError(stem)
    return None if valid else again


if __name__=='__main__':
    for policy in (S,U):
        for arm in (('before','after') if policy==S else ('after','before')):
            if (OUT/'profiles'/arm/('sample-'+policy+'.json')).exists():
                continue
            delay=6.65 if arm=='before' else 6.3
            for _ in range(3):
                delay=collect(arm,policy,delay)
                if delay is None:
                    break
    for arm in ('before','after'):
        dest=OUT/'profiles'/arm
        with (dest/'summary.txt').open('w') as f:
            subprocess.run([sys.executable,'-B',FIRST/'stacks.py',dest],stdout=f,check=True)
