# Attribute implementation architecture

Initial source baseline: `280ac7a66989b8ef3ecebe4c275033a5e6ad1720` on
2026-11-20.

The completion audit in
[`telos-attributes-completion-requirements.md`](telos-attributes-completion-requirements.md)
defines the implementation scope and acceptance gates. This file records the
architecture established by the live checkout and the work now in progress.
The audit names a later commit (`006a4b96...`) that is not in this checkout's
object database, so its detailed implementation map is treated as guidance and
must be checked against live source before applying.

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

## Live implementation state

| Area | Established in the live checkout | Remaining boundary |
|---|---|---|
| Syntax and identity | Attribute arguments, source owners, application IDs, and derivation syntax exist. | Verify component identity survives every artifact path. |
| Staging | Privileged hook evidence and typed effects are published through semantic lowering. Pending callable/getter target views now use canonical kinded type forms, and context effects require exact `CallableId` identity. | Source-level provider fixture is still blocked by unsupported static configuration reduction; verify component identity through artifacts. |
| Plan composition | Declaration transactions freeze slots, representations, chains, providers, and registrations with conflict checks. | Complete runtime consumers before lifting compiler barriers. |
| Hidden layout | Class compilation reserves private physical slots; VM helpers validate owner/application and read/write slots. | Connect authorized source APIs to invocation frames and close artifact persistence. |
| Executable chains | Frozen implementation chains enter from the exact selected method. VM-owned invocation objects retain witnesses, arguments, receiver, and call environments; `proceed` resumes the next implementation stage and survives forced GC. A source-owned pending method kind preserves bodyless declaration identity. | The class compiler still rejects every chain. Source activation is unverified because the privileged attribute constructors in the probe are unsupported by static configuration evaluation. Runtime activation also rejects rest-lane calls and class-side receivers pending their ABI/evidence contracts. |
| Physical representation | Representation effects and lowering specs are projected. | Storage construction/read/write/decomposition paths are not lowered; compilation rejects representation plans. |
| Dynamic mediation | Dynamic effects and chain descriptors are planned. A VM-owned `DeclarationInvocation` primitive and its Universe identity are being added in the main worktree. | Native handlers, accepted call evidence at runtime, forwarding, cursor activation, and receiver-local state are not implemented. |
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
- implementation-tier `LayoutSlot.reserve/layout` staging fails closed until
  an application-owned runtime capability recipe exists; the native slot
  methods are not yet connected to the VM's hidden-slot operations;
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
3. Dynamic declaration mediation is in progress under user management in the
   main `feat-attributes` worktree. Its dependencies, the Universe API and
   implementation-chain kernel, are merged. The working diff declares the
   native primitive and Universe key. Preserve the selected call's typed
   evidence and use an opaque VM-owned next-mediator cursor. Acceptance covers
   repeatable `proceed`, fresh-send `forward`, dynamic hidden-slot access,
   rooting, and VM error/control propagation. The task requirements are below.
4. The next gates are physical storage, artifacts, reflection, registrations,
   incremental invalidation, and reference attributes, in the order recorded by
   the completion audit.

## Focused evidence on the integrated branch

- The pending getter target/context semantic test selected one test and passed.
- The VM continuation discriminator selected one test and passed. It forced
  GC while an invocation escaped, then repeated the same inner getter witness
  and reached its provider twice.
- `cargo check -p telos-core --test core` passed. The chain branch reported 47
  library warnings and two test warnings.
- A source-level probe built a fresh canonical Universe and cleared target and
  Universe diagnostics. It stopped before hook execution because the static
  evaluator rejected the labeled attribute constructors as
  `attribute.non-static-configuration`. This does not prove source activation.

The focused VM test proves the fixed-cursor kernel, witness activation, provider
fallback, and rooting for the exercised getter case. Replacement arguments,
generic method environments, rest lanes, class-side receivers, dynamic chains,
physical representation, and artifact reload remain unverified or guarded.

## User-managed dynamic mediation task

This slice is in progress in the main `feat-attributes` tree after integration
of `02294784e` and `4d75f248c`. The user owns direct implementation and will
provide progress updates. The working diff declares the native invocation
primitive and Universe key. The coordinator tracks the live diff and this
architecture record.

After ordinary typed route selection, activate the frozen dynamic chain
attached to the exact selected method. Dynamic mediators surround the
implementation chain and retain source order within their tier. Each activation
receives an opaque VM-owned `DeclarationInvocation<R,S,Site,Arm>` with accepted
call evidence, arguments, hidden receiver, and its fixed next-mediator cursor.

### Required operations and invariants

- `proceed()` and `proceed(with:)` repeatably resume from the activation's same
  next cursor, without route selection or re-entry into an outer mediator;
- `forward(to:)` and its replacement-argument form perform a fresh ordinary
  send through the specified runtime surface;
- dynamic hidden-slot operations resolve through the hidden receiver and exact
  application/key identity, with ownership validation and rooted temporaries;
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
