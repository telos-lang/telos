# A8 — Type Tests: Normative Closure Before P5

**Status:** Temporary amendment instruction  
**Disposition:** Apply the changes below to the normative type-test specification and related registry/spec references, then delete this amendment file.  
**Primary normative target:** `docs/specs/typing/type-tests.md`  
**Secondary normative targets:** `docs/specs/typing/type-values.md`, `docs/specs/typing/runtime-reflection.md`, relevant error-handling/pattern specifications  
**Decision owner:** TDR-0097  
**Implementation target:** `docs/implementation-spec/type-system-and-callables/membership-kernel.md` and future `plans/P5-membership-kernel.md`

## 1. Purpose

Promote the type-test specification from:

```text
Draft normative language specification — proposed for adoption
```

to an adopted normative specification and close the remaining semantic seams that P5
must not be left to invent.

TDR-0097 is already **Accepted** and establishes:

- one certified membership kernel;
- runtime right sides of `Testable<B>`;
- type patterns;
- `catch`/handler use of the same kernel;
- `Testable.admits`;
- no selector dispatch for semantic membership.

The current type-test document already contains most of these rules. This amendment is a
closure pass: make the status authoritative, remove transitional ambiguity, name the
cross-surface invariant, and ensure the runtime-right-side refinement rule is explicit.

---

## 2. Promote the specification status

At the top of:

```text
docs/specs/typing/type-tests.md
```

replace:

```markdown
- **Status:** Draft normative language specification — proposed for adoption
```

with:

```markdown
- **Status:** Normative language specification
```

Keep the informative “Implementation status” section, but make its role explicit:

```markdown
This section is informative implementation tracking only. Deferred implementation does
not weaken, postpone, or condition the normative semantics below.
```

Do not remove deferred diagnostics merely because the specification becomes normative.

---

## 3. Runtime-right-side rule: preserve and make singular

The current §4.4 is already close to the desired final rule.

Keep:

```text
x is t
```

well-formed only when the runtime binding has static type:

```text
Testable<B>
```

or a subtype such as:

```text
Meta<B>
```

that semantically refines to `Testable<B>`.

Explicitly state:

```markdown
A runtime right side of static type `Type`, `SubtypeOf<B>`, or `AnyForm` is not
implicitly testable. The program must first obtain `Testable<B>` evidence, for example
through `.testable`, unless the static type already refines to `Testable<B>`.
```

### 3.1 `Dynamic` remains invalid as target

Keep and strengthen:

```markdown
`Dynamic` is a `Boundary` value, not a proper type value and not a `Testable` value.
It is never a legal type-test target.
```

Do not introduce a special dynamic-target escape hatch in P5.

---

## 4. Make positive and negative refinement explicit

For:

```text
Γ ⊢ e : A
Γ ⊢ t : Testable<B>
```

a successful runtime test:

```telos
if e is t {
    ...
}
```

refines the positive branch to:

```text
A & B
```

The negative branch does **not** generally refine `A`.

Add the explicit rationale:

```markdown
The runtime value `t` may denote a strict subtype of `B`. A failed test proves only that
the subject is not in the particular runtime-denoted type; it does not prove that the
subject is outside all of `B`.
```

Example:

```telos
let t: Testable<Shape> = config.shapeClass

if item is not t {
    // item is not necessarily `not Shape`;
    // t may denote only Circle.
}
```

### 4.1 Static right sides remain different

Do not weaken the existing static-target refinement rules.

For a statically known target `T`, positive and negative branches may use all facts
justified by the static type algebra and pattern-space/disjointness machinery.

The distinction is:

```text
static target T
    exact semantic target known at compile time

runtime target t : Testable<B>
    exact target chosen at runtime; only upper bound B is statically known
```

---

## 5. Add one named cross-surface invariant

Add to the invariant section:

```markdown
**`TT-ONE-MEMBERSHIP-KERNEL`**

> Every executable semantic membership surface uses the same certified membership
> relation and plan family. For equivalent `(value, type)` inputs, compiled `is`,
> `is not`, type patterns, `catch` / handler matching, `Testable.admits`,
> `Testable.narrow`, reflective membership after its capability check, and static
> evaluation where runtime evidence is applicable must agree.

No surface may redefine semantic membership by selector dispatch, raw class equality,
payload inspection, or a separate descriptor algorithm.
```

