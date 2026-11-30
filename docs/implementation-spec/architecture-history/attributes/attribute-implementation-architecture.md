# Attribute implementation architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Initial source baseline: `280ac7a66989b8ef3ecebe4c275033a5e6ad1720` on
2026-11-20.

The completion audit in
[`telos-attributes-completion-requirements.md`](telos-attributes-completion-requirements.md)
defines the implementation scope and acceptance gates. This file records the
architecture established by the live checkout and the work now in progress.
Merge `97e866519` retained the `AttributeInvocationObject` kernel as the
single implementation and dynamic invocation ABI. The explicit witness
isolation from `006a4b96c` is present in
`materialize_single_conformance_slot_against`. It passes the selected
caller type and conformance environments and the captured dispatch world
through nested witness recipes.

## System shape

Attribute execution is compiler-staged declaration formation. Source syntax
and ordinary type checking produce stable owner/application identities. The
semantic layer selects privileged protocol targets and records compiler-issued
hook operations as typed effects. The compiler composes those effects into a
declaration transaction, validates conflicts and provider obligations, freezes
the plan, and projects runtime values and witness evidence. Runtime installation
must consume the frozen plan without reopening declaration topology.

```text
source attributes
  → canonical application and target identities
  → privileged target selection and static hook effects
  → validated frozen declaration plan
  → projected runtime values and checked witnesses
  → atomic method/layout/registration publication
  → VM-owned execution and reflection
  → artifact capture/reload and incremental reuse
```

The latter runtime, reflection, artifact, and incremental stages are not yet
closed end to end.

## P5 architecture evidence (preliminary, 2026-11-21)

The following is a live-source census for P5 implementation planning, not a
signed T1 exit or a change to accepted language rules. P3 remains
`IN_PROGRESS / PARTIAL / UNVERIFIED`; recheck shared call/control seams after
P3 acceptance. At the user's direction, isolated P5 code slices are progressing
while P3 continues. Callback execution, frame-bound revocation, class/data
gateway integration, and guard retirement remain gated on the accepted P3
interfaces. P5 must preserve logical `T`, store exact `P`, and keep P7 artifact
work out of scope.

### Class storage

`AttributeStorageId::Field(FieldId)` retains the field's dispatch side. Current
staging forms `TargetShape::Storage` for attributed fields and stored-property
backing fields, and maps that view to `StorageTarget<R,T>` without an observed
class-side exclusion. This is evidence that a class-side field may reach the
same staging view when the hook conforms; it does not establish that static
representation is legal. Keep CV-08 open until the accepted target rules and a
focused admission case settle it.

`ClassLayout` owns field offsets. Instance layout construction copies inherited
instance slots and appends own fields. Static field offsets include the
superclass metaclass prefix, while each `ClassObject` currently owns its own
`static_slots` vector; the runtime does not copy base class-object static
values into subclass vectors. Preserve base `FieldId` ownership and offsets
for inherited instance fields. Do not assume static storage inherits values.

Class source reads lower to `GetField` or `GetFieldChecked`; generated
stored-property accessors use those same bytecodes, and assignments use
`SetField`. Their current handlers read/write raw `InstanceObject.slots` or
`ClassObject.static_slots`. Checked reads reject the uninitialized-binding
sentinel before mapping nil to logical absence. Instance allocation seeds
immutable fields with that sentinel; class creation does likewise for immutable
static fields, while mutable unset fields and valid logical `None` both use the
nil-facing path. `trace_object` traces every class slot as a `Value`. No
representation-aware class gateway is installed; the compiler guard remains.

The planned class gateway keeps `FieldId`, logical `T`, and existing offsets
authoritative. Represented first assignment must run checked `initialize(T) ->
P` and publish only after success; later access must use the logical gateway.
First-assignment detection must not infer initialized state from a nil value.
Static admission, initialization sentinel behavior, and class-side inheritance
remain unresolved inputs, not settled class-representation behavior.

### Data physical layout and construction

