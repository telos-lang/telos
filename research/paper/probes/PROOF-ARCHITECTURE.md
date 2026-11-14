# Shared proof architecture

## Purpose

The two papers should share a small dispatch metatheory while proving different research claims above it. The proof organization below is designed to prevent theorem duplication, hidden circularity, and accidental claims about all of Telos.

## Layer 0 — assumed ordinary typing substrate

The research calculus is parameterized over a sound ordinary type system with a subtype relation, finite joins where a paper uses them, exact runtime type tags for the modeled fragment, and checked method bodies. This layer is not a proof of the entire Telos language.

The papers may rely on the following meta-assumptions only when they are stated explicitly:

- **BT-TYPE:** ordinary expression typing is sound for the modeled constructs;
- **BT-SUB:** subtyping is reflexive/transitive and agrees with the runtime exact-tag relation in the finite fragment;
- **BT-BODY:** a checked body returning declared type `R` does not produce a value outside `R`;
- **BT-REIFY:** every dispatch-relevant runtime type/generic identity used by the model is exact.

## Layer 1 — shared typed-dispatch kernel

The common kernel owns these obligations.

| ID | Statement |
|---|---|
| SH-D1 | **Admission correctness.** An exact argument tuple is admitted by an arm exactly when every exact argument type is below the arm parameter bound and every modeled guard is true. |
| SH-D2 | **Unique-least selection.** In a well-formed route family, a covered exact tuple has one least admitting arm; ambiguity and unknown applicability are not silently tie-broken. |
| SH-D3 | **Route monotonicity.** If arm `a` is more specific than arm `b`, then `Result(a) <: Result(b)`. |
| SH-D4 | **Static result bound.** For every exact tuple in a statically admitted call domain, the selected arm result is below the call site's result bound. |
| SH-D5 | **Selection agreement.** The declarative selector, finite reference selector, production selector, and cache hit path select the same arm whenever each is in scope. |
| SH-D6 | **Ground generic stability.** Once a call's generic descriptor `G` is fixed, overload-arm selection does not reinfer or discriminate by an alternate `G`. |
| SH-D7 | **Exact-selector preservation.** A rest-backed declaration resolves an exact incoming selector; the symbolic rest clause never becomes the call key. |

P1 and P3 should import SH-D1–SH-D7 rather than restating them.

## Layer 2A — behavior-world refinement

P1 extends the kernel with immutable worlds and retained obligations.

Core theorem family:

- **BWR-W1:** candidate-world validation preserves every active call certificate;
- **BWR-W2:** one send uses one captured world for all behavior-sensitive phases;
- **BWR-W3:** publication and code registration are atomic with respect to the active dependency registry;
- **BWR-W4:** program-step preservation across arbitrary finite interleavings of compatible publications;
- **BWR-W5:** old checked code may select a newly published more-specific arm when SH-D3 and its retained result bound continue to hold;
- **BWR-W6:** retained frozen bodies/handles preserve their exact historical identities while nested live sends may capture newer worlds.

These are P1 results, not shared axioms. P3 may depend on a checked form of BWR-W4/W5 only for live-world `Proceed`.

## Layer 2B — typed interception

P3 extends the kernel with dual-index invocation evidence.

### Negative result

**TI-N1 — caller-site-only counterexample.** Let a static call site cover runtime arms with result types `R1 ... Rn`, so the static result is their join `R = join(Ri)`. A transformer that receives only the site type may return any value in `F(R)`, while the transformed overload surface promises `join(F(Ri))`. If

`F(join(Ri)) !<: join(F(Ri))`

then caller-site-only result transformation is unsound.

**TI-N2 — finite-join characterization.** Under the stated monotonicity/totality assumptions on `F`, caller-site-only transformation is safe for every finite route result family exactly when `F` preserves the relevant finite joins in the safety direction. The paper must state the precise direction required by the operational rule and separate it from stronger algebraic equality.

### Positive result

- **TI-P1 Site/Arm alignment:** machine-created `Invocation<S,Site,Arm>` has the same exact selector and ground generic descriptor at both indices; `Arm` names the actual selected declared arm; `Arm::Result <: Site::Result`.
- **TI-P2 Arm-rekey result:** for a well-formed mapped surface, `Rekey<Arm,T>::Result` is the transformed selected-arm result and lies within the transformed caller result.
- **TI-P3 Proceed reselection:** `proceed` performs an ordinary target send and may choose a more-specific target arm; SH-D3 keeps the returned value below the invocation arm result.
- **TI-P4 Handler preservation:** a typed interceptor returns `Arm::Result`; a typed transformer returns `Rekey<Arm,T>::Result`.
- **TI-P5 Proxy preservation/progress:** adding typed interception transitions to the base calculus preserves typing and introduces no new stuck state for a well-formed generated stub.
- **TI-P6 Stack composition:** in same-surface stacking, the inner handler's site is the outer selected arm, not the original outer caller site. Result bounds compose by arm-indexed rekeying.
- **TI-P7 Fixed-world transparency:** a no-op interceptor is observationally equivalent to direct dispatch for the modeled fixed-world observations, excluding proxy identity/reflection that intentionally differs.
- **TI-P8 Live-world lift:** an escaped `Proceed` invoked in a later compatible world remains within the retained `Arm::Result` contract by BWR-W4/W5 plus SH-D3.
- **TI-P9 Rest exactness:** one rest stub can serve unbounded exact selectors while every constructed site/arm key records the exact incoming selector.
- **TI-P10 Finality:** target-final routes bypass interception; transformation cannot weaken finality or change a final route's semantics.
- **TI-P11 No forgery:** source programs cannot construct invocation evidence or select an arbitrary `Arm`; construction is a runtime/compiler correspondence obligation.

## Proof-order gate

1. Close SH-D1–SH-D5 for the bounded shared kernel.
2. Prove TI-N1 before adding the positive mechanism.
3. State and prove TI-N2 with an explicit admitted result-transform class; do not use an invariant `List`-style example if that transform would already be rejected by route monotonicity.
4. Prove TI-P1 and TI-P2.
5. Prove TI-P3, then local handler/proxy preservation.
6. Add stacking and fixed-world transparency.
7. Add generic/rest/finality extensions.
8. Lift escaped `Proceed` to live worlds only after the P1 theorem it depends on is certified.
9. Prove compiler/runtime correspondence separately; do not bake production correctness into the calculus.

## Deliberate exclusions from the first P3 theorem

The first mechanized P3 core should cover result mapping and same-surface interception. Argument-mapping surfaces remain out of the main theorem until the two-surface invocation relation is specified: the exposed caller site belongs to the transformed surface while the target arm belongs to the source surface. Treating both as `Call<S>` would erase a real typing distinction.

Full relational parametricity is also excluded because Telos reifies types. The theorem target is type preservation plus a restricted no-forgery/typecase-free property, not a universal free theorem.
