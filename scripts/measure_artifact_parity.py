#!/usr/bin/env python3
"""Compare cold/incremental Measure artifact bytes in a single isolated source root."""
import argparse
import hashlib
import json
import struct
import subprocess
import tempfile
import time
from pathlib import Path
from archon_check_benchmark import copy_package_closure, clear_package_state, sha256, run_text

KINDS = dict(enumerate(["MODULE_WORLD","SEMANTIC_WORLD","QUERY_IMAGE","METADATA","PRESENTATION","SOURCE_MAPS","EXECUTABLE","TEST_CATALOG","ATTRIBUTES","TEST_CATALOG_V2","TEST_ENTRIES"], 1))

def inspect(data):
    assert data[:8] == b"TELOSC\x01\x00"
    assert struct.unpack_from("<I", data, 8)[0] == 2
    pos = 17
    for _ in range(2):
        pos += 4 + struct.unpack_from("<I", data, pos)[0]
    pos += 6 * 4 + 16 + 2 * 4
    header = {}
    for name in ("source","interface","semantic","query","metadata","artifact"):
        header[name] = data[pos:pos+32].hex()
        pos += 32
    count = struct.unpack_from("<I", data, pos)[0]
    pos += 4
    sections = {}
    for _ in range(count):
        kind, schema, flags, offset, encoded, decoded, digest = struct.unpack_from("<IIIQQQ32s",data,pos)
        assert offset + encoded <= len(data)
        payload = data[offset:offset+encoded]
        sections[KINDS.get(kind,str(kind))] = dict(schema=schema,flags=flags,encoded=encoded,decoded=decoded,digest=digest.hex(),sha256=hashlib.sha256(payload).hexdigest())
        pos += 68
    return dict(header=header,sections=sections,sha256=hashlib.sha256(data).hexdigest(),bytes=len(data))

def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--binary", type=Path, required=True)
    ap.add_argument("--output", type=Path, required=True)
    ap.add_argument("--check", action="store_true", help="Require byte parity for unchanged, reverted, and independent cold builds")
    ap.add_argument("--evict-original-generation", action="store_true", help="Force actual incremental reconstruction on revert, not historical artifact reuse")
    ap.add_argument("--require-historical-restore", action="store_true", help="Require one historical restore and no callable body recomputation on revert")
    args=ap.parse_args()
    if args.evict_original_generation and args.require_historical_restore:
        ap.error("historical restore and eviction are mutually exclusive")
    repo=Path(__file__).resolve().parent.parent
    binary=args.binary.resolve(strict=True)
    out=args.output.resolve()
    out.mkdir(parents=True,exist_ok=False)
    result=dict(binary=str(binary),binary_sha256=sha256(binary),universe_sha256=sha256(repo/"artifacts/universe.telosc"),commit=run_text(["git","rev-parse","HEAD"],cwd=repo),runs={})
    with tempfile.TemporaryDirectory(prefix="measure-parity-") as tmp:
        sandbox=Path(tmp)/"source"
        sandbox.mkdir()
        copied=set()
        manifest="packages/measure/Archon.toml"
        copy_package_closure(repo,sandbox,manifest, copied, include_state=False)
        clear_package_state(sandbox,copied)
        root=sandbox/"packages/measure"
        target=Path(tmp)/"target"
        def build(label):
            cmd=[str(binary),"--perf-report",str(out/(label+".perf.json")),"--perf-level","detailed","build","--toolchain",str(repo),"--manifest-path",str(sandbox/manifest),"--target-dir",str(target),"--offline","--plain"]
            start=time.perf_counter()
            proc=subprocess.run(cmd,cwd=sandbox,capture_output=True,text=True)
            elapsed=(time.perf_counter()-start)*1000
            (out/(label+".stdout")).write_text(proc.stdout)
            (out/(label+".stderr")).write_text(proc.stderr)
            if proc.returncode: raise RuntimeError(proc.stderr)
            # The current manifest is authoritative for locating the object.
            pointers=list((root/".telos/current").glob("*"))
            assert len(pointers)==1,pointers
            key=pointers[0].read_text().strip()
            manifest_bytes=(root/".telos/generations"/key/"manifest").read_bytes()
            assert manifest_bytes[:8]==b"TELOSGNM"
            pos=12
            def skip():
                nonlocal pos
                pos += 4+struct.unpack_from("<I",manifest_bytes,pos)[0]
            skip()
            present=manifest_bytes[pos];pos+=1
            if present: skip()
            skip();skip()
            assert manifest_bytes[pos:pos+32].hex()==key
            digest=manifest_bytes[pos+32:pos+64].hex()
            data=(root/".telos/objects"/digest[:2]/digest).read_bytes()
            (out/(label+".telosc")).write_bytes(data)
            perf=json.loads((out/(label+".perf.json")).read_text())
            result["runs"][label]=dict(wall_ms=elapsed,generation=key,object=digest,counters={k:perf.get("counters",{}).get(k,0) for k in ("historical_generation_lookup_count","historical_generation_restore_count","historical_generation_reject_count","callable_body_recomputed")},semantic_updates=sum(span["phase"]=="semantic.update.total" for span in perf["spans"]),**inspect(data))
            (out/"matrix.json").write_text(json.dumps(result,indent=2))
            print(label,round(elapsed,2),digest,flush=True)
        build("cold")
        build("unchanged")
        file=root/"src/dimension/dimension.telos"
        original=file.read_bytes()
        old=b"    match terms {\n      DimensionTerms::Empty => 0\n\n      DimensionTerms::Cons(term, rest) => {\n        if term.axis == axis"
        assert original.count(old)==1
        file.write_bytes(original.replace(old,old.replace(b" => 0",b" => (0 + 0)")))
        try: build("edited")
        finally: file.write_bytes(original)
        if args.evict_original_generation:
            original_manifest=root/".telos/generations"/result["runs"]["cold"]["generation"]/"manifest"
            original_manifest.unlink()
        build("reverted")
        clear_package_state(sandbox,copied)
        build("cold-again")
    baseline=result["runs"]["cold"]
    failures=[]
    for label,r in result["runs"].items():
        print(label,"header differences",[k for k,v in r["header"].items() if v!=baseline["header"][k]],"section differences",[k for k in sorted(set(r["sections"])|set(baseline["sections"])) if r["sections"].get(k)!=baseline["sections"].get(k)],flush=True)
        if label in ("unchanged","reverted","cold-again") and (r["sha256"]!=baseline["sha256"] or r["generation"]!=baseline["generation"]):
            failures.append(label)
    if args.check:
        if failures:
            raise SystemExit("artifact parity failed: "+", ".join(failures))
        assert result["runs"]["edited"]["generation"]!=baseline["generation"]
        assert result["runs"]["edited"]["sha256"]!=baseline["sha256"]
        print("artifact parity assertions passed",flush=True)
    reverted=result["runs"]["reverted"]
    if args.require_historical_restore:
        assert reverted["counters"]["historical_generation_restore_count"]==1,reverted
        assert reverted["counters"]["callable_body_recomputed"]==0,reverted
        assert reverted["semantic_updates"]==0,reverted
    if args.evict_original_generation:
        assert reverted["counters"]["historical_generation_restore_count"]==0,reverted
        assert reverted["semantic_updates"]>0,reverted

if __name__=="__main__": main()
