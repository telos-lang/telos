# Telos semantic audit

**In progress, 2026-12-29 UTC.** The current Rust relation engine can
prove a false Record subtype and disprove an intersection's inclusion in
its own factors. Two consumers agree on the wrong intersection result.
Equal type values can occupy different entries in an IndexedDict. In the
self-hosted library an isolated solver run returned contradictory bindings
and a warm query retained a proof after its only assumption disappeared.

The [build and reproduction record](evidence/README.md) identifies the
dirty checkout, input trees, binaries and fresh Universe. Both standalone
Archon commands stopped with the [same eight diagnostics](evidence/package.txt)
before the package consumer ran. All package execution evidence below is
from extracted components. No claim of package readiness follows from it.

## Findings

| ID | Consequence | Strongest evidence |
|---|---|---|
| [SA-01](rust-relations.md#sa-01-a-true-key-disappears-from-its-own-singleton-domain) | Losing singleton membership admits incompatible Records for all four key kinds. | Checked construction, substitution, standalone graph and semantic-world replay. Source reachability open. |
| [SA-02](rust-relations.md#sa-02-a-meet-fails-to-project-to-either-operand) | Failed sufficient searches produce definitive false answers. | Finite oracle, cache replay, constants and VM. |
| [SA-03](rust-relations.md#sa-03-unit-identity-depends-on-direction) | Unit fails subtyping toward its exact inhabitant's type. | Rust kernel and bounded equality. |
| [SA-04](rust-relations.md#sa-04-equal-type-values-produce-different-hashes) | An equal key misses in IndexedDict and reinsertion creates a second entry. | Rust kernel, constants and VM in both insertion orders. |
| [SA-05](rust-relations.md#sa-05-required-never-fields-behave-differently-across-products) | A required Never field fails to make the Record a bottom type. | Rust kernel, VM and extracted package evaluator. |
| [SA-06](self-hosted.md#sa-06-the-solver-returns-unequal-bindings-for-equal-variables) | `Solved` can violate a submitted equality. | Package solver under two relation implementations. |
| [SA-07](self-hosted.md#sa-07-the-first-lower-bound-determines-whether-a-solution-exists) | Reversing two compatible lower bounds changes the result. | Package solver, separate Rust controls. |
| [SA-08](self-hosted.md#sa-08-generic-call-checking-forgets-the-callback-label) | Dropping a callback label turns an open obligation into success. | Package type round trip and generic call. |
| [SA-09](self-hosted.md#sa-09-a-blocked-competitor-disappears-from-overload-selection) | An unresolved competitor permits a unique selection or NoMatch. | Package overload helper. |
| [SA-10](self-hosted.md#sa-10-body-products-can-record-an-expected-type-without-support) | The checker can record the expectation for an unsupported expression. | Source inspection. Library build blocks integration. |
| [SA-11](proofs-and-reuse.md#sa-11-a-cached-proof-outlives-its-sole-assumption) | An input list mutation leaves a stale positive decision. | Warm versus cold, direct and proof queries in the package fixture. |
| [SA-12](proofs-and-reuse.md#sa-12-readers-can-change-the-premises-of-a-retained-proof) | Reading a proof exposes mutable premise storage. | Package relation proof arena, same ID before and after mutation. |
| [SA-13](proofs-and-reuse.md#sa-13-a-caller-can-erase-an-invalidation-dependency) | Buffer reuse can prevent eviction on a module change. | Package query runtime and an unaffected input-list control. |
| [SA-14](rust-relations.md#sa-14-a-closed-identity-application-fails-at-a-return-boundary) | A function cannot return an `Id<Int>` parameter as Int. | Source diagnostic, call controls and runtime reflection. First missed reduction open. |

The [coverage review](coverage.md) compares all fifteen adversarial package
cases with their assertions. The [law index](law-index.tsv) tracks 408
rules. Fifteen have counterexamples, ten have sampled controls and fourteen
are used as context. The other 369 are open. Several laws can describe one
defect. These counts measure the scope of review.

## Next audit pass

1. **Follow positive authority first.** Trace admitted singleton key
   domains through source formation, substitution and artifact import.
   Check what can consume the false Record proof. Determine which library
   callers retain aliases to evidence and which checked products consume
   an invalid solution.
2. **Separate reduction from relation search.** Capture the definition and
   actual type node at the SA-14 return check. Independently follow a false
   SA-02 refutation into coverage, narrowing and overload exclusion. Retain
   blockers, cancellation and budget exhaustion as distinct controls.
3. **Verify publication and reuse.** Follow a generic solution and its proof
   into a snapshot. Compare cold, edited, undone and source-denied imports.
   Check that evidence belongs to the same declarations, scope and world.
4. **Resume package integration when buildable.** Use the unmodified
   consumer first, then the [remaining package gates](coverage.md#what-the-package-gates-still-need).
   The isolated runs cannot replace those gates.

Related open work includes [T0232, type operations and reflection](../../tasks/open/lang.type-operations-and-reflection.md)
and [T0233, stable Tuples](../../tasks/open/lang.stable-tuples-qualification.md).
Their workflow identifiers are separate from language law IDs. No
implementation, ticket transition, release gate or source-denied
certification was undertaken.

## Scope

The first question is whether a consumer can trust both signs of a subtype
decision. A positive answer permits a value to cross a boundary. A negative
answer can exclude a candidate, discard a case or reject a valid program.
Both need evidence. A failed search alone establishes neither.

The audit covers the production Rust engine in `telos-semantic` and the
self-hosted library in `packages/telos-semantic`. Track the first consumer
that can observe a discrepancy. Expand into the compiler, VM, package facade
or editor when that consumer needs a separate check. Keep proposed remedies
here until the owning work is authorized. This directory changes no language
rule, ticket status or product code.

## Where the decision becomes authoritative

| Boundary | Rust engine | Self-hosted library | What to compare |
|---|---|---|---|
| Formation | [Checked rows](../../../../telos-semantic/src/types/store.rs#L3710) and [semantic type identity](../../../../telos-semantic/src/types/type_form_identity.rs#L176) | [Store-local IDs and constructors](../../../../packages/telos-semantic/src/types/store.telos#L113) | Proper kind, denotation, owner, identity and hash. Normalizing an empty Tuple at different points is compatible with agreement on its meaning. |
| Judgment | [Bounded relation](../../../../telos-semantic/src/types/relation.rs#L601) and [failure classification](../../../../telos-semantic/src/types/outcome.rs#L515) | [Decision and derivation](../../../../packages/telos-semantic/src/types/derive.telos#L1241) share the evaluator. | Compare proof, decisive failure, missing authority and operational stops separately. A shared wrong answer can survive parity testing. |
| Constraint discharge | [Inference session](../../../../telos-semantic/src/checker/inference.rs#L3535) | [Solver](../../../../packages/telos-semantic/src/inference/solver.telos#L352) and [generic call instantiation](../../../../packages/telos-semantic/src/inference/solver.telos#L495) | Reapply the substitution to the original obligations, including argument shapes. Check the evidence for each binding. |
| Reuse | [Scoped relation lookup](../../../../telos-semantic/src/checker/context.rs#L1859) captures and replays observed dependencies. | [Session lookup](../../../../packages/telos-semantic/src/session.telos#L329) uses environment and operand IDs. [QueryRuntime](../../../../packages/telos-semantic/src/query/runtime.telos#L50) holds the caller's module list. | Hold the current inputs fixed. Compare a fresh query, a hit and a new proof after the same edit. |
| Consumption | [Return checking](../../../../telos-semantic/src/checker/body.rs#L638), [static evaluation](../../../../telos-semantic/src/static_eval/machine.rs#L10998) and [runtime queries](../../../../telos-core/src/typing/relation.rs#L358) | [Checked body products](../../../../packages/telos-semantic/src/checking/product.telos#L31) and [retained derivations](../../../../packages/telos-semantic/src/session.telos#L228) | Check the first observable consequence. A result printed by the VM and a value recorded by a checker answer different questions. |

## Authority and evidence

Follow the [specification index](../../../spec/README.md) to the owner of
each rule. The [law registry](../../../spec/lang/typing/type/README.md)
defines the algebra and the [solver laws](../../../spec/lang/typing/type/type.inference-solver.md)
constrain what a decision may claim. Check scope, kind and formation before
constructing a counterexample. Distinguish a required proof from a permitted
inconclusive answer. A disagreement between implementations needs an
independent oracle before either side can be called wrong.

Use the [engine documentation](../../../spec/arch/semantic/README.md) to
find mechanisms and prior receipts. The [package handoff](../packages/telos-semantic/implementation/HANDOFF.md)
sets out the outstanding parity work. Neither qualifies the current checkout.

For each judgment record the operands, authority and expected result, then
follow formation, decision, evidence, reuse and consumption. Preserve a
positive control, a negative control and an unresolved case where applicable.
Record the narrowest demonstrated consequence. Distinguish source inspection,
an executable kernel witness, a source program and an observed runtime effect.
A result on a prebuilt binary belongs to that binary. A clean rebuild, a
fresh process without source and an incremental replay answer separate questions.

## Review order

| Area | Question to settle | Discriminating check |
|---|---|---|
| 1. Type formation and identity | Which equalities require more than an interned ID? | Compare equivalent forms, same spelling across modules, wrong kinds and cloned or foreign stores. |
| 2. Relations and proof | Can either sign be wrong, or survive without its premises? | Exercise bounded subtype, equivalence, exact values, joins, meets, rows, tuples and functions. Repeat decisive and incomplete cases through caches. |
| 3. Constraints and inference | Does the chosen solution satisfy every original constraint? | Reverse insertion order, induce cycles, substitute through binders and replay all bounds. Inspect publication for local variables. |
| 4. Conformance, dispatch and projections | Does each winner have sufficient evidence of applicability and uniqueness? | Add a blocked rival, change a provider, shadow a bound, then remove the witness. Check ordering and selection separately. |
| 5. Flow, effects and proof use | Which facts survive assignment, joins, captures and loops? | Compare a reachable path with a diverging path. Invalidate a narrowing and check coverage, contracts and the static prover. |
| 6. Query and snapshot fidelity | Does reuse preserve answer, diagnostics and authority? | Compare cold analysis with edit, undo, cancellation and dependency removal. Keep an unrelated result as control. |
| 7. Lowering and portable products | Does the consumer enforce the judgment the producer certified? | Compare source, exported evidence, fresh import and execution. Check reification, attenuation and negative admission. |
| 8. Self-hosted parity | Which results agree in the shared fragment, including evidence and failure kind? | Pair each applicable case above with a package query. Track unsupported forms separately. Check facade and self-analysis independently. |

For each area, close individual obligations only after recording the rule,
live producer and consumer, test or counterexample, and any remaining gap.
A confirmed defect stays visible during later passes. Start with a direct
counterexample before spending time on whole-suite counts.