If the document already has an equivalent invariant such as TT-I21, retain the registry
identifier and either:

- make `TT-ONE-MEMBERSHIP-KERNEL` its prose name; or
- extend the existing invariant rather than duplicating it.

The important change is normative singularity, not a particular code label.

---

## 6. Clarify `Testable` semantics

In either `type-tests.md` or by cross-reference to `type-values.md`, add:

```markdown
`Testable<B>` is evidence that the represented type value has a complete, total runtime
membership procedure and denotes a subtype of `B`. It is not a separate semantic type
descriptor wrapper whose identity differs from the represented type.

Obtaining `Testable<B>` evidence may attach, discover, or reuse a certified membership
plan, but semantic type identity is unchanged.
```

This prevents P4/P5 from allocating a second wrapper object as the meaning of
`Testable`.

The implementation may of course carry internal evidence handles.

---

## 7. Type patterns must use the same target grammar

Where the type-pattern section defines:

```telos
name is T
```

state:

```markdown
The right side follows the same static-versus-runtime target resolution as the `is`
operator. A static type form must be a proper type; a runtime-selected target must have
static type `Testable<B>`. The pattern engine does not admit a broader reflective target
category.
```

The positive binding/refinement should use the strongest statically justified bound.

For a static target:

```text
name : subject_type & T
```

or the existing pattern-space equivalent.

For runtime `t : Testable<B>`:

```text
name : subject_type & B
```

The exact runtime-denoted subtype remains a runtime fact, not a new static type syntax.

---

## 8. `catch` / handler matching must be explicitly kernel-owned

Strengthen the handler section to say:

```markdown
Handler selection is semantic membership, not method dispatch. A handler target is
compiled/resolved to the same certified membership-plan family as `is`.

An ordinary method named `is(_)` or `is!(_)` is never consulted during handler selection,
and overriding such a method cannot change which handler matches.
```

If the existing error-handling specification still says or implies:

```text
error.is(handlerClass)
```

amend that specification to point to the membership kernel.

P5 completion must include removal of the legacy selector-send path.

---

## 9. Applied generics: preserve the authoritative-evidence rule

The current §10 correctly requires:

```text
origin membership
+
authoritative specialization evidence
```

for runtime-dependent applied-generic membership.

Add an implementation-facing normative sentence:

```markdown
The specification intentionally does not prescribe where authoritative specialization
evidence is stored. It may come from retained runtime type metadata, a generic environment,
a specialized data header, structural metadata, or another canonical source. The only
requirement is that the evidence denote the same semantic specialization as the static
type system.

If such evidence is absent, the test is unsupported; origin-class membership alone must
not be widened into successful applied-generic membership.
```

This gives P5 representation freedom while forbidding unsound fallback.

---

## 10. Exact-value and exact-case membership

Ensure the exact-type sections say explicitly:

```markdown
Exact semantic membership is compiler/runtime semantic identity, not a call to
user-overridable `==`.

A runtime test plan for an exact value/case must use the canonical identity mechanism
defined for that value family.
```

This is necessary for P5 artifact relocation.

Do not let:

```text
ExactValue(v)
```

be implemented by ordinary `v == candidate`.

---

## 11. Static evaluation agreement

Retain TDR-0097's rule that static `is` uses the same semantic membership relation.

Clarify:

```markdown
“Same membership relation” does not require the static evaluator to execute VM bytecode
or a runtime plan interpreter. It requires agreement of the semantic answer. The compiler
may discharge membership through its prover/type algebra when the operands are static.
```

This avoids making the one-kernel invariant accidentally require the static evaluator to
instantiate VM runtime structures.

For runtime-executable plans, compiler certification and runtime execution must agree.

---

## 12. Reflection agreement

In `runtime-reflection.md`, keep:

```text
TypingContext.matches(...)
```

as:

```text
capability check
+
same membership kernel
```

Add a cross-reference to the newly normative invariant.

Reflection must not:

- infer missing generic arguments from runtime class;
- evaluate a separate descriptor-specific membership relation;
- return false solely because metadata is unavailable.

Unavailable evidence remains an unavailable/invalid result according to the reflection
result algebra, not semantic non-membership.

---

## 13. Update implementation-status wording

The informative implementation section may continue to list deferred forms.

