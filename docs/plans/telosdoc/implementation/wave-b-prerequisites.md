# Wave B production prerequisites

**Status:** implementation-ready plan; production source remains untouched.

Wave B is mostly documentation-only. Its one concrete source prerequisite is to
make the Bool conditional method signatures express the semantics already
implemented by the VM and checker.

The broader hash-evidence cleanup discovered during Wave B is intentionally
tracked separately. It is not safe to guess conditional `Hash` conformances in
a documentation migration.

---

# B1 — type the Bool branch helpers to their actual contract

## Accepted behavior

The runtime and accepted sacred-selector model agree on:

```telos
ifTrue<R>(() -> R) -> Option<R>
ifFalse<R>(() -> R) -> Option<R>
ifTrue<R>(() -> R, ifFalse: () -> R) -> R
```

Semantics:

```text
true.ifTrue { x }
  Some(x)

false.ifTrue { x }
  None

true.ifFalse { x }
  None

false.ifFalse { x }
  Some(x)

b.ifTrue({ a }, ifFalse: { c })
  selected branch result directly
```

The selected argument is always activated as a zero-argument callable. The
current `Dynamic` source/native signatures are an erasure artifact, not the
public semantic contract.

---

## B1.1 Universe source signatures

### File

`packages/universe/src/bool.telos`

Replace the current broad signatures:

```telos
native ifTrue(_ thenValue: Dynamic) -> Dynamic
native ifFalse(_ otherwise: Dynamic) -> Dynamic
native ifTrue(_ thenValue: Dynamic, ifFalse: Dynamic) -> Dynamic
```

with:

```telos
native ifTrue<R>(_ thenValue: () -> R) -> Option<R>
native ifFalse<R>(_ otherwise: () -> R) -> Option<R>
native ifTrue<R>(_ thenValue: () -> R, ifFalse: () -> R) -> R
```

Use the Wave B shadow Telosdoc.

No runtime body algorithm change is required.

---

## B1.2 Native primitive semantic signatures

### File

`telos-core/src/primitive/boolean.rs`

The current macro declarations are semantically erased:

```rust
params = [Any]
returns = Option
types = "(Any) -> Option"
```

and:

```rust
params = [Any, ifFalse: Any]
returns = Any
types = "(Any, ifFalse: Any) -> Any"
```

The VM ABI may remain erased, but the **semantic type string** must carry the
real generic contract.

Target semantic type strings should be equivalent to:

```text
<R>(() -> R) -> Option<R>

<R>(() -> R, ifFalse: () -> R) -> R
```

Use syntax accepted by the native type-expression parser; generic native
signatures are already supported elsewhere, e.g. DynamicMethod invocation.

### ABI metadata

Do not change the shape ABI merely for typing precision.

The runtime still receives callable values as ordinary Values and invokes them
through:

```rust
vm.activate_function(...)
```

or `block_call`.

The primitive macro's low-level `params` / `returns` fields may stay broad if
they are ABI-shape metadata rather than formal semantic signatures. Confirm the
native-surface generator's distinction before editing them.

Preferred result:

```text
ABI
  erased Value / Option representation as today

semantic signature
  generic callable/result relationship
```

Do not encode a fake concrete return type merely to satisfy generator parsing.

---

## B1.3 Sacred-call checker parity

### Files

- `telos-semantic/src/checker/expression.rs`
- `telos-semantic/src/checker/control.rs`

The checker already understands these semantics.

`synthesize_control_method_call` recognizes Bool control sends with literal
block arguments.

`analyze_branch_pair` already rewrites a one-armed Bool conditional's
intermediate branch join to:

```rust
Option<branch_result_type>
```

when the else arm is absent.

Therefore the implementation should **not** add a second special-case inference
path.

Instead verify parity between:

1. sacred/literal-block structured analysis;
2. ordinary method dispatch against the newly precise source signature.

## Literal-block path

Examples:

```telos
let a = true.ifTrue { 1 }
let b = false.ifFalse { "x" }
let c = flag.ifTrue({ 1 }, ifFalse: { 2 })
```

Expected:

```text
a : Option<Int>
b : Option<String>
c : Int
```

## Non-literal callable path

The compiler inliner intentionally does not inline a block held in a variable.

Test:

```telos
let f = { 1 }
let a = flag.ifTrue(f)
```

This must type as `Option<Int>` through ordinary dispatch.

Likewise:

```telos
let yes = { 1 }
let no = { 2 }
let x = flag.ifTrue(yes, ifFalse: no)
```

must type as `Int` and execute identically to literal-block syntax.

This is the most important regression test for the source-signature migration:
the exact semantics must not depend on whether the inliner recognizes the call.

---

## B1.4 Paired branch type relationship

The staged source uses one result parameter `R` for both branches:

```telos
ifTrue<R>(() -> R, ifFalse: () -> R) -> R
```

Before production edit, verify this agrees with ordinary call inference for
branch values of different types.

The structured control checker may compute a joined result type for:

```telos
flag.ifTrue({ 1 }, ifFalse: { "x" })
```

If Telos's callable inference admits both branches by selecting a common
supertype/union for `R`, no additional change is needed.

If ordinary generic argument solving requires exact equality and would reject a
case that structured branch analysis currently accepts, decide explicitly
between:

1. keeping a single `R` and teaching generic inference to infer the join;
2. using separate `T` / `F` parameters and a compiler-owned joined result;
3. intentionally tightening paired method calls to one common inferred `R`.

Do not silently let the sacred path and ordinary dispatch disagree.

### Required test

Compile both literal and variable-callable forms with heterogeneous branch
results and compare their inferred public type/diagnostics.

This is a parity gate, not permission to redesign conditional typing during the
Telosdoc patch.

---

## B1.5 Runtime parity

### Files

- `telos-core/src/primitive/boolean.rs`
- `telos-core/src/vm/control.rs`
- `telos-core/src/compiler/inliner.rs`

No semantic runtime rewrite is expected.

Current behavior is already correct:

- one-armed primitive fallback calls the selected callable;
- `BoolBranchKind::IfTrueOption` / `IfFalseOption` wrap returned branch values
  in `Some`;
- untaken arm returns `None`;
- paired primitive activates exactly one branch and returns its result;
- sacred inliner emits equivalent behavior;
- deopt fallback performs the ordinary send.

The implementation pass should treat runtime changes here as suspicious unless a
test exposes an existing mismatch.

---

## B1.6 Generated native surface

After semantic type strings/source signatures change, regenerate:

`telos-native-surface/src/generated.rs`

and run the generator's check mode.

Verify the generated entries retain the generic relationship rather than
collapsing back to `Any -> Option` / `Any`.

---

## B1.7 Tests

### Semantic checker

Add focused tests for:

- one-armed literal block -> `Option<R>`;
- one-armed block variable -> `Option<R>`;
- paired literal blocks -> selected result type;
- paired block variables -> same type;
- callback arity mismatch is rejected statically;
- passing a non-callable value is rejected statically;
- expected-result propagation into branch bodies still works;
- heterogeneous paired branches have the same result/diagnostic on sacred and
  ordinary-dispatch paths.

### Runtime

Retain/add tests proving:

- callback is not invoked on the untaken one-armed branch;
- taken one-armed branch is Some-lifted;
- paired conditional invokes exactly one callable;
- raised Error/non-local control from the selected callable propagates the same
  through primitive and inlined paths.

### Compiler/inliner

Keep the existing sacred-call deopt parity tests and add a type-focused fixture
if one does not already exist.

The implementation should not change the value-demand optimization that elides
unobserved `Some` allocation in statement position.

---

# B2 — hash evidence cleanup is a separate implementation stream

Wave B found a broader inconsistency:

```text
member named hash
  !=
generic Hash evidence
```

Several types currently expose inherent `hash` members without publishing
corresponding lawful `Hash` conformance for the exact applied type.

Do not solve this piecemeal inside the Bool/Telosdoc migration.

## Separate audit scope

At minimum audit:

- `Option<T>`;
- `Result<T,E>`;
- `Bool`;
- `Tuple<...>`;
- `Record<...>`;
- `Pack<...>`;
- `Vector<T,N>`;
- `Map<K,V>`;
- `Set<T>`.

