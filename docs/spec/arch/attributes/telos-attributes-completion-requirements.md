# Telos Attributes — Completion Requirements, Implementation Scope, and Verification Plan

**Repository:** `telos-lang/telos`  
**Branch:** `feat-attributes`  
**Audited HEAD:** `006a4b96cf1c3325670ba862259e2c9b30336d40`  
**Relative to `next`:** 26 commits ahead, 0 behind at audit time  
**Audit date:** 2026-11-20  
**Primary specification:** `docs/spec/next/attributes/`

> This document is an implementation-completion analysis, not merely a status audit. It identifies what must be implemented, reconciled, inspected more deeply, and verified before the scoped Telos attribute system can be considered complete end to end.

---

# 1. Executive conclusion

The `feat-attributes` branch has implemented a substantial compiler-side foundation for the proposed attribute system. It now includes:

- expanded attribute syntax and stable application identity;
- component-level attribute ownership;
- explicit trailing `deriving` parsing and `Eq`/`Hash` expansion;
- privileged-protocol discovery;
- target-view applicability and most-specific selection;
- static configuration reduction;
- static execution of privileged hook bodies through compiler-issued context handles;
- typed staged effects;
- checked generic/conformance evidence retained on effects;
- provider preflight;
- declaration transactions with conflict checking;
- frozen layout/implementation/dynamic/registration plans;
- runtime materialization recipes for attribute values and protocol witnesses;
- physical hidden-slot allocation in class layouts;
- VM-private hidden-slot read/write capability;
- runtime registration storage and atomic registration publication;
- frozen executable-chain descriptors attached to exact method objects;
- VM-owned invocation-frame ABI for implementation transforms/providers;
- explicit materialization of generic/conformance witness recipes against the selected target call's environments.

That is a meaningful implementation. The core architecture is no longer hypothetical.

However, **the branch is still not end-to-end complete**. Several hard gates remain:

1. **The compiler explicitly rejects any declaration plan containing a physical storage representation.**
2. **The compiler explicitly rejects any declaration plan containing an executable attribute chain**, despite already having code that can attach a projected chain to a method.
3. **The VM implementation-frame `proceed()` path remains intentionally fail-closed.**
4. **Declaration-level dynamic mediation is not implemented as specified.** The runtime has no equivalent of the specified VM-owned `DeclarationInvocation<R,S,Site,Arm>` capability.
5. **The public Universe API currently diverges materially from the normative attribute specs** for pending targets, storage representation, layout-slot operations, and declaration invocation.
6. **Executable artifact capture explicitly rejects hidden attribute slots and executable chains.**
7. **Semantic artifact import reconstructs snapshots with `privileged_attributes` and `pending_attribute_providers` empty**, so the new semantic products are not currently artifact-closed.
8. **The proposed attribute reflection/provenance model is largely not implemented.**
9. **Compiler phase ordering does not currently match the normative lifecycle documents.**
10. **The verification/status section in `docs/spec/next/attributes/verification.md` is stale relative to current branch implementation.**

The correct interpretation is therefore:

> **The semantic planning layer is advanced; the runtime execution, storage-representation, artifact, reflection, and spec-alignment layers are incomplete.**

The highest-value completion sequence is to close the specification/API inconsistencies first, then remove the intentional compiler blockers, finish implementation-chain execution, implement declaration dynamic mediation, close physical storage semantics, and only then certify reflection/artifact/incremental behavior.

---

# 2. Current branch baseline

At audit time:

```text
feat-attributes HEAD
006a4b96cf1c3325670ba862259e2c9b30336d40

relative to next:
ahead  26
behind 0
```

The most recent attribute commits are:

```text
006a4b96cf1c  feat(attributes): materialize witnesses against target environments
e4e369d93e5d  fix(attributes): close source-owned frame UniverseKey match
e31f8c1c67e0  feat(attributes): establish VM-owned invocation frame ABI
280ac7a66989  fix(attributes): use VM error transport for chain materialization
59a114fe0346  feat(attributes): materialize method chains atomically
85a60e5daf59  feat(attributes): attach frozen chains to exact methods
fc7675396a0d  fix(attributes): tighten runtime witness projection
5ec7495d9d13  fix(attributes): preserve target evidence for forwarded witnesses
81a3ac3a19a6  feat(attributes): lower privileged protocol witnesses
25aa1389a2d6  feat(attributes): census protocol witness type roots
17970d0bd02a  feat(attributes): carry protocol evidence through frozen plans
10312263abf6  feat(attributes): retain checked context-call evidence
e1af22dde3cb  feat(attributes): publish registrations atomically
8ce55702ee2a  feat(attributes): add runtime registration storage
fcb55cba8ee7  feat(attributes): add hidden-slot runtime capability
1fdf3997535c  fix(attributes): close artifact and lowering authority gaps
c7cf5c3c9a19  feat(attributes): project executable installation plans
ee8a6c78e2a8  feat(attributes): project privileged effect payloads
b3c826cb7709  feat(attributes): elaborate attribute values and refine staging
d425311932d8  feat(attributes): stage privileged attribute declarations
cdf43eadaf86  feat(attributes): parse trailing derivation clauses
```

There are no GitHub check runs or commit statuses attached to `006a4b96cf1c` at the time of this audit, so branch build/CI status cannot be inferred from GitHub metadata.

Relevant branch comparison:

- `telos-ast`: parser, AST, derivation, structural hashing, tests;
- `telos-semantic`: attribute analysis, staging, contexts, static evaluator, snapshot integration, provider preflight;
- `telos-core`: attribute planning/elaboration, compiler integration, runtime layouts, lowering, VM attribute support, invocation primitives, module initialization;
- `telos-native-meta`: Universe keys for the new implementation invocation frame classes;
- `packages/universe`: proposed source-level attribute author API;
- artifact infrastructure: partial changes, but important unsupported cases remain.

Repository links:

- Branch: <https://github.com/telos-lang/telos/tree/feat-attributes>
- Attributes spec root: <https://github.com/telos-lang/telos/tree/feat-attributes/docs/spec/next/attributes>
- Universe attribute API: <https://github.com/telos-lang/telos/blob/feat-attributes/packages/universe/src/attribute.telos>

---

# 3. Definition of “complete”

A complete implementation of the scoped attribute system is not just “the parser accepts `@foo`” or “a frozen plan can be constructed.” Completion requires agreement across all of the following layers:

```text
source syntax
    ↓
stable declaration/application identity
    ↓
ordinary type checking
    ↓
Attribute marker proof
    ↓
privileged protocol discovery
    ↓
target-view selection
    ↓
static configuration reduction
    ↓
compiler-issued hook execution
    ↓
typed staged effects
    ↓
declaration transaction
    ↓
conflict/provider/layout validation
    ↓
frozen semantic plan
    ↓
runtime lowering recipes
    ↓
class/method/module installation
    ↓
runtime invocation/storage/registration
    ↓
reflection and provenance
    ↓
artifact persistence / reload
    ↓
incremental invalidation
```

The feature is complete only when an ordinary user-defined Telos attribute can traverse the relevant path without Rust-only special cases or deliberate “unimplemented” barriers.

For the four practical implementation families, the minimum end-to-end result is:

| Family | Required end-to-end behavior |
|---|---|
| Metadata / registration | attach typed values, reflect them, stage/publish typed registrations, preserve them across artifacts |
| Layout / representation | reserve hidden state; change physical backing while preserving logical type and reflection semantics |
| Implementation / provision | wrap an existing body or provide a body for a compiler-created pending declaration without changing declaration identity |
| Dynamic behavior | pre-bind a surface-polymorphic runtime mediator that runs after ordinary typed dispatch and uses a frozen repeatable continuation cursor |

These four families depend on a common attribute core: application identity, target views, static reduction, hook contexts, transactions, evidence, materialization, publication, diagnostics, reflection, artifacts, and incremental invalidation.

---

# 4. Current implementation map

## 4.1 Syntax and AST

**Status: substantially implemented**

Primary paths:

- `telos-ast/src/ast.rs`
- `telos-ast/src/parser.rs`
- `telos-ast/src/derivation.rs`
- `telos-ast/src/structural_hash.rs`
- `telos-ast/tests/attribute_syntax.rs`

Implemented or substantially present:

- ordinary attribute call arguments;
- labeled attribute arguments;
- multiple attributes in source order;
- class/member/data/component attachment representation;
- symmetric tuple/record component syntax support;
- trailing `deriving`;
- explicit `Eq` / `Hash` derivation expansion;
- duplicate/inapplicable derivation diagnostics.

Completion work here is smaller than the runtime work, but semantic-product publication and artifact preservation for component attributes still need closure.

---

## 4.2 Semantic attribute identity and analysis

**Status: substantially implemented**

Primary paths:

- `telos-semantic/src/attribute_analysis.rs`
- `telos-semantic/src/session.rs`
- `telos-semantic/src/snapshot.rs`

The branch now has stable identities such as:

```rust
AttributeOwnerId
AttributeApplicationId
AttributeArgumentId
AttributeStorageId
```

`AttributeOwnerId` includes:

```text
Declaration
Callable
Field
StoredProperty
DataComponent
Module
```