Update wording from:

```text
Deferred; each currently fails...
```

to make clear these are conformance gaps against an adopted specification:

```markdown
Not yet implemented; each currently fails closed with a dedicated diagnostic rather than
producing an unsound runtime plan:
```

Keep the current categories, including:

- applied generics;
- symbolic parameters/projections;
- structural targets;
- exact cases;
- runtime type-value RHS;
- type patterns;
- handler migration.

This is preferable to weakening the normative semantics to current implementation.

---

## 14. Amend the membership-kernel implementation draft

The draft currently preserves:

```text
TypeTestClasses
```

as a special bytecode path for class ancestry.

For normative closure, the draft may still optimize nominal ancestry, but it should be
described as an implementation of the same plan semantics rather than a second membership
surface.

Preferred P5 direction:

```text
all runtime-dependent tests receive/derive a certified membership plan
    ↓
plan evaluator has specialized fast arms
```

A nominal class test may compile to a compact ancestry-specialized plan/opcode, but:

```text
semantic identity of the test
    = same plan family / same membership relation
```

Do not let the optimization become an independently maintained behavior path.

---

## 15. Add P5 hard completion gates

The future P5 plan should not be considered complete until all of the following hold:

```text
P5-G1  compiled static-target is uses certified membership semantics
P5-G2  runtime Testable<B> RHS works
P5-G3  match type patterns use the same membership plan family
P5-G4  catch/handler selection no longer dispatches is(_)
P5-G5  Testable.admits / narrow use the same evaluator
P5-G6  TypingContext.matches delegates after capability checking
P5-G7  applied generic tests fail closed without authoritative specialization evidence
P5-G8  exact membership does not invoke user ==
P5-G9  user overrides of is(_) cannot affect any semantic membership surface
P5-G10 cross-surface agreement tests pass
```

---

## 16. Diagnostics to preserve

Do not collapse unsupported runtime-testability into ordinary false.

Preserve dedicated diagnostics such as:

```text
type-test.invalid-target
type-test.erased-specialization
type-test.missing-type-witness
type-test.structural-test-unavailable
type-test.runtime-test-unavailable
```

As P5 implements each category, retire only the diagnostic path corresponding to that
now-supported case.

A truly unavailable membership test remains a compile-time error.

---

## 17. Required agreement tests

Create a shared conformance matrix over representative `(value, type)` pairs and compare:

```text
x is T
x is not T
t.admits(x)
t.narrow(x)
match x { y is T => ... }
handler selection
TypingContext.matches(x, t)
```

where each surface is applicable.

Include:

```text
Any
Never
non-generic nominal
derived nominal
union
intersection
exact case
exact value
Tuple
Record
callable if runtime-testable
applied generic with retained evidence
applied generic without retained evidence
Meta<C>
runtime Testable<B> value
```

The unsupported-evidence row should fail to compile / produce unavailable reflection
results rather than produce a Boolean guess.

---

## 18. Non-goals

This amendment does not:

- mandate runtime descriptors for every generic parameter;
- make every proper type runtime-testable;
- add an `as` operator;
- restore `is!`;
- make `in` a type test;
- require runtime type values in annotations;
- require VM execution during static evaluation;
- prescribe where every specialization witness is physically stored;
- eliminate ordinary methods named `is` as ordinary dispatch.

---

## 19. Completion checklist

- [ ] `type-tests.md` status is Normative.
- [ ] Informative implementation status is clearly separated from normative requirements.
- [ ] Runtime RHS requires `Testable<B>`; plain `Type` / `SubtypeOf<B>` / `AnyForm` do not suffice.
- [ ] `Dynamic` is explicitly invalid as a target.
- [ ] Positive runtime-target refinement is `A & B`; negative branch has no general refinement.
- [ ] One named cross-surface membership invariant is present.
- [ ] Type patterns use the same target-resolution rules.
- [ ] Handler matching is explicitly kernel-owned and selector-independent.
- [ ] Applied generics require authoritative specialization evidence.
- [ ] Exact membership does not use user `==`.
- [ ] Static-evaluation agreement is semantic without requiring VM execution.
- [ ] Reflection delegates to the same kernel after capability checking.
- [ ] P5 has hard completion gates for `is`, patterns, handlers, `Testable`, and reflection agreement.
