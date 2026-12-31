"""Probe declared integration tests separately from the consumer regressions."""
from campaign import BASE,BIN,OUT,sha,setup,checkpoint,json,os,subprocess,time,datetime,timezone
import sys
followup = '--followup' in sys.argv
mode = 'targeted' if followup else 'integration'
root=BASE/mode
setup(mode)
if followup:
    marker=root/'packages/state/tests/.telos'
    assert not marker.exists()
    marker.write_text('expose .cells\n')
binary=BIN/'archon-time'
for package,case in [('parse-kernel','testByteAndLiteralSuccessAndFailureOffsets'),('state','cellAliasesAndReentrantReplacement'),
                     ('slotmap','reusedSlotInvalidatesStaleKey')]:
    if followup and package=='parse-kernel':
        continue
    guest=root/'packages'/package
    args=[str(binary),'test','--toolchain',str(root),'--manifest-path',str(guest/'Archon.toml'),
          '--tests','--offline','--timeout','120','--color','never','--filter',case]
    if followup and package=='slotmap':
        args+=['--kind','property']
    rec=dict(package=package,case=case,cmd=args,binary=sha(binary),start=datetime.now(timezone.utc).isoformat())
    start=time.monotonic_ns()
    try:
        result=subprocess.run(args,cwd=root,env={**os.environ,'TELOS_UNIVERSE_ARTIFACT_STRICT':'1'},
                              capture_output=True,text=True,timeout=180)
        rec.update(status=result.returncode,stdout=result.stdout,stderr=result.stderr,wall_ns=time.monotonic_ns()-start)
    except subprocess.TimeoutExpired as ex:
        rec.update(status='timeout',wall_ns=time.monotonic_ns()-start,stdout=(ex.stdout or b'').decode(errors='replace'),
                   stderr=(ex.stderr or b'').decode(errors='replace'))
    with (OUT/(mode+'.jsonl')).open('a') as f:
        print(json.dumps(rec,separators=(',',':')),file=f)
    print(package,rec['status'],rec['stdout'][-540:],rec['stderr'][:460],flush=True)
checkpoint(mode,'after')