This is a good foundation because later compiler stages no longer need to identify an attribute merely by a source span or attribute name.

Important completion requirement:

> every downstream product must use canonical declaration/application identity rather than falling back to selector strings, AST addresses, or runtime reflection values as authority.

---

## 4.3 Privileged staging

**Status: substantially implemented**

Primary paths:

- `telos-semantic/src/attribute_staging.rs`
- `telos-semantic/src/attribute_context.rs`
- `telos-semantic/src/static_eval/machine.rs`
- `telos-semantic/src/session.rs`

Implemented:

- privileged protocol-head discovery;
- target-view construction;
- most-specific applicability;
- ambiguity/illegal-target diagnostics;
- static reduction of privileged configuration;
- hook invocation through the ordinary static evaluator;
- compiler-issued target/context handles;
- exact context-operation interception;
- staged effect recording;
- `reject` handling;
- retained checked generic/conformance evidence.

This means an earlier `verification.md` claim that static hook execution is still pending is outdated. Current source executes hooks under a fresh static-evaluation budget and routes exact canonical context operations to an `AttributeEffectHost`.

The status document must be updated before promotion.

---

## 4.4 Declaration transaction

**Status: strongly implemented**

Primary paths:

- `telos-core/src/compiler/attribute_plan.rs`
- `telos-core/src/compiler/attribute_elaboration.rs`

Implemented:

- grouped declaration transactions;
- deterministic application ordering;
- hidden slot reservation;
- storage representation claims;
- implementation transformations;
- providers;
- dynamic interceptors;
- class-wide dynamic interceptors;
- registrations;
- same-application layout lookup validation;
- duplicate/conflict validation;
- pending provider satisfaction;
- frozen executable chains;
- atomic plan construction.

This is one of the strongest parts of the branch.

However, plan correctness is not sufficient while the compiler/runtime later reject or cannot execute several of these products.

---

# 5. Hard completion blockers in the current source

## 5.1 Executable attribute chains are intentionally rejected by the compiler

`telos-core/src/compiler/lib/class_decl.rs` currently calls:

```rust
pub(crate) fn checked_attribute_plan(...)
```

and then explicitly rejects plans containing an executable chain:

```rust
if plan.chains().next().is_some() {
    return Err(
        CompilerError::AttributeChainLoweringUnimplemented(range)
    );
}
```

The error is defined as:

```text
attribute.chain-lowering-unimplemented:
executable attribute chains are not lowered yet
```

This is currently a hard compiler barrier.

Importantly, the same file already contains:

```rust
attach_attribute_chain_plan(...)
```

which can attach a projected `AttributeExecutableChainLoweringSpec` to an exact `MethodObject` as:

```rust
MethodAttributeChain::Pending(plan)
```

Therefore the branch currently contains code on both sides of an intentional safety barrier:

```text
semantic plan
    ↓
runtime chain projection
    ↓
compiler rejects plan  ← CURRENT BARRIER
    ↓
attach pending chain to exact method
    ↓
materialize chain
    ↓
execute chain
```

The barrier is appropriate while the execution kernel is incomplete. It must not simply be deleted until chain execution is correct.

### Completion requirement

Remove `AttributeChainLoweringUnimplemented` only after:

1. exact-method installation is proven;
2. method dispatch can enter the chain;
3. mediator witness invocation works;
4. provider body invocation works;
5. `proceed` is cursor-correct and repeatable;
6. generic and conformance environments are preserved;
7. GC roots all chain payloads and invocation frames;
8. error/control-flow propagation is correct;
9. artifact behavior is either supported or explicitly prevented at an earlier coherent boundary.

---

## 5.2 Physical representations are intentionally rejected by the compiler

The same `checked_attribute_plan` contains:

```rust
if plan.has_representations() {
    return Err(
        CompilerError::AttributeRepresentationLoweringUnimplemented(range)
    );
}
```

The compiler already projects:

```rust
AttributeRepresentationLoweringSpec {
    application,
    storage,
    representation,
    evidence,
    encode_witness,
    decode_witness,
}
```

but it does not install those representation decisions into physical storage operations.

### Completion requirement

A representation plan must be converted into a real storage layout/access strategy before this barrier is removed.

At minimum the compiler/runtime must define:

- physical slot type;
- initialization;
- load semantics;
- write semantics;
- mutation semantics;
- constructor lowering;
- getter/setter lowering;
- data construction/decomposition;
- GC tracing of the physical representation;
- reflection of the logical type;
- derivation semantics over the logical value;
- artifact serialization.

---

## 5.3 Implementation `proceed()` is fail-closed

Current VM source in `telos-core/src/vm/attribute.rs`:

```rust
pub(crate) fn resume_attribute_implementation(
    &mut self,
    _receiver_index: usize,
    _capability: Value,
    _replacement: Option<Value>,
) -> VmDriveResult<CallOutcome> {
    Err(RuntimeError::Internal(
        "attribute implementation continuation reached \
         before chain activation is enabled".into(),
    )
    .into())
}
```

All of these primitives route through that function:

- `ImplementationInvocation.proceed()`
- `ImplementationInvocation.proceed(with:)`
- `GetterImplementationInvocation.proceed()`
- `SetterImplementationInvocation.proceed()`
- `SetterImplementationInvocation.proceed(with:)`

Thus the frame ABI exists, but implementation transformation is not operational.

### Completion requirement

Implement one shared frozen-chain continuation engine, not separate ad hoc implementations per frame kind.

It must support:

```text
mediator M[i]
   |
   +-- proceed()
         |
         +--> M[i+1]
               |
               +--> ...
                     |
                     +--> declared/provided body
```

and repeated calls to the same invocation must restart at the invocation's stored *next cursor*:

```text
retry invocation cursor = i + 1

proceed() → execute from i + 1
proceed() → execute from i + 1 again
```

It must never restart at mediator `i` or any outer mediator.

---

## 5.4 Declaration dynamic mediation is not yet represented by the specified VM capability

The normative `dynamic.md` / `developer-api.md` model specifies:

```telos
native primitive class DeclarationInvocation<R, S, Site, Arm> is Object
```

with:

- `arguments`;
- `selector`;
- `typeArguments`;
- `proceed`;
- `proceed(with:)`;
- `forward(to:)`;
- `forward(to:, with:)`;
- `layoutGet`;
- `layoutSet`;
- `layoutGetOrInit`.

Current `packages/universe/src/attribute.telos`, however, defines:

```telos
export data DeclarationInvocation<R, S, Site, Arm> internal(
  _ arguments: Arm::Arguments,
  _ resume: (Arm::Arguments) -> Arm::Result,
  _ redirect: (S, Arm::Arguments) -> Arm::Result,
)
```

This is a materially different architecture.

It also omits:

- native call-site selector evidence;
- fixed route generic reflection;
- VM-owned hidden receiver state;
- hidden layout slot operations;
- opaque VM continuation payload.

The Rust native Universe registry currently includes the five implementation/provider frame classes, but not a `DeclarationInvocation` runtime class equivalent to the spec.

### Completion requirement

Choose and implement one model. The recommended resolution is to follow the normative VM-owned primitive-capability design because it:

- preserves the original accepted dispatch evidence directly;
- avoids source-visible closure representation becoming the authority;
- can hide the target receiver;
- can enforce cursor stability in the VM;
- can safely implement dynamic hidden-slot access;
- can distinguish `proceed` from fresh forwarding;
- can retain runtime world/route evidence without reconstructing it in Telos source.

---

# 6. Specification / implementation inconsistencies that must be resolved first

The implementation cannot be considered complete while its public API and its normative docs describe materially different systems.

## 6.1 Pending target types are specified but not implemented

Normative specs define:

```text
PendingCallableTarget<R,A,Out>
PendingGetterTarget<R,T>
```

Current Universe source does not define these types.

Current semantic `TargetViewKind` also has no pending variants. It currently contains:

```text
Class
Data
Callable
Getter
NullaryMethod
UnaryMethod
Setter
Storage
MutableProperty
DataComponent
```

The current `ImplementationContext.provide` accepts an ordinary:

```text
CallableTarget<R,A,Out>
```

and plan validation later checks whether that target happens to be pending.

That is weaker than the specified typed authority model.

### Required decision

Prefer implementing explicit pending target views.

Why:

- source typing then makes provider-only operations impossible on ordinary executable targets;
- provider authority is explicit in the target type;
- `ImplementationDerive` applicability can distinguish transformation from provision;
- diagnostics become earlier and clearer;
- compiler contexts expose less authority.

If the implementation intentionally retains ordinary `CallableTarget` plus transaction validation instead, the spec must be amended consistently across `model.md`, `developer-api.md`, `layout.md`, `case-representation-and-provision.md`, and `syntax-and-migration.md`.

---

## 6.2 `LayoutSlot` API differs from the spec

Normative developer API:

```telos
native primitive class LayoutSlot<R,T> is Object {
  native get(_ receiver: R) -> T
  native set(_ receiver: R, _ value: T) -> Unit
  native getOrInit(_ receiver: R, _ initializer: () -> T) -> T
}
```

