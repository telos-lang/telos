# Probe evidence: index and cross-cutting findings

Evidence for the structural-type probes in [`../`](../README.md), run at commit `575b7e6ad` on the current worktree. One report per probe file, plus raw data.

This directory does not change the probe specs, the ratified specs, or any decision. Probe files still say `Result: not run`; the results are here. Nothing is committed.

## Reports

| Report | Probe file | Overall status |
|---|---|---|
| [01-pack-levels.evidence.md](01-pack-levels.evidence.md) | 01 | Blocked by naming (`CompletePack` etc. unresolved) and parse |
| [02-call-shapes.evidence.md](02-call-shapes.evidence.md) | 02 | Element reading confirmed; callable rest spellings rejected |
| [03-tuple-and-pack.evidence.md](03-tuple-and-pack.evidence.md) | 03 | Literal conversion rejected; spread sources differ from spec |
| [04-lane-subtyping.evidence.md](04-lane-subtyping.evidence.md) | 04 | Tuple/record lane rule holds; Pack rows partly blocked |
| [05-product-surfaces.evidence.md](05-product-surfaces.evidence.md) | 05 | Label collisions as predicted; unknown labels unchecked |
| [06-reification-and-descriptors.evidence.md](06-reification-and-descriptors.evidence.md) | 06 | `List<Int>` not reified; `is` validates elements |
| [07-rest-dispatch.evidence.md](07-rest-dispatch.evidence.md) | 07 | Rest-overlap soundness hole refuted for the shapes tested |
| [08-never-and-unit.evidence.md](08-never-and-unit.evidence.md) | 08 | No `Never` collapse; two `Unit` subtyping claims fail |
| [09-records-and-rows.evidence.md](09-records-and-rows.evidence.md) | 09 | Record order observable; retired names not enforced |
| [10-iteration-and-indexing.evidence.md](10-iteration-and-indexing.evidence.md) | 10 | Index counts both lanes; `Pack` lacks `count`, `each`, etc. |
| [11-decidability.evidence.md](11-decidability.evidence.md) | 11 | Expansive inheritance accepted (open soundness question); recursive alias crash |
| [12-wider-coherence.evidence.md](12-wider-coherence.evidence.md) | 12 | Narrowing against `Dynamic` accepted; most items B-gated |
| [13-usage-sketches.evidence.md](13-usage-sketches.evidence.md) | 13 | All sketches fail to compile; failures match the gap list |
| [14-proto-core.evidence.md](14-proto-core.evidence.md) | 14 | `Proto` library absent; two internal errors and a compile bug |
| [15-proto-surfaces.evidence.md](15-proto-surfaces.evidence.md) | 15 | Not testable: proto syntax does not parse |
| [16-proto-sketches.evidence.md](16-proto-sketches.evidence.md) | 16 | Sketches only; do not compile |

## Highest-value findings

Ranked by how much they change what the next architectural step should assume.

1. **Expansive inheritance and multiple instantiation are both accepted** (DC-03, DC-04). The Kennedy–Pierce risk combination is present. The DC-03 derivation was not traced; this is an open soundness question. See [11](11-decidability.evidence.md).
2. **Rest-route soundness hole (RD-01 to RD-03) is refuted for these shapes.** The checker rejects the overrides at `Child` with `type.override.incompatible`. The spec's "unsound today" claim does not hold for them. See [07](07-rest-dispatch.evidence.md).
3. **`dev check` and the artifact build disagree.** RD-07 (two rest families under one base) passes `dev check` and fails `compile` with `class.duplicate_rest_family`. Recorded in [07](07-rest-dispatch.evidence.md).
4. **Internal-error paths on recursive structural types.** DC-05_1 and PC-13 exit 70 with `semantic update blocked: SuppressedDependency`. PC-16_1 exits 4 with `canonical publication is incomplete: non-exportable internal form`. II-01 exits 4 with `complete type pack node has wrong entry kind`. See [11](11-decidability.evidence.md), [14](14-proto-core.evidence.md), [10](10-iteration-and-indexing.evidence.md).
5. **Spread sources.** `*Pack(...)` and `***[1]` are runtime errors; `**` accepts tuple, record and map sources. `ARG-PACK` as written does not match the code. See [03](03-tuple-and-pack.evidence.md).
6. **`Unit` is not a subtype of `(*: Int)` or `(...)`** (NV-04), although the spec says it is. See [08](08-never-and-unit.evidence.md).
7. **Record iteration order is observable** (RR-01): `keyAt(0)` differs for equal records. See [09](09-records-and-rows.evidence.md).
8. **Narrowing a `Dynamic` parameter in an override is accepted** (WC-08), while a bound narrowing is rejected (DC-01). Inconsistent override rules. See [12](12-wider-coherence.evidence.md).
9. **Products: unknown and wrong-typed labels are not statically checked** (PS-03, PS-04, PS-06). `(x: "s").x` passes a `-> Int` return. See [05](05-product-surfaces.evidence.md).
10. **Reification.** `List<Int>` is erased at runtime (SR-03). The handoff's belief is false for this build. See [06](06-reification-and-descriptors.evidence.md).
11. **Retired names are accepted** (RR-08): `CompleteTypePack`, `RecordFields` compile in user code.

