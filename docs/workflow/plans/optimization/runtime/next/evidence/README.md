# Initial investigation record

This directory preserves the original pre-repair audit. See [Priority 0](../priority-0/README.md) for the later implementation and release runs. The historical label extraction below applies to the separate-array design. Use [audit.py](../priority-0/audit.py) for the current source.

The study began with [execution status](../../execution/STATUS.md), [priorities](../../execution/analysis/priority-model.md), [Ecom traces](../../execution/analysis/ecom-source-to-runtime-traces.md), [cache and fallback decisions](../../execution/architecture/invalidation-and-fallback-model.md) and the [benchmark matrix](../../execution/verification/benchmark-matrix.md). I followed their evidence into the post-Weave records, later intrinsic work, current spec, compiler, prepared chunks, dispatch, heap, reactor and benchmark driver. Graph search located `run_until_inner`. Each implementation claim comes from the working source.

The requested directory is the existing `consolidation-candidate` worktree. The checked-out ref was `candidate/foundational-consolidation-20261216`. No local or remote-tracking branch named exactly `consolidation-candidate` was present. I made no branch change. The checkout had extensive staged, unstaged and untracked work, including changes to bytecodes, dispatch, typing, Archon, Universe and Ecom. [sources.csv](sources.csv) fingerprints selected files at review time. It is a drift detector, not a restorable build snapshot. No release binary was present at `target/release/archon`. The conclusions are source findings, historical measurements and derived estimates. No build, benchmark, test or runtime modification was made.

## Raw evidence and interpretation

| File | How to read it |
|---|---|
| [label-audit.csv](label-audit.csv) | Source revision, variant count, mismatches and digest of `telos-core/src/bytecode.rs`. The last row is the working copy. |
| [label-map.csv](label-map.csv) | Only the mismatched indices. Translate from displayed label to actual indexed variant. Identity mapping outside the listed range. |
| [rank-00-opcodes.csv](rank-00-opcodes.csv) | Every printed single-opcode row in [the receipt](../../../../../logs/planning/optimization/program/evidence/post-weave/rank-00-opt.compile.qualification-baseline-opt.runtime.ecom-attribution.md). Raw count divided by 50,000 includes setup amortized over the items. |
| [rank-00-pairs.csv](rank-00-pairs.csv) | Top 20 reported adjacent pairs per workload. Their absence from this table does not imply zero. The two axes use the same label table. |
| [counter-audit.csv](counter-audit.csv) | Static inventory of send, callable, frame, product, safepoint, heap, route and bilateral fields. Writer locations are relative to `telos-core/src`. A printed zero requires a positive control before interpretation. |

### Recheck the labels against a later checkout

The following read-only calculation uses the explicit index match rather than the order of the enum declaration. Run it at the repository root. It stops if coverage or uniqueness changes. With a redesigned bytecode definition, inspect the new producer before interpreting an empty result.

```python
from pathlib import Path
import re
import subprocess

path = "telos-core/src/bytecode.rs"
for rev in ("7c441349ce", "d925e0c99", "c934dd3a5", "HEAD", "worktree"):
    source = (Path(path).read_text() if rev == "worktree" else
              subprocess.check_output(["git", "show", f"{rev}:{path}"], text=True))
    names = re.findall(r'"(\w+)"', source.split("BYTECODE_NAMES:")[1].split("];")[0])
    body = source.split("pub fn index(&self)", 1)[1].split("pub fn name(", 1)[0]
    arms = re.findall(r"^\s+Bytecode::(\w+)[^\n]*?=> (\d+),", body, re.M)
    actual = {int(i): name for name, i in arms}
    assert len(arms) == len(actual) == len(names) == len(set(names)) > 0
    assert sorted(actual) == list(range(len(names)))
    assert set(names) == set(actual.values())
    diff = [(i, s, actual[i]) for i, s in enumerate(names) if s != actual[i]]
    print(rev, len(names), len(diff), diff)
```

Check that `opcode_stats::record` still uses `opcode.index()` and each dump still uses `BYTECODE_NAMES`. Reconstruct **historical** rows from their own revision even after a label fix. Each pair requires the same closure and consecutive IPs. This is evidence of adjacency, not a proof of CFG legality or selected method identity.

### Recheck writer coverage and numerical controls

For each field declared in the eight groups, compare the `dump_summary` references with `vm_counter!` calls and direct increments, assignments or map updates outside `runtime_counters.rs`. Search all missing names individually to catch aliases and multiline sites. The original field inventory includes 50 candidate-written fields and 30 without a writer. The four principal callable activation fields have no outside occurrences in either the working source or `c934dd3a5`. The following queries isolate the most consequential cases.

```sh
fields='exact_live_family_activation|pattern_family_activation|bound_method_activation|method_family_activation|source_frame_pushes|source_returns|gc_collections|gc_total_ns'
rg -n "$fields" telos-core/src
git grep -n -E "$fields" c934dd3a5 -- telos-core/src
rg -n 'set_execution_control|invoke_v2_entry_in_vm|run_v2_direct_target' archon/src/cli.rs
rg -n 'intrinsic_batching_allowed|wrapper_elision_is_legal' telos-core/src/vm/runtime_intrinsic.rs
```

I counted the `site` records in the historical [legacy inventory](../../../../../logs/planning/optimization/runtime/intrinsics/evidence/m6-legacy-ecom-inventory.txt) and [M6 inventory](../../../../../logs/planning/optimization/runtime/intrinsics/evidence/m6-current-ecom-inventory.txt). The former has 96 additions, 10 subtractions, 14 floor divisions, 8 remainders and 24 multiplications. The latter contains only 24 multiplications. This 128-site difference confounds elapsed-time comparisons. These are static sites across the artifact. Neither inventory reports how often a site executed or what is in today's build.

To reproduce the source arithmetic behind the [workload oracles](../measurement.md), let `q,r` be the quotient and remainder of `7i / 40`. Exactly 4,875 of 10,000 values round upward, including 125 of the 250 ties. The implied second HalfEven comparison count is 5,250. Multiplying `40,000 + 5,250` by the five measured invocations gives 226,250. Each pricing block of ten processes amounts 1000 through 1090 in increments of ten and discounts each by 10%, yielding 9,405. Check those values independently of elapsed time.

## Checks on this record

The label calculation reproduced all 28 mismatches on all five snapshots. Each of 51 single-opcode rows and 40 pair rows matched its cited receipt line, and the two instruction totals reconciled exactly. The listed writer locations contain their named fields. The arithmetic checks reproduced both pricing totals, the fiscal sum and tie counts. Of 93 selected source and evidence files, 43 differed from the recorded HEAD. Check the digests before relying on line references in a later checkout.

## Pending evidence

A new release profile, per-site getter identity, matched unrestricted driver, actual control denials, method metadata cost, measured Family activations, materialization reasons, host allocator samples, completed GC pauses and latency tails all remain unmeasured here. [The plan](../README.md) gives a decision for each outcome. This record does not change the previous plan, its tickets or historical results.