Current Universe source:

```telos
export data LayoutSlot<R,T> internal(_ key: Symbol)
```

The VM already has private hidden-slot resolution/read/write helpers, but no matching source-facing operations.

### Required decision

There are two coherent designs:

**A. Slot capability owns access**
```text
slot.get(receiver)
slot.set(receiver, value)
```

**B. Invocation capability owns access**
```text
invocation.layoutGet(slot)
invocation.layoutSet(slot, value)
```

The specs currently use both patterns in different tiers: implementation slots via `LayoutSlot`, dynamic slots via `DeclarationInvocation`.

That can be coherent, but the Universe implementation must expose the required primitives and carry enough application identity to prevent cross-application slot use.

The key security invariant is:

```text
(application identity, local key, nominal host)
```

not merely textual key equality.

---

## 6.3 Storage representation API is internally inconsistent

Normative `layout.md` / `developer-api.md`:

```telos
trait StorageRepresentation<T> {
  type Physical

  initialize(_ logical: T) -> Self::Physical
  read(_ cell: StorageCell<Self::Physical>) -> T
  write(_ cell: StorageCell<Self::Physical>, _ value: T) -> Unit
}
```

Current Universe source:

```telos
trait StorageRepresentation<T> {
  type Physical
  encode(_ logical: T) -> Self::Physical
  decode(_ physical: Self::Physical) -> T
}
```

Current compiler lowering explicitly projects witnesses for:

```text
encode(_)
decode(_)
```

not `initialize/read/write`.

This is not a cosmetic mismatch. The two APIs have different semantic power.

### `encode/decode` model

Good for:

- pure representation transforms;
- immutable/transparent codecs;
- simple compact backing.

Cannot naturally express:

- cell-aware read/write;
- atomic operations;
- weak handles;
- representation with mutation protocol independent of logical assignment;
- storage requiring special initialization behavior.

### `initialize/read/write` + `StorageCell` model

Supports richer storage policy while retaining logical `T`.

The specification currently describes richer representation semantics and explicitly mentions use cases that require more than pure encode/decode.

### Required decision

Before implementing representation lowering, settle this API.

Given the current scoped decision that `@weak`, `@atomic`, and fixed-width built-ins are out of scope, a pure encode/decode model may be sufficient for the first implementation. If that is the intended scope, update the normative specs to say that `StorageRepresentation` is currently pure and defer cell-aware representations to a later protocol.

Otherwise, implement `StorageCell`, `initialize/read/write`, and corresponding runtime storage hooks now.

Do not implement physical layout against one protocol while leaving the public spec describing another.

---

## 6.4 Layout applicability marker traits are missing

`developer-api.md` describes constraints such as:

```text
StatefulLayoutTarget<R>
StorageLayoutTarget<R,T>
RegistrationTarget
```

The current Universe implementation allows broader context operations and relies more heavily on transaction-time rejection.

This weakens the "typed capability first, conflict validation second" model.

### Completion requirement

Decide which restrictions must be expressed:

- statically through compiler-derived marker evidence;
- dynamically during declaration-plan validation.

A useful rule:

> If legality is intrinsic to target *shape*, encode it in compiler-derived target evidence. If legality depends on interactions between multiple attribute applications, validate it in the declaration transaction.

Examples:

- data cannot host receiver-local mutable hidden state: shape-level restriction;
- two attributes cannot own the same physical representation: transaction conflict;
- pending-only provider authority: target-state restriction, preferably explicit target type;
- duplicate registration key: registry policy / transaction conflict.

---

## 6.5 Lifecycle ordering does not match the compiler

Normative lifecycle:

```text
Layout
↓
nominal derivation
↓
Implementation
↓
Registration
↓
Dynamic
↓
freeze/publication
```

Current compiler hook order:

```rust
pub const PHASE_ORDER: [PrivilegedProtocol; 5] = [
    PrivilegedProtocol::Layout,
    PrivilegedProtocol::Implementation,
    PrivilegedProtocol::Dynamic,
    PrivilegedProtocol::DynamicClass,
    PrivilegedProtocol::Registration,
];
```

That is:

```text
Layout
Implementation
Dynamic
DynamicClass
Registration
```

The difference is observable in hook evaluation order, diagnostics, and any ordering-dependent static failure.

### Completion requirement

Align implementation and spec.

Recommended ordering:

```text
Layout
Implementation
Registration
Dynamic
DynamicClass
```

with compiler-owned nominal derivation logically between layout and implementation *if* the architecture truly requires that ordering.

However, current `Eq`/`Hash` derivation is an AST elaboration pass before semantic analysis. Moving it deep into attribute staging would add complexity and weaken its useful "ordinary conformance declaration" model.

A better reconciliation is likely:

1. **parse-time/syntax derivation expansion** forms ordinary generated declarations;
2. **semantic validation of derivation obligations** operates over logical state;
3. attribute layout planning does not mutate that logical state;
4. implementation attributes may later transform derivation-owned callables only where allowed.

Then amend lifecycle language to distinguish *derivation request expansion* from *effective semantic derivation validation/publication*.

---

# 7. Completion scope: attribute core

The attribute core is the common substrate all four families depend on.

## 7.1 Application identity

Must remain stable across:

- repeated same-name attributes;
- source-order changes;
- module reload;
- semantic snapshot reconstruction;
- artifact serialization;
- generic declaration specialization.

Required invariant:

```text
AttributeApplicationId
≠ source span
≠ runtime object pointer
≠ attribute name alone
```

The current implementation is moving in the right direction.

### Verify closely

- how occurrence ordinals are fingerprinted;
- whether inserting an unrelated attribute changes every later application's stable identity;
- how imported applications are reconstructed;
- whether source provenance and semantic identity are intentionally separate.

---

## 7.2 Attribute marker and privilege are orthogonal

The design correctly separates:

```text
A |= Attribute
```

from:

```text
A |= LayoutDerive<...>
A |= ImplementationDerive<...>
A |= DynamicBehavior<...>
A |= RegistrationDerive<...>
```

Completion requirement:

- ordinary attachment must require exact `Attribute` conformance;
- privileged protocol implementation must not manufacture `Attribute` evidence;
- an attribute may implement multiple privileged protocols without coherence ambiguity;
- passive attributes must remain runtime-materializable even when they have no privileged product.

---

## 7.3 Static configuration

Privileged configuration must use the ordinary static evaluator.

Required behavior:

```text
@retry(every: 13s, maximum: 5)
```

must reduce through the same binding-backed numeric suffix semantics as:

```text
retry(every: s(13), maximum: 5)
```

No special duration parser or attribute evaluator is allowed.

Completion requirements:

- fresh deterministic evaluation budget per application;
- no order-visible mutable compile-time state between applications;
- no fallback to passive runtime construction if a privileged configuration fails static reduction;
- diagnostics preserve the written source span;
- imported `const` dependencies participate in invalidation;
- static values materialize without rerunning the source initializer at module load.

---

## 7.4 Compiler-issued contexts

The current staged effect host is a strong design.

Completion requirements:

- context calls recognized by exact canonical callable identity;
- user-declared lookalike methods cannot gain compiler authority;
- context object must be exactly the issued instance;
- target handle must be exactly the issued target;
- context operations cannot execute in ordinary static evaluation;
- effects are not memoized away;
- hook failures abort the declaration transaction;
- every effect retains source provenance and checked evidence.

---

# 8. Completion scope: target views and applicability

Target-view correctness is foundational because all privileged authority depends on it.

Required target families from the specs include:

```text
ClassTarget<R>
DataTarget<D>

CallableTarget<R,A,Out>
GetterTarget<R,T>
SetterTarget<R,T>
NullaryMethodTarget<R,Out>
UnaryMethodTarget<R,A,Out>

StorageTarget<R,T>
MutablePropertyTarget<R,T>
DataComponentTarget<D,T>

PendingCallableTarget<R,A,Out>
PendingGetterTarget<R,T>
```

Potential general declaration handle:

```text
DeclarationTarget<T>
```

if retained by the final API.

## Required semantic behavior

1. Form all target views that genuinely correspond to one canonical source declaration.
2. Run ordinary conformance solving against each privileged protocol.
3. Select the unique most-specific applicable view.
4. Reject incomparable matches with `attribute.target-ambiguous`.
5. Never choose by source order.
6. Never use a selector string as mutation authority.
7. Preserve declared Pack/result shape.
8. Preserve nominal host independently from runtime caller surface.

## Additional close look

Getter/member shape classification must be robust for:

- ordinary zero-argument method versus getter;
- stored property getter versus computed getter;
- setter;
- index accessor;
- class-side/static member;
- generic callable;
- rest/Pack callable.

Pending target formation must happen only after ordinary declaration shape is known and only for permitted concrete declarations.

---

# 9. Completion scope: provider preflight

Current `provider_preflight`:

- considers directly attached callable applications;
- requires an admitted `Implementation` protocol;
- skips abstract classes;
- recognizes declaration-only methods/getters;
- marks them pending.

This is useful, but provider semantics require more precision.

## Required properties

A declaration-only body may be deferred only when all of the following hold:

