# Typed-interception theorem plan

## 1. Parameterized base calculus

The P3 calculus should be an extension of a base typed-dispatch interface rather than a second mini-Telos. Import the shared SH-D* properties from [../probes/PROOF-ARCHITECTURE.md](../probes/PROOF-ARCHITECTURE.md).

Required base operations:

- subtype judgment `<:`;
- exact runtime values/types;
- finite static call-domain expansion;
- route arms with parameter packs/results;
- unique-least selection;
- route-result monotonicity;
- static call result bound;
- fixed ground generic descriptor;
- ordinary target send.

This lets the paper prove typed interception as a conservative extension of typed dispatch.

## 2. Formal objects

A call key is modeled abstractly as:

`CallKey(S, selector, G, Arguments, Result)`.

The calculus distinguishes:

- `Site`: static key produced by the caller typing derivation;
- `Arm`: declared route-arm key produced by runtime selection;
- `Inv(S,Site,Arm)`: opaque invocation evidence;
- `Proceed(S,Arm)`: capability to issue a target send whose retained bound is `Arm::Result`;
- `Rekey(Arm,T)`: corresponding arm on a mapped target surface.

The operational semantics never pattern-matches an untyped universal message in the typed path.

## 3. Negative metatheory

### TI-N1 — constructive unsoundness

Exhibit:

- route results `R1`, `R2`;
- static result `R = R1 join R2`;
- an admitted transform `F`;
- witness `v : F(R)`;
- proof that `v` is not in `F(R1) join F(R2)`.

Then define the hypothetical site-only handler rule and derive preservation failure for a call whose runtime arm is one branch.

### TI-N2 — join-preservation boundary

For finite result families induced by route coverage, first state the general safety condition using the actual caller result `SiteResult`:

`F(SiteResult) <: join F(Ri)`.

When `SiteResult = join Ri` in the modeled fragment, this specializes to `F(join Ri) <: join F(Ri)`. If `F` is monotone, the converse inclusion `join F(Ri) <: F(join Ri)` follows from the branch inclusions, so caller-site-only safety is equivalent to preserving that finite join up to subtype equivalence. If `SiteResult` is only a wider declared upper bound, do **not** claim the equivalence: the general inclusion is strictly stronger.

Avoid claiming general lattice-homomorphism results beyond the route-derived finite join family.

Mechanized in `probes/formal/TypedInterceptionCharacterization.v` (section `JoinBoundary`): `site_only_safe_iff_preserves_join` is the exact-join equivalence; `site_only_safe_at_upper_bound_forces_join` is the one-directional upper-bound result (a safe site-only rule at any caller upper bound forces join preservation and `F(SiteResult) ~ join F(Ri)`); `join_failure_defeats_every_site_only_rule` is its contrapositive. TI-N1 is `DualInstance.dual_site_only_unsound` with `F = Dual<+T>` (`T * T`): both route families admitted, the mixed pair derived from `F`. Note: a family that also contains an arm whose result is the join itself (e.g. a broad `build(Node) -> ExprOut | StmtOut` arm) puts `F(join)` inside the armwise envelope, so the witness needs the join to be unreachable as a single arm result.

### TI-N3 — index precision (what "must be indexed by the Arm" means)

The title's "must" is not literal Arm identity. Mechanized (`IndexPrecision`, `ArmIndexCanonical`): for any fully static index `I` over runtime arms with authority `B(I(a))`, branch soundness `B(I(a)) <: F(R_a)` plus full branch authority `F(R_a) <: B(I(a))` force `I(a) = I(b) -> F(R_a) ~ F(R_b)`. Arm identity with `B = F o R` meets both; a constant (site-only) index meets both only when every mapped branch result is equivalent. Designs outside the hypotheses are named, not refuted: join-preserving `F` only, dynamic result checks, a common lower bound (drops full authority), or an existential witness carrying the selected result (an index by another name).

## 4. Dual-index lemmas

### TI-P1 — construction/alignment

The finite bridge now derives this family from `FiniteDispatchCore.semantic_call_okb_sound` plus `select_arms_selected_least`; it does not postulate an Arm selector separately.

For every machine-created invocation:

- Site and Arm are well-formed call keys;
- selectors equal the exact incoming selector;
- generics equal the call's fixed ground `G`;
- the exact runtime arguments inhabit both the Site domain and selected Arm domain;
- Arm is the selected declared arm;
- `Arm.Result <: Site.Result`.

### TI-P2 — rekey correspondence

For a well-formed result-mapped surface `T = MapResults<S,F>`, every interceptable source arm has one corresponding target arm preserving selector, generic descriptor, and argument pack, with target result `F(Arm.Result)`.

Prove that the selected arm's rekeyed result is accepted by the transformed caller contract.

In the finite bridge, the transformed caller is represented semantically by a downward-closed set of armwise reachable mapped result alternatives. The selected rekeyed Arm result is a member of that set by construction.

For a concrete Telos static caller Result `C`, distinguish two obligations:

- **safe representation:** every semantically accepted armwise mapped result is a subtype of `C`;
- **exact representation:** on the finite known type universe, `R <: C` iff `R` is semantically accepted by the armwise caller contract.

Only safe representation is required for preservation because the handler remains bounded by `Rekey<Arm,T>.Result`. Exact representation is a stronger precision property.

### TI-P2P — caller-result precision

Exact transformed caller Result representation is not part of the preservation theorem. If claimed, prove that the concrete Result type's known finite downward closure equals the armwise semantic caller acceptance relation. A safe but broader caller Result is permitted by TI-P2 as long as handler typing remains Arm-indexed.

### TI-P3 — target reselection

A `Proceed<S,Arm>` call is an ordinary target send. It can select a target arm more specific than the proxy-selected Arm. By route monotonicity, the target selected result remains below `Arm.Result`.

This lemma is the key reason Proceed may be live without lying about its result type.

The finite bridge derives target parameter refinement from leastness against an admitting broad target-route representation of the retained Arm, and derives result refinement from checked route-result monotonicity. Thus P3's target bound is no longer a free abstract assumption in the finite instantiation.

## 5. Preservation and progress

### TI-P4 — handler preservation

The fixed-surface machine makes two handler bounds explicit:

- ordinary: `HandlerBound = Arm.Result`;
- mapped result transform: `HandlerBound = Rekey<Arm,T>.Result`.

Both must be accepted by the actual caller-result contract. The abstract machine now represents that contract as a downward-closed predicate. Ordinary interception instantiates it as `<: Site.Result`; the finite mapped instantiation uses the armwise reachable mapped-result alternatives. Handler return preservation follows by downward closure; the mapped proof never substitutes `F(Site.Result)` for the rekeyed Arm.

Authored formal source: `TypedInterceptionMachine.v` (unchecked).

### TI-P5 — proxy extension preservation

The authored small-step control relation contains generated-stub entry, handler return, Proceed target send/return, and final bypass. The local theorem target is:

`WellTypedControl C /\ Step C C' -> WellTypedControl C'`.

The current source includes a proof term for that local theorem, but it remains `AUTHORED_NOT_RUN` until Rocq/Coq checks it.

### TI-P5b — progress

The fixed-surface calculus also contains a local progress theorem. It makes ordinary final-route dispatch an explicit progress premise rather than manufacturing a target selection inside the interception proof.

Production Telos progress remains broader: dynamic-not-understood behavior outside the typed generated member set, allocation/promotion failure policy, guest exceptions/effects, and live publication are not in this local machine.

## 6. Composition

### TI-P6 — same-surface stack typing

For outer then inner interception of the same surface:

- outer sees `Site0, Arm0`;
- the inner proxy call site is `Arm0`;
- inner sees `Site1 = Arm0, Arm1`;
- target result is below `Arm1.Result <: Arm0.Result <: Site0.Result`.

The finite bridge proves literal machine-key equality for the same-surface handoff. The Python operational model now supports arbitrary-depth ordinary same-surface stacks: nested Proceed suspends each outer handler, the deepest layer runs normally, and each inner `Done` result resumes its parent handler only if it remains within the retained outer Arm. `TypedInterceptionFiniteStack.v` lifts the two-layer result chain to arbitrary-depth unwind and proves the result remains below every enclosing Arm/Site. Transformed stacks still require the corresponding Rekey composition law.

### TI-P7 — fixed-world identity transparency

An identity/no-op handler that calls Proceed once with unchanged arguments is equivalent to the direct target send for modeled operational observations in a fixed world. Proxy identity/reflection differences are excluded by statement, not ignored.

## 7. Extensions

### TI-P8 — live-world Proceed

Given a retained invocation arm contract established in W0, an escaped Proceed invoked in compatible Wn returns within `Arm.Result`. This theorem imports the P1 publication/refinement result; it should not duplicate world machinery.

### TI-P9 — rest exactness

Rest declaration resolution preserves the exact incoming selector in Site/Arm keys. One symbolic stub suffices; key cardinality follows calls, not generated methods.

### TI-P10 — finality

Stub entry performs ordinary target selection to obtain an entry target Arm used for finality classification. Finality is checked on that target Arm, not on the retained source/proxy Arm; the entry target may be strictly more specific. Exact target-final routes bypass handlers and return directly within the caller contract. A transformed surface cannot use a handler that never runs to change the semantics/result of the final path, and later compatible worlds cannot invalidate the finality assumption.

### TI-P11 — no forgery

Only machine/compiler construction rules introduce invocation evidence. User-level type reflection can inspect permitted descriptors but cannot construct an arbitrary Arm witness or unwrap target/interceptor/captures.

Because reified types permit typecase, this is not a full relational-parametricity theorem.

## 8. Mechanization acceptance

- no `Admitted`/sorry for central claims;
- explicit theorem dependencies;
- negative witness compiled/checked by the same formal definitions used by the positive theorem;
- assumption audit for promoted theorem families;
- finite examples showing the calculus accepts nontrivial overloaded programs;
- mutation theorem/probe agreement;
- source-to-production correspondence kept outside the core preservation proof.
