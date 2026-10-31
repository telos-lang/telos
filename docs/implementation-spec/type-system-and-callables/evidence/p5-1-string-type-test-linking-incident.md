# P5.1 incident: Universe type-test dependency duplication

## Scope and invariant

P5.1 migrates eligible semantic membership checks to compiler-owned `is`.
Runtime dependencies must retain their canonical target, product, timing,
source span, and producer evidence without publishing duplicate obligations.
Linker duplicate detection must remain intact unless its owning contract is
amended.

## Reproducer

In `packages/universe/src/scalar/string.telos`, temporarily change the guard in
`String.==(_ other: Dynamic)` from `Substring.hasInstance(other)` to
`other is Substring`. `Substring` is a non-generic class; `other` is explicitly
`Dynamic`. Run `language::strings_text_model::substring_slicing` with a fresh
temporary Universe artifact and state directory. The unchanged guard passes
the same test using the existing strict-validated artifact.

The isolated rebuild failed before running the test:

```text
canonical Universe linking failed: duplicate runtime dependency obligation from universe:scalar.string to universe:text.substring at CopyRange { start: 2365, end: 2383 }
```

The temporary artifact and log are under `/tmp/telos-p51-string.m5aBg6/`.
The guard was restored and the focused test passed again. The tracked Universe
artifact was not refreshed by this experiment.

## Evidence and decision needed

`RuntimeDependencyRequirement::obligation_key` in `telos-modules/src/linker.rs`
excludes the observation producer; executable finalization rejects repeated keys.
An instrumented isolated rebuild captured **two identical records**, both from
`CompilerGeneratedRead`, targeting the `Substring` binding in `text.substring`
with product `SourceInitializedValue` and timing `DuringModuleInitializer` at
the same source span. `runtime_metadata_type_requirements` appends type-test
class reads to `contextual_receiver_requirements`; unlike metadata-owner edges,
those reads are not locally joined. The full output is in
`/tmp/telos-p51-string.m5aBg6/duplicates.log`. The temporary instrumentation
and infix guard were removed after the run.

The owner chose to join identical records while preserving distinct provenance
and the linker check. A correction that joined identical type-test class reads
within `runtime_metadata_type_requirements` passed a focused unit test but did
not fix the isolated Universe rebuild. It was removed along with its test.

A subsequent diagnostic-only rebuild recorded the same requirement in both
`semantic.generated_runtime_requirements` and the result of
`runtime_metadata_type_requirements` at the final failing join. Its output is
in `/tmp/telos-p51-string.m5aBg6/origins.log`. Both records have the same
`CompilerGeneratedRead` provenance and all other fields match. The temporary
logging and infix guard were removed.

The same nontrivial failure survived one serious correction. Under the
repository escalation protocol, an adviser must determine which collection owns
the cross-stage join and how to prove it preserves distinct provenance and
availability before another corrective attempt. Then restore the infix guard
and rerun the isolated Universe rebuild and String/Substring equality tests.