- the declaration is an ordinary source-declared concrete class/inherent callable;
- it has no existing source/native/foreign/intrinsic implementation;
- a directly attached privileged application is applicable for implementation provision;
- the selected provider target shape is legal;
- final/static/access/route constraints allow provision;
- the transaction must end with exactly one effective provider.

## Important question to resolve

The current preflight records any admitted `ImplementationDerive` application, but `ImplementationDerive` is also used for transforms.

Therefore preflight currently cannot know whether the hook will actually call `provide`.

That is acceptable only if the semantic contract is:

> “presence of an applicable implementation derivation authorizes temporary deferral; hook execution then must resolve the pending obligation.”

If the normative rule instead requires proof that a specific provider-capable target exists, explicit `Pending*Target` types are the cleaner solution.

## Diagnostics

Required causal behavior:

- hook fails → report hook failure;
- no provider effect after successful hook → `attribute.pending-provider-unsatisfied`;
- two successful provider effects → `attribute.pending-provider-ambiguous`;
- provide on a non-pending target → type error with pending target API, or deterministic plan conflict if the weaker API is retained.

Avoid emitting misleading secondary missing-body errors when a more precise provider failure already explains the cause.

---

# 10. Completion scope: hidden layout slots

Current branch already implements significant pieces:

- transaction reservation;
- prohibition on hidden mutable state for data;
- physical `ClassLayout.hidden_attribute_slots`;
- slot allocation after ordinary instance fields;
- inherited-prefix validation;
- VM-private lookup;
- receiver class/subclass validation;
- read/write helpers;
- GC tracing of ready chain payloads.

## Remaining requirements

### 10.1 Source API

Implement the chosen `LayoutSlot` / `DynamicLayoutSlot` APIs.

### 10.2 Initialization

Define initial slot state.

Questions that must have one answer:

- Is a reserved slot initially `nil`, an uninitialized sentinel, or a type-specific default?
- How is `getOrInit` made atomic with respect to ordinary single-threaded or future concurrent semantics?
- Can `get` before initialization occur?
- If yes, what error does it produce?

### 10.3 Inheritance

Current VM validates strict subclass use while relying on the inherited layout prefix preserving offsets.

Verify:

- subclass field additions never shift base hidden slots;
- base application identity resolves to base layout;
- descendant application with the same textual key is independent;
- class-wide attributes on descendants get descendant-owned slots, not base mutation.

### 10.4 Generic classes

Hidden slot logical type can depend on owner generic parameters.

Verify that:

- one class layout can represent the generic slot schema;
- runtime type checking/materialization uses the actual applied class environment where needed;
- no closed runtime descriptor is incorrectly cached for all specializations.

### 10.5 Artifacts

Currently **not supported**. Executable capture rejects any class layout containing hidden attribute slots.

This must be implemented before artifact closure.

---

# 11. Completion scope: physical storage representation

This is a distinct subsystem, not “one more hidden slot.”

The source declaration retains logical type `T`; the representation owns physical backing.

## Required architecture

```text
logical declaration
      T
      |
      v
StorageRepresentation<T>
      |
      v
physical representation P
      |
      v
object/data layout
```

All language-visible semantics remain in the logical domain.

## Required integration points

### Construction

Every logical initial value must be translated into physical storage.

### Field/property read

Physical backing must be projected into `T`.

### Field/property write

Logical `T` must be converted/stored according to the representation protocol.

### Constructor initialization analysis

Constructor definite-initialization rules must continue to reason about the logical member.

### Data products

If component representation is allowed:

- product construction;
- decomposition;
- pattern matching;
- structural equality;
- hash derivation;
- reflective `ProductShape`;
- variant payload extraction

must remain logical.

### GC

Tracing must follow the actual physical value.

A representation may not accidentally hide a heap reference from the collector.

### Reflection

Reflect:

```text
logicalType = T
effect = StorageRepresentation
```

Do not expose raw physical offsets or substitute the physical type into structural reflection.

### Derivation

`Eq` and `Hash` must consume logical components, never physical bytes/words/handles.

## Current blocker

The compiler has representation descriptors and checked encode/decode witness projection but deliberately rejects representation plans before codegen.

Therefore no representation example is currently end-to-end.

---

# 12. Completion scope: implementation transforms

The implementation tier is supposed to wrap an already-declared body while preserving the same callable contract.

## 12.1 Required runtime chain entry

Ordinary dispatch still selects the method.

Then:

```text
selected MethodObject
      |
      v
frozen attribute chain?
      |
  no  |  yes
      |   v
      | implementation mediator 0
      |   ↓
      | implementation mediator 1
      |   ↓
      | effective body
      v
ordinary body
```

The VM must not discover transforms by scanning attached runtime attribute values.

## 12.2 Invocation frame

Current `AttributeImplementationCall` correctly stores:

- exact selected method object;
- original receiver;
- selector;
- evaluated arguments;
- target runtime type environment;
- target runtime conformance environment;
- frozen materialized chain.

This is a good base.

## 12.3 Witness materialization

The latest commit adds explicit materialization of type/conformance recipes against an already-established target environment rather than implicitly using `frames.last()`.

This is essential.

The runtime must preserve this rule:

> A wrapper/provider witness is instantiated in the selected target call's semantic environment, not in the wrapper object's lexical environment and not in whatever frame happens to be topmost.

## 12.4 Required call semantics

For each mediator:

1. materialize or reuse its static attribute transformer value;
2. resolve the preselected `ImplementationTransform` witness without trait search;
3. construct an invariantly typed VM invocation frame;
4. invoke the witness method;
5. check/propagate the expected result;
6. allow nested `proceed`.

Getter and setter forms must use their shape-specific frame protocols.

## 12.5 `proceed(with:)`

Replacement arguments must be checked against the already-selected declaration's argument shape.

No route reselection.

No selector lookup.

No surface widening.

For setter replacement, preserve the exact logical assigned value type.

---

# 13. Completion scope: provider execution

A provider is the terminal base implementation of a pending declaration.

Required chain:

```text
dynamic mediators
      ↓
implementation transforms
      ↓
provided body
```

The provider body has no `proceed`.

## Runtime requirements

- construct `DerivedInvocation<R,A,Out>` or `DerivedGetterInvocation<R,T>`;
- invoke the preselected `ImplementationBody` witness;
- run under the target call's type/conformance environment;
- preserve original receiver and argument Pack;
- return exactly the declared result;
- do not create another method identity;
- do not re-run route selection.

## Static/runtime ownership

The source declaration owns:

- selector;
- visibility;
- generic binders;
- argument/result contract;
- route identity;
- finality/access rules.

The provider owns only executable behavior behind that declaration.

---

# 14. Completion scope: dynamic declaration mediation

This is the most architecturally demanding runtime piece.

## 14.1 Dispatch boundary

The required ordering is:

```text
ordinary typed dispatch
      |
      v
selected Site / Arm / declaration
      |
      v
declaration dynamic mediator chain
      |
      v
implementation transform chain
      |
      v
effective body
```

The dynamic mediator must receive actual runtime caller-surface evidence.

It must not use installation-time `CallableTarget<R,A,Out>` as a substitute for `S/Site/Arm`.

## 14.2 VM-owned `DeclarationInvocation`

Recommended payload should retain at least:

```text
nominal host R
actual caller surface S
accepted Site
selected Arm
selector
fixed route generic arguments
Arm::Arguments
result contract
hidden receiver
next dynamic cursor
effective implementation-chain entry
dispatch world / call evidence required for explicit forwarding
attribute application identity for hidden-state access
```

Not all of these need to be directly stored if some are recoverable from one immutable accepted-call descriptor, but the VM must not rediscover them by repeating route resolution during `proceed`.

## 14.3 `proceed`

Semantics:

```text
current dynamic mediator = M[i]
stored cursor = i + 1

proceed(args)
  → dynamic M[i+1] if present
  → otherwise implementation chain
```

Repeated `proceed` starts from the same stored cursor.

## 14.4 `forward(to:)`

This is intentionally different.

`forward` performs a **fresh ordinary typed send** to the supplied target, so route selection/interception rules apply normally.

Do not implement `proceed` in terms of `forward`.

## 14.5 Late generic binding

`DeclarationIntercept<R>.intercept<S,Site,Arm>` has runtime-supplied method generics.

The current `AttributeProtocolWitnessLoweringSpec` stores only:

```text
requirement
RuntimeConformanceSlotRecipe
```

The existing typed interception subsystem already has machinery such as:

```text
InterceptionHandlerGroundBindings
project_interception_handler_ground_bindings(...)
```

The attribute dynamic path should reuse or generalize that machinery.

Completion requires an explicit answer for how `S`, `Site`, and `Arm` are bound to the selected witness callable's stable generic parameters at runtime.

This is a major close-look item.

## 14.6 Hidden receiver-local state

Dynamic mediation may use `DynamicLayoutSlot<R,T>` only through the VM-created invocation.

The interceptor must not receive the raw hidden target receiver merely to access state.

Implement:

```text
layoutGet
layoutSet
layoutGetOrInit
```

as VM operations that combine:

```text
invocation hidden receiver
+
originating attribute application identity
+
slot local key
```

