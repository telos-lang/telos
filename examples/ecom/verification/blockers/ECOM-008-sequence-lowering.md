# ECOM-008 — Valid contextual sequence literal previously lacked lowering evidence

- Priority: P1
- Status: Previously observed; retest required
- Owner area: Compiler / lowering
- Audit revision: `9c848a004` (plus local ecom changes)
- Evidence method: source inspection and explicitly identified historical observations; no new execution

## Evidence and impact

Earlier query fixture compilation emitted compiler.missing_sequence_literal_lowering; explicit List construction was substituted to retain the intended values. The current compiler still has fail-closed checks for missing evidence, but their existence does not establish this old failure persists.
Evidence: ecom README historical note; `telos-core/src/compiler/lib/expr.rs` around 2011–2163; `telos-core/src/diagnostics/compiler.rs` maps MissingSequenceLiteralLowering. Contract: `docs/spec/lang/collection/sequence-literals.md`.
Affected: original query fixture and future contextual collection workloads.

## Minimal probe or reproduction target

```text
let values: List<Int> = [1, 2, 3]
```

The probe is a proposed reproduction target, not a newly executed result. Imports/context may need to be supplied in an isolated package.

## Resolution / closure criteria

First rerun a minimal contextual sequence and then restore the original query shape in an isolated fixture. Establish semantic sequence-family/element evidence and pass it through lowering. Confirm exact runtime contents; the negative case must not be a compiler-internal failure. Close only with a fresh run.
