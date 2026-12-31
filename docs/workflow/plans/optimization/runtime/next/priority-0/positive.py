"""Untimed counters in independent scratch packages. Never admitted to the timing matrix."""
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

out = Path(__file__).resolve().parent
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
root = target.parent / "counter-guests"
programs = {
    "dispatch_pricing": ["dispatchUsesRuntimeVariantThroughRootType", "callableRoutesAgreeWithDirectMultiDispatch", "patternFamilyPreservesDistinctSelectors"],
    "commercial_units": ["mixedUnitAndCurrencySuffixesComposeInBothDirections", "exactChargesRoundOnceAfterAggregation", "commercialSuffixCallsRetainValueClassifiers"],
}
for name in sys.argv[1:]:
    ecom = name in programs
    src = root / ("examples/without-reports" if ecom else "benchmarks/vm/rif-layout-control")
    dst = src.parent / ("probe-" + name)
    shutil.copytree(src, dst, ignore=lambda parent, names: [n for n in names if n == ".telos" and (Path(parent) / n).is_dir()])
    module = dst / "src" / ((name if ecom else "control") + ".telos")
    text = module.read_text()
    if ecom:
        text = text.replace("from universe.testing import test\n", "from universe.testing import test, bench\n")
        body = "".join("  " + fn + "()\n" for fn in programs[name])
        text += "\n@bench\nfn positiveControl() -> Unit {\n" + body + "}\n"
    else:
        text = (out / (name + ".telos")).read_text()
    module.write_text(text)
    cmd = [str(target / "archon-count"), "bench", "--toolchain", str(root),
           "--manifest-path", str(dst / "Archon.toml"), "--lib", "--offline", "--filter",
           "positiveControl", "--timeout", "0"]
    p = subprocess.run(cmd, cwd=root, capture_output=True, text=True, timeout=120,
                       env={**os.environ, "ARCHON_BENCH_CONTROL": "supervised"})
    record = dict(probe=name, source_sha256=sha256(text.encode()).hexdigest(), cmd=cmd,
                  status=p.returncode, stdout=p.stdout, stderr=p.stderr)
    with (out / "positive.jsonl").open("a") as f:
        print(json.dumps(record, separators=(",", ":")), file=f)
    print(name, p.returncode, p.stdout[-250:], flush=True)
    if p.returncode:
        print(p.stderr[:800], flush=True)