`DataConstructionLoweringSpec` carries a closed or template type recipe,
`ProductLayoutSpec`, and argument/component mappings. `ConstructData` currently
fills a logical component vector and encodes it with
`ProductStorage::from_values` before allocating `DataObject`. Static constants
and associated-family constructors share this helper. Runtime-owned data can
also call the construction helper directly. `product_opt::build_virtual_shape`
and `emit_virtual_projection` can keep construction virtual and project
components without either data opcode; represented virtual projections must
preserve any required `initialize` and `read` effects.

Declared component reads resolve `DataComponentId` to a descriptor slot and
call `ProductStorage::load_component`. Expansion-field reads lower to the
source-visible `GetDataProductSlot` opcode and read an exact
specialization-local index. Both paths currently load raw product storage.
Expansion-only fields have no stable `DataComponentId`, so their exact
specialization mapping must be retained. There is no single-opcode-only
assumption for logical data observation.

`ProductLayout` and `ProductStorage` are the existing physical encoding
authority. Current layout projection derives `ProductSlotRepr` from logical
component `T`: `Float`, `Bool`, and `Symbol` use packed slots; arbitrary
precision `Int` and other unsupported representations use `Value`. Product GC
traces the `value_slot_offsets()` from the installed layout. Therefore a P5
layout must be derived from exact `P`, and a wrong P slot mask is a heap safety
defect. `RuntimeTypeRecipe::Template` binds a descriptor per active type
environment; closed recipes use a descriptor cache. Runtime data identity is
interned by semantic owner and exact type, while product layouts are interned
separately. The current descriptor does not carry a P schema, and the exact
associated `Physical` recipe is not yet installed. Do not share a descriptor or
layout across specializations with incompatible P layouts.

### Logical observation and value laws

The accepted data-object rule keeps `===` as exact applied-type plus recursive
component sameness, independent of storage representation. This is distinct
from data `==`, derived `Eq`, and `Hash`, which follow their accepted logical
component contracts. Current runtime paths nevertheless read raw data slots:
`VM::semantic_same` implements `===`; `primitive/object.rs::data_eq` handles
`==`, `!=`, and `matches(_)`; `object_hash` sends component hashes;
`Value::value_eq` has a direct data comparison; and route reflection's
`structural_value_eq` and data-component handling include raw-slot reads.
Derived data hashing expands to declaration-ordered component reads and
`.hash`. Product view reads and ADT sum-payload reads are separate storage
paths; current `DataComponentId` staging is product-data-specific, so do not
silently widen representation to sum payloads.

The public `StorageRepresentation.read` declaration has no purity/effect
qualifier. A Telos implementation may raise or yield in a permitted call
context. `VM::semantic_same` and route-reflection equality helpers are
synchronous; `Bytecode::Same` also expects an immediate boolean. The logical
law cannot be replaced with comparison of physical `P`, and the callback
cannot be assumed effect-free. P5 must reconcile these synchronous consumers
with ordinary VM call/control semantics before routing them through `read`.
That control question remains open; no equality or hashing behavior is changed
by this census.

### DataComponent representation API conflict (INC-01)

**Current status:** The ruling retained data-component representation and
introduced `LayoutContext.representComponent` for the exact issued
`DataComponentTarget<D,T>`. Staging records the same checked representation
effect used for fields; the source-backed component test now reaches the
physical-type root and compiler recipe. Runtime physicalization and callback
execution remain gated on P3. The following paragraphs describe the incident
before that ruling and implementation.

The P5 plan includes represented data components, but the live source API does
not currently provide a coherent way for a `DataComponentTarget<D,T>` hook to
issue that effect. `LayoutContext.represent` accepts a `StorageTarget<R,T>`;
`DataComponentTarget<D,T>` exposes no storage accessor; and semantic context
validation requires the target passed to `represent` to be the exact target
issued to the hook. The attempted source-backed fixture therefore fails with
`GenericInferenceConflict` and `AttributeHookNonStatic: physical storage
result type is not closed`.