## Environment problem found while running (and its workaround)

- **`C.new()` does not work on user classes in this build**: `<class C> does not understand 'new()'`. `C()` works. This happens in both `telos dev run` (checked, ~1m29s, exit 70) and the artifact path. Fixtures under `telos-core/tests/fixtures` use `.new()`, so either a regression or a fixture/Universe mismatch. Not diagnosed. Many probes are affected (12 blocks in the source, plus TP-01). The affected blocks were rerun with `()` and are marked `_nw` in the reports.
- **`dev` cost**: every `telos dev check` / `dev run` recompiles the Universe from source (~1m30s–2m30s each, measured). The probes were run through the artifact pipeline (`telos universe ensure` once, then `check`/`compile`/`run` per block). Six `dev` spot checks were run. Agreement with the artifact path: RD-07 `dev check` passes (exit 0); RD-01 `dev check` rejects (exit 65 vs artifact exit 3, same outcome); DC-03 `dev check` accepts (exit 0); TP-06_2 `dev run` gives the same runtime miss on `[_]`. Not captured: II-01 `dev run` exits 70 but its log has no diagnostic text (`raw/dev/10_II-01_1.run.log`), so only the artifact message is recorded. RD-06 `dev run` exits 70 from the original `.new()` form, the same instantiation failure as above.
- **Package-root marker**: the root `.telos` must be a *file* (the package root module). Empty file works.

## Not run, and why

- **B-gate probes** (`surfaces`, `proto`, `interception`, `descriptors`, `reify`, `dispatch`): the features are absent, so the source does not compile. Each is recorded with its actual diagnostic (mostly `syntax.unrecognized_token`, `unresolved name`, or `unresolved type`). None is a runnable test.
- **Two-module probes** (WC-02, WC-03, WC-04, PF-13 and the `// module a/b` blocks): not built. The harness supports one module per package. Gate B(surfaces) in any case.
- **P-gate (paper) probes** (CS-P1, SR-05, SR-06, RR-P1, TP-P1, PL-P1, DC-P1, LS-05, DC-09, PS-12 and others): desk only; no result here.
- **Desk-side claims** in the reports are only where the probe's own gate was C.

## Raw data

- [`raw/results.json`](raw/results.json), [`raw/results2.json`](raw/results2.json): one record per block (source, `check` / `build` / `run` stdout, stderr, exit, timing).
- [`raw/rowresults.json`](raw/rowresults.json): matrix-row variants (LS-01..04, TP-01, NV-04, II-04).
- [`raw/nwresults.json`](raw/nwresults.json), [`raw/nwresults2.json`](raw/nwresults2.json): `.new()` → `()` variants.
- [`raw/blocks.json`](raw/blocks.json), [`raw/rowblocks.json`](raw/rowblocks.json): the block extraction.
- [`raw/dev/`](raw/dev/): `dev check` / `dev run` spot-check logs (see the caveat on `10_II-01_1.run.log`).
- [`raw/*.py`](raw/): the extraction, runners, and report generator used.

The record count is 268 across the JSON files. This includes superseded TP-01 original rows (kept in the raw data, omitted from reports).
