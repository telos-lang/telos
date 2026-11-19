# Interception Must Be Indexed by the Arm

## Typed mediation for runtime-selected overloads, with a mechanized boundary

**Telos research manuscript · revised 19 November 2026**

**Evidence status.** The negative results, the mediation calculus and its metatheory, and the finite instantiation over the shared dispatch kernel are mechanized in Coq 8.20.1 with no axioms and no admitted lemmas (run records `probes/evidence/runs/2026-11-18-p3-ratified/` and `probes/evidence/runs/2026-11-19-p3-extension-formal/`: 22 libraries compile, 236 of 236 theorems closed under the global context across 20 audited libraries, mutation controls fail as required). The executable reference model checks the ratified semantics (run `probes/evidence/runs/2026-11-18-p3-model/`). Production correspondence combines a source audit with oracle-checked production traces for plain, stacked, final-route and checked-reject interception; the transforming path is not implemented, and the evaluation is **not** done; Section 9 states what is and is not established. Claim-to-evidence rows live in `probes/evidence/claim-ledger.md`.

## Abstract

A typed proxy is easy to type when a method name denotes one function type. It becomes subtle when a call site denotes an open overload family whose runtime-selected arm may be strictly more specific than the caller's static view. We show that a result-transforming interceptor typed by the caller's call site alone is unsound: if a site covers arms with results `R1` and `R2`, a handler typed `F(R1 ⊔ R2)` may build a value that no selected arm's transformed contract `F(R1)` or `F(R2)` admits. We characterize the boundary exactly: in a finite route family, site-only typing is safe iff `F` preserves the route-derived join, and any branch-sound handler index with full branch authority must separate arms up to mapped-result equivalence, so arm identity is the canonical index.

The repair, as ratified in the Telos dispatch suite, carries three call keys per mediation event: the caller's `Site`, the arm selected in the admitted **exposed** route set, and the declared **source** arm that the continuation retains. Plain interception is the case where exposed and source arm coincide (`Invocation<S, Site, Arm>`); a transforming proxy selects directly in the mapped route set and projects the source arm from the mapping derivation (`Transformation<S, FA, FR, Site, ExposedArm>`), with no Rekey lookup. We give a small-step mediation calculus with proven and checked call sites, live re-selecting `Proceed`, and no finality bypass, and prove preservation, progress, strong normalization, arm-contract integrity, the absence of boundary failures at proven sites, and fixed-world identity transparency. A finite instantiation derives every premise from a shared unique-least-arm dispatch kernel, proves that result-only exposed selection coincides with the image of source selection, and composes the result with stacked proxies, escaped continuations across world publication, exact-selector rest stubs, and a scoped capability-provenance model.

## 1. Introduction

Overloaded operations in Telos are not a compile-time convenience that disappears before runtime. A selector names an open route set: a family of declared arms `(P1, ..., Pn) -> R` from which the runtime selects the unique least arm admitting the exact argument types. A caller typed against a structural surface knows only a static over-approximation of which arm will run, and its static result is the bound computed over every arm its argument types can reach. The selected arm may be strictly narrower.

That gap is harmless for ordinary sends. Route-result monotonicity guarantees that a more specific arm returns a more specific result, so the caller's static result remains an upper bound. It becomes dangerous when a proxy interposes on the send and is allowed to *change the result type*. A tracing or retrying interceptor returns what the target returned. A transformer that wraps each result in `Attempted<T>`, schedules it as `Task<T>`, or fans the call out to replicas and returns both answers produces a value of a mapped type `FR<R>`. Which `R`? The answer the type system gives determines whether the proxy can lie.

The natural design types the handler by the caller's site: the handler sees `Site`, and the transformed caller expects `FR<Site::Result>`. Section 3 shows that this is unsound for open overloads whenever `FR` does not preserve the route-derived join, gives a minimal mechanized counterexample, proves the exact boundary, and replays the failure in the operational semantics, where it surfaces as an unchecked delivery of a value outside the caller's static type. The witness uses a covariant two-slot result map, which the ratified suite admits for every source surface without a premise.

The repair indexes the handler by the selected arm. Section 4 presents it as Telos ratified it on 16 November 2026. The design has three ingredients:

1. **Select in the exposed route set.** A transforming proxy's exposed surface is formed armwise, `(FA<P1>, ..., FA<Pn>) -> FR<R>`, and independently admitted. The VM selects the least exposed arm `E` for the mapped caller values. It never preselects a source arm from those values and never searches for a corresponding arm afterwards.
2. **Project the source arm from the derivation.** `E` carries compiler-owned `MappedArmOf` evidence naming the source arm `A` it was formed from. The handler returns `E::Result = FR<A::Result>`. `Proceed` retains `A`.
3. **Re-select on every continuation call.** Each `proceed` is a fresh ordinary send to the target. It may select a more specific target arm; route monotonicity keeps its result below `A::Result`.

Sections 5–7 give the calculus, the finite instantiation, and the composition results. Section 8 summarizes the mechanization; Section 9 states the implementation status honestly; Section 10 places the work.

### Contributions

1. **A negative theorem with an exact boundary** (Section 3). A constructive counterexample (TI-N1), the finite-join characterization (TI-N2), an index-precision theorem stating what "indexed by the arm" means (TI-N3), and an operational form of TI-N1 inside the calculus. All mechanized.
2. **A mediation calculus for the ratified design** (Section 5). Proven and checked sites, exposed and source arms, live re-selecting continuation, no finality bypass. Preservation, progress, strong normalization, termination, arm-contract integrity, proven-site safety without runtime checks, and identity transparency. All mechanized, with premises limited to reflexivity, transitivity and decidability of subtyping.
3. **A finite instantiation that discharges every premise** (Section 6). Site/Arm construction and continuation re-selection are derived from a shared unique-least-arm kernel. Exposed-arm selection is related to source selection by a naturality theorem; for result-only maps the two coincide, which shows that the earlier "Rekey" design is the ratified exposed arm obtained by selection rather than by lookup.
4. **Composition** (Section 7). Arbitrary-depth same-surface stacks, staged transformed stacks, escaped continuations across compatible world publication (composed with the behavior-world refinement result), exact-selector rest stubs, and a scoped capability-provenance model.
5. **A correction to the earlier design** (Section 4.5, Appendix B). The previous revision's final-route bypass rested on a progress premise that is vacuous in every nontrivial model; the ratified suite removes the bypass, and the calculus needs no finality input.

## 2. Setting: typed open dispatch

This section fixes the parts of Telos dispatch the paper depends on. The normative sources are the ratified documents under `docs/spec/lang/dispatch/`.

### 2.1 Surfaces, selectors, route sets

