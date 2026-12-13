"""Matched debug qualification: same binary, same paths, reset only disposable state."""
import argparse, hashlib, importlib.util, json, os, pathlib, re, shutil, statistics, struct, subprocess, tempfile, time
P = pathlib.Path
repo = P.cwd()
spec = importlib.util.spec_from_file_location("bench", repo / "scripts/archon_check_benchmark.py")
bench = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bench)
parser = argparse.ArgumentParser()
parser.add_argument("--binary", required=True, type=P)
parser.add_argument("--output", required=True, type=P)
parser.add_argument("--pairs", type=int, default=1)
parser.add_argument("--off-only", action="store_true")
parser.add_argument("--skip-isolated", action="store_true")
parser.add_argument("--workload", choices=["dependency-control","measure","ecom"], default="dependency-control")
args = parser.parse_args()
out = args.output.resolve(); out.mkdir(parents=True, exist_ok=True)
binary = args.binary.resolve()
toolchain = repo
manifest = "packages/measure/Archon.toml" if args.workload == "measure" else "examples/ecom/Archon.toml"
flags = {"vm": "TELOS_PERF_SCAN_METADATA_CALLABLES", "roots": "TELOS_PERF_SCAN_TYPE_ROOTS", "join": "TELOS_PERF_SCAN_BINDING_OCCURRENCES"}
phases = ["package.vm_create","metadata.callable_index_build","package.compiler_projection","package.type_root_registration","compiler_projection.module_lowering","semantic_lowering.total","package.capture.total","package.publication_admission"]
counters = ["metadata_callable_index_build_rows","metadata_callable_bind_requests","metadata_callable_candidate_visits","lowering_binding_target_lookups","lowering_binding_occurrence_writes"]
report = {"workload":args.workload,"binary_sha256":bench.sha256(binary),"universe_sha256":bench.sha256(repo/"artifacts/universe.telosc"),"samples":[]}
def flush():
    (out/"samples.json").write_text(json.dumps(report,indent=2)+"\n")
def section_hashes(path):
    # Read-only diagnostic of the already-admitted V2 container directory.
    # This is not an artifact validator; the compiler remains the authority.
    data=path.read_bytes()
    assert data[:8]==b"TELOSC\x01\x00"
    pos=17
    for _ in range(2):
        n=struct.unpack_from("<I",data,pos)[0]; pos+=4+n
    pos+=8*4+16+6*32
    count=struct.unpack_from("<I",data,pos)[0]; pos+=4
    result={}
    for _ in range(count):
        tag,schema,flags,offset,length,decoded,digest=struct.unpack_from("<IIIQQQ32s",data,pos)
        pos+=68
        assert offset+length<=len(data)
        result[str(tag)]={"schema":schema,"sha256":hashlib.sha256(data[offset:offset+length]).hexdigest(),"length":length}
    return result
with tempfile.TemporaryDirectory(prefix="telos-optqual-") as temp:
    sandbox=P(temp)/"source"; sandbox.mkdir()
    target=P(temp)/"target"; copied=set()
    bench.copy_package_closure(repo,sandbox,manifest,copied,include_state=False)
    if args.workload == "dependency-control":
        src=sandbox/"examples/ecom/src"
        shutil.rmtree(src); src.mkdir()
        (src/".telos").write_text("expose .main\n")
        (src/"main.telos").write_text("export value\nlet value = 1\n")
    # Archive source hashes, including lock and manifests (not mutable build state).
    report["source_files"]={str(p.relative_to(sandbox)):bench.sha256(p) for p in sorted(sandbox.rglob("*")) if p.is_file()}
    # Reset lock files as well: compare the same source and lock inputs in every arm.
    locks={p: p.read_bytes() for p in sandbox.rglob("Archon.lock")}
    def reset():
        bench.clear_package_state(sandbox,copied)
        shutil.rmtree(target,ignore_errors=True)
        for p in sandbox.rglob("Archon.lock"):
            if p not in locks: p.unlink()
        for p,b in locks.items(): p.write_bytes(b)
    def run(label, scan, detailed, action="check"):
        reset()
        env=os.environ.copy()
        for key in [*flags.values(),"TELOS_EXPERIMENTAL_COMPILER_ONLY_CHECK_DEPS","TELOS_CHECKED_BODY_ROUNDTRIP","TELOS_PERF_FRESH_NATIVE_DISPATCH"]:
            env.pop(key,None)
        env.update(TELOS_UNIVERSE_ARTIFACT=str(repo/"artifacts/universe.telosc"),TELOS_UNIVERSE_ARTIFACT_STRICT="1",RUST_MIN_STACK="33554432",ARCHON_TOOLCHAIN=str(toolchain))
        for k in scan: env[flags[k]]="1"
        cmd=["/usr/bin/time","-l",str(binary)]
        perf=out/(label+".json")
        if detailed: cmd += ["--perf-report",str(perf),"--perf-level","detailed","--perf-run-id",label]
        cmd += [action,"--toolchain",str(toolchain),"--manifest-path",str(sandbox/manifest),"--target-dir",str(target),"--offline","--plain"]
        begin=time.perf_counter()
        p=subprocess.run(cmd,cwd=sandbox,env=env,capture_output=True,text=True)
        ms=(time.perf_counter()-begin)*1000
        (out/(label+".stdout.log")).write_text(p.stdout)
        (out/(label+".stderr.log")).write_text(p.stderr)
        m=re.search(r"(\d+)\s+maximum resident set size",p.stderr)
        # Record the exact produced artifact projections, not every content-addressed copy.
        artifacts={}
        sections={}
        for root in sorted(copied):
            for f in sorted((sandbox/root/".telos"/"build").rglob("*.telosc")):
                key=str(f.relative_to(sandbox))
                artifacts[key]=bench.sha256(f)
                sections[key]=section_hashes(f)
        s={"label":label,"scans":scan,"detailed":detailed,"action":action,"exit":p.returncode,"wall_ms":ms,"peak_rss_bytes":int(m[1]) if m else None,"artifacts":artifacts,"sections":sections}
        if perf.exists():
            d=json.loads(perf.read_text())
            s["phases"]={k:{"count":sum(x["phase"]==k for x in d["spans"]),"ms":sum(x["duration_ns"] for x in d["spans"] if x["phase"]==k)/1e6} for k in phases}
            s["counters"]={k:d.get("counters",{}).get(k,0) for k in counters}
        report["samples"].append(s); flush()
        print(json.dumps({k:v for k,v in s.items() if k not in ("artifacts","sections")}),flush=True)
        return p.returncode
    action="build" if args.workload=="measure" else "check"
    proceed=True
    if not args.off_only:
        baseline=run("scan-detailed",list(flags),True,action)
        candidate=run("indexed-detailed",[],True,action)
        proceed=not (baseline or candidate)
        if proceed and args.workload=="dependency-control" and not args.skip_isolated:
            run("vm-scan-detailed",["vm"],True,action)
            run("projection-scan-detailed",["roots","join"],True,action)
    if proceed:
        for i in range(args.pairs):
            for label,scan in ([("indexed",[]),("scan",list(flags))] if i%2==0 else [("scan",list(flags)),("indexed",[])]):
                if run(f"{label}-off-{i+1}",scan,False,action): break
flush()
