# Stable Tuples implementation decisions

Branch `candidate/foundational-consolidation-20261216` · 2026-12-19 · [Serial implementation ledger](SERIAL_IMPLEMENTATION.md#4-b--stable-tuples-range-pack-and-g8-active)

The user delegated architecture and implementation decisions on this branch.
Record new decisions here before implementing them. The serial ledger owns
workstream status. Qualification receipts own test results.

## Entry and transfer

1. **Activate B at 66f908426.** The A4/A6 producer rebuilt 210 modules,
   admitted the seven-section Universe and passed ten source-denied Tuple
   and Range witnesses. The final conditional Family correction restored
   the exact pre-change inherent impl result of 21/25. The [A6 report](docs/workflow/plans/language/tuples/qualification/2026-12-19-b-entry/incident.md)
   records the four inherited failures and their owners.
2. **Run A-residual after B and before C.** A retains the remaining A2
   qualification, A5 remainder, A6 P2 and A7 archive audit. The split changes
   the implementation order only. It grants no verification credit for
   deferred work. Reopen any dependency immediately if a B witness needs it.
3. **Keep recursive A2-08 rejection during B.** The [projection analysis](docs/workflow/plans/language/tuples/qualification/2026-12-19-b-entry/recursive-witness.md)
   explains why removing the guard would lose proof authority. For A-residual,
   carry the selected proof and lexical slot layout through the shared
   antecedent projection. Use existing nested call recipes for non-flat
   selections. Validate the exact child census and callable, selector, slot
   and binding correspondence at each level. Apply the same projection to
   compiler and runtime defaults. Keep the flat form for flat evidence.
   Share proof budget and cancellation. Reject unresolved, cyclic, ambiguous,
   over-budget and cancelled chains. Exercise finite chains and forged
   descendants before lifting the guard. No new schema is allocated.
4. **Invocation belongs to C.** The two explicit calls omit required fixed
   slots before lowering. Migrate those fixtures with explicit inference
   holes while preserving the forged-handler control. Reassign to A if a
   fully specified application exposes a foundational forwarding defect.
5. **Use release measurements at G8.** Compare repeated matched baseline
   and candidate runs, distinguish cold and warm runs and report allocation
   counters. Debug tests establish behavior only. Preserve the pinned
   artifact and defer promotion to main.

## Candidate invariants

- The authorized candidate cutover uses Tuple for public ordered products
  and Unit for the empty product. Private pack lanes keep their positional
  and labeled domains. Preserve membership, label order, argument identity
  and proof controls. Spec 43 governs language-wide supersession.
- Conditional Family acquisition owns receiver specialization and proofs.
  Activation retains the selected target and uses the captured callable
  contract. A second direct call environment broke two runtime controls.
  The correction at 1925c2e7a passed both.
- Checked producer identity must survive serialization and relocation.
  Reject ambiguous producers, invalid aliases and wrong provider modules.
  Build generic substitutions from the active caller frame.
- A union lookup requires every alternative and one checked key. Infer
  the aggregate payload before constructing Option. Erased callables retain
  the declared broad contract. Optimization cannot alter these results.
- Use the structural corpus as a diagnostic during implementation and run
  both optimization modes for acceptance. Preserve negative cases and
  exact expectations. Do not restore archive versions of candidate proof,
  schema, interception or unrelated package work.

## Corpus and implementation order

Use the dual-mode B7 runner during B2–B5 to expose interactions. Integrate
it under the existing language-corpus target. Use the fresh candidate
artifact for both modes. Check negative diagnostics and runtime error kinds.
The optimization switch takes effect at VM compilation. Negative semantic
rejections precede that switch.

Two contradictory fixture annotations require correction before execution.
Empty labeled and complete captures have type Unit under specs 03 and 04.
Spec 24 requires the concrete visible runtime type. Keep the joined static
type and check both concrete results separately at the two callers. Add
the invariant Option check for the same union. These changes follow the
archived fixture corrections and preserve the original value assertions.

The live candidate already has bounded same-frame immutable local proofs,
getter and Range chains and active caller substitution. Keep those paths
and require provider and alias substitution negatives. Explicit static
unqualified calls must use the same binder as qualified calls. Preserve
the distinction between omitted and explicitly empty argument lists.

For V75/V48 relocation, preserve the source callable ordinal in every
owner decoder. Require a canonical nonzero decimal suffix for secondary
contributions. Primary contributions remain unsuffixed.

## First corpus run

The runner passed 68 of 76 cases. The independent mixed expansion also
blocked. Resolve the four distinct causes at their owners.

- The parser rejects the assignment token with `syntax.unrecognized_token`.
  Use that exact code in migration and verify the immutable ordinal reason.
  The archive expected the generic message code.
- Synthetic module receivers share a range with the enclosing call.
  Compile the receiver as an internal operand. Only the source call may
  emit a result observation or apply the call's existential conversion.
- A static argument in a type member key position becomes an exact term
  in the paired store. Preserve the symbolic key until binding. An ordinary
  type position must still reject a value. Use the existing projection
  normalizer to derive positive, negative and absent payloads.
- A complete expansion after the fixed arguments of a homogeneous complete
  rest parameter contributes a Tuple. Check both open lanes against the
  element contract in the shared binder. Keep fixed arguments, ordinary
  scalar inputs and kinded lanes distinct. The caller evaluates each operand
  once. Use the checked source for a residual view only after physical
  identity and both lane offsets are verified.

## B5 — complete spreads and scalar generic captures

Observed — The homogeneous binder change left mixed expansion and forwarding blocked.
Hypothesis — The argument checker acquires an unrelated positional iteration proof.
Evidence — The mixed witness trace shows the same Iterate goal for type 849 in
`analyze_application_argument_owned` and `refresh_generic_conformance_root_for_settlement`.
The latter blocks publication. Tuple construction already separates these cases.
Decision — Only positional spreads of non-products request iteration. Complete
and labeled spreads retain their binding, key and lane checks. Leave conformance
settlement strict. Expect the independent mixed witness and forwarding fixture
to compile in both modes. Exercise non-product positional iteration separately.

Observed — Scalar generic positional and labeled captures reify True for a
producer checked as Bool. The generic lane solver consumes typed operands,
but only non-generic application publishes their scalar argument evidence.
Decision — Share scalar publication for solved direct module lane applications.
Require exact target, clean ordered producers and agreement with the inferred
pack. Use existing proven ordinary sends and their physical operand checks.
Expansion forwarding retains its separate checked pack and active caller
environment. Expect both variadic modes to retain Bool without changing the
runtime type of a singleton producer. Test forged specialization independently.

## B6 — match scratch provenance and broad native Tuple receiver covariance

Observed — Fresh Universe validation rejected `RangeMap::removing(_)` at
`lowerSplit[1]` (`prototype 2637`, ip `81`) with `mandatory Tuple at result
sequence disagrees with checked producers`.
Hypothesis — `match` expressions lower arm results into an anonymous
`ReserveScratchLocal` slot before reading it back via `GetLocal`, which
`TupleFlow` did not track, dropping provenance across `let lowerSplit = match ...`.
Evidence — `tuple_flow.rs` previously treated non-declaration `ReserveScratchLocal`
slots as opaque `Unknown` and gated `captured_slots` on `has_pack_envs`.
Decision — Add `Origin::MatchScratch(ExpressionId, bool)` and
`Origin::MatchValue(ExpressionId)` to `TupleFlow`, and collect `captured_slots`
unconditionally for all analyzed prototypes so closures can never alias a
match scratch slot. A non-declaration, non-captured `ReserveScratchLocal`
matching a clean compound expression becomes `MatchScratch(expr_id, false)`.
Writes into `MatchScratch` must come from a checked producer or nested
`MatchValue` strictly within `join_expr.range` and mark the slot written
(`true`); `GetLocal` emits `MatchValue(expr_id)` only when written and span-matched;
`Op::Closure` revokes captured `MatchScratch` slots to `Conflict`. Initializing
a `Reserved` declaration from `MatchValue` verifies span order and subtype
compatibility (`init_ty <: declared`). Added hostile negative tests confirming
rejection of forged out-of-match writes and unwritten paths.

Observed — Broad dynamic-key `Tuple::at(_)` over `(Any, String)` and open
receiver `(Int, *: String, ready: Bool)` failed runtime activation:
`stable_tuple_g4_native_at_broad_carrier_identity` raised `compiler-projected
and receiver-derived runtime bindings conflict`, and
`stable_tuple_g4_native_at_broad_open_receiver` mismatched `Option`
specialization between `hit` and `tailHit`/`miss`.
Hypothesis — `vm/send.rs` merged the concrete runtime receiver's narrower
`Tuple<P>` binding into the compiler-projected formal receiver environment via
strict equality (`merge_checked_with_values`), rejecting covariant subtypes
(`(Int, String) <: (Any, String)`) and narrowing open-tuple `Option<Element>`
carriers to the concrete receiver's narrower union.
Evidence — `Tuple<P>` is covariant in `P`; broad safe `Tuple::at(_)` and
`Tuple::get(_)` reify `Option<Element>` from the checked formal receiver
contract rather than the concrete runtime value's narrower runtime shape.
Decision — Add `materialize_complete_pack_as_tuple` in `typing/environment.rs`
and, exclusively for `Tuple`-held method activations (`requires_tuple_native_environment`
or `holder == UniverseKey::Tuple`, covering `at(_)`, `get(_)`, `first`, `last`, etc.)
with a non-empty compiler-projected environment in `vm/send.rs`, verify that the
concrete runtime receiver satisfies `reflected_value_membership` against the
materialized projected `Tuple` contract (and `subtype` for `self_type`/type
bindings, `equivalent_values` for value bindings), then retain the
compiler-projected environment without narrowing it. All ordinary callables
and non-Tuple activations keep strict `merge_checked_with_values`.

Observed — `stable_tuple_unqualified_static_key_calls_survive_source_free_package`
compared `TypeDescriptor(of: first)` against `TypeDescriptor.reflect<Option<Int>>()`.
Evidence — Runtime `TypeDescriptor(of:)` on an enum variant value returns
`TypeDescriptor::Variant(Option<T>, #Some(_))` / `TypeDescriptor::Variant(Option<Never>, #None)`,
not `TypeDescriptor::Applied(Option, [T])`.
Decision — Assert exact variant descriptor equality (`TypeDescriptor(of: Option<Int>::Some(0))`,
`Option<Bool>::Some(false)`, `Option<Never>::None`), which checks both exact
`Option<T>` specialization and the active variant.

Observed — `core_outgoing_packs_completion::stable_tuple_rejected_inference_downgrades_computed_key_reservation_and_validation`
failed at `result.ok` with `method activation: subtype constraint Canonical(A) <: Canonical((*: Any, **: Any)) was not satisfied`
when a downgraded Tuple label access forwarded to `Any::doesNotUnderstand`.
Evidence — `Message<+TSel <: Selector, +A <: (***: Any), +R>` and `Any::doesNotUnderstand`
require `A` to be a `Tuple` subtype of `(***: Any)`. Both `build_checked_call_boundary`
(`telos-semantic/src/checker/context.rs`) and the fallback arm of
`does_not_understand_type_environment` (`telos-core/src/vm/send.rs`) were still
constructing `Pack` instead of `Tuple`, which also masked `ExactCase` terms
inside `Message` argument types because `semantic_lowering::contains_exact_case`
checks `TypeData::Tuple` but not `TypeData::Pack`.
Decision — Construct `Message<Selector, A, R>` argument types as `Tuple`
(`try_tuple` / `RuntimeOverlayTypeNode::Tuple`) in both places, and filter
`ExactCase`-containing slot types to `Any` inside `build_checked_call_boundary`
so `Message` satisfies both `A <: (***: Any)` and `OpenDataConstructionType`
without weakening lowering validation. Also updated line 1014 of
`telos-core/tests/core/collections/outgoing_packs_completion.rs` from
`result.ok == 42` to `result[#ok] == 42`, matching the Stable Tuples contract
where labeled access uses `Tuple::[_ label: Symbol]` / `Tuple::get(_)` rather
than dynamic `doesNotUnderstand` dot-access.

Observed — `telos-compiler-artifact/tests/round_trip_test.rs`
(`semantic_world_v4_validation_matches_projected_v3_for_shared_hostile_cases`)
expected `self_alias` (`ModuleValue { module, name: "value", import_binding: None }`)
to fail validation, but both V4 and projected V3 returned `Ok(())`.
Evidence — Commit `da00e4c367` explicitly permits same-module, same-name
`import_binding: None` `ModuleValue` authority within `binding.declaration_source`.
Decision — Updated the test expectation to `true` for the matching local slot
and added a hostile negative case for a mismatched name (`"other"`, expecting `false`).

## B8 — lazy MetadataTuple covariant activation (P10/P11)

Observed — Under `--features runtime-counters`,
`stable_tuple_g7_tuple_fusion_lazy_metadata_and_virtual_rest_counters` passed P10
(`descriptorCount`: 0 reifications) and P08 (`virtual_rest_elisions >= 1`), but
failed P11 (`descriptorLast`: expected 1 metadata element reification, observed 2).
Evidence — In `telos-core/src/vm/send.rs` (`is_tuple_covariant_activation`),
calling `reflected_value_membership(self, receiver, projected_tuple)` directly on
a lazy `MetadataTupleObject` entered `membership.rs` and called
`materialize_metadata_tuple_all`, eagerly reifying every element before
`Tuple::last` ran.
Decision — Check non-materializing
`crate::typing::relation::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, receiver_ty, projected_tuple) == Some(true)`
first in `is_tuple_covariant_activation`, falling back to
`reflected_value_membership(self, receiver, projected_tuple) == Member` only when
`subtype` does not return `Some(true)`. This preserves full covariant receiver
verification without forcing eager metadata materialization.

## B9 — release benchmark harness fixes and baseline

Observed — The initial release timing run of `stable_tuple_bench` panicked in
`mixed(_)` on `value.count` (`Iterate` conformance blocked with
`UnderconstrainedTypeVariable`), and `--features runtime-counters` failed to
compile because `Heap::allocation_totals()` did not exist.
Decision — Switched `mixed(_)` in `telos-core/examples/stable_tuple_bench.rs`
from `value.count` to `value[#count]` (matching the labeled Tuple access
contract) and added `#[cfg(feature = "runtime-counters")] pub fn
allocation_totals(&self) -> (u64, u64)` in `telos-core/src/heap/mod.rs`.
Recorded matched release timing (`n = 20000`) and counter (`n = 1000`) outputs
under `docs/workflow/plans/language/tuples/qualification/2026-12-19-b9/`.
