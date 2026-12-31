# Execution checkpoints

> [T0235 — Track reusable Universe iteration capabilities](../../../../../tasks/closed/universe.iteration-capabilities.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


Local IDs, not canonical lifecycle IDs.

| ID | Deliverable / exit gate |
|---|---|
| RIT-C0 | Compatible compiler/Universe baseline; module selector exports/qualified and direct import, generic inheritance, protected/final, superclass projection, explicit leaf and inherited conformance probes |
| RIT-C1 | Cursor, IndexedCursor, StatefulCursor candidate; Pull/Unfold/IndexedSourceIter; exact types, super/init and lifecycle tests; verify stateful usefulness |
| RIT-C2 | Module functions and IterableSource; nine selectors, inference, exact result types, lazy/identity/nested Option tests, no Iterators |
| RIT-C3 | SequentialSource default sequentialCursor, SequentialIter projection, explicit Iterate, Grid/Vector const N; cyclic module evidence |
| RIT-C4 | Automatic source conformance and optional inherited-base evidence, design ratification and unique evidence replay; independently deferrable |
| RIT-C5 | Collection and adapter migration, one at a time, policy, exported identity and performance gates; module relocation only if compatible |
| RIT-C6 | Broader typed callable acceptance, projection reuse, separately approved derived constructors; dispatch gates |
| RIT-C7 | Integration, artifact, performance closeout; C4 either verified or explicitly deferred |

Source-first. Do not introduce Dynamic, unsupported default bindings,
special-case dispatch or runtime opcodes. C0 records baseline and reduces
failures to owning compiler layer. C1 verifies abstract bases and final hooks,
explicit leaf witness strategy and state replacement. C2 checks module
function ownership through imported selectors and module alias. C3 checks
default capability witness and projected generic superclass. C4 is separate
language-design work, not prerequisite for reusable cursors. C5 retains
optimized/native paths when measured or identity requirements warrant.
C6 does not silently accept callable objects as Function.

Record exact command, HEAD, relevant dirty diff, expected/actual output,
diagnostics, test counts, artifact version, perf environment. File/link
atomic blockers in docs/tasks; preserve negative evidence and unrelated
edits. Promote/link existing canonical programs before implementation.
