---
ticket_code: T0016
---

# opt.proof.guaranteed-representation-proofs — Guaranteed physical representation proofs

Priority: **P1–P2**  
State: **OPEN**
Depends on: accepted guarded RIF substrate; opt.artifact.artifact-validation-and-parity guaranteed-proof admission shape; opt.call.selected-call-intrinsic-lowering for ordinary selected calls.  
Optional optimization: guarded RIF remains semantically complete without this ticket.

## 1. Objective

Give `RuntimeRepresentationProof::Guaranteed` a sound, independently admissible basis.

The first implementation is intentionally narrow:

```rust
RuntimeRepresentationProof::Guaranteed {
    shape,
    basis: RuntimeRepresentationGuaranteeBasis::CanonicalDomain,
}
```

`CanonicalDomain` means:

> Every legal runtime value in the exact admitted semantic operand domain has the requested physical representation under the current runtime representation ABI.

This allows the VM to remove the representation guard **without trusting compiler-local flow analysis**.

---

## 2. Why the original broader idea is deferred

Compiler-local facts such as:

- “this local currently came from a small Int literal”;
- “this induction variable appears bounded”;
- “all current predecessors happen to produce immediate Int”;

are not automatically verifiable by source-free artifact admission.

A hostile artifact could otherwise flip:

```text
Guarded(ImmediateIntImmediateInt)
```

to:

```text
Guaranteed {
  shape: ImmediateIntImmediateInt,
  basis: CanonicalDomain
}
```

and force the VM to reinterpret a LargeInt as an immediate i64.

Therefore the first opt.proof.guaranteed-representation-proofs slice admits only `CanonicalDomain`.

Any future dataflow/range/producer guarantee requires a separate stable evidence/certificate design and a formal loader verifier. It must not be smuggled under the `CanonicalDomain` label.

---

## 3. Normative references

- [../ARCHITECTURE.md](../../plans/optimization/runtime/intrinsics/ARCHITECTURE.md)
- [../DATA-MODEL.md](../../plans/optimization/runtime/intrinsics/DATA-MODEL.md)
- [../SEMANTIC-AUTHORITY.md](../../plans/optimization/runtime/intrinsics/SEMANTIC-AUTHORITY.md)
- [../ARTIFACT-CONTRACT.md](../../plans/optimization/runtime/intrinsics/ARTIFACT-CONTRACT.md)
- [../VERIFICATION.md](../../plans/optimization/runtime/intrinsics/VERIFICATION.md)
- [../DECISIONS.md](../../plans/optimization/runtime/intrinsics/DECISIONS.md)

---

## 4. Trusted representation-domain descriptor

Use the exact-callable `RuntimeIntrinsicBinding.domain_representation` established by opt.proof.runtime-intrinsic-identity-and-proof to answer:

```text
Does this exact intrinsic semantic domain have one physical representation?
```

The binding exposes:

```rust
pub enum RuntimeIntrinsicDomainRepresentation {
    Variable,
    Canonical(RuntimeIntrinsicFastShape),
}
```

Do not create a second operation/domain representation table in opt.proof.guaranteed-representation-proofs.

Examples:

```text
Int × Int
    -> Variable
       because immediate Int and LargeInt are both legal

exact `Float::isFinite` / `Float::isNaN` receiver domain
    -> Canonical(Float)

exact Bool-owned receiver domain
    -> Canonical(Bool)

exact Char-owned receiver domain
    -> Canonical(Char)

`Number.*(_)` arm = "Float"
    -> Variable
       unless the complete exact callable domain (including receiver) is
       independently proven canonical; the typed argument arm alone is insufficient
```

Do not populate this table from selector spelling.

---

## 5. Exact callable/domain validation

A `CanonicalDomain` guarantee is legal only when:

1. the site has exact semantic authority;
2. the trusted operation descriptor identifies the exact semantic operand domain;
3. that domain's runtime ABI guarantees one physical shape;
4. the requested `RuntimeIntrinsicFastShape` exactly matches that canonical shape;
5. no legal carrier/wrapper representation is admitted by that call edge.

The validator must be able to reach the same conclusion from source-free executable metadata.