For each type choose one coherent surface:

```text
lawful unconditional Hash
lawful conditional Hash
no Hash capability
```

If an inherent `hash` remains without conformance, it must have a deliberate
semantic role distinct from generic key capability. The current design does not
provide a strong reason for such duplicate notions.

This cleanup should be planned/implemented as a dedicated hashing capability
workstream, because it affects trait derivation, generic admission, keyed
collections, and possibly native/generated surfaces across many types.

Wave B Telosdoc must continue to describe only evidence actually available.

---

# B3 — extraction/error documentation requires no production code change

The source audit established the current extraction semantics:

```text
Option.unwrap
  None -> ArgumentError

Result.unwrap
  Error(e) -> e.raise()

Result.unwrapErr
  Ok(_) -> fresh generic Error

Result.expect / expectErr
  failed extraction -> UnwrapError with caller diagnostic context
```

The Wave B shadow now documents the live behavior.

Do not change these semantics merely to make extraction methods look uniform.
A future diagnostics redesign may rationalize them separately.

---

# Recommended implementation order

## Slice B1 — native/source Bool typing

1. verify native generic type-string syntax with a focused parser/generator test;
2. update Bool Universe signatures;
3. update primitive semantic type strings;
4. regenerate native surface;
5. run checker/native-surface tests.

## Slice B2 — sacred/ordinary parity tests

1. literal block fixtures;
2. variable-held callable fixtures;
3. heterogeneous paired-branch fixture;
4. runtime primitive versus inliner/deopt parity.

Only modify checker inference if this test set proves a real mismatch.

## Slice B3 — Wave B Telosdoc promotion

1. refresh shadow from production;
2. reapply reviewed comments;
3. regenerate `wave-b.patch`;
4. audit non-comment lines;
5. promote docs;
6. run Telosdoc link/render/example checks.

Do not bundle the broad hash-conformance migration unless it is independently
ready.

---

# Verification matrix

| Layer | Required evidence |
| --- | --- |
| Universe source | Bool helpers expose callable/generic result relation |
| Native semantic signature | generated surface retains generic R |
| VM primitive | runtime behavior unchanged |
| VM control | one-arm Some-lift unchanged |
| Sacred inliner | fast path remains equivalent to ordinary send |
| Semantic checker | literal and non-literal callable forms agree |
| Error handling | selected branch raises/unwinds identically on both paths |
| Hash surface | no new false claim that inherent hash implies Hash evidence |
| Docs | Option/Result/Iter/Eq/Hash/Ordering/Error/Unit/Bool links render clean |

---

# Failure modes

## Source is precise but native metadata remains erased

Symptom: source typechecker and native conformance disagree or generated native
surface reports `Any`.

## Sacred calls type differently from ordinary calls

Symptom:

```telos
flag.ifTrue { 1 }
```

and:

```telos
let f = { 1 }
flag.ifTrue(f)
```

produce different public types.

This is unacceptable: inlining eligibility is an optimization detail.

## Non-callable values remain accepted

Symptom:

```telos
true.ifTrue(42)
```

typechecks and then fails only when the runtime tries to activate `42`.

The typed signature should reject this statically.

## One-arm result loses Some-lift

Symptom: source/native signature says `Option<R>` but a fallback or fast path
returns raw `R`.

Existing control machinery should make this unlikely; tests must lock it down.

## Heterogeneous paired branches diverge by path

Symptom: literal-block structured analysis accepts a join while variable-callable
ordinary dispatch rejects, or vice versa.

Resolve the inference policy before promotion.

---

# Exit criteria

Wave B prerequisite work is complete when:

- Bool source and native semantic signatures express zero-argument callables and
  result genericity;
- generated native surface agrees;
- literal and non-literal call paths infer the same public result type;
- inlined and primitive/deopt runtime behavior remains observationally identical;
- invalid non-callables/arity are rejected statically;
- no broad Hash-conformance assumptions were smuggled into this patch;
- the refreshed Wave B shadow diff contains only intended signature/doc changes.