and validate nominal host ownership.

---

# 15. Completion scope: registration

Registration is currently the closest privileged feature to end-to-end runtime publication.

Current branch has:

- staged `Publish` effect;
- transaction registration records;
- runtime materialization descriptors;
- module-level runtime registration storage;
- atomic publication after successful module initializer execution.

That is a good base.

## Remaining requirements

### 15.1 Public consumption API

Define how frameworks query registrations.

The runtime should expose a typed framework-facing abstraction rather than force consumers to inspect `ModuleObject` internals.

### 15.2 Duplicate semantics

The core language should distinguish:

- declaration transaction correctness;
- registry-specific duplicate key policy.

The spec says framework registry duplicate semantics are not dispatch semantics.

Decide whether duplicate policy is:

- encoded by the attribute hook before publish;
- enforced by a registry adapter;
- validated by the module publication transaction.

### 15.3 Target authority

A registration record may identify a callable, but metadata discovery must not automatically grant unchecked invocation authority.

If a framework needs executable invocation, it should obtain a statically checked adapter/capability.

### 15.4 Artifacts

Registrations must survive source/artifact equivalence.

Current semantic artifact import drops privileged attribute products, so this is not yet proven.

### 15.5 Reflection

Registration provenance should describe the existing declaration. It must not create synthetic routes or surface entries.

---

# 16. Completion scope: reflection and provenance

The attribute reflection proposal is currently much further ahead in the docs than in implementation.

Normative reflection proposes descriptive values such as:

```text
DeclarationMetadata
StorageMemberDescriptor
DataComponentDescriptor
DataVariantDescriptor
AttributeApplicationDescriptor
AttributeTargetDescriptor
AttributeEffectDescriptor
```

plus:

```text
MethodDescriptor.attributeApplications
TypeConstructor.declarationMetadata(...)
Behavior.declarationMetadata
```

Current branch comparison contains no corresponding implementation of these new public reflection products.

Existing Universe reflection still includes:

```telos
primitive class DynamicMethod {
  native attributes<T>() -> PositionalPack<T>
}
```

while the candidate attribute reflection document says a typed `method.attributes<A>()` primitive is not the canonical metadata model and that `MethodDescriptor.attributes: PositionalPack<Any>` is the owner.

This must be reconciled with the accepted reflection specifications outside the attribute subtree.

## Required reflection rules

### Structural identity must not change

Attributes do not participate in:

- `SurfaceDescriptor` identity;
- route identity;
- callable signature identity;
- structural product/variant identity;
- `TypeDescriptor` semantic identity.

### Descriptive provenance must be available

Expose:

- attached values;
- application source order;
- static/runtime-retained stage;
- target category;
- effect categories;
- representation/mediation provenance where permitted.

### Do not expose authority

Reflection must not expose:

- compiler target/context handles;
- mutable `LayoutSlot`;
- hidden receiver;
- raw slot offset;
- continuation;
- selected-arm evidence;
- `DynamicMethod` acquisition merely from metadata;
- live compiler transaction state.

### Snapshots/worlds

A reflected descriptor must remain a snapshot of its publication world.

Later publication must not mutate a previously captured descriptor.

---

# 17. Completion scope: artifacts

This is one of the largest remaining cross-cutting gaps.

## 17.1 Executable artifact capture currently rejects hidden slots

`telos-core/src/artifact/capture.rs` has an explicit failure:

```text
executable artifacts cannot yet persist
hidden attribute slot identities
```

and rejects classes whose `ClassLayout.hidden_attribute_slots` is non-empty.

Therefore stateful layout attributes are not executable-artifact compatible.

## 17.2 Executable artifact capture currently rejects executable attribute chains

The same capture path records whether a method has an `attribute_chain` and then rejects:

```text
attribute executable chain
```

Thus implementation and dynamic attributes are not artifact compatible.

## 17.3 Semantic artifact import drops privileged products

`telos-semantic/src/artifact/import.rs` currently reconstructs snapshots with:

```rust
attribute_analyses: Arc::new(BTreeMap::new()),
privileged_attributes: Arc::new(BTreeMap::new()),
pending_attribute_providers: Arc::new(BTreeMap::new()),
```

That is not sufficient for source/artifact equivalence of the new attribute system.

## Required artifact products

Persist or deterministically reconstruct:

- stable attribute application identity;
- materialized static configuration;
- selected privileged protocol conformance;
- selected target view;
- staged normalized effects, or the equivalent frozen plan;
- hidden slot schema;
- representation plans;
- executable chain topology;
- provider identity;
- dynamic mediator identity;
- registration records;
- required runtime type recipes;
- required conformance witness recipes;
- reflection provenance.

## Required artifact validation

On load, validate:

- declaration identities still resolve;
- target schemas agree;
- witness recipes reference valid metadata pools;
- slot keys/applications match class layout;
- method chains reference the exact intended method;
- no stale generic/conformance layout is accepted;
- publication fingerprints agree.

---

# 18. Completion scope: fingerprints and incremental invalidation

The specification requires a publication fingerprint to include at least:

```text
attribute nominal declaration identity
canonical reduced configuration value
canonical target identity/schema
selected privileged conformance
normalized attribute effects
static dependencies
relevant derivation dependencies
```

Current branch has some semantic snapshot and type-root integration, but no complete attribute-plan fingerprint product is evident.

## Required invalidation edges

Changing any of the following must invalidate the affected attribute publication product:

1. attribute constructor definition;
2. imported constant used in configuration;
3. numeric suffix binding used by configuration;
4. privileged protocol conformance;
5. selected hook body;
6. target declaration signature;
7. storage/member shape;
8. superclass/publication closure affecting class-wide mediation;
9. another attribute application in the same declaration transaction;
10. provider availability;
11. generic/conformance witness plan;
12. logical component set relevant to derivation;
13. registration metadata/key;
14. reflection metadata if separately cached.

## Required equivalence property

For unchanged source:

```text
cold analysis
==
incremental reanalysis
==
semantic artifact load
==
executable artifact load
```

for all observable attribute semantics.

---

# 19. Completion scope: derivation integration

The new `telos-ast/src/derivation.rs` is a useful design because `Eq`/`Hash` requests become ordinary conformance declarations.

That should be retained unless a concrete semantic issue requires moving the machinery.

## Required guarantees

- derivation is explicit;
- duplicate requests are rejected;
- unsupported derivations are rejected;
- generic component constraints become ordinary evidence requirements;
- `Hash` does not silently imply `Eq`;
- derived equality/hash reason about logical state;
- hidden attribute slots never become equality/hash inputs;
- physical representation never becomes equality/hash input;
- attributes cannot create nominal conformance;
- implementation attributes may only transform a derivation-owned callable where the derivation owner permits it.

## Ordering reconciliation

Current specs describe:

```text
layout
→ nominal derivation
→ implementation
```

while AST expansion occurs earlier.

Recommended interpretation:

```text
parse
→ expand explicit derivation request into generated ordinary declarations
→ semantic logical-state/evidence validation
→ attribute layout planning
→ implementation attribute effects
```

The important semantic invariant is not the physical time the AST node is synthesized. It is that derivation meaning depends on logical declaration state, not the eventual physical representation.

Update lifecycle docs accordingly if this interpretation is accepted.

---

# 20. Coexistence with the legacy/builtin attribute compiler

`telos-core/src/compiler/attributes.rs` still contains the existing compiler attribute expansion infrastructure for constructs such as:

- `@requires`;
- `@ensures`;
- `@invariant`;
- accessor generation;
- `@data`;
- `@ignore`;
- historical attribute-class machinery.

The new typed attribute system is being integrated beside this machinery.

This boundary needs explicit closure.

## Required decisions

For every existing builtin attribute, classify it as one of:

```text
A. remains compiler-only syntax/expansion;
B. migrates to the new Attribute protocol;
C. is removed;
D. becomes a standard-library user-defined attribute;
E. remains a separate accepted language feature that merely shares @ syntax.
```

Do not accidentally run both the old expander and the new runtime/privileged path for the same application.

## Required invariant

A user-defined attribute name must not impersonate a compiler-reserved expansion where the compiler owner still reserves that spelling.

Conversely, names removed from compiler ownership should resolve through ordinary user attribute rules.

This should be tested deliberately.

---

# 21. Compiler phase and publication model

A coherent final publication pipeline should have one authoritative phase diagram.

Recommended logical pipeline:

```text
P0  parse
P1  elaborate explicit derivation requests / source sugar
P2  form nominal declarations, callable schemas, logical storage
P3  type-check attribute construction and Attribute evidence
P4  discover privileged protocol heads
P5  reduce privileged configuration
P6  form/select canonical target views
P7  provider preflight
P8  execute layout hooks
P9  validate logical derivation obligations / generated witnesses
P10 execute implementation hooks
P11 require pending bodies satisfied
P12 validate effective callable rules
P13 execute registration hooks
P14 execute dynamic / class-dynamic hooks
P15 validate combined declaration transaction
P16 project runtime recipes
P17 install layouts/method chains/registrations
P18 freeze publication
```

Some implementation phases may run earlier internally for compiler convenience, but the resulting semantics must be equivalent to this dependency order.

