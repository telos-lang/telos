# Behavior-World Refinement for Safe Live Evolution

## Static Contracts across Changing Dispatch Worlds

**Telos research manuscript · 13 November 2026**

**Research status.** This manuscript develops a proposed semantics, a restricted decidable validation procedure, and paper proofs of the central claims under explicit assumptions. It does not report an implemented world-publication system, a mechanized proof, or experimental measurements. The Telos implementation discussion is grounded in source and documentation reading, not execution. The accompanying [proof plan](proof-and-mechanization-plan.md), [verification and results plan](verification-and-results-plan.md), and [literature evidence](literature-evidence.md) specify the evidence needed to turn this manuscript into a completed systems paper.

## Abstract

Live evolution exposes a conflict between open dispatch and static compilation. A newly installed specialization may become the most specific implementation of a call whose machine code predates that specialization. Preserving the old implementation avoids the conflict by limiting visibility; unrestricted rebinding exposes the caller to behavior outside its compiled contract. We investigate a third choice: make publication conditional on the behavioral obligations of retained code. A **dispatch world** is an immutable snapshot of effective behavior. Each live send captures the current world once, while subsequent sends, including sends within an existing activation, may capture a newer world. A finite certificate records the call domains, result bounds, structural capabilities, and optimization assumptions on which compiled code depends. Publication admits a candidate only if it is internally valid and satisfies every retained certificate.

We formalize this discipline as dependency-relative world satisfaction, present a small world-indexed calculus, and derive contract preservation for executions that intentionally cross world boundaries. The argument permits an old call to select a new specialized route; it requires neither unchanged dispatch targets nor whole-execution version consistency. We give a decidable validator for a finite exact-type fragment, explain the conditions under which incremental checking is sound, and specify an atomic publication protocol that includes code loading and retained historical bodies. Telos supplies the motivating combination of typed route sets, reified argument types, conditional members, structural surfaces, and temporally distinct reflective handles. Its current infrastructure supplies parts of that substrate, but immutable worlds and their publication certificates remain research work. We conclude with a falsifiable evaluation design and the proof and implementation obligations that remain open.

**Keywords:** live programming; dynamic software updating; multiple dispatch; behavioral subtyping; separate compilation; refinement; type safety.

## 1. Introduction

A static call contract is a claim about future execution. If a compiler accepts a call returning `Description`, generated code may store the result in a `Description` field, pass it to another typed operation, or remove a redundant check. Live evolution changes the behavior that must justify that claim. This tension becomes especially sharp when an update can introduce a new specialization rather than merely replace a body behind an unchanged signature.

Consider the following schematic Telos declarations. They illustrate route semantics; they are not presented as executable fixtures for the current compiler.

```telos
base class Animal {}
class Dog is Animal {}

// Initial route family.
describe(_ animal: Animal) -> Description { ... }

// Compiled before the specialization below is loaded.
fn report(_ animal: Animal) -> Description {
    describe(animal)
}
```

The caller has established a contract over all admitted `Animal` values. A candidate update introduces:

```telos
describe(_ dog: Dog) -> DogDescription { ... }
```

Assume \(\mathsf{DogDescription}<:\mathsf{Description}\). For a runtime `Dog`, the new route should be selectable by the existing `report` code. The caller's implementation need not change because its result promise survives. A specialization returning `Socket`, however, cannot be exposed to that caller when `Socket` is outside `Description`. Nor can a new route be exposed if it makes selection ambiguous or defeats an unguarded direct binding that the caller actually uses.

The problem is therefore more precise than checking whether a method signature changed. It is to determine whether the *effective behavior newly visible to an existing call domain* remains within the obligations used to compile that domain. Argument specialization is permitted; preservation of the caller's result bound is required. A dynamically chosen target may change while a static proof remains valid.

Our proposal separates two questions. **Coherence within a send** asks whether lookup, conditional applicability, route selection, and target resolution consult one behavior snapshot. **Safety across sends** asks whether every snapshot a caller may encounter satisfies its compiled assumptions. Immutable worlds answer the first question. Dependency-relative validation answers the second.

The distinction matters because a method activation may span publications. An outer body can send `a()` in \(W_0\), remain active while \(W_1\) is published, and send `b()` in \(W_1\). This history need not correspond to execution of either complete program version. The promised property is preservation of certified contracts during mixed-world execution, not transaction-level version consistency.

The manuscript makes four technical contributions at the level of a research design:

1. A send-local world semantics with explicit temporal boundaries for live sends and frozen handles.
2. A finite dependency language whose denotation quantifies over complete static call domains, including negative assumptions introduced by optimization.
3. A preservation argument and a terminating, exact validator for a deliberately restricted finite fragment.
4. A separate-compilation and publication protocol that accounts for concurrent loading, historical code retention, and world-sensitive caches.

The intended systems contribution is a Telos implementation and empirical study. Neither is claimed as completed here. This distinction is substantive: a cache epoch is not an immutable world, a declared return type is not a checked body, and an executable test matrix is not evidence until its tests have run.

## 2. What safety permits

### 2.1 Contract preservation and observable change

Let \(\Delta\) denote obligations carried by retained executable code. We write

\[
W\models\Delta
\]

when world \(W\) satisfies every obligation. Satisfaction is intentionally weaker than contextual equivalence. Two satisfying worlds may print different strings, perform different mutations, select different methods, allocate different objects, or diverge differently. A type contract alone does not preserve termination, atomicity of an application transaction, or an application's representation invariant.

For example, replacing a `Description` result with a different `Description` is allowed. Changing a bank-transfer implementation so that it returns the expected receipt type but debits twice is not prevented by the core theory. An application needing such a property must supply a stronger specification and a sound checker for that specification. This paper does not identify nominal result covariance with behavioral correctness in the full sense of refinement logic.

The word *behavioral* identifies the subject of the obligations: dispatch behavior and the assumptions compiled from it. The core result is a type-safety result for these obligations. It is not unrestricted semantic refinement of all observations.

### 2.2 Comparison with visibility-based protection

Julia's formal world-age account makes method visibility part of the semantics and uses that boundary to justify optimizations [Belyakova2020]. Behavior-world refinement instead admits the newest validated world at each new send. Both approaches require a precise account of visibility. Their preservation arguments differ: one can protect code by excluding definitions too new for its execution context; the other must establish that every admitted definition preserves the retained obligations.

Type-safe dynamic software updating is established prior art. Formal DSU and versioned object-oriented updating already investigate how code can change without violating typing [Bierman2003; Bierman2008]. Our research question is narrower: how can independently compiled calls discover new, runtime-selected specializations while preserving finite exported assumptions? We do not claim that worlds, safe updates, retained old code, or modular multimethod checking are individually new.

### 2.3 Scope

The theorem-bearing core keeps object representations, exact type identities, and the subtype relation fixed during an update sequence. It supports new behavior over existing exact types. Adding a `Dog` arm is in scope when the `Dog` type already exists, even if that arm does not. Adding instance fields, changing class ancestry, migrating a heap, changing native representations, and arbitrary persistent-state conversion are outside the core.