A **surface** `S` is a structural protocol: a set of route entries keyed by **exact selector**. Selector identity encodes arity and labels but no parameter types, so `build(_)` is one selector regardless of which argument types its arms accept. Each entry owns an admitted **route set** of declared arms `(P1, ..., Pn) -> R`.

A call is resolved in two steps. First the call obtains one fixed ground generic instantiation `G`; arm selection never re-infers it. Then the runtime selects, among the arms whose parameter pack admits the exact runtime argument types, the unique least one under the pointwise domain order. Admission rejects route sets in which some reachable argument tuple has no unique least arm.

**Route-result monotonicity** (ROUTE-MONOTONE) is the law that makes runtime selection compatible with static typing: if arm `a`'s domain is below arm `b`'s, then `a.Result <: b.Result`. A static call site checks every argument tuple its static bounds admit and requires each selected arm's result to lie below the site's result bound.

### 2.2 Proven and checked sites

A call site is **proven** (`Site |= Call<S>`) when the compiler has established the coverage and result facts above. For a proven site and its selected arm, `Arm::Result <: Site::Result` (SOUND-PROVEN-SEND), and the send needs no runtime result check.

A **checked** site (`Site |= CallSite<S>`, arising at a Dynamic or Message boundary) keeps its caller selector, generics, argument pack and result `R` fixed at compile time, but no subtype fact is invented: the outer checked boundary tests the value leaving the boundary against `Site::Result` (SOUND-CHECKED-SEND, SOUND-CHECKED-NO-FORGED-PROOF). The calculus of Section 5 models both modes.

### 2.3 Mediation

A proxy is a generated object whose static promise is an explicit protocol `S`; the same `S` gives the stub shape, the call evidence and the authority the proxy grants (PROXY-ONE-SURFACE). A generated stub performs the ordinary entry, generic and arm-selection work, constructs call evidence, and delivers it to the handler through a live proven send of the exact trait requirement the proxy was created with (PROXY-HANDLER-LIVE, PROXY-NO-TEXT-FALLBACK).

Two facts about mediation matter for the theory:

- **Finality has no mediation semantics** (FINAL-INHERITANCE-ONLY, PROXY-FINAL-MEDIATED). Finality restricts inheritance and replacement only; a non-reserved final route on the target is intercepted exactly like any other.
- **Reserved root operations never enter mediation.** They execute on the generated proxy itself.

## 3. Why the site is not enough

### 3.1 Running example

Consider a source surface with one selector and two incomparable arms, and a transformer that fans each call out twice and returns both answers. The surface syntax below is an illustrative sketch; the mechanized model is in Section 3.6.

```telos
protocol Builder {
  build(_ node: Expr) -> ExprOut
  build(_ node: Stmt) -> StmtOut
}

type Same<T> = T
type Twice<T> = Pair<T, T>     // covariant, two independent occurrences of T
```

`Twice` is covariant, and the argument map is the identity, so the transformed surface `TransformedSurface<Builder, Same, Twice>` is admitted for every admitted source surface without a premise (XFORM-ADMISSION-TRIVIAL). Its exposed route set is formed armwise:

```text
build(Expr) -> Twice<ExprOut>
build(Stmt) -> Twice<StmtOut>
```

A caller holding `u: Expr | Stmt` makes a proven call `proxy.build(u)`. Its static result is the coverage result of the exposed route set, `Twice<ExprOut> | Twice<StmtOut>`. At runtime `u` is an `Expr`, and the `Expr` arm is selected.

### 3.2 The site-only rule

Suppose the transformer is typed by the caller's site in source terms: the handler receives `Site` with `Site::Result = ExprOut | StmtOut` and must return `FR<Site::Result> = Twice<ExprOut | StmtOut>`. Telos reifies types (`typeArguments`, selector refinement), so a handler can learn `Site::Result` and construct values of it. The pair `(exprOut, stmtOut)` inhabits `Twice<ExprOut | StmtOut>`. It inhabits neither `Twice<ExprOut>` nor `Twice<StmtOut>`. It reaches a proven caller whose static type is their union, with no runtime check on the way. Preservation fails at the proxy boundary.

The failure has nothing to do with dynamism or reflection as such. The operation that ran has a more precise type than the caller's view, and the result map is branch-sensitive: it does not distribute over the join of the branch results.

### 3.3 TI-N1: constructive unsoundness

Fix a route family whose selected results for a site are `R1, ..., Rn`, a finite join `⊔`, and a result map `F`. Write `env(Rs) = ⊔ F(Ri)` for the **armwise envelope**, the exact semantic result of the transformed call. The site-only rule is safe at a caller result `C` when `F(C) <: env(Rs)`.

**Theorem N1** (`DualInstance.dual_site_only_unsound`, `dual_defeats_every_site_only_rule`). In a closed model whose types are value predicates, with `F = Dual` (`Dual T = T × T`, monotone) and the family `build(Expr) -> ExprOut`, `build(Stmt) -> StmtOut`: the source family is route-result monotone; the mapped family is route-result monotone; there is a value in `Dual(ExprOut ⊔ StmtOut)` outside `env`; and the site-only rule is unsafe at the exact join and at every caller upper bound.

The mixed value is derived from `F`, not listed by hand. A witness whose mapped family failed route-result monotonicity would show an inadmissible surface rather than an interception bug; both families are proved admissible in the same development.

One caveat follows from Theorem N2(1) below, instantiated at `Ri = ⊔Rs`: if the join itself is the result of an arm reachable from the site (for example a broad `build(Node) -> ExprOut | StmtOut` that some argument tuple of the site selects), then `F(join)` lies inside the envelope and the witness disappears for that site.

### 3.4 TI-N2: the exact boundary

**Theorem N2** (`site_only_safe_iff_preserves_join`, `site_only_safe_at_upper_bound_forces_join`, `join_failure_defeats_every_site_only_rule`). Let `<:` be a preorder, `⊔` a finite least upper bound, and `F` monotone.

1. Arm-indexed authority is always safe: `F(Ri) <: env(Rs)` for every branch (`arm_indexed_always_safe`; no monotonicity needed).
2. The envelope never exceeds the site image: `env(Rs) <: F(⊔Rs)`.
3. At the exact join, the site-only rule is safe **iff** `F` preserves this finite join up to equivalence: `F(⊔Rs) ~ ⊔F(Ri)`.
4. At any caller upper bound `C ≥ Ri`, a safe site-only rule forces join preservation and `F(C) ~ env(Rs)`. The converse does not hold for a strictly wider `C`, and none is claimed.

The statement concerns the join of one route family's selected results. It is not a lattice-homomorphism claim about `F`.