## Atomicity

`ATTR-ATOMIC-PUBLICATION` must hold at two levels:

### Semantic atomicity

No `FrozenAttributePlan` exists if the declaration transaction conflicts.

### Runtime publication atomicity

No partially installed combination of:

- layout;
- representation;
- method chain;
- provider;
- registration;
- reflective provenance

may become observable as a successfully initialized declaration.

Registration publication already stages before committing. Equivalent discipline is required for other runtime products.

---

# 22. Runtime chain implementation requirements

This is the highest-priority engineering slice.

## 22.1 Shared continuation kernel

Implement one kernel conceptually equivalent to:

```rust
enum AttributeContinuationRequest {
    Captured,
    Replacement(Value),
}

fn resume_attribute_chain(
    invocation: AttributeInvocationPayload,
    request: AttributeContinuationRequest,
) -> VmDriveResult<CallOutcome>
```

The frame-specific primitives should be thin decoders.

## 22.2 Chain cursor

The payload must represent the **next** entry, not the current entry.

That makes repeatability natural.

## 22.3 Base body

At end-of-chain:

```text
Declared
→ invoke exact selected source/derived method body

Provided
→ invoke provider witness with DerivedInvocation
```

## 22.4 No redispatch

The exact selected declaration must remain fixed.

`proceed` must not call the normal selector lookup path.

## 22.5 Environment preservation

Use:

```text
AttributeImplementationCall.type_environment
AttributeImplementationCall.conformance_environment
```

as the parent environments for witness materialization.

The latest `materialize_*_against` changes are intended for exactly this.

## 22.6 Stack/frame ownership

Carefully define:

- where receiver/arguments are stored while wrapper runs;
- how replacement arguments are placed;
- how the original method frame is eventually activated;
- how non-local returns/errors interact with wrapper frames;
- how temporary roots are truncated on every exit path.

## 22.7 GC

Trace:

- receiver;
- captured arguments;
- materialized transformer/provider values;
- frozen chain values;
- any escaped invocation capability;
- any world/continuation lease if dynamic forwarding requires one.

---

# 23. Generic correctness requirements

Attributes stress almost every generic layer in Telos.

The following cases require direct examination:

## Generic host

```telos
class cache<K,V> { ... }
```

## Generic method

```telos
map<T>(_ value: T) -> T
```

## Generic attribute

```telos
data wrapper<T>(...)
```

## Generic transformer/provider

```telos
ImplementationTransform<R,A,Out>
```

## Generic dynamic interceptor

```telos
intercept<S,Site,Arm>(...)
```

## Conditional conformance

A transformer's protocol witness may depend on caller/host generic evidence.

### Required invariants

- target declaration generic environment is preserved;
- wrapper object's own generic environment cannot shadow target evidence;
- conformance witness recipes are materialized from compiler-selected evidence;
- no runtime trait search is introduced for already-proven effects;
- forwarded/assumed evidence preserves the correct caller slot mapping;
- dynamic `Site/Arm` method generics are late-bound from accepted dispatch evidence;
- artifact relocation preserves stable generic parameter identity.

---

# 24. Inheritance and publication closure

This needs a dedicated close look before class-wide dynamic attributes are enabled.

Questions requiring exact answers:

1. Does a member attribute remain owned by the base declaration when inherited?
2. If a descendant overrides the method, does the base declaration's mediation apply to the override?
3. Does class-wide mediation on the base enumerate only the base's publication closure?
4. Does a descendant receive a separately frozen class-wide chain?
5. How do external inherent/conformance contributions enter the publication closure?
6. What happens to final methods?
7. What happens to compiler-owned non-interceptable methods?
8. Are trait-default implementations mediated at the nominal declaration or effective method object?

The spec states that class-wide binding freezes over already-admitted interceptable declarations and does not reopen later.

The implementation must derive its method set from the same canonical dispatch/coherence publication model used by ordinary Telos, not from a simple source member scan.

---

# 25. Reflection implementation requirements

Recommended implementation work:

## 25.1 Define Universe descriptor types

Add/refine source declarations for:

```text
AttributeStage
AttributeTargetDescriptor
AttributeEffectDescriptor
AttributeApplicationDescriptor
DeclarationMetadata
StorageMemberKind
StorageMemberDescriptor
DataComponentDescriptor
DataVariantDescriptor
MediationTier
```

## 25.2 Add runtime metadata projection

Compiler/lowering must retain enough immutable provenance to materialize those descriptors.

## 25.3 MethodDescriptor integration

Expose:

```text
attributes
attributeApplications
```

without adding a parallel decorated-method identity.

## 25.4 TypeConstructor/Behavior metadata

Add viewer-aware declaration metadata access while obeying existing reflection authority.

## 25.5 Component metadata

Ensure tuple- and record-shaped components are represented symmetrically.

## 25.6 Snapshot stability

Reflected metadata must be tied to the same publication world/snapshot as the owning descriptor.

---

# 26. Registration implementation requirements

Recommended API layering:

```text
RegistrationDerive<Target>
        ↓
RegistrationContext.publish(...)
        ↓
Frozen registration product
        ↓
Module initialization publication
        ↓
Framework-owned typed catalog
```

Core should provide:

- typed target identity;
- key/metadata static payload;
- application provenance;
- deterministic publication;
- no synthetic route creation.

Framework libraries should own:

- key domain;
- duplicate rules;
- lookup;
- executable adapter policy.

This keeps HTTP routing, CLI commands, test discovery, events, serialization, etc. out of the language core while still giving them compiler-checked registration.

---

# 27. Detailed implementation work packages

## WP0 — Reconcile the normative API

**Priority: P0**

Resolve these differences before deeper runtime work:

- `Pending*Target` present or removed;
- `LayoutSlot` access model;
- `StorageRepresentation` protocol shape;
- `StorageCell` / `PhysicalStorage`;
- `DeclarationInvocation` primitive vs data closure model;
- target marker traits;
- phase ordering;
- reflection canonical API.

### Gate

There must be one source-of-truth API reflected consistently in:

```text
README.md
model.md
developer-api.md
lifecycle.md
layout.md
dynamic.md
reflection.md
case-*.md
packages/universe/src/attribute.telos
```

---

## WP1 — Finish target-view authority

**Priority: P0**

Implement missing pending target views if retained.

Validate target applicability for every supported declaration kind.

### Gate

No privileged context operation relies on a target shape that cannot be represented by the target type/evidence model.

---

## WP2 — Finish provider preflight and body obligations

**Priority: P0**

Ensure pending body deferral is precise and diagnostic-safe.

### Gate

For a concrete declaration-only method/getter:

```text
0 provider effects → deterministic unsatisfied error
1 provider effect  → accepted
2+ provider effects → deterministic ambiguous error
```

No source-declared API is invented.

---

## WP3 — Finish implementation chain runtime

**Priority: P0 / critical**

Implement:

- chain entry;
- mediator activation;
- invocation frame allocation/virtualization;
- witness activation;
- repeatable cursor;
- replacement arguments;
- declared body fallback;
- provided body execution.

### Gate

Remove `AttributeChainLoweringUnimplemented`.

---

## WP4 — Finish dynamic declaration mediation

**Priority: P0 / critical**

Implement the VM-owned `DeclarationInvocation`, late `S/Site/Arm` binding, `proceed`, `forward`, and hidden-state operations.

### Gate

`@retry`-style multiple `proceed()` works without re-entering outer mediators or rerunning route selection.

---

## WP5 — Finish hidden-slot developer API

**Priority: P1**

Wire source-facing slot operations to VM-private slot lookup/read/write.

### Gate

A pure Telos attribute can reserve and use application-owned state without exposing an ordinary field.

---

## WP6 — Finish physical storage representation

**Priority: P1**

Settle protocol, then integrate with storage layout and access.

### Gate**

Remove `AttributeRepresentationLoweringUnimplemented`.

Logical reflection/derivation remains unchanged.

---

## WP7 — Close registration API

**Priority: P1**

Expose typed catalog consumption and artifact persistence.

### Gate

A user-defined registration attribute can be discovered by a framework after module initialization from both source and artifact-loaded builds.

---

## WP8 — Implement reflection provenance

**Priority: P1**

Implement descriptor types and projection.

### Gate

Attribute application/effect metadata is observable without granting execution/compiler authority.

---

## WP9 — Artifact closure

**Priority: P1 / release blocker**

Persist/reconstruct hidden slots, chains, representation plans, registrations, and provenance.

Remove artifact capture rejection paths.

### Gate

Cold source compilation and artifact load are observationally equivalent.

---

## WP10 — Incremental fingerprint closure

**Priority: P1**

Add normalized publication-plan fingerprints and dependency edges.

### Gate

Changing configuration/hook/evidence/target invalidates exactly the affected products; unrelated declarations remain reusable.

---

## WP11 — Derivation reconciliation

**Priority: P1**

Align lifecycle documentation with AST derivation implementation and verify logical-state semantics.

### Gate

Representation changes cannot alter derived `Eq`/`Hash`.

---

## WP12 — Diagnostics

**Priority: P1**

