#!/usr/bin/env python3
"""Summarize completed samples and compare compatible successful checks only."""
from pathlib import Path
import json, re, statistics, datetime

e = Path(__file__).resolve().parent
repo = next(p for p in e.parents if (p / 'Cargo.toml').exists())
out = repo / 'docs/workflow/logs/opt/results/2026-12-08-archon-check-release-expanded.md'
old = e / 'previous-baseline.md'
names = ['ecom','cli','http','hypothesis','measure','testkit','nanoid','uuid','slotmap','weave','weave-composable-api']
legacy = {}
for line in old.read_text().splitlines():
    m = re.match(r'^\| `([^\x60]+)` \| `([^\x60]+)` \| (\d+) \| \*\*([\d,.]+) ms\*\* \| \*\*([\d,.]+) ms\*\*',line)
    if m:
        name,manifest,rc,c,w = m.groups()
        legacy[name] = (int(rc), float(c.replace(',','')), float(w.replace(',','')))
assert all(n in legacy for n in names), legacy
acq_file = e.parent/'acq-004-release-2026-12-07-235913/walltime/results.json'
acq = json.loads(acq_file.read_text())
acq_pkgs = {p['name']:p for p in acq['packages']}
results = {}
for n in names:
    p = e/'matrix'/n/'results.json'
    if p.exists():
        r = json.loads(p.read_text())
        assert len(r['packages']) == 1 and r['packages'][0]['name'] == n and not r['perf_reports']
        results[n] = r
if not results:
    raise SystemExit('No completed packages yet')
r = next(iter(results.values()))
assert all(x['archon_sha256'] == r['archon_sha256'] and x['universe_sha256'] == r['universe_sha256'] and x['source_commit'] == r['source_commit'] for x in results.values()), 'provenance mismatch'
def fmt(n): return '—' if n is None else f'{n:,.2f}'
def delta(before, after): return '—' if before is None or after is None else f'{(1-after/before)*100:+.2f}%'
def ratio(before, after): return '—' if before is None or after is None or after <= 0 else f'{before/after:.3f}×'
def successful_median(p,state):
    s=p[state+'_samples']
    return statistics.median(x['elapsed_ms'] for x in s) if s and all(x['returncode']==0 for x in s) else None
def elapsed(p,state):
    s=p[state+'_samples'];return statistics.median(x['elapsed_ms'] for x in s) if s else None
def codes(p,state):
    return ','.join(str(x['returncode']) for x in p[state+'_samples'])
rel_e = '../../../../plans/archon-check-performance-qualification/evidence/'+e.name
# results/ is under workflow/logs/opt; walk up three levels to workflow.
rel_e = '../../../plans/archon-check-performance-qualification/evidence/'+e.name
rel_acq = '../../../plans/archon-check-performance-qualification/evidence/acq-004-release-2026-12-07-235913'
lines = [
    '# Release `archon check` — expanded package benchmark',
    '',
    'Date: 2026-12-08',
    '',
    f'**Status:** {len(results)}/{len(names)} packages recorded. '+('Complete matrix.' if len(results)==len(names) else 'Partial matrix; unrecorded packages are not evaluated.'),
    '',
    '## Provenance and protocol',
    '',
    f'- Binary: `{r["archon_binary"]}`',
    f'- SHA-256: `{r["archon_sha256"]}`',
    f'- Source HEAD: `{r["source_commit"]}` plus uncommitted working-tree source. [Source diff]({rel_e}/source-code.diff), [source status]({rel_e}/source-status.txt), [build log]({rel_e}/build.log).',
    f'- Universe artifact SHA-256: `{r["universe_sha256"]}`.',
    f'- Host: `{r["host"]}`; compiler: `{r["rustc"]}`.',
    '- Build: `cargo build --release -p archon --features perf-observability -j 2`, using the preserved release target. No profiling requested in timed runs (observer off).',
    '- Each sample is a new process. Each package has a temporary isolated package/path-dependency closure. One state-cold sample clears sandbox-local .telos and target; three state-warm samples reuse those products. All runs sequential; no CPU-cache flushing.',
    '- Duplicate measure entry in request is deduplicated. No developer package state is deleted.',
    '- Invocation: `archon check --toolchain <worktree> --manifest-path <sandbox-manifest> --target-dir <isolated-target> --offline --plain`.',
    '- Earlier [full release baseline](2026-12-07-archon-check-release-baseline.md) used three cold and five warm samples, clearing target only. The historical comparison is descriptive (different compiler and source revisions, cold-state definition, sample counts, no baseline Universe hash); not a controlled A/B. The historical binary digest was recorded as `4231d58e7702a2b3ded9875cbf65acceaa18287d2e8523b74d41fdae8a3233c1`.',
    '- Four common packages also compared with the [post-ACQ-004 release certification]('+rel_acq+'/COMPARISON.md) (3 cold / 5 warm, same isolated-state harness). Same Universe digest: '+str(acq['universe_sha256']==r['universe_sha256'])+'. Source revisions include local changes. Compare medians only for successful runs; failure timings are not successful-check speedups.',
    '',
    '## Comparison with previous full release baseline',
    '',
    'Milliseconds; positive reduction = faster. All new warm medians use three samples. Cold is a single measurement, not a dispersion estimate.',
    '',
    '| Package | Previous rc | Current cold / warm rc | Old cold | New cold | Cold reduction | Old warm | New warm | Warm reduction | Warm speedup |',
    '|---|---:|---|---:|---:|---:|---:|---:|---:|---:|'
]
for n in names:
    old_rc,c,w = legacy[n]
    if n not in results:
        lines.append(f'| {n} | {old_rc} | pending | {fmt(c)} | — | — | {fmt(w)} | — | — | — |')
        continue
    p = results[n]['packages'][0]
    nc,nw = elapsed(p,'cold'),elapsed(p,'warm')
    sc,sw=successful_median(p,'cold'),successful_median(p,'warm')
    compare_c= c if old_rc==0 else None
    compare_w= w if old_rc==0 else None
    lines.append(f'| {n} | {old_rc} | {codes(p,"cold")} / {codes(p,"warm")} | {fmt(c)} | {fmt(nc)} | {delta(compare_c,sc)} | {fmt(w)} | {fmt(nw)} | {delta(compare_w,sw)} | {ratio(compare_w,sw)} |')