### 3.5 TI-N3: what "indexed by the arm" means

The title does not mean that handlers must literally name arm identities. It means:

**Theorem N3** (`index_must_separate_mapped_results`, `arm_identity_index_is_sound_and_full`, `constant_index_collapses_mapped_results`). Let `I` be any fully static handler index over runtime arms with result authority `B(I(a))`. If the index is *branch-sound* (`B(I(a)) <: F(R_a)`: the handler never exceeds the selected arm's mapped contract) and has *full branch authority* (`F(R_a) <: B(I(a))`: the handler can return anything that contract admits), then `I(a) = I(b)` implies `F(R_a) ~ F(R_b)`. Arm identity with `B = F ∘ R` satisfies both conditions. A constant, site-only index satisfies both only when every mapped branch result is equivalent.

Designs outside the hypotheses are named, not refuted: restricting `F` to join-preserving maps (TI-N2 makes them safe); a dynamic result check at every mediated call; giving the handler a common lower bound (losing full authority); or passing an existential witness of the selected result, which is an arm index by another name.

### 3.6 Operational form

**Theorem N1-op** (`site_only_handler_bound_breaks_proven_delivery`, `site_only_bound_violates_proven_event_invariant`). Instantiate the calculus of Section 5 with the same closed model and the transforming event of Section 3.1: a proven exposed site with result `Dual ExprOut ⊔ Dual StmtOut`, selected exposed arm `build(Expr) -> Dual ExprOut`, source arm `build(Expr) -> ExprOut`. Then:

- the handler program "return the mixed pair" satisfies the site-only bound `Dual(ExprOut ⊔ StmtOut)`;
- the arm-indexed typing of Section 5 rejects it;
- run anyway, the machine delivers the pair to the proven caller in three steps, without a check;
- the pair is outside the caller's static result;
- the site-only bound is not below the exposed site's result, so it cannot be the handler bound of any proven event at this site.

The last point locates the defect precisely: the calculus's event invariant `Exposed.Result <: Site.Result` is what licenses unchecked delivery, and the site-only bound violates exactly that invariant.

## 4. Design: Site, selected arm, source arm

### 4.1 Plain interception

A plain interceptor receives a VM-constructed capability (interception.md section 2):

```telos
primitive class Invocation<S, Site, Arm> is Object
  where Site |= CallSite<S>,
        Arm |= Intercepted<S>
{
  native arguments -> Arm::Arguments
  const selector -> Site::Sel { Site::Sel }
  native message -> Message<Site::Sel, Site::Arguments, Site::Result>
  native proceed() -> Arm::Result
  native proceed(with arguments: Arm::Arguments) -> Arm::Result
  native continuation -> Proceed<S, Arm>
  native forward(to target: S) -> Arm::Result
}

trait Intercept<S> {
  intercept<Site, Arm>(around invocation: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
}
```

| Index | Meaning | Chosen by | Used for |
|---|---|---|---|
| `Site` | caller's call key: exact selector, fixed `G`, caller argument pack, caller result | caller typing / compiled send | `selector`, `message`, checked-boundary result |
| `Arm` | actual arm selected for the evaluated arguments | runtime route selection | `arguments`, handler result bound, continuation contract |

Construction invariants (INT-SITE-ARM, INT-PROVEN-SITE-RESULT): `Site::Sel = Arm::Sel`, `Site::Generics = Arm::Generics`, `Arm` is the actual selected arm, and for proven sites `Arm::Result <: Site::Result`. `message` keeps the caller's own pack and result (INT-MESSAGE-CALLER); runtime selection never rewrites them.

### 4.2 Transforming mediation: select, then project

A transforming proxy maps arguments and results uniformly. For each source arm `(P1, ..., Pn) -> R` the exposed arm is `(FA<P1>, ..., FA<Pn>) -> FR<R>`; labels, selector, generic binder and rest topology are preserved, and the mapped route sets must pass ordinary admission (XFORM-UNIFORM, XFORM-ADMITTED). The handler receives:

```telos
primitive class Transformation<S, FA, FR, Site, ExposedArm> is Object
  where Site |= CallSite<TransformedSurface<S, FA, FR>>,
        ExposedArm |= Intercepted<TransformedSurface<S, FA, FR>>,
        ExposedArm |= MappedArmOf<S, FA, FR>
{
  native arguments -> ExposedArm::Arguments
  native proceed(with arguments: ExposedArm::Source::Arguments)
    -> ExposedArm::Source::Result
  native continuation -> Proceed<S, ExposedArm::Source>
}

trait TransformSend<S, FA, FR> {
  transformSend<Site, ExposedArm>(
    around transformation: Transformation<S, FA, FR, Site, ExposedArm>
  ) -> ExposedArm::Result
}
```

The VM selects `ExposedArm` in the admitted exposed route set against the mapped caller values (SOUND-XFORM-EXPOSED-SELECT). Its source arm comes only from the compiler-owned mapping derivation (SOUND-XFORM-SOURCE-PROVENANCE): `ExposedArm::Arguments = MapPack<Source::Arguments, FA>` and `ExposedArm::Result = FR<Source::Result>`. For a proven exposed site, `ExposedArm::Result <: Site::Result` follows from ordinary selection in the exposed set; it is TI-P1 applied to the exposed surface.

**Why not Rekey.** The earlier revision of this paper selected the source arm `A` and then "rekeyed" it into the mapped surface, typing the handler at `Rekey<A, T>::Result`. That design has two problems the ratified one avoids. With a non-identity argument map, the caller supplies mapped values (thunks, encodings), so there is no source call to select from before lowering (XFORM-NO-SOURCE-PRESELECT); preselection would require an implicit decode. And the correspondence would have to be recovered by a lookup, which the suite forbids (XFORM-NO-REKEY). Section 6.3 proves that nothing is lost: for result-only maps, selecting in the exposed set selects exactly the image of the source winner, so the two designs agree wherever the old one was defined.

The handler cannot hand the continuation result back unmapped. `proceed` returns `Source::Result`, the handler must return `FR<Source::Result>`, and the identity program is typable only when `Source::Result <: FR<Source::Result>` (Section 5.5).

### 4.3 Proceed

`Proceed<S, Arm>` is a first-class, repeatable, escapable continuation for one source declared-arm contract (interception.md section 3). Every call starts a fresh ordinary target send with the same exact selector and fixed `G`, replacement arguments checked statically against `Arm::Arguments`, the creator's authority over the hidden target, and the dispatch world current at that call. The target may select a more specific arm; ROUTE-MONOTONE keeps its result within `Arm::Result`.

`forward(to:)` has the same typing as `proceed` (same retained selector, `G` and source-arm contract) and different authority: it uses authority legitimate for the explicit target, never the creator's hidden-target authority (INT-FORWARD-NO-CONFUSED-DEPUTY). The calculus types both by one rule; the authority distinction belongs to Section 7.5.

### 4.4 Proven versus checked sites

Mediation does not change what a caller may assume. At a proven site, the selected arm's result is below the site result, so the value a handler returns, bounded by that arm, needs no check. At a checked site no such fact exists; the outer boundary tests the returned value against the caller's `Site::Result` and may reject. Arm-indexed typing gives checked sites a property site-indexed typing cannot: a rejected value is still inside the selected operation's contract. The handler did not fabricate it; the caller's claimed result was wrong (Theorem 4 below).

### 4.5 Finality is not a mediation concept

The previous revision classified every stub entry by an entry-time target selection and bypassed the handler when that target arm was final. The ratified suite removes the bypass (FINAL-INHERITANCE-ONLY), and the calculus has no finality input. Three reasons support the change; the third is a finding of this revision.

1. **Completeness.** Auditing, tracing, revocation and policy interceptors are complete over the promised non-reserved surface only if no route escapes them.
2. **Transformation.** A bypassed final route returns an unmapped result `R` to a caller expecting `FR<R>`. Supporting the bypass would require either rejecting transformed surfaces over final arms or requiring `R <: FR<R>`.
3. **Vacuity.** The old progress theorem assumed, for **every** machine contract whose entry target is final, that the caller accepts the target's direct result. Contracts with arbitrary downward-closed acceptance predicates are constructible, so in any model with a final arm and some type not above its result, the premise forces that arm to be non-final. The final branch of the old progress theorem was therefore vacuous in every nontrivial instantiation, and no finite bridge discharged it. The ratified calculus has no such premise.

## 5. A mediation calculus

The calculus is type-level and fixed-world. A value is represented by its exact runtime type; route selection is supplied by the dispatch layer as evidence; the dispatch world does not change during one derivation. Live worlds are Section 7.3. The development is `TypedInterceptionMachine.v`.

### 5.1 Syntax

A **call key** `k = (sel, G, args, res)` has an exact selector, a fixed generic descriptor, an argument pack and a result.

A **continuation selection** `Sel(a, t)` (`ProceedSelection`) states that `t` is an arm a fresh target send can select under the retained contract `a`: same selector and `G`, `t.args ≼ a.args`, `t.res <: a.res`.

A **mediation event** `e = (mode, Site, E, A)` has a site mode `proven | checked`, the caller key `Site`, the selected exposed arm `E` and the source arm `A`, with invariants

- `Site`, `E`, `A` share selector and `G`;
- `mode = proven ⇒ E.res <: Site.res`;
- `∃ t. Sel(A, t)` (the hidden target was proven to satisfy the source surface at creation).

A **plain** event has `E = A`. A **mapped** event has a `MappedArmShape(A, E)`: `E.args = FA(A.args)`, `E.res = FR(A.res)`.

Handler programs are lists of instructions:

```text
i ::= return τ        return a handler-constructed value of exact type τ
    | proceed         fresh target send under A (proceed, proceed(with:), forward)
    | returnLast      return the last continuation result unchanged
```

Control states:

```text
c ::= Stub(e, p) | Handler(e, p, ℓ) | Target(e, p, t)
    | Returned(e, τ) | Delivered(e, τ) | Rejected(e, τ)
```

where `ℓ` is the optional type of the last continuation result. `Delivered` and `Rejected` are terminal.

### 5.2 Typing

```text
           τ <: E.res                         e ⊢ p : A.res
  ───────────────────────── (T-Ret)     ──────────────────────── (T-Proceed)
   e ⊢ [return τ] : ℓ                     e ⊢ proceed :: p : ℓ

           τ <: E.res
  ───────────────────────── (T-Last)
   e ⊢ [returnLast] : τ
```

Every returned value is bounded by the selected exposed arm (INT-RETURN-ARM; `transformSend` returns `ExposedArm::Result`). The continuation result is statically typed at the source arm result, as `proceed() -> Arm::Result` is.

Control typing: `Stub(e, p)` and `Handler(e, p, ℓ)` are typed by their programs; `Target(e, p, t)` requires `Sel(A, t)` and `e ⊢ p : A.res`; `Returned(e, τ)` requires `τ <: E.res`; `Delivered(e, τ)` requires `τ <: E.res` and `τ <: Site.res`; `Rejected(e, τ)` requires `mode = checked`, `τ <: E.res` and `τ ≮: Site.res`.

### 5.3 Reduction

```text
(Stub)        Stub(e, p)                  → Handler(e, p, ·)
(Ret)         Handler(e, [return τ], ℓ)   → Returned(e, τ)
(Proceed)     Handler(e, proceed :: p, ℓ) → Target(e, p, t)     if Sel(A, t)
(Last)        Handler(e, [returnLast], τ) → Returned(e, τ)
(TargetRet)   Target(e, p, t)             → Handler(e, p, τ)    if τ <: t.res
(DeliverP)    Returned(e, τ)              → Delivered(e, τ)     if mode = proven
(DeliverC)    Returned(e, τ)              → Delivered(e, τ)     if mode = checked, τ <: Site.res
(RejectC)     Returned(e, τ)              → Rejected(e, τ)      if mode = checked, τ ≮: Site.res
```

The rules carry no static type checks. Handler returns and proven delivery are unchecked, as in the VM; the only runtime test is the checked-site boundary. `(Proceed)` is nondeterministic over every target arm a fresh selection may choose, which is how live re-selection appears in a fixed-world calculus. `(TargetRet)`'s premise is the base calculus's dispatch guarantee: a target send returns within its selected arm. `(Stub)` has no finality premise.

### 5.4 Metatheory

The only Section premises are that `<:` is reflexive and transitive, and, for progress only, decidable (the checked boundary runs a runtime type test). Target availability is an event invariant, discharged by the finite instantiation.

**Theorem 1 (preservation)** (`fixed_machine_preservation`). If `c` is well typed and `c → c'`, then `c'` is well typed.

**Theorem 2 (progress)** (`fixed_machine_progress`). A well-typed state is terminal or steps.

**Theorem 3 (strong normalization and termination)** (`fixed_machine_strongly_normalizing`, `fixed_machine_terminates`). Every state is accessible under the reverse step relation; every well-typed state reaches a well-typed terminal state. The measure is linear in the remaining program.

**Theorem 4 (arm-contract integrity)** (`delivered_result_within_site_and_arm`, `boundary_rejection_is_checked_and_within_arm`). If `Stub(e, p)` is well typed and reaches `Delivered(e', τ)`, then `e' = e`, `τ <: E.res` and `τ <: Site.res`. If it reaches `Rejected(e', τ)`, then `e' = e`, the site is checked, `τ <: E.res` and `τ ≮: Site.res`.

**Theorem 5 (proven sites)** (`proven_event_never_boundary_rejected`, `proven_event_delivers_within_arm`). A proven event never reaches `Rejected`. Every well-typed proven event terminates by delivering, without a runtime result check, a value inside both the selected exposed arm and the caller site.

Theorem 5 is the mediation analogue of SOUND-PROVEN-NO-ROUTE-TYPEERROR. Theorem N1-op shows it fails under site-only typing.

### 5.5 Transparency and leakage

**Theorem 6 (identity transparency, TI-P7)** (`identity_handler_transparent`, `identity_handler_transparent_proven`). Let `id = [proceed; returnLast]`. For every event, `Stub(e, id)` reaches `Returned(e, τ)` iff there is a target arm `t` with `Sel(A, t)` and `τ <: t.res`: the identity handler returns exactly the results of the direct target send. At proven sites the same holds for `Delivered`.

This is transparency at the calculus's level of observation: result types in a fixed world. Proxy identity, reflection on the generated class and allocation are excluded by statement. It does not extend to arbitrary live-publication schedules; Section 7.3 states the live claim, which is type safety, not equivalence.

**Theorem 7 (continuation-result leakage)** (`identity_program_typing`, `identity_program_well_typed_plain`, `mapped_identity_requires_inclusion`). `e ⊢ id : ·` iff `A.res <: E.res`. Hence the identity handler is well typed for every plain event, and for a mapped event only when `A.res <: FR(A.res)`. A transformer cannot return the source result unmapped.

## 6. Finite instantiation over the shared dispatch kernel

The calculus takes selection as evidence. This section derives that evidence from the finite dispatch kernel shared with the behavior-world refinement paper, so the calculus's premises are theorems rather than assumptions.

### 6.1 The kernel

`FiniteDispatchCore.v` fixes a finite type universe with an explicit, checked-reflexive and checked-transitive subtype relation; arms `(id, parameters, result, binding)`; least-arm selection `select_arms` returning `Selected`, `Miss` or `Ambiguous`; route-set well-formedness (unique ids, equal arity, known types, no equivalent distinct domains, route-result monotonicity); world validity (`SemanticWorldValid`, including selection coherence for every runtime argument vector); and a checked call-site judgment `semantic_call_okb` that generates the finite call domain of a site and requires every call to resolve to a selected arm whose result is below the site bound. The kernel is certified by the base gate it shares with the behavior-world refinement development (`gate.sh`: 8 libraries, 217 theorems closed).

### 6.2 Construction and re-selection

**Theorem 8 (TI-P1)** (`checked_site_constructs_finite_invocation` and projections). For a checked finite site and an exact call in its generated domain, the kernel selects an arm that is the declared least admitting arm of the call's route entry, shares the site's exact selector and `G`, admits the call, and has result below the site result. The bridge `finite_invocation_to_machine_source` turns this into the calculus's proven-site evidence.

**Theorem 9 (TI-P3)** (`proceed_target_arguments_refine_retained`, `proceed_target_result_refines_retained`, `finite_proceed_from_target_route`). If the retained arm is represented by an admitting arm of the target's route entry, the target arm a fresh send selects has parameters below the retained arm's (by leastness) and result below the retained result (by checked route monotonicity). The bridge `finite_proceed_to_machine_selection` yields `Sel`.

### 6.3 Exposed selection

`TypedInterceptionExposedSelection.v` maps an arm uniformly, `map(FA, FR)(a) = (a.id, FA(a.parameters), FR(a.result), a.binding)`, and records the derivation of an exposed route entry from a source entry (`ExposedEntryDerivation`).

**Theorem 10 (selection naturality)** (`select_arms_natural`). If an arm map `h` preserves admission (`admits(call', h a) = admits(call, a)`) and the domain order (`h a ≤ h b` iff `a ≤ b`), then `select(call', map h arms) = h(select(call, arms))`, including `Miss` and `Ambiguous`.

**Corollary 11 (result-only coincidence)** (`result_only_exposed_selection_is_mapped_source_selection`, `result_only_exposed_winner_has_mapped_result`). For `FA = id`, selecting in the exposed arms selects the `FR`-image of the arm the unmediated call selects. The exposed winner has the source winner's parameters and result `FR(R)`.

Corollary 11 is the formal content of "select, then project" agreeing with "select, then rekey" wherever the latter was defined. With a non-identity `FA` the source call does not exist before lowering, and the theorem's hypotheses have no instance; the ratified design does not need one.

**Theorem 12 (exposed provenance and the transformation theorem)** (`exposed_selected_arm_has_source`, `finite_transformation_theorem`). If an exposed site is checked in the exposed world and an exact call in its domain resolves through an entry derived from a source entry, then the selected exposed arm `E` has a source arm `A` in the source entry with `E = map(FA, FR)(A)`, so `E.parameters = FA(A.parameters)` and `E.result = FR(A.result)`, and `E.result` is below the exposed site's result.

The exposed world's validity is the admission premise of XFORM-ADMITTED; it is a hypothesis of the site check, never assumed for a symbolic surface.

### 6.4 Closing the premises

`finite_plain_event` and `finite_mapped_event` build calculus events from Theorems 8, 9 and 12, instantiating `<:` with the kernel's subtype relation and discharging reflexivity, transitivity (from type-universe validity) and decidability.

**Theorem 13 (finite total correctness)** (`finite_plain_event_delivers_within_arm`, `finite_mapped_event_delivers_within_arm`, `finite_mapped_event_bound`, `finite_identity_handler_transparent`). For every well-typed handler program, a finite plain event delivers, without a check, a value below the selected arm's result and the site's result; a finite mapped event delivers a value below `FR(A.result)` and the exposed site's result; and the finite plain identity handler is well typed and transparent.

No premise remains beyond the validity of the finite type universe.

### 6.5 Precision is separate from safety

The concrete static result the compiler gives a transformed caller may be broader than the exact armwise envelope. `TypedInterceptionResultRepresentation.v` separates a **safe** representation (every reachable mapped result is below the concrete result) from an **exact** one (on the known type universe, `R <: C` iff `R` is a reachable mapped result) and proves that a safe but imprecise representation does not break arm-indexed safety (`imprecision_does_not_break_selected_rekey_safety`, `exact_representation_equivalence_on_known_types`). The unsound move is not a broad caller result; it is reusing a broad caller result as the handler bound.

## 7. Composition and extensions

### 7.1 Same-surface stacks (TI-P6)

For `Proxy.of(Proxy.of(x, inner), outer)` the outer handler's continuation calls the inner proxy, so the inner Site is the outer Arm: `Site_inner = Arm_outer` (`finite_stack_link_machine_key_equality`). `TypedInterceptionFiniteStack.v` defines arbitrary-depth unwind frames and proves that the innermost result stays below every enclosing Arm and every enclosing Site and returns within the outermost caller's result (`finite_stack_unwind_refines_every_arm`, `finite_stack_unwind_refines_every_site`, `finite_stack_unwind_returns_to_outer_caller`).

### 7.2 Transformed stacks (TI-P6T)

Transformed stacks compose in stages, not by a blanket `F(G(R))` law. A child proxy's caller-visible result must refine the parent's retained **source** arm before the parent's continuation resumes; only afterwards may the parent return through its own exposed arm. `TypedInterceptionTransformedStack.v` proves this at arbitrary depth with one result per frame and no equation between adjacent frames' results (`transformed_child_caller_result_resumes_outer_proceed`, `transformed_stack_all_resume_boundaries`, `finite_transformed_stack_every_result_accepted`).

### 7.3 Escaped continuations across worlds (TI-P8)

A `Proceed` may escape and be called after the dispatch world has been republished. `TypedInterceptionLiveProceed.v` turns the retained source arm into a live call certificate of the behavior-world refinement development: its exact-call domain is the complete arm-derived continuation domain, its runtime-key domain is the exact encoding of that domain, and accepted publication preserves it. For any later world produced by accepted publication, every exact call of the continuation's domain resolves to a target arm whose result is below the retained source arm (`escaped_proceed_contract_survives_publication`, `escaped_proceed_later_target_result_refines_source_arm`). The theorem imports the publication invariant; it does not duplicate world machinery. It is a type-safety claim; fixed-world transparency (Theorem 6) does not extend to arbitrary publication schedules.

### 7.4 Rest selectors and fixed generics (TI-P9)

One symbolic rest stub may serve every selector admitted by a rest declaration, but every invocation key uses the exact incoming selector, and Site, Arm and every continuation share the one fixed `G` (`checked_rest_invocation_preserves_exact_selector`, `checked_rest_invocation_preserves_fixed_generic`, `rest_instantiations_differ_only_in_selector`, `finite_proceed_preserves_ground_generic`). Rest is a synthesis compression, not a wildcard call identity.

### 7.5 Authority (TI-P11, scoped)

`TypedInterceptionAuthority.v` models user and reflection actions as producing descriptive facts and using capabilities already possessed, and VM transitions as the only minting steps (a Proceed mint requires a possessed Invocation). It proves that reflection-only traces preserve capability possession exactly and that every capability in a mixed trace was initially possessed or VM-minted (`reflection_only_cannot_forge_capability`, `every_capability_has_initial_or_vm_provenance`). Because Telos reifies types, this is a scoped no-forgery theorem, not relational parametricity. Native extensions, debugger authority, a future public call-key descriptor with an inverse, and the explicit-forward deputy rule are not modelled.

## 8. Mechanization

All results are in `research/paper/probes/formal/`, checked by `gate-p3.sh` (Coq 8.20.1). The gate compiles in a temporary copy and runs `audit_p3.py`, which rejects `Admitted`, `admit`, `Abort`, `Axiom`, `Parameter`, `Conjecture`, and any `Variable`, `Context` or `Hypothesis` outside a Section, then prints `Print Assumptions` for every theorem and requires each to be closed under the global context.

| Library | Content | Section premises |
|---|---|---|
| `FiniteDispatchCore` | shared kernel | none |
| `TypedInterceptionCharacterization` | TI-N1 (order level), TI-N2, TI-N3 | preorder, finite lub; `sub` sound for denotation |
| `TypedInterceptionSiteOnlyMachine` | TI-N1 operational | none |
| `TypedInterceptionMachine` | calculus, Theorems 1–7 | `<:` reflexive, transitive, decidable |
| `TypedInterceptionFiniteBridge`, `…FiniteMachineBridge` | Theorems 8–9 | none |
| `TypedInterceptionExposedSelection` | Theorems 10–13 | finite type universe valid |
| `TypedInterceptionFiniteExtensions` | rest, fixed `G` | none |
| `TypedInterceptionResultRepresentation` | safe vs exact caller result | none |
| `TypedInterceptionFiniteStack`, `…TransformedStack` | TI-P6, TI-P6T | none |
| `TypedInterceptionLiveProceed` (+ P1 `BehaviorWorldSeed`, `ExactCallEncoding`) | TI-P8 | none |
| `TypedInterceptionAuthority` | TI-P11 | none |
| `TypedInterceptionSeed`, `…Negative`, `…Rekey` | earlier abstract vocabulary, hand-listed witness, result-only derivation | `subtype` transitive (Seed) |
| `TypedInterceptionEvidenceRoles` | checked Site, proven Call, ArmOf, Intercepted and mapped provenance stay distinct roles | none |
| `TypedInterceptionLowerArguments` | SOUND-XFORM-LOWER-SHAPE: lowering preserves position, labels, rest topology, assigned lane and slot typing (no value-level inverse law) | slotwise lowering operation |
| `TypedInterceptionGenericFamilies` | mapping commutes with fixed-`G` instantiation | instantiation commutes pointwise with `FA` and `FR` |
| `TypedInterceptionForwardAuthority` | explicit `forward(to:)` needs an explicit-target grant; hidden creator authority is never promoted | none |

Gate results for this revision (run `probes/evidence/runs/2026-11-19-p3-extension-formal/`): `core` 14/14 libraries, 192/192 closed; `ext` 22/22 compile, 44/44 extension items closed; `all` 22/22 compile, 236/236 closed across 20 audited libraries; the base kernel gate 8/8, 217/217. The last four libraries in the table are scoped models added after ratification; their mutation controls (target-only forwarding, a dropped commutation premise, label erasure in lowering) each fail to compile. Mutation controls on scratch copies of the calculus each fail to compile: delivering checked sites without the boundary test, bounding handler returns by `FR(Site.Result)`, and typing the continuation result at the exposed result all break `fixed_machine_preservation`; an axiom appended to a library fails the audit.

Reproduce with:

```bash
research/paper/probes/formal/gate-p3.sh all
```

## 9. Implementation status

Telos implements the dispatch kernel the paper relies on. The table below records the first re-audit of the production proxy and interception path; the implementation pass and the checked send-site contracts that followed it are summarized after the table. The path was re-audited against the ratified design in `production-correspondence-ratified.md` (run record `probes/evidence/runs/2026-11-19-p3-production-audit/`). That audit read the source at commit `70371773a`, which last changed proxy synthesis and the interception VM, and ran the focused typed-interception tests. No Rust source was changed and no production trace was acquired, because no trace emitter existed at that revision. Of the six obligations, two are met, two are partial and two are missing.

| Obligation | Ratified rules | Production at `70371773a` | Verdict |
|---|---|---|---|
| Site/Arm construction (TI-P1, TI-P5C) | INT-SITE-ARM, INT-PROVEN-SITE-RESULT, INT-CHECKED-SITE-RESULT | `capture_intercepted_call` aligns selector and `G` and uses the selected arm. Statically bound sends carry no caller contract, so the VM synthesizes Site from Arm. No proven/checked site mode: whenever a contract is present, Arm result <: Site result is required before the handler runs. The arm is selected in the target's route set, not `S`'s, and the caller's `G` is re-inferred at capture | partial |
| Proceed (TI-P3) | INT-PROCEED-LIVE, INT-TARGET-RESELECTS, INT-PROCEED-G | `resume_interception` selects the target afresh in the current world under the captured `G` and checks the result against the retained arm | met (plain proxies) |
| Transforming mediation (TI-P2, TI-P2P, TI-P6T) | XFORM-NO-REKEY, XFORM-NO-SOURCE-PRESELECT, SOUND-XFORM-EXPOSED-SELECT | still the withdrawn result-only Rekey design: source-arm preselection, runtime `rekey_selected_arm`, no exposed route set, no `MappedArmOf`, no `Transformation` capability. Both Rekey-era production probes are rejected at compile time (`TransformSend` conformance unsatisfied) | missing |
| No final-route bypass (TI-P10) | FINAL-INHERITANCE-ONLY, PROXY-FINAL-MEDIATED | no finality branch on the stub or delivery path; a probe observes a `final` call reaching the interceptor | met |
| Handler delivery (TI-P4, TI-P5) | PROXY-HANDLER-LIVE, PROXY-NO-TEXT-FALLBACK | generated stubs activate a witness frozen at proxy creation, not a live send of the proven requirement. The selector-text `Lookup` path remains but is reachable only from Rust callers | missing (live send); partial (text fallback) |
| Continuations and allocation (TI-P6, TI-P8, TI-E1) | trace contract, INT-PROCEED-ESCAPABLE, representation | no per-Proceed continuation token; source cannot acquire a Proceed (the Universe `Invocation` has no `continuation`) and nothing registers its world dependencies; every Invocation is heap-allocated | missing |

The focused test run selected 17 tests: 14 passed, 2 failed and 1 is ignored. Both failures are transforming tests whose fixtures do not type-check, so the production control for TI-N1 is recorded as FAILED rather than as a runtime rejection. In the claim ledger's production column, TI-P10 is CHECKED_IMPLEMENTATION for intercepting proxies only, observed through a side-effect counter rather than a schema-3 trace. TI-P3 is INCONCLUSIVE because its probe exercises reselection and repeatability but not the retained-result bound or a world change. TI-P11 remains AUTHORED_NOT_RUN. Every other P3 row is BLOCKED on a named missing prerequisite. The audit's follow-ups list the implementation work in dependency order: transport the caller's call key and site mode to stubs; deliver through a live proven requirement send; implement the ratified transforming path and remove Rekey; add `Invocation.continuation`, per-Proceed tokens and dependency registration; then add a trace emitter and acquire the TI-P1/P3/P6/P10 traces.

An implementation pass followed the audit (commits `cf9ebaf7b` and `203c95dd8`; report `production-correspondence-p3-implementation.md`, run record `probes/evidence/runs/2026-11-19-p3-production-trace/`). It adds a proven/checked site mode, takes a proven Site from the route contract of `S` and selects the arm in a nominal `S`'s route, removes the frozen-witness and selector-text delivery paths, adds `Invocation.continuation` with per-activation continuation tokens and leases that refuse a publication widening an escaped continuation's retained result, and adds a schema-3 trace recorder. The first production traces were checked by the offline oracle: the plain, stacked and final-route fixtures pass, so TI-P1 (proven sites), TI-P6 (same-surface stacks) and TI-P10 are CHECKED_IMPLEMENTATION in the production column. The checked-site fixture first failed: a send through a statically `Dynamic` receiver reached the proxy stub without its caller contract, was classified as proven, and delivered a `String` to a caller expecting `Int`. Checked send-site contracts (`ExecutableSendSite`, `CheckedCallSiteSpec` and schema-10 send-site rows) then carried the caller's checked contract to every dispatch path. On re-acquisition (commit `1c0d607da`) the trace records a checked site with `Site.Result = Int`; the handler is entered although the arm result `Int | String` is not below it, and the returned `String` is rejected at the outer boundary. All four traces pass the oracle. TI-P5C is INCONCLUSIVE rather than CHECKED_IMPLEMENTATION, because no checked-accept trace exists yet and only one checked path is traced. A subclass's own `intercept(around)` is still not observed, because impl methods resolve before the receiver class, so TI-P4 stays BLOCKED. The transforming path and allocation-free Invocation (TI-E1) are unchanged.

The executable Python reference model (`probes/model/interception_machine.py`) and the schema-3 runtime trace oracle implement the ratified semantics. An exhaustive sweep over enumerated handler programs finds no preservation, progress or termination violation, and the model equivalents of the Coq mutation controls are rejected (run `probes/evidence/runs/2026-11-18-p3-model`). This is model evidence; the production traces above are the only implementation evidence.

The evaluation corpus of `paper-requirements.md` (logging, timing, retry, memoization, result wrapping, async transforms, attenuation; casts, Dynamic use and manual arm enumeration recorded for each) and the performance protocol are not yet executed.

## 10. Related work

**Intercession APIs and proxy invariants.** Van Cutsem and Miller's design principles for ECMAScript proxies (DLS 2010) separate the handler from the proxy and stratify meta-level traps; their trustworthy, target-carrying direct proxies (ECOOP 2013) enforce invariants by checking trap results against the target. Those systems are dynamically typed and enforce invariants at runtime; this paper asks which static index makes a typed handler's result safe without a check, and shows that for runtime-selected overloads the answer is the selected arm.

**Chaperones and impersonators.** Strickland, Tobin-Hochstadt, Findler and Flatt (OOPSLA 2012) distinguish interposition that may only return the original value or a chaperone of it from impersonation that may replace values, as runtime support for contracts. Plain interception in Telos is closer to a typed impersonator constrained by the selected arm's contract; the arm index plays the role that the chaperone's "same or wrapped" restriction plays dynamically.

**Typed advice.** StrongAspectJ (De Fraine, Südholt and Jonckers, AOSD 2008) types around advice with generic signatures that separate the advice's own type from the type of `proceed`, so advice can be reused across join points without unchecked casts. Jagadeesan, Jeffrey and Riely studied parametric polymorphism for aspects. Telos's `Invocation<S, Site, Arm>` separates caller view from selected arm in the same spirit; the new ingredient is that the join point's type is chosen at runtime from an open overload family, and the paper characterizes exactly when the caller's view suffices.

**Effect handlers.** Handlers interpret operations with typed continuations (for example Kiselyov and Ishii's freer monads, Haskell 2015), and capability-passing formulations make handler authority lexical (Brachthäuser, Schuster and Ostermann, OOPSLA 2020). `Proceed` is a typed, repeatable, escapable continuation, but it re-selects against an open, live dispatch world on every call, and its type is indexed by a runtime-selected arm rather than by a statically declared operation signature.

**Parametricity with type analysis.** Neis, Dreyer and Rossberg (JFP 2011) recover parametricity-style reasoning in the presence of type analysis. Telos reifies types, so the paper does not claim relational parametricity; its soundness claim is type preservation plus a scoped no-forgery property, and TI-N1 explicitly uses type reification to construct the counterexample.

A primary-source novelty comparison against Join Point Interfaces and typed operation-algebra transformations is still required by gate G1 and is not claimed complete.

## 11. Limitations

- **Type-level calculus.** Values are represented by exact types; the target-return premise is the base calculus's dispatch soundness. Effects, exceptions, allocation failure and non-termination of handler bodies are outside the calculus, which therefore proves termination of mediation control, not of arbitrary handler code.
- **Fixed world.** Theorems 1–7 hold in one dispatch world. The live claim (Section 7.3) is type safety under accepted publication, not equivalence.
- **Finite instantiation.** The kernel is a finite type universe with an explicit subtype table. Generic route families, symbolic transformed surfaces (XFORM-ADMISSION-PREMISE) and rest-lane mapping are covered only by the abstract calculus and the finite rest lemmas.
- **Argument maps in the finite model.** Theorem 12 covers arbitrary `FA` for selection and provenance; argument lowering (`LowerArguments`) has a mechanized pack-shape theorem (SOUND-XFORM-LOWER-SHAPE) over an abstract slotwise lowering, not a value-level inverse law.
- **Authority.** Section 7.5 and the explicit-forward deputy rule are scoped models over abstract grants, not over the VM's authority representation.
- **Production.** Section 9. Production traces exist for plain, stacked, final-route and checked-reject interception and pass the oracle. No checked-accept trace exists, live handler overrides are not observed, and the ratified transforming path is not implemented. No benchmark evidence is claimed.

## 12. Conclusion

When a call can select an arm more precise than its caller knows, a result-transforming interceptor typed by the caller's site can lie, and it can lie exactly when the transform breaks the join of the branch results. Indexing the handler by the selected arm removes the lie without a runtime check, and the ratified Telos design realizes that index by selecting in the admitted exposed route set and projecting the source arm from the mapping derivation. The mechanized calculus shows that this design is type-preserving, terminating, safe without checks at proven sites, honest at checked sites, and transparent for identity handlers; the finite instantiation shows that its premises follow from ordinary least-arm dispatch. What remains is engineering evidence: production correspondence for the ratified mediation path, an updated reference model, and the evaluation.

## Appendix A. Rule-to-artifact index

| Ratified rule | Formal artifact |
|---|---|
| INT-SITE-ARM, INT-PROVEN-SITE-RESULT | `MediationEvent` invariants; `checked_site_constructs_finite_invocation` |
| INT-CHECKED-SITE-RESULT, SOUND-CHECKED-SEND | `CheckedSite` mode; `Step_DeliverChecked`, `Step_RejectChecked`; `boundary_rejection_is_checked_and_within_arm` |
| SOUND-PROVEN-SEND | `Step_DeliverProven` (unchecked); `proven_event_delivers_within_arm` |
| INT-RETURN-ARM, XFORM-PARAMETRIC | `PWT_Return`, `PWT_ReturnLast`; `fixed_machine_preservation` |
| INT-PROCEED-LIVE, INT-TARGET-RESELECTS, SOUND-PROCEED-RESELECT | `Step_HandlerProceed` over `ProceedSelection`; `proceed_target_result_refines_retained` |
| SOUND-PROCEED-WORLD | `escaped_proceed_later_target_result_refines_source_arm` |
| XFORM-UNIFORM, XFORM-CORRESPONDENCE | `uniform_map_arm`, `ExposedEntryDerivation`, `MappedArmShape` |
| SOUND-XFORM-EXPOSED-SELECT, XFORM-NO-REKEY | `finite_transformation_theorem`, `select_arms_natural` |
| XFORM-PROCEED-SOURCE | `event_source`; `PWT_Proceed` types continuation results at the source arm |
| FINAL-INHERITANCE-ONLY, PROXY-FINAL-MEDIATED | `Step_StubEnter` has no finality premise |
| INT-SELECTOR-EXACT, INT-G-PRESERVED | `checked_rest_invocation_preserves_exact_selector`, `finite_proceed_preserves_ground_generic` |
| INT-INTERNAL-CONSTRUCTION, SOUND-ARM-NO-FORGE | `every_capability_has_initial_or_vm_provenance` (scoped) |

## Appendix B. Changes from the 14 November seed

- **Spec alignment.** The seed predated the dispatch suite ratified on 16 November 2026. The handler bound for transforming proxies is now the selected exposed arm, obtained by selection in the admitted exposed route set; `Rekey` is gone. Argument maps, which the seed excluded, are in scope through `Transformation` and source-arm projection. Proven and checked sites are distinguished. Finality no longer bypasses mediation.
- **Progress premise.** The seed's progress theorem assumed `final_direct_progress` for every machine contract. That premise is vacuous in every nontrivial model (Section 4.5); it and the bypass rule are removed, and progress holds with no premise beyond decidable subtyping.
- **New results.** Operational TI-N1; strong normalization and termination; arm-contract integrity; proven-site no-rejection; identity transparency (TI-P7, previously unmechanized); continuation-result leakage; selection naturality and result-only coincidence; exposed provenance; finite total correctness with every premise discharged.
- **Strengthened lemma.** `one_symbolic_rest_stub_has_selector_independent_identity` proved only `x = x`; it is replaced by `rest_instantiations_differ_only_in_selector`.
- **Running example.** The seed's `Builder` with a meet arm is replaced by the two-arm family and two-slot transform that the mechanization uses, so every claim about the example is checked.