Ensure deterministic codes, primary/secondary spans, and causal suppression.

Important codes include:

```text
attribute.non-static-configuration
attribute.illegal-target
attribute.target-ambiguous
attribute.surface-mutation
attribute.storage-illegal
attribute.pending-provider-ambiguous
attribute.pending-provider-unsatisfied
attribute.implementation-conflict
attribute.elaboration-failed
```

### Gate

No “unimplemented” diagnostic remains on a supported attribute path.

---

## WP13 — Reference attributes

**Priority: P2**

Use ordinary Telos source to prove architecture.

Recommended progression:

```text
@tag / passive metadata
@route / registration
@lazy / hidden state + implementation transform
@config / pending getter provider
@rpc / generic callable provider
@trace / dynamic single proceed
@retry / dynamic repeated proceed
@signal / layout + getter/setter transforms + runtime state
```

### Gate

No reference implementation requires a compiler hard-coded attribute name.

---

## WP14 — Tooling

**Priority: P2**

Language tooling should surface:

- attached value;
- target declaration;
- selected privileged capabilities;
- provider provenance;
- transform/mediation provenance;
- derived/generated body provenance.

Do not expose VM offsets or compiler context authority.

---

# 28. Required close-look investigations before code is declared done

The following deserve focused audits rather than broad repository review.

## A. `class_decl.rs` installation ordering

Study exactly when:

- class layout is fixed;
- method objects are created;
- frozen chains are attached;
- attributes are runtime-attached/frozen;
- route metadata is installed.

Ensure attribute plan validation does not run after partial mutation.

---

## B. `vm/dispatch.rs` call-entry seam

Identify the single correct point where an already-selected method should enter its attribute chain.

The seam must be downstream of route selection and access checking but upstream of target body execution.

Avoid duplicating dispatch logic.

---

## C. Witness activation

For:

```text
ImplementationTransform
GetterImplementationTransform
SetterImplementationTransform
ImplementationBody
GetterImplementationBody
DeclarationIntercept
StorageRepresentation
```

verify that:

- compiler-selected witness is retained;
- runtime does not search again;
- exact target generic/conformance environment is used;
- method-level generic binders are handled correctly.

---

## D. Dynamic late generic roles

Generalize existing typed interception machinery rather than inventing a second Site/Arm binding mechanism.

---

## E. Physical storage owner

Trace every ordinary storage operation in compiler and VM to find the one canonical representation seam.

Do not patch individual getter/setter cases independently.

---

## F. Artifact relocation

Check metadata-pool remapping for every runtime recipe nested inside attribute products.

Current materialization already remaps representation and mediator witness recipes; artifact capture still rejects the products.

---

## G. Semantic artifact import

Determine whether attribute semantic products should be serialized directly or deterministically recomputed from retained source/query products.

Leaving them empty is not an acceptable completed state.

---

## H. Reflection ownership

Reconcile candidate attribute reflection with accepted reflection specs and current `DynamicMethod` API.

---

## I. Inheritance

Use the actual dispatch publication closure, not source member enumeration, for class-wide dynamic plans.

---

# 29. Verification strategy

Verification should be layered. A green full test suite is not a substitute for proving the architecture at each seam.

## 29.1 Compile-time rapid iteration

During implementation slices:

```text
cargo check -p telos-ast
cargo check -p telos-semantic
cargo check -p telos-core
cargo check -p telos-native-meta
```

or the repository's equivalent package/workspace checks.

Run the smallest relevant check first after each structural change.

---

## 29.2 Syntax/semantic unit verification

Required focused coverage:

### Syntax

- bare attribute;
- positional/labeled/multiline args;
- repeated attributes;
- data component attrs;
- trailing deriving;
- duplicate deriving;
- malformed placement.

### Staging

- passive attribute stays passive;
- privileged config reduces;
- non-static config rejects;
- target applicability;
- most-specific selection;
- incomparable ambiguity;
- exact context identity;
- cross-context misuse;
- `reject`;
- fresh budget behavior.

### Plan

- duplicate hidden key;
- cross-application same textual key allowed;
- storage representation conflict;
- provider ambiguity;
- provider unsatisfied;
- transform stacking;
- dynamic stacking;
- fixed tier precedence;
- target outside surface;
- data hidden-state rejection.

---

## 29.3 Runtime implementation-chain verification

Required matrix:

| Scenario | Expected |
|---|---|
| one transform | wrapper → source body |
| two transforms | source order outer-to-inner |
| getter transform | correct result |
| setter transform | correct assigned value |
| `proceed(with:)` | replacement used, no redispatch |
| provider only | provider executes |
| transform + provider | transform wraps provider |
| generic transform | target generic environment retained |
| conditional witness | exact preselected evidence used |
| error from inner body | ordinary propagation |
| repeated proceed | independent calls from same cursor |

---

## 29.4 Dynamic runtime verification

Required matrix:

| Scenario | Expected |
|---|---|
| one interceptor | dynamic → implementation/body |
| two interceptors | source order |
| dynamic + transform | dynamic always outer |
| retry | repeated proceed does not re-enter outer |
| zero proceed | body skipped |
| explicit forward | fresh ordinary dispatch |
| call through two surfaces | same declaration mediator, actual `S` differs |
| generic route | actual Site/Arm/fixed generics retained |
| hidden slot | only correct application can access |
| subclass receiver | inherited slot resolves correctly |
| class-wide mediation | only publication closure members |

---

## 29.5 Representation verification

At minimum:

```text
constructor logical → physical
read physical → logical
write logical → physical
reflection reports logical type
Eq uses logical value
Hash uses logical value
artifact round trip preserves representation
GC follows physical references correctly
```

---

## 29.6 Registration verification

- local registration;
- imported registration;
- duplicate-key policy;
- module initializer failure → no partial publication;
- artifact-loaded module;
- generic target metadata;
- no route/surface mutation.

---

## 29.7 Reflection verification

Confirm:

- attribute application order;
- effect categories;
- component metadata;
- stored-property metadata;
- no hidden offsets;
- no hidden receiver;
- no continuation;
- no selected-arm capability;
- viewer/access filtering;
- snapshot immutability.

---

## 29.8 Artifact verification

For each attribute family compare:

```text
A. clean source build
B. second incremental build
C. semantic artifact reconstruction
D. executable artifact materialization
```

Observable result must match.

Negative artifact tests:

- stale target identity;
- stale witness fingerprint;
- invalid metadata pool relocation;
- hidden slot identity mismatch;
- method-chain target mismatch.

---

## 29.9 Performance verification

The specification requires no attribute scan on undecorated sends.

Measure:

- undecorated call baseline;
- one implementation transform;
- two transforms;
- one dynamic mediator;
- retry/multi-proceed;
- hidden-slot access.

Primary performance invariant:

```text
normal undecorated dispatch
must not scan Method.attributes
```

Attribute topology is publication metadata, not runtime discovery.

---

# 30. Completion gates by milestone

## Milestone A — Semantic core complete

Required:

- canonical API reconciled;
- target views complete;
- static staging complete;
- provider preflight complete;
- transaction rules complete;
- diagnostics stable.

No runtime execution claim yet.

---

## Milestone B — Implementation/provision runtime complete

Required:

- compiler chain blocker removed;
- exact method chain entry works;
- implementation invocation frames work;
- repeatable continuation works;
- provider body works;
- generics/evidence work.

At this point `@lazy`, `@config`, and implementation-wrapper examples can become real.

---

## Milestone C — Dynamic runtime complete

Required:

- VM-owned `DeclarationInvocation`;
- Site/Arm late binding;
- dynamic cursor;
- forward;
- hidden state access;
- class-wide publication closure.

At this point `@trace`, `@retry`, breaker/synchronization patterns become real.

---

## Milestone D — Representation complete

Required:

- final storage protocol;
- compiler layout integration;
- read/write/init integration;
- logical derivation/reflection;
- GC.

---

## Milestone E — Reflection/artifact closure

Required:

- public provenance descriptors;
- artifact persistence;
- incremental fingerprints;
- source/artifact equivalence.

This is the promotion/release gate.

---

# 31. Definition-of-done checklist

The feature should not be promoted from `docs/spec/next/attributes` until all applicable items below are true.

## Core semantics

- [ ] One canonical public attribute API exists.
- [ ] Every privileged operation has exact typed authority.
- [ ] Pending provider targets are resolved consistently.
- [ ] Phase ordering matches the normative lifecycle.
- [ ] No privileged hook mutates a live runtime class/method.

## Layout

- [ ] Hidden slots are usable from Telos source.
- [ ] Same textual key is isolated by application identity.
- [ ] Data cannot acquire identity-sensitive hidden mutable state.
- [ ] Inheritance preserves base slot offsets.
- [ ] Generic host slots behave correctly.

## Representation

- [ ] Final representation protocol is settled.
- [ ] Compiler no longer emits representation-unimplemented.
- [ ] Construction/read/write all use representation.
- [ ] Reflection remains logical.
- [ ] Eq/Hash remain logical.
- [ ] GC traces physical representation correctly.

## Implementation/provision