The accepted materials disagree on scope: `layout.md` and
`developer-api.md` describe representation through `StorageTarget`, while
`verification.md` includes DataComponent representation. This is a public
target/context contract conflict, not a product-layout helper defect. P5 has
not changed the Universe API or either normative statement. DataComponent
source representation remains stopped pending a principal-architect ruling
that either extends compiler-issued target/context authority and reconciles
the specs, or narrows P5 acceptance to StorageTarget-backed class properties.
The independent exact-P projection, StorageCell raw-access, and pure physical
layout slices are integrated and focused-tested within the pre-G0 boundary;
they do not activate represented class/data execution.

### Pre-G0 implementation slices

Three isolated pre-G0 slices are integrated in the local `feat-attributes`
branch. The root agent owns this specification and `CHECKPOINT.md`; the
implementers owned code only. Their original worktrees were removed after
integration at the user's direction, and their branch refs remain.

T2 now projects the exact `StorageRepresentation<T>::Physical` type from
staged conformance evidence. It cross-checks the associated binding against
the instantiated `initialize(_)` result, rejects Dynamic or ambiguous proof
shapes, and handles guarded generic rules by applying their certified
substitution to both type templates. A P recipe is emitted only for a
canonical type already present in the immutable semantic snapshot. The type
is added to the runtime-root census and the recipe is remapped to the
materialized module metadata pool. Focused helper tests pass. The
source-backed DataComponent root fixture is blocked by INC-01. The class
projection filter still fails 0/2 after replacing the property fixture with
declared `_count: Int` storage fields: `context.represent(target, using:
Packed())` reports `GenericInferenceConflict`, followed by
`AttributeHookNonStatic` because the `PhysicalStorage` result type is not
closed (INC-02). The generic `Physical = List<T>` template-root test is also
unverified. T2 does not yet materialize the runtime representation registry
or specialization-local slot mappings.

T3 now has a private `StorageCell` heap payload that carries canonical storage
identity, representation value, physical locator, exact P, access mode, and
the issuing `FrameToken`. Raw load/store validates activation liveness,
identity/locator agreement, P, and access mode; the data-component path is
read-only. Heap tracing retains the cell class, owner, and representation.
`cargo test -p telos-core storage_cell::tests -- --nocapture` passed 3/3 after
the follow-up exact-P load, activation-generation reuse, forced-GC retention,
and static raw-locator cases were integrated as `0752db27a`. The static case
uses an internal capability and does not admit source-level static
representation. Representation callback entry, explicit control-phase
cleanup, and all-exit revocation remain gated on P3; the capability is not
wired into source-visible execution.

T2/T5 now maps exact runtime P to the existing product slot representation
and composes per-component overrides into `ProductLayoutSpec`, preserving
unrepresented components and rejecting duplicate or absent indexes. The
`physical_slot_repr_tests` filter passed 9/9 after merge `37439c263`, covering
packed widths, mismatch rejection, both physical GC directions, and distinct
layout registration/round-trip. This proves the pure layout and raw-storage
substrate; it does not build represented data objects or invoke callbacks.
The DataComponent-root fixture is blocked by INC-01 and is not evidence for
or against the product-layout helper. No slice activates callbacks or retires
the compiler guard while P3's call/control contract remains open.

## Live implementation state

