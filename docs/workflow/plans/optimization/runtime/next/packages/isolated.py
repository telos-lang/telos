"""Select single examples in their own scratch consumer units, preserving test bodies."""
import shutil
from campaign import BASE,BIN,OUT,sha,setup,checkpoint,json,subprocess,time,datetime,timezone
root=BASE/'isolated'
setup('isolated')
binary=BIN/'archon-time'
for name,filename,case in [('state','cells','cellAliasesAndReentrantReplacement'),
                           ('slotmap','basic','generationalSlotMapOperations')]:
    guest=root/'consumers'/name
    module=guest/'src'/'probe.telos'
    source=root/'packages'/name/'tests'/(filename+'.telos')
    shutil.copy2(source,module)
    if name=='state':
        shutil.copytree(source.parent/'support',guest/'src'/'support')
    assert sha(module)==sha(source)
    cmd=[str(binary),'test','--toolchain',str(root),'--manifest-path',str(guest/'Archon.toml'),
         '--lib','--offline','--timeout','120','--color','never','--filter',case]
    data=dict(case=case,source=str(source.relative_to(root)),sha256=sha(module),cmd=cmd,binary=sha(binary),
              start=datetime.now(timezone.utc).isoformat())
    start=time.monotonic_ns()
    try:
        result=subprocess.run(cmd,cwd=root,text=True,capture_output=True,timeout=180)
        data.update(status=result.returncode,stdout=result.stdout,stderr=result.stderr,wall_ns=time.monotonic_ns()-start)
    except subprocess.TimeoutExpired as ex:
        data.update(status='timeout',stdout=(ex.stdout or b'').decode(errors='replace'),
                    stderr=(ex.stderr or b'').decode(errors='replace'),wall_ns=time.monotonic_ns()-start)
    with (OUT/'isolated.jsonl').open('a') as f:
        print(json.dumps(data,separators=(',',':')),file=f)
    print(case,data['status'],data['stdout'][-300:],data['stderr'][:480],flush=True)
