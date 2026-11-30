# Verification blockers — 2026-11-30

Worktree: `/Users/altunhasanli/telos-lang/.worktrees/const-data`, branch
`feat/const-data`. Other agents are modifying the compiler and Universe.

## TOOLCHAIN-01 — stale development driver

Initial existing binaries (built 02:26 local time) rejected the current
Universe artifact with:

```
error[toolchain.selection.failed]: ... artifact validation error:
limit exceeded: unsupported semantic world schema
```

Rebuilt `archon` and `telos-cli` using
`RUSTFLAGS='' cargo build -p archon -p telos-cli`. Build succeeded.

## TOOLCHAIN-02 — canonical Universe publication incomplete

Rebuilt Archon still rejects the active artifact before checking package source:

```
error[toolchain.selection.failed]: ... canonical image error:
canonical publication is incomplete: bootstrap availability is missing
native binding proof for UnboundFamily
```

The Testkit runtime target was also attempted with the rebuilt Archon and failed at the same publication gate, before compilation or execution.

No change to the shared Universe artifact was made by the parser implementer.

## TOOLCHAIN-03 — source bootstrap panic

Attempted `target/debug/telos dev check --plain --diagnostic-detail compact
packages/telos-parser/src/parser.telos`. The driver panicked before checking
the package:

```
telos-semantic/src/declarations.rs:1317:13:
ordinary native Universe binding MethodFamily has no canonical source
declaration at universe:callable.family::MethodFamily
```

This is consistent with the concurrent callable migration. Do not patch
compiler/Universe files from this package task or infer that parser source is
semantically valid from bootstrap failure.

## Re-entry sequence

1. Confirm the current compiler and Universe publication agree.
2. Run Archon check for this package; classify every diagnostic.
3. Run the test target, fix language/source issues and implementation failures.
4. Add isolated capability fixtures for any compiler issue and record them as
   atomic tickets when reproducible.
5. Verify source/compiled-artifact parity.

## Checkpoint 2 recheck

Archon check was repeated and failed with the same TOOLCHAIN-02 publication
gate. The structured declaration and grammar changes are syntax-validated only.

## GRAMMAR-01 — result-only sum/behavior signature ambiguity

The current source syntax can resemble both a result-indexed variant and a
bodyless behavioral member. The parser preserves unresolved candidates instead
of relying on capitalization or semantic lookup. Resolve the authoritative
head grammar and add positive and negative conformance fixtures before assigning
a final variant/member category. This is an open frontend/design question,
not a confirmed compiler defect.

## GRAMMAR-02 — ratified frontend deltas

Independent fixtures under \`fixtures/ratified/\` reproduce existing Rust
syntax gaps for attached case/root behavior, primary class headers, and
labeled closures. Constructor default selection is accepted by the current
Rust syntax parser. Keep the ratified fixtures separate from the reference
corpus until the reference frontend closes these gaps.

## Checkpoint 3 — external gate persists

Reattempted Archon check, package test target, and isolated corpus consumer.
All three fail at canonical publication validation with missing native binding
proof for UnboundFamily. No semantic/runtime gate has been passed. See
`completion.md` for the remaining gate sequence.

## Checkpoint 4 — modular source and test root

The same external toolchain gate persists after the package reorganization.
The new constrained grammar-context architecture and 48 registered cases have
passed Rust source-syntax and local dependency/route structure checks only.
No native semantic analysis or test execution has occurred.

Interpolation fragments and type-member projection/list-expansion paths were
implemented, but require native tests. Result-only sum/behavior ambiguity,
normalized AST parity and residual lexical/static grammar edge cases remain
tracked in the coverage and completion ledgers.

## Checkpoint 5 — publication gate persists

Archon check and the runtime command were repeated after the independent grammar and differential changes. Both fail at the same UnboundFamily publication check. The Rust oracle generators reproduce 33 expression-tree and 228 logical-token expectations; this is not execution of the native comparison cases. The static syntax-shape audit is an additional source consistency gate, not a substitute for semantic checking.

Remaining design questions include result-only sum/behavior ambiguity and full static classifier grammar. Native correctness gates remain recorded in completion.md. Do not bypass the canonical toolchain check to hide this failure.