| Area | Established in the live checkout | Remaining boundary |
|---|---|---|
| Syntax and identity | Attribute arguments, source owners, application IDs, and derivation syntax exist. | Verify component identity survives every artifact path. |
| Staging | Privileged hook evidence and typed effects are published through semantic lowering. Pending callable/getter views use canonical types. Labeled static configuration and numeric suffix calls passed focused verification at `91170f770`. | Verify component identity through artifacts. |
| Plan composition | Declaration transactions freeze slots, representations, chains, providers, and registrations with conflict checks. | Complete runtime consumers before lifting compiler barriers. |
| Hidden layout | `LayoutSlot` exposes implementation-tier state keyed by application and symbol. Focused source verification covers inherited and generic hosts. | Integrate dynamic-tier access and close artifact persistence. |
| Executable chains | Frozen implementation chains enter from the exact selected method. At `91170f770`, focused source tests passed for instance wrappers, providers, replacements, rest lanes, and generic environments. | Class-side chains, initializers/factories, and data declarations remain guarded. |
| Physical representation | Exact checked P type recipes and runtime roots are projected; StorageCell raw-access mechanics and P-derived product-layout composition exist with focused tests. | Runtime representation registry, class/data gateways, data physicalization, logical observation, Eq/Hash and callback lifecycle are not integrated; compilation still rejects representation plans. |
| Dynamic mediation | Slice 3 implements the VM-owned `DeclarationInvocation`, fixed continuation, forwarding, and nil-safe hidden-slot initialization. Both focused source-to-VM tests and the targeted nil/unwind/GC VM regression pass. | Independent review found accepted-evidence and authority gaps: actual caller surface and exact proven Site are reconstructed or absent; slot handles lack application identity; forwarding omits target environment/result checks; `selector` is wider than `Site::Sel`. These are under fix on `codex/attributes-dynamic-slice-3`. Unsupported declaration shapes remain guarded. |
| Registrations | Registration plans are published atomically at module initialization. | Public typed catalog consumption and artifact persistence remain open. |
| Reflection/artifacts | Ordinary attributes and partial semantic products have existing infrastructure. | Provenance projection and attribute semantic/runtime artifact closure remain incomplete. |

Source anchors: `telos-semantic/src/attribute_staging.rs`,
`telos-core/src/compiler/attribute_plan.rs`,
`telos-core/src/compiler/attribute_elaboration.rs`,
`telos-core/src/compiler/lib/class_decl.rs`,
`telos-core/src/vm/attribute.rs`,
`telos-core/src/method/object.rs`, and
`telos-core/src/artifact/capture.rs`.

## Fixed architecture and safety rails

- Stable `AttributeApplicationId` and canonical declaration/callable/storage
  identities remain the authority. Source spans, selector strings, and
  reflective values do not replace them.
- Privileged hooks run in the restricted static evaluator. Context operations
  append staged effects to a declaration transaction; they do not mutate live
  classes or methods.
- Publication plans are immutable after validation. Runtime installation
  preserves the declared nominal topology and callable contracts.
- Hidden slots remain compiler-owned, absent from ordinary fields and
  behavioral surfaces, keyed by exact application identity plus local key, and
  traced by the normal heap layout.
- Implementation and dynamic continuation are declaration-owned frozen-chain
  execution. `proceed` starts at the activation's fixed next cursor and is
  repeatable; forwarding is a fresh ordinary send. It must not re-enter an
  outer mediator or redo the accepted dispatch. For rest-lane declarations,
  retain the complete argument Pack through the frame and reuse the established
  rest reshaper at the exact base, including replacement arguments.
- Physical representation preserves logical types and logical component
  identity. Equality, hashing, reflection, and construction observe logical
  values.
- Plan rejection for executable chains and representations remains in place
  until their complete runtime path is operational. Removing a guard alone is
  not implementation.
- Runtime publication remains atomic, and artifact-loaded behavior must agree
  with cold source compilation before the feature is considered complete.

## Contract reconciliation and remaining gaps

The API prerequisite is integrated on `feat-attributes` at `02294784e` from
`codex/attributes-api`. It adds explicit pending target types, native
implementation/provider frames, a primitive `LayoutSlot`, `StorageCell`, and
`initialize/read/write` storage witnesses. The semantic target-form bug is
fixed by applying canonical `DeclarationTypeTable::form` declarations instead
of interning generic targets as ordinary type constructors. The focused
provider target/context test passed.

The remaining API/runtime contract gaps are:

- the feature API uses `intrinsic trait` target markers such as
  `StatefulLayoutTarget<R>` and `StorageLayoutTarget<R,T>`, but this branch has
  no `intrinsic trait` implementation;