lines += ['', '## Comparison with latest post-ACQ-004 release certification', '', '| Package | State | Prior successful median | Current successful median | Reduction | Speedup |', '|---|---|---:|---:|---:|---:|']
for n in names:
    if n not in results or n not in acq_pkgs: continue
    for st in ('cold','warm'):
        b=successful_median(acq_pkgs[n],st);c=successful_median(results[n]['packages'][0],st)
        lines.append(f'| {n} | {st} | {fmt(b)} | {fmt(c)} | {delta(b,c)} | {ratio(b,c)} |')
lines += ['', '## Raw samples and diagnostic evidence', '', '| Package | Cold ms (rc) | Warm ms (rc) | Warm MAD (successful only) | Raw evidence |', '|---|---|---|---:|---|']
total=passed=0
for n in names:
    if n not in results: continue
    p = results[n]['packages'][0]
    s1,s2=p['cold_samples'],p['warm_samples']
    total += len(s1)+len(s2);passed += sum(s['returncode']==0 for s in s1+s2)
    def seq(s): return ', '.join(f'{x["elapsed_ms"]:,.2f} ({x["returncode"]})' for x in s)
    mad=p['warm_summary']['mad_ms']
    lines.append(f'| {n} | {seq(s1)} | {seq(s2)} | {fmt(mad)} | [JSON and stdout/stderr]({rel_e}/matrix/{n}/) |')
lines += ['',f'**Successful commands:** {passed}/{total}.', '', '### Diagnostics for non-zero commands', '']
failed=[]
for n,r in results.items():
    p=r['packages'][0]
    for st in ('cold','warm'):
        for s in p[st+'_samples']:
            if s['returncode']!=0:
                failed.append(n)
                f=e/'matrix'/n/n/f'state-{st}-{s["index"]:02d}.stderr.log'
                txt=f.read_text().splitlines() if f.exists() else []
                lines += [f'- {n}, {st} {s["index"]}, exit {s["returncode"]}: [stderr]({rel_e}/matrix/{n}/{n}/{f.name})'+(' — '+next((t.strip() for t in reversed(txt) if t.strip()),'') if txt else '')]
if not failed: lines.append('No failures in completed samples.')
lines += ['', '## Interpretation', '', '- Cold Ecom includes path dependency rebuild/admission work; historical baseline did not clear all package-local state. Do not infer a cold regression from these two protocols without a matched A/B.', '- Nanoid previously exited 65; if it succeeds now, report the status change, not a speedup versus failure latency.', '- Warm historical comparisons include the cumulative compiler changes since the previous log. The ACQ-004 comparison is more recent for its four workloads. Neither isolates an individual optimization.', '- Full release regression suite is outside this timing-only exercise. No commit/push and no deletion of existing compiler incremental targets.', '']
out.write_text('\n'.join(lines))
print(out, f'{len(results)}/11 packages; {passed}/{total} successful commands')