- [ ] Compiler no longer emits chain-lowering-unimplemented.
- [ ] Transform chain executes.
- [ ] Provider body executes.
- [ ] Getter/setter specialized frames execute.
- [ ] `proceed(with:)` works.
- [ ] Repeatable `proceed` is cursor-stable.
- [ ] No redispatch occurs during implementation proceed.

## Dynamic

- [ ] `DeclarationInvocation` matches the final spec.
- [ ] Accepted `S/Site/Arm` evidence is retained.
- [ ] Dynamic mediation is outer to implementation transforms.
- [ ] `forward` is a fresh send.
- [ ] Hidden receiver is not exposed.
- [ ] Dynamic hidden-slot API works.
- [ ] Class-wide closure is deterministic and frozen.

## Registration

- [ ] Registration publication is atomic.
- [ ] Framework consumption API is defined.
- [ ] Duplicate policy is defined.
- [ ] Registration grants no accidental invocation authority.
- [ ] Registrations survive artifacts.

## Reflection

- [ ] Attached values are reflected.
- [ ] Application/effect provenance is reflected.
- [ ] Component/storage metadata is reflected.
- [ ] Structural route/surface identity is unchanged.
- [ ] No hidden implementation authority leaks.

## Artifacts/incremental

- [ ] Hidden slots persist.
- [ ] Chains persist.
- [ ] Representations persist.
- [ ] Registrations persist.
- [ ] Attribute semantic products are imported/reconstructed.
- [ ] Fingerprints include normalized attribute publication inputs.
- [ ] Incremental invalidation is correct.
- [ ] Cold/incremental/artifact results agree.

## Derivation

- [ ] Eq/Hash explicit derivation is stable.
- [ ] Logical state is the derivation input.
- [ ] Representation cannot change equality/hash semantics.
- [ ] Attribute protocols cannot add nominal conformance.

## Verification

- [ ] Focused compiler checks green.
- [ ] Targeted semantic tests green.
- [ ] Runtime chain tests green.
- [ ] Dynamic tests green.
- [ ] Representation tests green.
- [ ] Artifact equivalence tests green.
- [ ] Performance invariant verified.

---

# 32. Recommended implementation order

The most efficient dependency order from current HEAD is:

```text
1. Reconcile specs ↔ Universe API
2. Add pending target types / target authority if retained
3. Align phase ordering
4. Finish implementation-chain activation
5. Finish provider execution
6. Remove chain-lowering compiler blocker
7. Implement VM DeclarationInvocation + dynamic chain
8. Implement dynamic hidden-state API
9. Settle StorageRepresentation API
10. Implement physical storage representation
11. Remove representation compiler blocker
12. Complete registration consumer surface
13. Implement reflection provenance
14. Implement artifact persistence/reconstruction
15. Add publication fingerprints/incremental closure
16. Reconcile derivation lifecycle wording
17. Build reference attributes
18. Certification/performance pass
```

Why this order:

- chain execution is currently the central runtime blocker;
- dynamic mediation builds on the same frozen-chain/environment machinery;
- representation is relatively independent but currently blocked at codegen and needs an API decision first;
- reflection and artifacts should be built against finalized runtime products, not temporary structures;
- reference libraries should prove the generic machinery rather than drive special-case compiler design.

---

# 33. File-by-file implementation map

## Specifications

```text
docs/spec/next/attributes/README.md
docs/spec/next/attributes/model.md
docs/spec/next/attributes/developer-api.md
docs/spec/next/attributes/lifecycle.md
docs/spec/next/attributes/layout.md
docs/spec/next/attributes/dynamic.md
docs/spec/next/attributes/reflection.md
docs/spec/next/attributes/composition-and-materialization.md
docs/spec/next/attributes/deriving.md
docs/spec/next/attributes/verification.md
docs/spec/next/attributes/case-*.md
```

Immediate task: reconcile internal mismatches and refresh implementation status.

## Universe API

```text
packages/universe/src/attribute.telos
telos-native-meta/src/universe.rs
telos-core/src/universe/core_classes.rs
```

Immediate task: final target/context/invocation/storage protocol.

## Parser / AST

```text
telos-ast/src/ast.rs
telos-ast/src/parser.rs
telos-ast/src/derivation.rs
telos-ast/src/structural_hash.rs
```

Immediate task: mostly verification and artifact identity.

## Semantic

```text
telos-semantic/src/attribute_analysis.rs
telos-semantic/src/attribute_staging.rs
telos-semantic/src/attribute_context.rs
telos-semantic/src/session.rs
telos-semantic/src/class_instantiation.rs
telos-semantic/src/static_eval/machine.rs
telos-semantic/src/snapshot.rs
```

Immediate task: pending targets, applicability closure, lifecycle alignment, artifact/fingerprint products.

## Compiler plan

```text
telos-core/src/compiler/attribute_plan.rs
telos-core/src/compiler/attribute_elaboration.rs
```

Immediate task: phase order and any new target/effect distinctions.

## Code generation / installation

```text
telos-core/src/compiler/lib/class_decl.rs
telos-core/src/compiler/lib/data_decl.rs
telos-core/src/compiler/lib/attribute_value.rs
telos-core/src/compiler/lib/error.rs
```

Immediate task: remove intentional blockers only after operational paths exist.

## Lowering

```text
telos-core/src/modules/semantic_lowering.rs
telos-core/src/modules/materialize.rs
```

Immediate task: dynamic late generic roles, representation final protocol, artifact-ready normalized products.

## Runtime method/heap

```text
telos-core/src/method/object.rs
telos-core/src/heap/interception.rs
telos-core/src/heap/module.rs
telos-core/src/heap/trace.rs
```

Immediate task: final invocation payloads, GC, registration/catalog representation.

## VM

```text
telos-core/src/vm/attribute.rs
telos-core/src/vm/dispatch.rs
telos-core/src/vm/interception.rs
telos-core/src/primitive/attribute_invocation.rs
```

Immediate task: chain execution, proceed, provider activation, dynamic invocation.

## Artifacts

```text
telos-core/src/artifact/capture.rs
telos-core/src/artifact/materialize.rs
telos-core/src/artifact/validate.rs
telos-semantic/src/artifact/import.rs
telos-semantic/src/artifact/projection.rs
telos-semantic/src/db/fingerprint.rs
```

Immediate task: eliminate unsupported attribute-layout/chain artifact cases and preserve semantic products.

## Reflection

```text
packages/universe/src/reflect/*
telos semantic metadata exporter
runtime reflection primitives
```

Immediate task: implement the candidate provenance ontology and reconcile current `DynamicMethod` attribute access.

---

# 34. Key architectural recommendations

## 34.1 Keep staged effects, do not turn hooks into compiler macros

The current static evaluator + compiler-issued context design is one of the best parts of the implementation.

Do not replace it with arbitrary AST mutation.

---

## 34.2 Keep declaration topology compiler-owned

Attributes should continue to be unable to:

```text
defineMethod
addRoute
addField
addComponent
addAssociatedType
addConformance
```

This is the defining safety property.

---

## 34.3 Keep declaration continuation separate from proxy continuation

`proceed` for a declaration mediator is not a fresh send.

Do not reuse proxy `Proceed` semantics.

---

## 34.4 Reuse typed interception's evidence machinery

Dynamic attribute mediation should reuse:

- accepted call-site/arm evidence;
- stable generic role mapping;
- dispatch-world capture where needed;
- checked result boundaries.

Do not create an untyped `Message` side channel.

---

## 34.5 Prefer target types over late plan errors for intrinsic authority

Pending provider authority and layout applicability are better represented in target types/evidence when possible.

Transaction conflicts should be reserved for interactions that genuinely require seeing several effects together.

---

## 34.6 Treat artifacts as part of the feature, not cleanup

Telos's semantic/runtime architecture is artifact-heavy.

An attribute feature that only works on cold source compilation is incomplete.

The current explicit artifact rejection paths are useful safety rails; replace them with serialization/validation rather than removing them prematurely.

---

# 35. Final assessment

`feat-attributes` is past the “prototype design” stage. It now has a real staged compiler architecture, real target/evidence products, real declaration transactions, real runtime chain descriptors, real hidden layout slots, and real registration publication.

The remaining work is concentrated in the most consequential integration boundaries:

```text
plan → executable runtime
logical storage → physical storage
selected dispatch → declaration mediation
runtime products → reflection
semantic/runtime products → artifacts
```

The immediate implementation priority should be:

> **Finish exact method-chain execution and provider semantics using the target-environment witness machinery that has just landed, while simultaneously reconciling the public API/spec so the runtime is built against the intended final model.**

After implementation-chain execution is working, the next architectural slice is the VM-owned `DeclarationInvocation` and surface-polymorphic dynamic mediation. Physical representations should follow once the representation protocol is settled. Reflection and artifact closure are then mandatory before the feature can reasonably be considered complete or promoted.

The most important concrete fact from current source is that **the branch itself still prevents executable chains and physical representations from reaching runtime**, and **artifact capture still prevents hidden-layout/chain persistence**. Those deliberate barriers provide clear milestones: completion is achieved when those barriers can be removed without weakening type, authority, publication, artifact, or reflection guarantees.