- `DeclarationInvocation` is being changed from a source closure product to a
  VM-owned primitive with a canonical Universe key; its runtime handlers and
  accepted call/cursor payload still need implementation.

The implementation/provider frame API now uses VM-owned primitives. The
canonical dynamic contract remains the VM-owned `DeclarationInvocation`
capability described by the feature specs; its source closure model is retained
until dynamic runtime behavior is implemented. Do not widen authority or add a
second runtime source of truth to close these gaps.

Layout marker proof remains a specific unresolved part of that reconciliation.
The live transaction already rejects hidden mutable state on data hosts, and
internal target/context values prevent untrusted code from fabricating a
staging request. Do not replace the missing compiler-derived marker evidence
with ordinary user-implementable traits. Until a compiler-owned proof mechanism
is available, preserve plan-time rejection and record the typed-applicability
gap rather than weakening authority.

## Active implementation slices

1. Target and Universe contract reconciliation is integrated in merge
   `02294784e` from `codex/attributes-api`. Pending views and native frame
   declarations are present. Compiler-derived layout-marker evidence, slot
   capability materialization, and static configuration evaluation remain
   open.
2. The implementation-chain kernel is integrated in merge `4d75f248c` from
   `codex/attributes-chain`. The VM continuation kernel and pending method
   state are present, with a focused VM test. Keep the global compiler chain
   guard until a valid source-level implementation attribute reaches and passes
   activation. The current probe cleared target and Universe diagnostics but
   stopped at unsupported static configuration expressions.
3. Dynamic declaration mediation Slice 3 is under correction on
   `codex/attributes-dynamic-slice-3` in a separate worktree. Commit `512fb335`
   passes both focused source-to-VM gates and the targeted hidden-slot
   nil/unwind/GC regression. Independent review rejected acceptance on five
   findings: actual caller surface S is not carried; proven Site can be
   reconstructed from the wrong dispatch world (notably `super`); a slot
   handle lacks exact application provenance; forwarding carries the original
   environments and skips selected result validation; and the public selector
   type is `Selector` instead of `Site::Sel`. These findings are assigned to
   fix round 1 on the same branch. Keep unsupported-shape guards intact. The
   task requirements are below.
4. Privileged static attribute construction is integrated at
   `37e027822` from `codex/attributes-static-config`, whose tip matches
   `feat-attributes`. Runtime attribute construction now uses the same call AST
   as written `Name(arguments...)`, preserving checked constructor identity and
   label mapping. `cargo check -p telos-semantic` and five focused evaluator /
   staging cases passed, including `@Increment(by: 1)` and runtime-dependent or
   identity-bearing rejection cases. The existing `@Retry(every: 13s,
   maximum: 5)` case still fails: the duration suffix and literal share a span,
   making the expression ID ambiguous, and the equivalent `s(13)` call is not
   supported for a module function by the static evaluator. Source chain
   activation remains to be probed; keep compiler barriers until it passes.
5. Semantic artifact closure was investigated on
   `codex/attributes-semantic-artifacts`, whose tip is an ancestor of
   `feat-attributes`, but no implementation was produced. Current V19 artifact
   worlds contain no per-application attribute sites, reduced configurations,
   or hook effects, and cold reconstruction needs source scope that import no
   longer retains. The existing portable query owner also conflates multiple
   attribute arguments on the same callable. Closing this requires a versioned,
   module-owned attribute semantic product family with exact application
   identity and dependency/order authority, plus coordinated artifact version
   handling. Pending provider preflight can be rebuilt from those persisted
   applications. Keep executable capture rejection for hidden slots and
   chains. The semantic artifact design and implementation are still open.
6. Remaining gates include physical storage, runtime artifact persistence,
   reflection, registrations, incremental invalidation, and reference
   attributes, in the order recorded by the completion audit.

## Focused evidence on the integrated branch

- The pending getter target/context semantic test selected one test and passed.
- The VM continuation discriminator selected one test and passed. It forced
  GC while an invocation escaped, then repeated the same inner getter witness
  and reached its provider twice.
