# RIF-016 — Guaranteed physical representation proofs

Priority: **P1–P2**  
State: **OPEN**  
Depends on: accepted guarded RIF substrate; RIF-010 for ordinary selected calls.  
Optional optimization prerequisite for unconditional `RuntimeIntrinsic` emission beyond trivially fixed representations.

## 1. Objective

Give `RuntimeRepresentationProof::Guaranteed(shape)` a sound, explicit owner.

The ratified architecture distinguishes:

```text
semantic type
from
physical runtime representation
```

but the baseline compiler currently has no general RIF representation-proof pass.

Without this ticket, operation-specific code might incorrectly infer:

```text
static Int => immediate i64
```

or otherwise emit unconditional `RuntimeIntrinsic` from semantic type spelling.

RIF-016 establishes conservative physical representation facts that can safely eliminate runtime representation guards.

---

## 2. Normative references

- [../ARCHITECTURE.md](../ARCHITECTURE.md)
- [../DATA-MODEL.md](../DATA-MODEL.md)
- [../SEMANTIC-AUTHORITY.md](../SEMANTIC-AUTHORITY.md)
- [../VERIFICATION.md](../VERIFICATION.md)
- [../DECISIONS.md](../DECISIONS.md)

---

## 3. Governing rule

`Guaranteed(shape)` means:

> Every runtime execution reaching this exact intrinsic site presents the operands in the physical representation required by the resolved executor.

It is stronger than:

- static semantic type;
- exact callable identity;
- one successful observed execution;
- common-case likelihood.

If the representation can vary on any legal path, emit `Guarded`.

---

## 4. First proof sources

Begin with facts that are locally certain and inexpensive to maintain.

Candidates:

### Literal constants

Examples:

```text
small Int literal known to fit immediate i64
Float literal
Bool literal
Char literal
```

### Exact immediate-producing operations

A prior trusted operation whose descriptor guarantees an immediate result may publish a representation fact for the immediately consumed value where the compiler's dataflow is local and unambiguous.

### Statically materialized constants

If constant materialization descriptor guarantees a primitive immediate representation, use that existing authority.

Do not infer from source syntax after semantic materialization has changed representation.

---

## 5. Representation fact vocabulary

Add a narrow compiler/semantic representation fact, conceptually:

```rust
pub enum RuntimeRepresentationFact {
    ImmediateInt,
    Float,
    Bool,
    Char,
    // add only when required
}
```

or reuse an existing physical-representation product if one already expresses these facts exactly.

Do not create a second parallel representation system if current static/materialization descriptors already own the truth.

The RIF projection maps a proven fact to `RuntimeIntrinsicFastShape`.

---

## 6. Ownership

Expected owners may include:

```text
telos-core/src/modules/semantic_lowering.rs
compiler constant/representation facts
compiler/lib/product_opt.rs where an existing product fact is relevant
a new narrow representation-fact module if necessary
```

The representation fact must originate from compiler/semantic authority, not the VM.

---

## 7. No general SSA requirement

The first implementation must not introduce a full SSA/dataflow optimizer solely to remove RIF guards.

Use conservative local facts.

A fact may be propagated only where the current compiler can prove the value identity cleanly.

If a merge/use is difficult, lose the fact and emit `Guarded`.

Correctness dominates guard elimination.

---

## 8. Merge rule

At a control-flow join:

```text
Guaranteed(shape)
AND Guaranteed(same shape)
=> Guaranteed(shape)
```

Any disagreement or unknown path:

```text
=> Unknown / Guarded
```

Do not represent “probably immediate.”

---

## 9. Invalidating operations

A representation guarantee must be dropped across any operation that can change or obscure the carrier unless explicitly modeled.

Examples:

- arbitrary call result;
- existential packing;
- Option/Some wrapping;
- opaque generic conversion;
- dynamic proxy/interception boundary;
- phi/join with unknown representation;
- heap boxing/materialization;
- a numeric operation whose result may promote to LargeInt.

For example:

```text
immediate Int + immediate Int
```

does **not** automatically guarantee immediate Int result because overflow may promote.

---

## 10. Float nuance

The runtime currently stores Float as an immediate `Value` representation, but RIF must still distinguish:

- a raw Float operand;
- an Option/existential carrier containing Float;
- an opaque value whose semantic type is not enough to establish the raw carrier.

Where the checker/lowering guarantees an expression evaluates directly to a Float value with no wrapper carrier, `Guaranteed(Float)` may be legal.

Document and test the exact proof rather than globally asserting “all Float-typed sites are guaranteed.”

---

## 11. Int nuance

Static `Int` is never sufficient by itself.