---

## 6. Int is explicitly not canonical-immediate

This ticket must contain a regression test proving:

```text
semantic domain = Int × Int
requested shape = ImmediateIntImmediateInt
basis = CanonicalDomain
=> reject
```

because LargeInt is also Int.

This remains true even if profiling shows every observed value was small.

No nominal Int shortcut.

---

## 7. Float qualification

Float-owned predicate callables such as the current `Float::isFinite`, `Float::isNaN`, and `Float::isInfinite` are strong initial candidates because their exact receiver domain is Float and the current runtime representation is immediate binary64.

By contrast, Number-owned arithmetic with `arm = "Float"` remains guarded under the first `CanonicalDomain` design: the typed arm constrains the argument, not the full receiver domain.

Do not globally assert:

```text
static spelling Float => guaranteed
```

without validating the exact call edge/domain cannot carry:

- an existential wrapper;
- Option/Some carrier;
- another semantic abstraction whose runtime value is not raw Float.

The trusted exact-callable/domain descriptor owns the answer.

---

## 8. Bool qualification

Bool is another candidate if the exact semantic domain guarantees raw Bool `Value` representation.

The fact that later `Value::class()` distinguishes True/False concrete behavior does not invalidate the raw Bool payload representation.

Tests must prove:

- `Guaranteed { shape: Bool, basis: CanonicalDomain }` is admitted only for the exact canonical Bool domain;
- resulting Bool semantics/reflection remain correct.

---

## 9. Char qualification

Char may use `CanonicalDomain` if every legal Char value is the immediate Char tag under the runtime ABI. Note: `Value::as_raw_char_unchecked` still validates Unicode-scalar legality (`char::from_u32(...).expect(...)`) in release builds, so Char elides the Value-tag check but is not literally zero-check in release.

Again, the descriptor proves the domain; the call site does not infer from method name or observed tag.

---

## 10. Lowering publication

opt.proof.guaranteed-representation-proofs extends semantic lowering so an already-authorized site can be upgraded:

```text
Guarded(shape)
    ↓ trusted domain representation proof
Guaranteed {
    shape,
    basis: CanonicalDomain
}
```

The operation/callable authority does not change.

Coverage does not change.

Only representation proof strength changes.

---

## 11. Compiler emission

When:

```text
representation = Guaranteed { ..., CanonicalDomain }
AND no other normal miss condition exists
```

emit:

```text
RuntimeIntrinsic
```

rather than:

```text
TryRuntimeIntrinsic
```

No cold representation-miss block is needed.

If some other partiality condition still requires generic fallback, keep the conditional form; representation guarantee alone does not erase unrelated semantic fallback.

---

## 12. VM contract

For a valid guaranteed site:

- no release-mode tag/depth eligibility check;
- no normal representation miss;
- executor directly extracts/uses the known representation;
- canonical kernel errors still propagate normally.

Debug/test builds may assert the invariant if the assertion does not survive into the release hot path.

A mismatch indicates a compiler/artifact/runtime invariant failure.

---

## 13. Portable proof

Persist:

```text
Guaranteed {
    shape,
    basis: CanonicalDomain
}
```

using explicit stable tags.

Do not persist a basis-less guaranteed representation proof.

Do not persist compiler-internal type IDs as the basis.

---

## 14. Formal artifact admission

opt.artifact.artifact-validation-and-parity must independently recompute:

```text
exact callable
+ operation
+ trusted semantic domain descriptor
+ current runtime representation ABI
=> canonical physical shape
```

and compare it with the artifact's claimed shape.

Reject if:

- operation/domain is variable representation;
- claimed shape differs;
- callable/domain does not authorize the basis;
- representation ABI/catalog version is incompatible.

Thus a hostile artifact cannot promote guarded Int arithmetic to unconditional i64 execution.

---

## 15. Compatibility/fingerprinting

If canonical domain representation mapping is part of a runtime/native compatibility descriptor, ensure changes invalidate stale artifacts.

If a future runtime changes a domain so it is no longer canonical for the persisted abstract shape, formal admission against the current trusted domain descriptor rejects the old guarantee.

