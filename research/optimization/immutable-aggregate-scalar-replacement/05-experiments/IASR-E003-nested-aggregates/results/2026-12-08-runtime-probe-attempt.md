# E003 runtime probe attempt — INCONCLUSIVE

Date: 2026-12-08.
Live checkout: feat/const-data at HEAD 89fa9338f45d5be29527602568db8453853e3abb with unrelated dirty work preserved.

## Objective

Execute the nonzero nested-offset fixture with ProductOptimizationMode enabled and disabled without modifying production source or the checked-in test suite.

## Probe

A small ignored path-dependent Rust probe was created under:

    .artifacts/iasr-e003-probe/

It used ProgramCompiler::compile_entry_selection(EntrySelection::Inline(...)), set VM.product_optimization_mode explicitly and intended to report nestedSecond/nestedFirst for both modes.

The first isolated build exposed a probe-only Cargo feature-unification mismatch: mio::unix required os-ext. The probe manifest, not the Telos workspace, was amended to request mio os-ext.

The corrected build completed telos-core and the probe. On execution, Telos reported that compiler producer fingerprints for the shared artifacts/universe.telosc had changed and attempted an incremental Universe refresh.

The probe was terminated immediately because this research task must preserve concurrent Universe authority and may not replace the shared artifact.

## Provenance safeguard

After termination:
- artifacts/universe.telosc SHA-256: 1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8
- artifact mtime: 2026-12-08 08:23:41 +0300
- artifact size: 42,848,583 bytes

The artifact mtime predates the probe, so this attempt did not replace the canonical Universe artifact.

packages/universe/.telos/sources.idx had a recent 2026-12-08 11:04:03 +0300 mtime after the aborted refresh attempt. It was left untouched; no claim is made about its prior bytes.

The isolated probe target directory grew to 9.7 GB. Because that directory was created solely by this probe and did not pre-exist, only that exact .artifacts/iasr-e003-probe/target directory was removed. The small probe source/manifest remain for reproducibility.

## Result

INCONCLUSIVE. No Telos fixture result was produced, so this is not runtime evidence for or against IASR-F045.

The source-level coordinate inconsistency remains SOURCE-CONFIRMED. Runtime qualification must use a provenance-safe execution environment: either an isolated copy of matching Universe artifact/state or an already-authoritative compiler/runtime whose producer fingerprints match the preserved Universe. Do not rerun the current probe against shared Universe state.
