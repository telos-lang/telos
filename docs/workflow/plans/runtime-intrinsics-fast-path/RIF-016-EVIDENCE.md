# RIF-016 — Canonical-domain publication and remaining provenance gate

## Implemented

Selected call lowering publishes Guaranteed { shape, basis: CanonicalDomain } only when the existing exact canonical callable binding independently proves its unary receiver domain, and the proven call boundary, attribute/interception, specialization, caller-authority and environment gates all pass. Four Float-owned getters, Bool.not and twelve Char-owned getters/predicates have this qualification. Number-owned typed Float arms, Int operations and structural storage operations stay guarded. No new portable schema or representation tags are introduced.

The compiler emits RuntimeIntrinsic without a normal miss continuation. Portable semantic rows retain the explicit basis. Artifact admission checks exact callable identity, operation, shape, coverage, authority, authenticated Universe anchor and opcode/proof agreement. The VM publishes the same result as the guarded lane.

## Important distinction: domain versus operand provenance

A callable's canonical domain is necessary but not sufficient to establish the physical representation of an arbitrary operand in a source-free executable. The existing stack validator validates stack height and control flow, not the type or tag of every producer. The package hostile-mutation fixture demonstrates this concretely: a well-formed FloatIsFinite canonical proof attached to a Nil producer is accepted by the metadata validator. A direct invocation of the unconditional runtime handler with the corresponding non-Float operand rejects it, preserving the stack.

Consequently the unconditional opcode retains the physical tag/depth check in release builds. It has no normal fallback edge; an invalid operand is an internal representation invariant error. This is a conservative intermediate implementation, not fulfillment of RIF-016's zero-guard performance target. The unchecked extraction helpers remain unused for these sites.

Removing that last check requires independently establishing operand-domain membership at each opcode use. The next design must cover parameter admission (including host and native entry), instruction producers, local/upvalue aliasing, branch merges, resumed frames, wrappers/existentials, and formal source-free verification or explicit runtime boundary checks. A portable canonical callable row alone cannot serve as that certificate. Do not silently substitute a producer/range proof under the CanonicalDomain label.

## Verification

- Float unary selected-getter differential: passed, all four operations compared with both explicitly guarded and generic execution across IEEE edge values; unconditional opcode emitted and no cold Invoke block.
- Bool/Char immediate differential: passed, all thirteen operations compared with both explicitly guarded and generic execution across Unicode and Boolean edge values; unconditional opcode emitted.
- Float source-free package: passed, four unary Guaranteed rows and eight guarded Number-owned binary rows with corresponding opcodes.
- Bool/Char source-free package: passed, thirteen Guaranteed rows/opcodes, source removed before load, exact result and counter parity.
- Direct VM wrong-carrier regression: passed, Int, None and Some operands rejected for canonical Float/Bool/Char sites without modifying the operand window; wrong shapes and Int canonical-immediate proofs rejected.
- Package hostile admission matrix: passed, canonical Float domain accepted, wrong shape, forged Int guarantee and opcode/proof mismatch rejected.

## Remaining

Independent producer/domain-membership proof or equivalent checked activation boundary; release-mode guard elimination; hostile operand-provenance rejection before execution; optimized assembly and guarded/unconditional timing on a quiet machine. Keep the RIF-016 ticket open and do not claim the M11/M6 performance gates are closed.