Introducing new exact types is an extension requiring a further argument. An old universal obligation over `Animal` must apply to future admitted subtypes too. A validator that enumerates only today's concrete classes cannot establish that stronger claim. Section 7 explains how the finite result can be used without disguising this limit.

## 3. Worlds, routes, and observations

### 3.1 Stable types and exact observations

Fix a finite set \(K\) of exact runtime type identities and a finite selector set \(\mathcal S\). A type \(T\) denotes a set \(\llbracket T\rrbracket\subseteq K\). For data admitted to dispatch, define

\[
T<:U\quad\Longleftrightarrow\quad
\llbracket T\rrbracket\subseteq\llbracket U\rrbracket.
\]

Type denotations may encode nominal supertypes or finite structural capabilities, but the denotation used by this core does not change during evolution. World-dependent structural evidence will be represented by obligations rather than silently changing this fixed subtype relation. For an argument pack \(\bar A=(A_1,\ldots,A_n)\), write \(\llbracket\bar A\rrbracket=\prod_i\llbracket A_i\rrbracket\).

A value \(v\) has an exact observation \(\mathsf{tag}(v)\in K\). The runtime must recover this observation faithfully. Erasing `Box<Int>` and `Box<Text>` to the same class identity is insufficient when route admission distinguishes them. Reification soundness is an assumption of the model and an implementation obligation, not a consequence of publication checking.

An ordinary call domain is

\[
Q(T,s,\bar A)=\llbracket T\rrbracket\times\{s\}\times
\llbracket\bar A\rrbracket.
\]

Selectors include fixed call shape. Generic applications in the finite fragment are elaborated to finitely many ground instances before validation. Access context and explicit lookup start, where relevant, are additional fixed components of a call key; the notation suppresses them in examples only.

### 3.2 The world record

A world is an immutable record

\[
W=(\omega,\mathcal E,\mathcal B,\mathcal G,\mathcal F,\mathcal X),
\]

where \(\omega\) is a never-reused identity, \(\mathcal E\) maps an exact receiver and selector to an effective route family, \(\mathcal B\) maps code identities to immutable bodies, \(\mathcal G\) contains canonical applicability evidence, \(\mathcal F\) contains finality and binding facts, and \(\mathcal X\) contains relevant access and reflection metadata. Physical representations may share immutable substructures. Logical immutability forbids mutation of anything whose value participates in dispatch, even when a pointer to it is reachable through an otherwise immutable wrapper.

The effective family is receiver-first. Inheritance, trait contributions, ownership restrictions, and conditional availability determine \(\mathcal E_W(k,s)\) before arguments select an arm. A global search across all receiver classes would define a different language. World validity includes the legality of this effective-family construction.

An arm is

\[
a=(\alpha,\bar P_a,R_a,b_a,\phi_a),
\]

with stable arm identity \(\alpha\), parameter pack \(\bar P_a\), declared result \(R_a\), body identity \(b_a\), and a decidable receiver applicability condition \(\phi_a\). Conditions in the finite fragment are total, effect-free predicates over exact receiver tags and fixed finite evidence. They execute no user code.

For receiver tag \(k\) and argument tags \(\bar k\), the admitting set is

\[
\mathsf{Adm}_W(k,s,\bar k)=
\{a\in\mathcal E_W(k,s)\mid\phi_a(k)\land
\forall i.\ k_i\in\llbracket P_{a,i}\rrbracket\}.
\]

Write \(a\preceq b\) when \(P_{a,i}<:P_{b,i}\) for every slot. Equal packs do not create a tie-breaking order; duplicate effective packs must be resolved or rejected by world formation. Selection returns the unique least admitting arm:

\[
\mathsf{sel}_W(q)=a
\quad\Longleftrightarrow\quad
a\in\mathsf{Adm}_W(q)\ \land\
\forall b\in\mathsf{Adm}_W(q).\ a\preceq b,
\]

with uniqueness of arm identity. A merely minimal element is insufficient. Two incomparable minimal arms do not determine a unique route.

Neither static result expectations nor source annotations participate in selection. They constrain admission to the statically certified program and publication of later worlds. This preserves the intended agreement between a typed send and a dynamic send on the same exact values in the same world.

### 3.3 Internal validity

\(\mathsf{Valid}(W)\) requires well-formed identities and types, legal effective-family construction, terminating guard evaluation, unique least selection whenever the admitting set is nonempty, and the route monotonicity laws required by the language. In the finite core, the latter include

\[
a\preceq b\Longrightarrow R_a<:R_b
\]

for comparable effective arms. These requirements do not imply that every possible selector or argument tuple is covered. Coverage is relative to certificates.

Bodies must also be checked. For each reachable body \(b_a\), the artifact checker establishes

\[
\mathsf{self}:T_a,\ \bar x:\bar P_a
\vdash_{\Delta_{b_a}}e_{b_a}:R_a.
\]

Its actual effective receiver domain must be admitted by \(T_a\). Metadata that says “returns \(R_a\)” cannot substitute for this derivation. Trusted native bodies are a separately identified premise. A malformed body, an unchecked native return, or a forged artifact invalidates the theorem's hypotheses.

### 3.4 Observable traces

A trace may contain

\[
\mathsf{publish}(\omega),\quad
\mathsf{capture}(j,\omega),\quad
\mathsf{select}(j,\alpha),\quad
\mathsf{return}(j,v),
\]

along with ordinary application observations. Send identifier \(j\) distinguishes a parent send from a nested one. The consistency property is that one send's selection facts come from its captured \(\omega\). It does not require every event between that send's entry and return to have the same world: nested sends have different identifiers and may capture later worlds.

## 4. Behavioral certificates

### 4.1 Call obligations

The central certificate is

\[
\mathsf{Call}(T,s,\bar A,R).
\]

Its denotation is

\[
W\models\mathsf{Call}(T,s,\bar A,R)
\iff
\forall q\in Q(T,s,\bar A).\ 
\exists!a.\ \mathsf{sel}_W(q)=a\land R_a<:R.
\tag{1}
\]

Equation (1) bundles selector availability, coverage, uniqueness, and result covariance. It quantifies over *all* runtime tags admitted by the static receiver and argument domains. Testing the tag written in an annotation or one representative object is insufficient.

Empty domains are vacuously safe because no such call can execute. This fact must not be confused with inhabited generic values whose type arguments include an empty type. An `Option<Never>` value may exist even though a value of `Never` cannot; exact tags for such inhabited constructions remain in the call domain.

A finite certificate can denote a large universal property. Its finiteness concerns syntax, not a bound on the number of future calls. Compilers emit one obligation per distinct justified contract or optimization assumption, with deduplication preserving provenance for diagnostics.

### 4.2 Other obligations and their denotations

The extended certificate language is

\[
\begin{aligned}
d::={}&\mathsf{Call}(T,s,\bar A,R)
\mid\mathsf{Conditional}(\psi,d)
\mid\mathsf{Surface}(T,S)\\
&\mid\mathsf{Final}(T,s)
\mid\mathsf{Bind}(Q,b)
\mid\mathsf{Absent}(Q,p)
\mid\mathsf{Proxy}(p,S).
\end{aligned}
\]