- `cargo check -p telos-core --test core` passed. The chain branch reported 47
  library warnings and two test warnings.
- The Slice 3 handoff reports `RUSTFLAGS='' cargo check -p telos-core` passed
  and both focused VM attribute tests passed, including an escaped dynamic
  invocation surviving forced GC and resuming through dynamic and
  implementation tiers.
- The focused source-to-VM tests for dynamic mediation and implementation
  continuation selected one test each and passed on final Slice 3 code.
- `hidden_attribute_slot_initialization_preserves_nil_and_discards_abrupt_transfers`
  selected one test and passed after disk space recovered; it exercises valid
  stored nil, exception/non-local-return behavior, and receiver rooting under
  forced GC.
- The regenerated Universe artifact was byte-identical across two generations
  and matched the final generated projection (SHA-256
  `c1125937ce0a016f351a2b412b43d7e2165d5e93e6e21edb8120f627d2540d0c`).
- A source-level probe built a fresh canonical Universe and cleared target and
  Universe diagnostics. It stopped before hook execution because the static
  evaluator rejected the labeled attribute constructors as
  `attribute.non-static-configuration`. This does not prove source activation.

The focused VM test proves the fixed-cursor kernel, witness activation, provider
fallback, and rooting for the exercised getter case. Replacement arguments,
generic method environments, rest lanes, class-side receivers, dynamic chains,
physical representation, and artifact reload remain unverified or guarded.

## Dynamic mediation Slice 3 task

This slice is being corrected on branch `codex/attributes-dynamic-slice-3` in
`/Users/altunhasanli/.codex/worktrees/attributes-dynamic-slice-3/feat-attributes`.
The Slice 3 changes are committed at `512fb335`; the worker owns fix round 1
and the coordinator will review and integrate only after re-review. In addition
to caller surface S and exact proven Site, the fix must carry application
identity in dynamic slot handles, use target-specific forwarding environments
with selected-result validation, and expose `selector` as `Site::Sel`. Keep the
focused test evidence above while treating these runtime authority findings as
open acceptance blockers.

After ordinary typed route selection, activate the frozen dynamic chain
attached to the exact selected method. Dynamic mediators surround the
implementation chain and retain source order within their tier. Each activation
receives an opaque VM-owned `DeclarationInvocation<R,S,Site,Arm>` with accepted
call evidence, arguments, hidden receiver, and its fixed next-mediator cursor.

### Required operations and invariants

- retain the accepted call-site/arm evidence and argument lane layout at the
  post-dispatch boundary. `send.rs` has `InvocationLayout` and
  `ExecutableSendSite` when it selects the exact method; the activation path
  must carry the needed evidence into the capability rather than reconstruct
  it later;
- `proceed()` and `proceed(with:)` repeatably resume from the activation's same
  next cursor, without route selection or re-entry into an outer mediator;
- `forward(to:)` and its replacement-argument form perform a fresh ordinary
  send through the specified runtime surface;
- dynamic hidden-slot operations resolve through the hidden receiver and exact
  application/key identity, with ownership validation and rooted temporaries;
- `layoutGetOrInit<T>` must distinguish an uninitialized slot from a valid
  logical `nil`. `InstanceObject::new` currently nil-fills every slot, so this
  needs an explicit hidden-slot initialization state;
- generic/conformance environments, VM error propagation, control flow, and GC
  liveness remain intact across mediation;
- the hidden receiver and physical offsets remain inaccessible to source.

### Acceptance

A pure Telos dynamic attribute can repeat `proceed()` and forward while
preserving the already-selected typed call. The dynamic compiler guard stays
until entry, continuation, forwarding, hidden state, rooting, and error
propagation are jointly operational. Start verification with focused
`cargo check -p telos-core` iteration and the smallest runtime discriminator
covering repeated `proceed`; defer broad suites unless integration evidence
requires them.

Changes to ownership, identity, accepted dispatch evidence, cursor semantics,
or logical-versus-physical storage semantics require an architecture update
before crossing their current boundary.
