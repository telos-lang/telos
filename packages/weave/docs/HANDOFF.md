# Handoff: finishing `packages/weave` (mechanical work)

The design and static review are done. What remains is edits that follow fixed rules, then a
compile-and-fix loop once Universe builds again. You do not need to make design decisions: when
something below says "stop and report", do that instead of improvising.

Read first: `probes/README.md` (current blockers and the probe kit that reproduces them), then `docs/DESIGN.md`, sections "What Universe must provide", "Static review, 2026-11-13"
and "Known risks on first compile". Nothing is committed. The whole package is untracked.

## House rules

- Cargo: `-j 2` and `RUST_TEST_THREADS=2`. Never run `cargo fmt`.
- Do not edit `packages/universe`, `telos-core` or any file outside `packages/weave`.
- Do not change a test's expected value to make it pass. If a test fails, fix the library or
  report the failure. The oracle-vs-VM case in `tests/src/compat_test.telos` is a probe: if it
  disagrees, report it as a finding about `isSubtype` or surface reflection.
- Every public Telos item keeps its `///` doc comment. Each new declaration needs one too.
- Do not commit unless the user asks.

## Part A: edits you can do now (no compiler needed)

A1. `README.md`
- Lines 13–14 and 83: `DESIGN.md` → `docs/DESIGN.md`. Line 83 is the layout table row, so also
  add a row `docs/HANDOFF.md   this file`.
- Lines 91–95, "Running" block: replace the four `telos dev run benchmarks/<name>.telos` lines
  and the `measure-memory.sh` line with:
  ```sh
  archon bench --bench intercept_overhead     # layer and aspect cost
  archon bench --bench dispatch_paths         # reflective send ladder
  archon bench --bench reflection_cost        # descriptor and mirror cost
  archon bench --bench memory_churn           # retention and drift
  packages/weave/scripts/measure-memory.sh memory_churn   # peak RSS, run from repo root
  ```
- If the README mentions `isSubtype(of:` with a `Mirror` argument, change it to
  `isSubtype(ofMirror:`. If it shows `type Ledger = protocol {`, change it to
  `protocol Ledger {` with newline-separated entries and no commas.

A2. `src/intercept/weaver.telos` lines 3–5 and `src/intercept/gate.telos` lines 3–6: the module
doc points to a section titled "Universe declarations weave needs". Change it to
`` `docs/DESIGN.md`, "What Universe must provide" ``.

A3. Check:
```bash
grep -rn 'DESIGN.md\|telos dev run\|Universe declarations weave needs' packages/weave | grep -v 'docs/DESIGN.md'
```
Every remaining hit must say `docs/DESIGN.md`.

A4. Re-run the static checkers in `scripts/check/`. They must print nothing, except that
`imports.py` prints the two known `universe.proxy` lines:
```bash
cd packages/weave && python3 -I scripts/check/unused.py && python3 -I scripts/check/missing.py
cd ../.. && python3 -I packages/weave/scripts/check/imports.py
```
`missing.py` also lists variant names declared inside `data X { … }`, for example `Closed` or
`Leaf`. Those are false positives; only a name used in a test, benchmark or example matters.

## Part B: compile-and-fix loop (only when Universe builds)

B0. Gate. Run this from the repo root:
```bash
./target/debug/telos universe ensure --state packages/universe/.telos --output artifacts/universe.telosc
```
If it still fails with `associated lookup lowering is not implemented`, stop: Part B is blocked
upstream. Report that and end. If it succeeds, rebuild the tools:
```bash
cargo build -j 2 -p archon -p telos-cli
```

B1. Stage the check bottom-up in a scratch copy, so that one layer's errors do not drown the
next layer's:
- Copy `packages/weave` to your scratchpad.
- In the copy's `Archon.toml`, point `testkit` at the absolute path `packages/testkit`.
- Trim the copy's `src/.telos` to `expose .errors`, `.support`, `.mirror`, `.dispatch`. Drop the
  `[tests]`, `[benches]` and `[examples]` tables.
- Run:
  ```bash
  target/debug/archon check --toolchain <repo-root> --manifest-path <copy>/Archon.toml --plain
  ```
- Fix errors in the **real** `packages/weave` files, re-copy, and re-check.
- Then add `.intercept` and `.testing`, then `.bench`. Last, run `archon check` on the real
  package.

B2. Fixing errors: use the risk list in `docs/DESIGN.md`. For each risk, the allowed local fix is
fixed in advance:

| Risk | Allowed fix |
|---|---|
| 1. `x is Arm::Result` does not refine | Stop and report. Do not add casts or `Dynamic`. |
| 2. Bodyless base-class member rejected | Give it a body that raises `Error("abstract: <name>")`. |
| 3. Absolute `weave.*` import rejected | Switch to a relative import (`from ..support import X`). |
| 4. `U` not inferred in `transforming` | Pass `U` explicitly at call sites in tests and the example. |
| 5. `P::Surface::Surface` not normalized | Stop and report the exact error. |
| 6. `Pack<>`/`Pack()` rejected | Use the spelling the error suggests. If it suggests none, stop and report. |
| 7. Bare field read in `impl` rejected | Prefix with `self.` |
| 8. `RingNode` `self` in init rejected | Make `_peer: Option<RingNode>`, start at `None`, and have the `peer` getter return `_peer.unwrapOr(self)`. |
| 9. Selector collision | Rename the newer overload with a distinguishing label, then update callers. |

Unused-variable or unused-import warnings: remove the item. Any other error: make the smallest
local fix that keeps the documented behavior. If none exists, stop and report the error text and
`file:line`.

B3. Run the suites. `tests/src/main.telos` registers all twelve; to run a subset, comment out
`harness.register` lines in a **scratch copy** only. Run in this order:
1. `mirror_test`, `compat_test`, `snapshot_test`, `reflective_test`, `dispatch_test`. These need
   no interception natives.
2. The rest. Each one needs `Invocation` natives and `Proxy`. If those still raise
   "not implemented yet" or `universe.proxy` is missing, record the suites as blocked and stop.

```bash
target/debug/archon test --toolchain . --manifest-path packages/weave/Archon.toml
```

B4. Run the benchmarks with `archon bench --bench <name>` for each of the four targets. Paste the
`##bench`, `##per-layer`, `##ratio` and `##retained` lines into a new `docs/BENCH-RESULTS.md`,
dated. Under them, compare against "Expected shapes" in `docs/DESIGN.md`, one line per bullet:
holds, fails, or not measurable. Do not tune code to match an expectation.

## Report back

- Part A: done or not, plus the checker outputs.
- Part B: the gate result. If you got past the gate, also list the files changed with one line
  of reason each, per-suite pass, fail or blocked with the decisive error line, and the path of
  the benchmark results file.
- Every "stop and report" you hit, with error text and `file:line`.