\(\mathsf{Conditional}(\psi,d)\) restricts the quantified domain to exact instantiations satisfying the certified premise \(\psi\). The candidate must retain the conclusion wherever that premise holds; strengthening a new implementation's guard does not strengthen an old caller's premise. \(\mathsf{Surface}(T,S)\) expands into the finite member obligations represented by \(S\), including callable coverage rather than only member names.

\(\mathsf{Final}(T,s)\) states the unshadowability fact actually used by compilation. It does not by itself prove that an inlined body remains equal to the live target. \(\mathsf{Bind}(Q,b)\) requires that every call key in \(Q\) still selects body identity \(b\), with the same relevant calling convention and immutable body content. If inlining also assumes a constant global or native semantic property, that assumption requires its own certificate or must remain outside the optimization.

\(\mathsf{Absent}(Q,p)\) says that no candidate satisfying predicate \(p\) exists in the relevant lookup frontier. An absence claim must record its scope. “No more-specific arm exists for these exact receiver and argument domains” is meaningful; “no arm was found during this traversal” is an implementation accident. Negative lookup dependencies are particularly important for incremental validation because insertion creates no old arm identity to invalidate.

\(\mathsf{Proxy}(p,S)\) records the fixed exposed surface of an existing proxy and the obligations of the live target sends its stubs can initiate. A new target member need not become a new proxy stub. The publication gate preserves old stub contracts; it does not silently widen existing proxy shapes.

These extension forms are semantic requirements and proposed certificate schemas. The complete preservation proof below is for ordinary calls and exact bindings in the restricted core. Conditional and surface obligations reduce to that core only when their domain expansions are finite and checked. Full Telos proxy/interception correctness requires the additional proof obligations listed in the companion plan.

### 4.3 Satisfaction and refinement

For finite \(\Delta\), define

\[
W\models\Delta\iff\forall d\in\Delta.\ W\models d.
\]

A useful dependency-relative relation is