`RuntimeIntrinsicFastShape` is a stable abstract executor shape, not a serialization of raw tag-bit layout. If the meaning of a portable shape tag itself changes incompatibly, that is a portable schema/ABI change.

No per-hit generation check and no new baseline compatibility-header field is required.

---

## 16. First forcing sites

Select one or more exact operations whose domain is truly canonical under current representation.

Preferred candidates after verification:

```text
Float.isFinite / isNaN / arithmetic
Bool.not
Char.codePoint
```

Do not force a guaranteed test by using Int.

If compile-time folding would erase a literal test, use an exact canonical call whose runtime operand comes from a parameter/local whose **semantic domain itself** has canonical representation. The guarantee must not rely on the local reaching definition.

---

## 17. Verification — admitted canonical domain

For each first admitted domain:

- semantic lowering emits `Guaranteed { ..., CanonicalDomain }`;
- compiler emits `RuntimeIntrinsic`;
- artifact round-trip preserves basis;
- formal admission independently accepts;
- release VM performs zero representation eligibility branches;
- result/error parity matches guarded/generic oracle.

---

## 18. Verification — hostile mutation

Starting from a valid guarded Int artifact, mutate:

```text
Guarded(ImmediateIntImmediateInt)
->
Guaranteed {
    ImmediateIntImmediateInt,
    CanonicalDomain
}
```

Formal admission must reject before VM execution.

Also mutate:

- valid canonical guarantee to wrong shape;
- valid Float guarantee to Int shape;
- callable/operation so domain no longer matches.

Reject all.

---

## 19. Verification — representation ABI drift

Where test infrastructure permits, alter/mock the trusted canonical representation descriptor/fingerprint and prove the old guaranteed artifact is rejected.

No runtime per-hit ABI check is required once admission succeeds.

---

## 20. Performance gate

Compare guarded versus canonical-domain guaranteed execution for tiny kernels.

Measure:

- representation guard branches;
- physical instructions/assembly;
- wall time in guard-dense loops;
- interpreter/code-layout impact.

If removing the guard is not materially valuable, keep the guaranteed catalog narrow.

Correctness/value ratio governs expansion.

---

## 21. Future dataflow/range guarantees

Not part of this ticket's accepted implementation.

A later ticket/spec may introduce a new guarantee basis such as:

```text
CertifiedDataflow
CertifiedRange
```

only if it defines:

- stable portable evidence;
- source-free formal verification;
- merge/invalidation rules;
- loop/backedge semantics;
- mutable/captured-local handling;
- artifact compatibility.

Until then:

```text
small Int local
bounded induction variable
constant-derived Int
```

remain `Guarded` unless constant evaluation removes the operation entirely.

---

## 22. Non-goals

opt.proof.guaranteed-representation-proofs does not:

- build SSA;
- perform range analysis;
- track reaching definitions;
- infer immediate Int from nominal Int;
- trust compiler-local facts that the loader cannot verify;
- speculate from profiling;
- add JIT guards/deoptimization;
- change semantic callable authority.

---

## 23. Exit criteria

opt.proof.guaranteed-representation-proofs is complete when:

1. `Guaranteed` carries an explicit verifiable guarantee basis;
2. `CanonicalDomain` is trusted-descriptor-driven and source-free admissible;
3. at least one exact canonical domain uses `RuntimeIntrinsic` with zero release-mode representation guard;
4. forged Int `CanonicalDomain -> ImmediateInt` artifacts are rejected;
5. future dataflow/range guarantees remain explicitly deferred until they have their own formal evidence model.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. CanonicalDomain validation exists and rejects variable-representation Int guarantees. Entry guards require independent entry-slot evidence. Empty evidence at production callers leaves checked-entry optimization disabled.

Source anchors: `telos-core/src/vm/runtime_intrinsic.rs::materialize_runtime_intrinsic_entry_guards`; `telos-core/src/artifact/validate.rs`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Planning links

- [optimization/runtime/intrinsics/IMPLEMENTATION-SEQUENCE.md](../../plans/optimization/runtime/intrinsics/IMPLEMENTATION-SEQUENCE.md)
- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