Guaranteed immediate Int requires an additional range/representation proof.

First-wave examples:

- literal within i64;
- exact compile-time constant within i64;
- a value loaded from a local whose current reaching definition is one such fact and no unknown assignment intervenes.

Do not infer from nominal Int type.

---

## 12. Local propagation

A conservative local fact table may track immutable locals or clearly dominated assignments.

Requirements:

- assignment invalidates/replaces the fact;
- mutable local with multiple reaching definitions merges conservatively;
- captured/upvalue mutation invalidates unless proven immutable;
- branch joins apply the merge rule;
- loop backedges default to unknown unless a dedicated induction proof exists.

Do not implement complex loop range analysis in the first slice.

---

## 13. Bounded induction follow-on

Later, measured loops may justify a narrow range/induction proof.

Example:

```text
i = 0
while i < 1_000_000 {
    i = i + 1
}
```

A sound range proof could establish that:

- `i` remains immediate;
- `i + 1` cannot overflow.

Then the loop's comparison/increment may use unconditional representation lanes.

This is a follow-on inside RIF-016, not required for the first `Guaranteed` acceptance.

---

## 14. Lowering effect

When semantic intrinsic authority already exists and representation analysis proves the exact fast shape:

```text
Guarded(shape)
-> Guaranteed(shape)
```

The compiler emits:

```text
RuntimeIntrinsic
```

instead of:

```text
TryRuntimeIntrinsic
```

provided no other partiality condition requires a normal miss edge.

---

## 15. Runtime contract

For a guaranteed site:

- no release-mode representation guard;
- no normal representation miss;
- executor performs the machine/storage kernel directly;
- a mismatch in debug/direct-construction tests is an internal invariant failure.

Do not retain a hidden tag check and still call the site “guaranteed” for performance accounting.

A debug assertion may exist if it compiles away in release mode.

---

## 16. Artifact persistence

Portable proof already carries:

```text
Guaranteed(shape)
```

RIF-008 admission must validate that the persisted site category is allowed to carry the guarantee.

The artifact cannot manufacture a guarantee solely by changing the enum tag.

If the exact representation proof depends on compiler-only facts not otherwise reconstructible, persist enough stable proof class/producer identity for formal admission or restrict `Guaranteed` to proof classes the loader can validate from admitted executable semantics.

Do not trust compiler output blindly.

---

## 17. Source-free requirement

A guaranteed site must remain guaranteed after:

```text
capture
encode
decode
formal admission
materialization
```

Source text is not required.

If the loader cannot reconstruct the proof, the artifact must be rejected or captured as guarded; it must not silently reinterpret `Guaranteed`.

---

## 18. First forcing examples

Choose low-risk examples such as:

```text
literal small Int + literal small Int
Float literal predicate
Bool literal not
```

provided constant folding does not eliminate the operation first.

Remember optimization order:

```text
compile-time folding
> guaranteed RIF
```

A fixture may need to inhibit folding while keeping representation known, e.g. immutable local initialized from a known immediate producer.

---

## 19. Verification — no guard

Use release assembly/instrumentation to prove:

```text
representation guard branches = 0
intrinsic representation misses = 0
```

for a guaranteed site.

Structural disassembly must show `RuntimeIntrinsic`, not `TryRuntimeIntrinsic`.

---

## 20. Verification — negative facts

Ensure the compiler emits guarded/unknown for:

- Int from arbitrary call;
- Int result of overflowing-capable arithmetic;
- local assigned immediate on one branch and LargeInt-capable value on another;
- existentially wrapped value;
- Option-wrapped value;
- mutable captured local with unknown writes;
- loop-carried Int without range proof.

---

## 21. Performance gate

Measure whether removing the raw tag/depth guard matters after baseline RIF.

Report:

- guarded vs guaranteed instruction/executor path;
- branch count;
- wall time in guard-dense loops;
- code size/layout effects.

If gains are negligible, keep the proof system conservative and do not expand complexity solely for theoretical completeness.

---

## 22. Non-goals

RIF-016 does not:

- prove semantic callable authority;
- implement general type inference;
- build a full SSA compiler;
- guarantee Int representation from nominal type;
- speculate from profiling;
- add JIT guards/deoptimization;
- weaken artifact admission.

---

## 23. Exit criteria

RIF-016 is complete for its first slice when:

1. physical representation facts have an explicit compiler/semantic owner;
2. at least one non-folded RIF site is soundly published as `Guaranteed`;
3. source-free artifact admission preserves that proof;
4. release execution uses `RuntimeIntrinsic` with zero representation eligibility branches;
5. ambiguous/merged/wrapped/LargeInt-capable cases remain guarded.