\[
W'\sqsubseteq_\Delta W
\iff
(W\models\Delta\Rightarrow W'\models\Delta).
\tag{2}
\]

This is a preorder for fixed \(\Delta\), but the implication is vacuous when the old world does not satisfy the obligations. Publication never relies on that vacuity: the registry invariant establishes \(W\models\Delta\), and the validator checks \(W'\models\Delta\) directly. Equation (2) does not order all program observations or compare arbitrary worlds by behavioral subtyping.

For fixed \(\Delta\), all satisfying worlds are mutually related. This is useful rather than paradoxical: the relation classifies them by precisely the promises retained code may use. Adding an unrelated selector need not be compared with an old selector table entry. Enlarging \(\Delta\) can shrink the admitted world set. In particular, an optimizer may deliberately trade future evolution freedom for a stronger binding certificate.

### 4.4 Why adjacent-world checks are insufficient

Suppose a caller was compiled with result bound `Description`. An update that changes a declaration to return `Any` cannot be justified merely because a newly compiled caller accepts `Any`. The original caller remains relevant while its code is callable. Repeatedly checking only each new source module against the immediately preceding module loses historical obligations.

The gate therefore consults a live obligation registry. Its roots include exported entry points, active frames, stored closures, callbacks, exact method handles, frozen families, and executable bodies reachable through retained worlds. Unloading a source module is not evidence that these roots have disappeared. A conservative first implementation may retain certificates until restart. More precise reclamation requires a proof that the corresponding code can no longer execute.

## 5. A calculus of send-local worlds

### 5.1 Expressions and machine states

The core is a call-by-value typed expression language extended with sends and internal captured-send forms:

\[
e::=x\mid v\mid\mathsf{let}\ x=e\ \mathsf{in}\ e
\mid\mathsf{send}(e,s,\bar e)
\mid\mathsf{send}^{\omega}(v,s,\bar v)
\mid\mathsf{direct}_b(v,\bar v).
\]

Method recursion is permitted through sends. Ordinary value constructors and typed primitives are conventional and assumed to satisfy substitution and local preservation. The minimal calculus has no mutable layout evolution; a fixed-layout store extension requires the usual store-typing invariant.

A configuration is

\[
\mathcal C=\langle e,\mathcal W,\omega_*,L,\nu\rangle,
\]

where \(\mathcal W\) retains immutable worlds, \(\omega_*\) names the current world, \(L\) is a set of retained code records with checked typing derivations and certificates, and \(\nu\) is a publication/registry generation. Write \(\Delta_L=\bigcup_{c\in L}\Delta_c\). Captured sends and active bodies retain the code and world references they need. World history is a finite prefix at any finite execution point, although the execution may have arbitrarily many publications.

### 5.2 Operand evaluation and capture

The receiver and arguments are evaluated once in the language's prescribed order; argument evaluation is left to right. The dispatch boundary occurs after operand evaluation. Publications during operand evaluation are therefore visible to capture. This boundary is a choice of the core model that the implementation must match consistently; “capture somewhere before selection” is not a sufficient specification.

With evaluation context \(E\), capture is

\[
\frac{\mathcal W(\omega_*)=W}
{\langle E[\mathsf{send}(v,s,\bar v)],\mathcal W,\omega_*,L,\nu\rangle
\longrightarrow
\langle E[\mathsf{send}^{\omega_*}(v,s,\bar v)],\mathcal W,\omega_*,L,\nu\rangle}.
\tag{CAPTURE}
\]

The capture transition emits \(\mathsf{capture}(j,\omega_*)\). The captured world reference is retained before a concurrent reclaimer could free it. This is an atomic snapshot-acquisition requirement, not merely an integer read.

Resolution and invocation use that captured world:

\[
\frac{\mathsf{sel}_{\mathcal W(\omega)}(\mathsf{tag}(v),s,\mathsf{tag}(\bar v))=a}
{\mathsf{send}^{\omega}(v,s,\bar v)
\longrightarrow e_{b_a}[v/\mathsf{self},\bar v/\bar x]}.
\tag{INVOKE}
\]

The body is selected from \(\mathcal B_{\mathcal W(\omega)}\). The substitution does not annotate nested sends with \(\omega\). When one of those sends later reaches its own capture boundary, CAPTURE consults the then-current world. Retaining a body and its implementation dependencies is distinct from freezing all behavior invoked by that body.

### 5.3 Static send typing

An effect-like dependency judgment \(\Gamma\vdash_\Delta e:T\) records the assumptions required to type an expression. For sends:

\[
\frac{\Gamma\vdash_{\Delta_0}e_0:T\qquad
\Gamma\vdash_{\Delta_i}e_i:A_i\ (1\le i\le n)}
{\Gamma\vdash_{\bigcup_{i=0}^n\Delta_i\cup
\{\mathsf{Call}(T,s,\bar A,R)\}}
\mathsf{send}(e_0,s,\bar e):R}.
\tag{T-SEND}
\]

This is a conditional typing rule. It may generate an unsatisfiable obligation; such code is not loadable until a world satisfies the certificate. A source compiler can reject an obligation against its compilation world early. The separate-compilation theorem depends on subsequent validation, not on treating generated obligations as established facts.

Dependency weakening is admissible. Code identity and its derivation fix the generated obligations; later optimization cannot erase a dependency without proving it unnecessary. Direct invocation requires both the body's checked callable type and \(\mathsf{Bind}(Q,b)\) when it implements a source live send.

### 5.4 Publication

A proposed update contains candidate \(W'\) and new checked code \(N\). Let \(L'=\mathsf{retain}(L,N,W')\), where retention conservatively contains all previously executable code plus newly reachable candidate code. Publication requires

\[
\mathsf{Valid}(W')\qquad
\mathsf{CodeOK}(L')\qquad
W'\models\Delta_{L'}.
\tag{3}
\]

Only then may the system transition atomically to

\[
\langle e,\mathcal W[\omega'\mapsto W'],\omega',L',\nu+1\rangle.
\tag{PUBLISH}
\]

The running expression is unchanged. In particular, an internal \(\mathsf{send}^{\omega}\) retains \(\omega\). Rejection leaves published behavior and the registry unchanged. This rule does not promise rollback of arbitrary user initialization effects. Candidate construction must be effect-free with respect to visible program state, or such effects must be separately staged under a proved protocol.

Checking the union with \(N\) is essential. A new body may call a selector absent from the candidate, even if it advertises a compatible return type. Loading its own dependencies only after publishing would open a safety gap.

## 6. Metatheory

The results in this section are paper arguments for the core calculus. They rely on a sound ordinary type system, faithful exact tags, checked bodies, immutable world contents, and the atomic rules above. They are not claims of a completed Lean development or of correctness of the current Telos VM.

### 6.1 Selection adequacy

**Lemma 1 (Certified selection).** If \(W\models\mathsf{Call}(T,s,\bar A,R)\), \(v:T\), and \(\bar v:\bar A\), then \(\mathsf{sel}_W(\mathsf{tag}(v),s,\mathsf{tag}(\bar v))\) exists uniquely, selects an arm admitting the arguments, and has declared result below \(R\).

**Proof.** Value typing and faithful tags place the observed key in \(Q(T,s,\bar A)\). Instantiate the universal quantifier in (1). The selected arm's admission gives each argument's membership in its parameter denotation. The same instance supplies uniqueness and \(R_a<:R\). No runtime result has yet been inferred from metadata; that step requires body typing. \(\square\)

**Lemma 2 (Body substitution).** If an arm body is checked at \(R_a\), and its actual receiver and arguments satisfy its parameter environment, substitution yields an expression of type \(R_a\) under its retained dependencies.

**Proof.** Induction on the body's typing derivation. Variable cases use the supplied value typing; constructors and primitives use their ordinary rules. A send case preserves its generated call obligation under substitution because exact call-domain bounds are determined by the substituted typing derivation. Bound variables are renamed to avoid capture. The remaining cases follow the ordinary substitution lemma. \(\square\)

### 6.2 The mixed-world invariant

A well-formed configuration has the following properties:

1. Every retained body has a checked derivation, and its dependencies occur in \(\Delta_L\).
2. The current world satisfies \(\Delta_L\).
3. Every captured send retains its immutable world and a derivation of the particular call obligation that world satisfied at capture.
4. Active bodies and direct targets remain retained until they cannot resume or be called.
5. Every ordinary subexpression has its assigned type under the dependencies of its owning retained code.

Property 3 deliberately does not require an old world to satisfy dependencies added by a module loaded later. A captured old send needs its original call contract. Once its selected body executes, that body's nested live sends use the current world, which satisfies the still-retained body dependencies by properties 1 and 2. Requiring every historical world to satisfy every future module's dependencies would unnecessarily prohibit ordinary separate loading.

**Lemma 3 (Publication preserves configuration well-formedness).** A PUBLISH step satisfying (3) preserves these five properties.

**Proof.** Code checking and conservative retention establish properties 1 and 4. Equation (3) establishes property 2 for the new current world. Existing captured sends retain the same references and the same evidence, so property 3 is unaffected. Publication does not rewrite expressions or values, so property 5 remains valid. Newly retained code has checked derivations before it can execute. \(\square\)

### 6.3 Contract preservation

**Theorem 1 (Preservation under live publication).** Let \(\mathcal C\) be a well-formed configuration with running expression of type \(T\). If \(\mathcal C\longrightarrow\mathcal C'\), then \(\mathcal C'\) is well formed and its running expression retains type \(T\), modulo the ordinary typing of evaluation contexts.

**Proof.** By cases on the transition. Ordinary reductions use local preservation. CAPTURE uses current-world satisfaction to attach the existing call certificate to the selected immutable world; it changes no operand values. INVOKE uses Lemma 1 for admission and the result bound, then Lemma 2 for the body, and subsumption from \(R_a\) to the caller's \(R\). The body's dependency record is already retained, so future sends from that body are justified by the current-world invariant even after publication. A direct invocation uses its checked target type and binding obligation. PUBLISH is Lemma 3. Contextual reduction preserves the surrounding typing derivation. These cases exhaust the core transitions. \(\square\)

**Theorem 2 (Dispatch progress).** In a closed, well-formed core configuration, an enabled certified send is not stuck because of a missing selector, uncovered argument tuple, ambiguous least arm, or absent selected body.

**Proof.** Before capture, the current-world certificate supplies the witness needed by Lemma 1. After capture, the retained certificate applies to the unchanged world. World and code validity supply its body. Ordinary progress handles operand evaluation and body execution. This theorem permits divergence and does not claim that a scheduler must choose the enabled program step instead of another publication. \(\square\)

**Corollary 2.1 (Result safety).** In every finite trace from a well-formed initial configuration, any normally returned result of a certified call belongs to its certified result type. Arbitrarily many intervening compatible publications do not change this statement.

**Proof.** Induct on trace length using Theorem 1; apply canonical forms at return. The result does not require a finite global bound on publications, only a finite prefix ending in that return. \(\square\)

### 6.4 One-send coherence

**Theorem 3 (One-send coherence).** Every lookup, applicability, selection, and target-resolution fact used for a captured send is a fact of one world, regardless of intervening publications.

**Proof.** The only rule that installs a world on an uncaptured send is CAPTURE. All subsequent dispatch rules read that stored identity. PUBLISH changes only the current pointer, registry, and retained-world set. Immutability ensures that reading the stored identity later denotes the same facts. Nested sends receive distinct capture events and are outside the parent's dispatch-resolution operation. \(\square\)

This is a property of the rule interfaces as well as of the mathematics. An implementation helper that silently reads a global current-world pointer violates the theorem's premise even if most of its callers pass an explicit world.

### 6.5 Safe specialization

**Theorem 4 (Specialization on a changed selection region).** Suppose \(W\models\Delta\), and \(W'\) is valid with checked bodies. For each call obligation \(d=\mathsf{Call}(T,s,\bar A,R)\in\Delta\), let

\[
S_d=\{q\in Q(T,s,\bar A)\mid
\mathsf{sel}_{W'}(q)\ne\mathsf{sel}_W(q)\}.
\]

If selection is preserved outside \(S_d\), and every \(q\in S_d\) has a unique selected arm in \(W'\) whose result is below \(R\), then \(W'\models d\). If all non-call obligations also hold, \(W'\models\Delta\).

**Proof.** Partition the quantified call domain into \(S_d\) and its complement. The premise supplies the required witness in the former; old satisfaction and preserved selection supply it in the latter. Apply conjunction over the certificate. \(\square\)

The usual “specialized input, covariant output” example is a corollary when the new arm is least exactly on its admitted subdomain and leaves other selection unchanged. Merely checking \(\bar A'<:\bar A\) and \(R'<:R\) is insufficient if another arm introduces an unresolved overlap. World validity remains a separate premise.

### 6.6 Binding and separate compilation

**Theorem 5 (Exact direct binding).** A live send over domain \(Q\) can be implemented by an unguarded direct call to immutable body \(b\) across a publication sequence if every admitted world satisfies \(\mathsf{Bind}(Q,b)\), and the compiler's local direct-call transformation is otherwise semantics preserving.

**Proof.** At every source capture point, the binding certificate equates the selected live target with \(b\). Immutable body identity and the local compiler-correctness premise equate invocation behavior. Nested sends remain live in both executions. This is stronger than result-type preservation and is needed to preserve the language's target-selection semantics. \(\square\)

**Theorem 6 (Certificate-based loading).** Let an artifact \(M\) contain checked executable code and its complete dependency certificate \(\Delta_M\). If the registry transaction validates the current or candidate world against \(\Delta_L\cup\Delta_M\) before making \(M\) executable, adding \(M\) preserves the configuration invariant without re-typechecking the source of retained modules.

**Proof.** The new derivations extend code well-formedness; union satisfaction supplies the enlarged current-world invariant. Existing captured sends are unchanged. Apply Theorems 1 and 2 to subsequent execution. The premise requires artifact checking or an explicit trusted compiler; a certificate alone is not a proof that its bytecode obeys it. \(\square\)

Theorem 6 is a loading theorem, not a complete compilation-and-linking commutation theorem. Establishing correctness of Telos lowering, portable identities, and optimized artifact execution remains necessary for that stronger result.

## 7. Deciding and maintaining satisfaction

### 7.1 An exact finite validator

The semantic definition is independent of a validation algorithm. For the finite fragment, a direct procedure establishes decidability:

```text
validate(candidate, retained_code):
    reject malformed types, identities, bodies, or effective-family metadata
    for each receiver tag, selector, and relevant argument-tag tuple:
        evaluate canonical applicability predicates
        form the admitting set
        reject a nonempty admitting set without a unique least arm
    check required route monotonicity and declaration ownership
    for each retained call obligation (T, s, A, R):
        for each key q in its complete finite domain:
            reject unless selection is defined uniquely
            reject unless selected_result(q) is a subtype of R
    check exact binding and finite expanded auxiliary obligations
    accept
```

**Theorem 7 (Finite validation).** With finite \(K\), finite route tables, finite arities, terminating guard evaluation, and decidable type membership, the procedure terminates. It accepts exactly when the candidate satisfies the finite-core validity and certificate predicates it implements.

**Proof.** Every loop ranges over a finite explicitly defined set. Computing a least arm requires finitely many admission and pairwise specificity checks. Subtyping is inclusion between finite denotations. Acceptance checks each conjunct of validity and each quantified instance of (1); therefore it implies them. Conversely, if those predicates hold, no rejection condition is encountered. Body checking is a separate terminating premise for the chosen core language. \(\square\)

For \(k=|K|\), maximum arity \(n\), \(m\) arms per family, and \(d\) call obligations, a deliberately naive certificate pass costs at most \(O(d\,k^{n+1}m^2)\) relation operations, assuming precomputed finite subtype and guard tables. Global coherence checking additionally ranges over relevant selectors. This bound demonstrates termination, not practicality. Arbitrary predicate solving or general Telos generic inference is not hidden inside a constant-time oracle.

### 7.2 Symbolic partitions

A practical validator should partition a call domain by the predicates actually used for admission and applicability. Within a cell, all candidate-admission truth values are fixed; the least arm and its declared result are consequently fixed too. The validator can check one *symbolic cell* rather than one observed value, provided it proves that the cells cover the original domain and that its admission abstraction is exact or sound in the required direction.

For two arguments, rectangular route domains may overlap in a region requiring a meet arm. A partition procedure must preserve that overlap, not discard it because neither rectangle contains the other. For generic and structural types, deciding whether a cell is empty may itself be difficult. An unknown result is a refusal to publish, not a proof that the cell is empty.

The finite theorem does not establish decidability of this richer symbolic procedure. It gives a reference semantics against which a proposed symbolic algorithm can be proved sound, and a small complete oracle for bounded differential testing.

### 7.3 Incremental validation

Let \(\chi\) describe changed world facts, and \(\mathsf{Affected}(\chi,\Delta)\) select potentially affected obligations. Reusing a prior verdict requires the implication

\[
d\notin\mathsf{Affected}(\chi,\Delta)
\Longrightarrow
(W\models d\iff W'\models d).
\tag{4}
\]

Equation (4) is the soundness obligation of the dependency index. It must account for inheritance, route insertions, conditional evidence, access changes, and negative lookup frontiers. Indexing only the body selected yesterday is unsound: a new more-specific arm changes selection without changing that body.

Conservative over-approximation of affected obligations is safe and may cost time. Under-approximation is unsafe. The first implementation should use full checking as the oracle, then add incremental reuse only after cold and incremental verdicts agree over generated update histories. A digest is an implementation accelerator; it does not prove that all semantically relevant inputs were included in the digest.

### 7.4 Growing the type universe

There are two defensible extensions beyond fixed \(K\). One is to revalidate all old quantified obligations over an enlarged finite universe before making any new type inhabitable or dispatchable. Old type denotations must be extended according to a stable, explicit subtype semantics, and exhaustiveness or representation assumptions require additional certificates. Another is to check symbolic universally quantified obligations over all admissible future subtypes, using ownership and sealing restrictions to make that reasoning tractable.

Neither extension follows from a finite census of existing instances. The core contribution remains meaningful without them: method replacement and new specializations over existing types already change the targets of old calls. New-type admission belongs to a separately stated theorem and implementation milestone.

## 8. Publication as a checked linking transaction

### 8.1 Atomicity of code and obligations

A runtime can represent the published root as

\[
P=(\omega_*,L,\nu).
\]

Validation may be expensive, so it need not run while holding a global execution lock. The following protocol separates private construction from the short commit boundary:

1. Snapshot \(P_0=(\omega_0,L_0,\nu_0)\) and retain the required inputs.
2. Construct \(W'\) privately; check its bodies, metadata, and obligations of \(L'=\mathsf{retain}(L_0,N,W')\).
3. Commit only if the current root is still \(P_0\); atomically install \((\omega',L',\nu_0+1)\).
4. If the comparison fails, recompute against the new root or reject this attempt. Never publish a verdict validated against a stale registry.

Module loading without a world change follows the same registry transaction. This closes a simple race: validator reads \(\Delta\); another thread loads code depending on \(d\); validator publishes a world satisfying \(\Delta\) but violating \(d\). A generation increment for both registry and world changes makes the interference visible. A lock-based implementation is also valid; lock freedom is not part of the semantic claim.

Rejected updates produce no partially installed method tables. Candidate construction must not mutate published classes in place. Likewise, a successful atomic pointer swap cannot repair a candidate that already exposed new descriptors or ran visible initializers. Initialization effects require a separate staging policy, and a loader lacking one must reject updates that depend on such effects.

### 8.2 Portable certificates and trust

A module artifact should carry code identity, a semantic-format version, canonical type and selector references, body signatures, dependency records, and enough provenance to report which compiled use rejected an update. Generic binders require owner-qualified identities and explicit substitution; a process-local arena index is not a portable type identity. Source spelling alone cannot distinguish shadowed binders or unrelated same-named classes.

The loader validates references, well-formedness, and correspondence between executable code and its declarations. Two trust models are possible: trust a designated compiler and check artifact integrity, or verify typed bytecode and independently reconstruct/check the certificate. The latter reduces reliance on compiler provenance but requires a stronger verifier. A content hash establishes integrity only after the expected content is authenticated; it does not establish semantic correctness.

Publication certificates and invocation contracts serve different roles. A caller-typed message can describe one send's expected arguments and result. A publication certificate aggregates universal assumptions before new behavior is visible. Reusing canonical type representations is desirable; treating an optional runtime message field as a complete dependency certificate is not justified.

### 8.3 Retention and reclamation

The simplest correct policy retains old bodies and their obligations while any old frame or handle can reach them. It may conservatively keep them until process termination. That policy can reject an update whose only conflicting obligation belongs to otherwise dead code, but it remains sound.

More precise collection must coordinate code reachability, world references, closures, native callbacks, and reflective handles. Reclaiming a world table is not automatically permission to discard its body dependencies: an exact method handle may retain a body whose internal sends remain live. Conversely, after proving all relevant code unreachable, the runtime may remove its obligations and admit updates previously blocked by them. Such removal is another registry generation change.

No claim of bounded memory follows from immutable worlds. Long-lived frozen handles may intentionally retain old code indefinitely. The evaluation must report retention under those workloads, including worst-case histories, rather than only the cost of worlds immediately reclaimed after publication.

## 9. Optimization, reflection, and interception

### 9.1 World-safe caches

A selected-arm cache may be keyed by

\[
(\omega,\mathsf{receiverType},s,\bar G,
\mathsf{discriminatingArgumentTypes},\mathsf{lookupContext}).
\]

Only semantically relevant components need appear physically, but each omission needs a proof. Receiver class alone is inadequate when exact generic specializations have different conditional applicability. Omitting argument types is inadequate when those types choose an arm. Omitting the world is inadequate when a new arm changes the winner.

**Proposition 8 (World-keyed cache soundness).** If a cache entry was computed by canonical selection for a complete dispatch key in immutable world \(W\), and a later hit establishes equality of every relevant key component including \(W\), then reusing the selected arm is sound.

**Argument.** The immutable function inputs are equal; canonical selection is deterministic on them. The cached output is therefore the same output. Lifetime safety additionally requires the selected code and world to remain retained.

Cross-world reuse requires a stronger proof that the selected target is unchanged on the cached domain. The fact that both worlds satisfy a `Description` result contract does not justify reusing yesterday's `Animal` arm after a `Dog` arm is introduced. Type preservation and dispatch equivalence must not be conflated.

For guarded optimization, capture a world and check the guard against that same world. If it fails, use canonical dispatch in the captured world. Reloading the global pointer in the slow path would make the optimization choose the send's visibility boundary accidentally. For unguarded optimization, record the exact assumption as a persistent obligation and reject incompatible publication.

### 9.2 Temporal behavior of handles

| Operation | Binding retained | Boundary for new behavior |
|---|---|---|
| Ordinary send | None before capture | Captures current world after operand evaluation |
| Exact acquired method | Acquired immutable implementation | Nested ordinary sends capture independently |
| Frozen family snapshot | Acquired arms and implementations | Snapshot selection stays frozen; bodies' sends remain live |
| Ordinary virtual family activation | Receiver and selector contract | Activation creates a new live send |
| Proxy stub | Created external shape and contract | Each target send captures its invocation-time world |
| `Proceed` or forwarding | Continuation contract and invocation data | Each activation starts a live target send |

This table follows the proposed Telos world laws. It distinguishes a frozen implementation reference from a live virtual operation. A runtime cannot infer the distinction from “callable object” alone. Reflection must expose identities consistently with the chosen operation, and its caches must obey the same world discipline as execution.

### 9.3 Proxy and continuation obligations

A proxy can intercept an overloaded entry while preserving a fixed external surface. Its static contract concerns the arguments it accepts and results it exposes, whereas its live target send may choose different arms in later worlds. The implementation must carry the caller contract through interception, forwarding, and result checking; recording only the arm selected when the proxy was created is insufficient.

An escaped `Proceed` value creates a retention problem as well as a timing problem. Its future activation must retain the data and certificate needed to initiate its send, but it must not accidentally freeze a world when the specified operation is live. Result transformations and argument rekeying need their own preservation lemmas. These mechanisms motivate the certificate vocabulary; they are outside the completed core proof in Section 6.

## 10. Telos: substrate, authority, and remaining implementation

The inspected worktree was `next` at commit `d965a506ce3adb023fc1388bcf6c3f943fcceb77`, with unrelated existing changes, on 13 November 2026. This identifies a reading context rather than a tested release. No compiler, runtime probe, test, benchmark, or proof assistant was executed for this manuscript.

The governing distinction is between the current specification corpus and buildwork ratification. [The specification index](../../docs/specs/README.md) owns current specification authority. [The route-set document](../../docs/work/history/buildwork/ratified/route-sets.md) explicitly says “ratified within the future proposal” and warns that its world semantics are not a claim of current VM implementation. This manuscript takes those laws as the research design it formalizes; it does not silently promote them into implemented or universally adopted language behavior.

| Capability | Evidence available from reading | Claim permitted here |
|---|---|---|
| VM mutation/cache epoch | `telos-core/src/vm/mod.rs` declares and documents `world_version` | Cache invalidation substrate exists; it is not a retained world snapshot |
| Canonical least-arm kernel | `telos-semantic/src/route_kernel.rs` defines `select_least_arm` | A shared selection kernel exists for its documented scope |
| Static/runtime selection agreement | Current handoff records a separate static `routes::apply_route` path | Complete convergence remains unverified |
| Caller send contracts | Handoff describes `CallerSendContract` and send-site metadata | Partial potential source of publication obligations |
| Artifact preservation | Handoff records dropped send-site contracts and pending route metadata | Portable certificate completeness is not established |
| Runtime exact types and callable reflection | Handoff records transport/reification gaps | Full exact admission and reflection cannot be assumed from declarations |
| Immutable worlds and atomic publication | Proposed world laws specify them | Required research implementation, not demonstrated current behavior |
| Mixed-world contract gate | `WORLD-STATIC-COMPAT` states the intended requirement | The relation and registry here are proposed realizations |
| Universe bootstrap and integrated runtime | Current handoff explicitly withholds integrated runtime verification | No end-to-end runtime result is claimed |
| Mechanization and empirical study | No results acquired in this writing task | Planned, with explicit acceptance procedures |

The [current migration handoff](../../docs/work/history/buildwork/arch/dispatch-reflection/CURRENT-HANDOFF.md) is a status source, not executable proof. Its positive compile reports concern particular earlier boundaries; they cannot certify later edits or the proposed live-evolution design.

Implementation should preserve semantic ownership. The semantic layer should emit canonical route contracts, applicability evidence, and dependency identities. Artifact transport should preserve those products. The runtime should validate and consume them, rather than reconstruct types from selector text or invent a second compatibility interpretation. Existing epoch invalidation can be transitional infrastructure, but a counter cannot retain the old effective routes needed by an in-flight send.

An implementation sequence follows the proof dependencies: establish static/runtime selection agreement; recover exact admission types; make behavior tables world-owned; pass captured worlds through dispatch; stage and atomically publish candidates; register portable call obligations; then admit semantic specialization. Exact binding, conditional evidence, and proxy obligations can follow as separately verified extensions. A conservative early gate that rejects relevant changes is useful for testing world mechanics, but it does not yet demonstrate refinement-guided specialization.

## 11. Evaluation design and result obligations

This section defines the empirical questions; it reports no measurements. Detailed procedures and result schemas are in [verification-and-results-plan.md](verification-and-results-plan.md).

**RQ1: Does the implementation realize the distinctive execution?** Compile and retain an old `Animal → Description` caller; start an activation; publish `Dog → DogDescription`; show that a later send from that same activation selects the new arm without recompilation. Then propose `Dog → Socket` and show rejection before any send can observe it. Record code identities, world identities, selected arm identities, registry generations, and result types. A fresh caller after reload is insufficient evidence.

**RQ2: Does validation reject adversarial candidates?** Exercise loss of coverage, incomparable overlapping routes, a missing meet arm, conditional guard strengthening, absent-next-arm assumptions, finality violations, stale direct targets, missing certificates, forged identities, load/publication races, and prematurely released historical bodies. A rejection caused by an unrelated parser error does not count as a publication-gate success.

**RQ3: What useful evolution does the gate admit?** Replay a curated set of behavior-only changes, then a predeclared repository-history sample. Report eligible histories, excluded layout/state changes, accepted candidates, soundly rejected candidates, and unknown/unsupported candidates separately. Classify a rejection's reason. Do not make the denominator smaller after seeing failures, and do not call synthetic updates representative of production workloads.

**RQ4: What does validation cost?** Measure candidate construction, body/artifact checking, full certificate validation, incremental validation, atomic commit pause, and post-publication cache recovery separately. Vary worlds, retained modules, obligations, arm counts, arity, generic exact types, overlap density, and fraction of changed dependencies. Report distributions and uncertainty, including worst-case publication latency and retained memory.

**RQ5: What is the cost of the visibility policy?** Compare immutable per-send capture without updates, repeated compatible publication, a conservative reject-on-change policy, a full-validation reference, and incremental validation. Where feasible, include a matched frozen-visibility implementation to isolate the cost of fresh capture. A world-age-style baseline has different visibility semantics; report that difference rather than treating its faster execution as an equivalent implementation.

The finite enumerator from Section 7 should be used as a correctness oracle for small generated worlds. Differential checking must compare selection and validation verdicts, not only returned values: two incorrect routes can happen to return equal values. Reproducibility requires fixed seeds, minimized counterexamples, complete environment records, precise revision identities, raw observations, and scripts published with the eventual artifact.

The evaluation can falsify the design. One accepted candidate that violates a retained call contract refutes validator soundness. A send that consults mixed worlds refutes the implementation of capture. A program whose required behavior cannot be certified without effectively freezing every useful route challenges practical permissiveness. Excessive certificate or retention costs challenge deployability even if the theory survives.

## 12. Related work

**World age and Julia optimization.** Belyakova and colleagues formalize world age in Julia and explain its role in optimizing dispatch in the presence of `eval` [Belyakova2020]. Their work supplies the closest vocabulary for separating method-table evolution from executing-code visibility. Our preservation property concerns future worlds satisfying retained call obligations; it does not establish devirtualization opportunities or comparative performance. Nor does the comparison imply that Julia lacks explicit facilities for reaching newer definitions: the reviewed paper discusses `invokelatest` and top-level evaluation explicitly.

**Typed dynamic software updating.** The update calculus of Bierman, Hicks, Sewell, and Stoyle already allows an executing function to continue after an update and resolve a subsequent unversioned module reference to the new version [Bierman2003, §2.2]. Its chosen safety check re-typechecks the running program; it also discusses subtype restrictions as an alternative [§4.1]. Thus, mixed-world execution and type-safe observation of new definitions are themselves prior art. UpgradeJ investigates incremental typechecking for class upgrades and explicit versions [Bierman2008]. The narrower proposed contribution concerns effective open route domains, new runtime-selected specializations, and finite certificates sufficient to preserve retained callers without source re-typechecking. General state transformation and explicit version management remain capabilities of related work that this core does not attempt to subsume.

**Modular multimethods.** Millstein and Chambers study modular static checking of multimethods [Millstein2002]. Their work addresses the difficulty that separately developed extensions can affect applicability, ambiguity, and result typing. Our publication validator inherits that difficulty and places it at a temporal boundary: the candidate must remain compatible with already executing, separately compiled clients. Calling this merely a method-table update would hide the central coherence problem. The paper must ultimately compare admissible extension classes with this literature, not just compare runtime mechanisms.

**Runtime dependency tracking and code evolution.** The HotSpot server compiler describes speculative optimization and runtime support relevant to dependency invalidation [Paleczny2001]. Dynamic Code Evolution for Java studies changes in a managed runtime beyond simple method-body replacement [Wurthinger2010]. These systems make optimization and retention costs unavoidable parts of the comparison. Our unguarded binding certificate takes a conservative route: reject a candidate that violates a retained exact target. Guarding and deoptimization are alternatives with additional correctness obligations, not mechanisms invented by this proposal.

**Boundaries of the literature claim.** The local collection contains downloaded primary texts for the works cited above. Its inventory also lists important unavailable or uninspected works, including Proteus, transactional version consistency, MultiJava, and other DSU systems. Those records motivate further coverage but are not treated as primary-text evidence here. The manuscript makes no priority claim that the conjunction proposed here is absent from all prior literature. Before submission, the related-work audit must resolve that question through the missing primary sources. The [evidence ledger](literature-evidence.md) records the versions actually read and the limits of the comparison.

## 13. Limits and research consequences

The main formal restriction is the fixed finite exact-type universe. It makes contract satisfaction decidable without concealing difficult general subtyping problems. Extending the result to arbitrary generic applications, recursive structural types, user-definable predicates, or newly introduced subclasses requires a sound richer procedure. Returning `unknown` and refusing publication is safe, but a refusal-heavy implementation may not support useful live development.

The main compilation restriction is completeness of emitted dependencies. A source-level call certificate does not protect an optimizer that silently used stronger assumptions. The publication gate must know about devirtualization, inlining, constant-folded reflective queries, negative lookup results, and conditional evidence whenever they affect executable behavior. Optimizer correctness and certificate extraction must be proved together at the relevant transformation boundary.

The main runtime restriction is atomic visibility coupled with retention. A pointer swap is insufficient if helpers recapture global state, native code mutates published tables, or collection frees historical targets. These are cross-layer invariants. The finite calculus isolates them as premises; the implementation must discharge them.

Finally, preserving types leaves room for application failures. Mixed-world execution can expose a new producer to an old consumer even when both agree on a nominal result type. Where their agreement includes stronger protocol, state, or temporal invariants, the certificate language must express those invariants or the application must impose an update boundary. The design makes that choice explicit; it does not eliminate it.

## 14. Conclusion

Static compilation need not force an executing computation to observe one permanent dispatch version. It can instead record the obligations that make each call safe and require every newly visible world to satisfy them. Immutable send-local snapshots prevent one dispatch from mixing incompatible facts; publication checking preserves the contracts needed by later sends. The resulting execution may cross world boundaries and select implementations that did not exist when its caller was compiled.

The restricted calculus establishes why this composition is sufficient under stated premises and identifies what a practical runtime must preserve: complete call domains, checked bodies, retained dependencies, exact runtime admission, and an atomic relationship between code loading and world publication. Telos provides a demanding setting in which to test the idea. The remaining research is to discharge the mechanization and implementation obligations and determine whether the validator admits useful changes at acceptable cost. Those are empirical and formal questions, not results supplied by the present draft.

## References

The bibliography identifies locally available versions; page-level evidence and fuller metadata appear in [literature-evidence.md](literature-evidence.md).

- **[Belyakova2020]** Julia Belyakova et al. *World Age in Julia: Optimizing Method Dispatch in the Presence of Eval*. OOPSLA, 2020. [DOI: 10.1145/3428275](https://doi.org/10.1145/3428275). Local extended version: [arXiv manuscript](../literature/tier-a/p1-typed-world-refinement/BelyakovaEtAl_2020_WorldAgeInJulia_arXivExtended.pdf).
- **[Bierman2003]** Gavin Bierman, Michael Hicks, Peter Sewell, and Gareth Stoyle. *Formalizing Dynamic Software Updating*. 2003. [Local author manuscript](../literature/tier-a/p1-typed-world-refinement/BiermanEtAl_2003_FormalizingDynamicSoftwareUpdating_USE.pdf).
- **[Bierman2008]** Gavin Bierman, Matthew Parkinson, and James Noble. *UpgradeJ: Incremental Typechecking for Class Upgrades*. ECOOP, 2008; extended Cambridge report UCAM-CL-TR-716. [DOI: 10.1007/978-3-540-70592-5_11](https://doi.org/10.1007/978-3-540-70592-5_11). [Local author copy](../literature/tier-a/p1-typed-world-refinement/BiermanEtAl_2008_UpgradeJ_AuthorCopy.pdf).
- **[Millstein2002]** Todd Millstein and Craig Chambers. *Modular Statically Typed Multimethods*. Information and Computation 175, 2002. [DOI: 10.1006/inco.2002.3103](https://doi.org/10.1006/inco.2002.3103). [Local manuscript](../literature/tier-a/p1-typed-world-refinement/MillsteinChambers_2002_ModularStaticallyTypedMultimethods_IandC.pdf).
- **[Paleczny2001]** Michael Paleczny, Christopher Vick, and Cliff Click. *The Java HotSpot Server Compiler*. Java Virtual Machine Research and Technology Symposium, 2001. [Local proceedings copy](../literature/tier-a/p1-typed-world-refinement/PalecznyVickClick_2001_TheJavaHotSpotServerCompiler_JVM.pdf).
- **[Wurthinger2010]** Thomas Würthinger, Christian Wimmer, and Lukas Stadler. *Dynamic Code Evolution for Java*. PPPJ, 2010. [Local author manuscript](../literature/tier-a/p1-typed-world-refinement/WurthingerEtAl_2010_DynamicCodeEvolutionForJava_PPPJ.pdf).

## Appendix A. Counterexamples that delimit the theorem

### A.1 Covariance without coherence

Let an old two-argument family contain \((\mathsf{Animal},\mathsf{Animal})\to\mathsf{Description}\). Add both \((\mathsf{Dog},\mathsf{Animal})\to\mathsf{DogDescription}\) and \((\mathsf{Animal},\mathsf{Dog})\to\mathsf{DogDescription}\). Every new result is covariant. For \((\mathsf{Dog},\mathsf{Dog})\), however, the two specialized arms are incomparable. Without a least meet arm, publication violates validity. Return-type checks alone cannot prove safety.

### A.2 Safe metadata with an unsafe body

A candidate declares `Dog → Description` but its unchecked bytecode returns a `Socket`. Equation (1), read only as a metadata check, would pass. The body-checking premise excludes the candidate. This is why the theorem is not a claim that dispatch-table inspection verifies arbitrary executable code.

### A.3 Dropping an old body's obligations

Acquire an exact handle to body \(b\), which internally sends `normalize()` with result bound `Text`. Replace its public method entry and remove \(\Delta_b\) merely because the entry no longer points to it. Publish an incompatible `normalize()` route. Calling the retained handle now violates its body typing. Rooting obligations in all executable references, rather than current table entries alone, prevents this history.

### A.4 Safe results with a stale direct target

An old call is directly bound to `Animal → Description`. A new `Dog → DogDescription` arm preserves the result bound. If the direct instruction remains unguarded, it still calls the old arm, violating the required runtime specialization semantics. A `Call` obligation permits the update, while `Bind` rejects it. This demonstrates why optimization assumptions must be recorded separately from type safety.

### A.5 Recapture between lookup and selection

Lookup finds a route head in \(W_0\). Publication installs \(W_1\). A helper reads the global current-world pointer and resolves the old head's ordinal using \(W_1\)'s arm array. The selected identity may be meaningless or wrong even when each world is independently valid. Passing a retained world through every behavior-sensitive phase rules out this execution.

### A.6 Finite observations mistaken for universal coverage

Only one `Animal` object, a `Dog`, happens to exist during validation. The candidate removes the general arm and retains `Dog → Description`. Checking allocated objects passes, but a later `Cat` value has no route. Certificates quantify over the full admitted type domain, including values not yet allocated. Heap sampling is not a sound coverage algorithm.

## Appendix B. Evidence required for stronger claims

| Desired claim | Evidence required before making it |
|---|---|
| Mechanized mixed-world preservation | Checked formal development with the assumptions and transition system of Sections 3–6, no unreported axioms |
| Correct Telos implementation | Conformance from canonical semantic products through artifacts, world capture, validation, invocation, and return checks |
| Sound incremental validator | Proof of (4), plus cold/incremental agreement over adversarial histories |
| Practical compatible evolution | Declared update corpus, eligibility rules, acceptance/rejection data, and diagnosis of conservative refusals |
| Low publication overhead | Reproducible timing and memory distributions against semantically explained baselines |
| No recompilation of old callers | Persistent code-identity evidence across the decisive live-specialization trace |
| Safe reflection and interception | Separate handle/proxy/continuation retention and contract proofs, with runtime conformance evidence |
| Publication-ready novelty | Primary-source review of the missing DSU, version-consistency, open-multimethod, and separate-compilation literature |

All rows are pending in this manuscript. The companion documents provide the procedures for acquiring the evidence without representing planned outcomes as results.
