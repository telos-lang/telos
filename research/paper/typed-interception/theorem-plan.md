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

## 4. Dual-index lemmas

### TI-P1 — construction/alignment

For every machine-created invocation:

- Site and Arm are well-formed call keys;
- selectors equal the exact incoming selector;
- generics equal the call's fixed ground `G`;
- the exact runtime arguments inhabit both the Site domain and selected Arm domain;
- Arm is the selected declared arm;
- `Arm.Result <: Site.Result`.

### TI-P2 — rekey correspondence

For a well-formed result-mapped surface `T = MapResults<S,F>`, every interceptable source arm has one corresponding target arm preserving selector, generic descriptor, and argument pack, with target result `F(Arm.Result)`.

Prove that the selected arm's rekeyed result is contained in the transformed static caller result.

### TI-P3 — target reselection

A `Proceed<S,Arm>` call is an ordinary target send. It can select a target arm more specific than the proxy-selected Arm. By route monotonicity, the target selected result remains below `Arm.Result`.

This lemma is the key reason Proceed may be live without lying about its result type.

## 5. Preservation and progress

### TI-P4 — handler preservation

The fixed-surface machine makes two handler bounds explicit:

- ordinary: `HandlerBound = Arm.Result`;
- mapped result transform: `HandlerBound = Rekey<Arm,T>.Result`.

Both must refine the actual caller-result contract. Handler return preservation then follows by transitivity; the mapped proof must never substitute `F(Site.Result)` for the rekeyed Arm.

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

For transformed stacks, prove the corresponding Rekey composition law under the mapped-surface premises.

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
