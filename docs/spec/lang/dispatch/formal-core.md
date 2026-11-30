# Typed dispatch core calculus

Status: **informative formal model of the accepted dispatch fragment**, not normative and not a Rust implementation refinement proof. Reviewed against source at `9c848a004` on 2026-11-30. The normative language rules
are in [dispatch specifications](README.md); the theorem
inventory is [soundness.md](soundness.md). This document
restates the dispatch-relevant fragment as a calculus: domains, judgments,
rules, theorems, and the boundary of what is decidable and what is
machine-checked.

It contains no VM structures, artifact formats, caches, or performance
requirements. Where the calculus is narrower than the specification, the gap is
listed in [section 17](#17-decidability-boundary) or
[section 18](#18-mechanization-status), not papered over.

Mechanized sources live in
[research/paper/probes/formal](../../../../research/paper/probes/formal/README.md).
A theorem is called **checked** only when `formal/gate.sh` compiles it and
`formal/audit.sh` reports it closed under the global context.

## 1. Semantic domains

| Symbol | Meaning |
|---|---|
| `𝒱` | Semantic value universe. One universe for all proper types. |
| `tag(v)` | Exact runtime type of value `v`. |
| `𝒯_W` | Finite set of exact runtime tags creatable in world `W`. |
| `α ∈ Atom` | Atomic type predicate: nominal class, ground applied generic, exact variant, protocol surface. |
| `σ` | Exact selector (name, arity, kind). |
| `G` | Fixed generic instantiation of one route set. |
| `W` | Immutable dispatch world. |
| `V` | Lexical viewer. |
| `κ` | Authority capability. Never part of a type. |

Viewer and world are premises of behavioral judgments. They do not change `𝒱`:
a member hidden from `V` is still a member.

Three judgments about a type are kept distinct:

```text
semantic membership      v ∈ ⟦τ⟧
behavioral conformance   W; V ⊢ tag(v) satisfies P
runtime reifiability     Reifiable(τ, k)   k ∈ {Exact, WitnessBacked, Unavailable}
```

## 2. Type grammar

Source types:

```text
τ ::= Any | Never | α | τ ∪ τ | τ ∩ τ
```

Internal regions, used only by proofs and never written in source:

```text
r ::= τ | r ∪ r | r ∩ r | ¬r
```

`Dynamic` is **not** a production of `τ` or `r`. It is a boundary mode
(section 12).

Denotation over tags, relative to an atom oracle `inst_W : 𝒯_W × Atom → Bool`:

```text
⟦Any⟧    = 𝒯_W                ⟦r₁ ∪ r₂⟧ = ⟦r₁⟧ ∪ ⟦r₂⟧
⟦Never⟧  = ∅                  ⟦r₁ ∩ r₂⟧ = ⟦r₁⟧ ∩ ⟦r₂⟧
⟦α⟧      = { t | inst_W(t, α) }   ⟦¬r⟧   = 𝒯_W \ ⟦r⟧
```

Complement is always relative to `𝒯_W`. A value belongs to a type when its tag
does: `v ∈ ⟦τ⟧  iff  tag(v) ∈ ⟦τ⟧`.

The atom oracle is the theory layer. It encapsulates nominal ancestry, variance
of ground applied generics, exact variants, and protocol conformance. The
calculus requires only that it is total and decidable.

Tuples, records, callables, existentials, recursive types, and type variables
are outside this grammar (section 17).

## 3. Runtime values

A runtime value is a pair `(t, payload)` with `t ∈ 𝒯_W`. Dispatch observes only
`t`. A runtime argument tuple is `t⃗ = (t₁, …, tₙ)`; the receiver is slot 1.

## 4. Viewer and world context

A world `W` fixes `𝒯_W`, `inst_W`, and for each `(σ, G)` one route set. A send
captures one world after receiver and argument evaluation and uses it for
resolution, selection, and invocation; a nested ordinary send captures again.
The production bilateral operator lease is outside this model.

This document treats `V` as fixed. Every judgment below is implicitly indexed
by `W; V`. World change is section 13's compatibility relation.

## 5. Subtyping judgment

Subtyping is denotation inclusion:

```text
r₁ <: r₂   iff   ⟦r₁⟧ ⊆ ⟦r₂⟧
```

Derived relations:

```text
Empty(r)        iff  ⟦r⟧ = ∅
r₁ <: r₂        iff  Empty(r₁ ∩ ¬r₂)
Disjoint(r₁,r₂) iff  Empty(r₁ ∩ r₂)
r₁ ≡ r₂         iff  r₁ <: r₂ and r₂ <: r₁
```

`Empty` is semantic emptiness. `¬Empty(r)` yields a tag in `𝒯_W`, not a
constructible value: constructibility under authority is a separate judgment
and is not used by route admission.

## 6. Runtime membership judgment

```text
test(r, t) = true   iff   t ∈ ⟦r⟧
```

`test` is the structural recursion of section 2 with `inst_W` at atoms. In this
calculus the static relation and the runtime test are the same function, so
correspondence holds by construction. For the implementation it is an
obligation: `Run(TypeTestPlan(τ, W, V), v) = true  iff  v ∈ ⟦τ⟧`.

## 7. Route-arm domain

```text
arm a = ⟨id, P, R⟩      P = (r₁, …, rₙ)  argument pack      R  result region
```

`id` is semantic declaration identity. Bodies are not modeled: selection and
result typing do not depend on them.

```text
a admits t⃗      iff  |P| = |t⃗| and tᵢ ∈ ⟦rᵢ⟧ for every i
a ≤ b           iff  |P_a| = |P_b| and P_a,i <: P_b,i for every i
P_a ⊓ P_b       =    (P_a,1 ∩ P_b,1, …, P_a,n ∩ P_b,n)
Overlap(a, b)   iff  every component of P_a ⊓ P_b is nonempty
```

`≤` is a preorder on arms.

## 8. Route-set admission

A route set `RS` for one `(σ, G)` is **admitted** when, for all `a, b ∈ RS`:

```text
(MEET)      Overlap(a, b)  ⟹  ∃ m ∈ RS.  m ≤ a,  m ≤ b,  P_a ⊓ P_b ≤ P_m
(DISTINCT)  a ≤ b and b ≤ a  ⟹  id_a = id_b
(MONOTONE)  a ≤ b  ⟹  R_a <: R_b
```

MEET is ROUTE-MEET / ROUTE-MEET-EXPLICIT: an unordered overlap needs an arm
whose domain is exactly the overlap. When `a ≤ b`, `a` is its own witness. The
meet domain need not be either operand: `Animal ∩ Pet` can equal `Dog`.
DISTINCT is ROUTE-EQUIVALENT-DOMAIN. MONOTONE is ROUTE-MONOTONE.

Admission is sound for coherence (Theorem 9.1) and deliberately not complete:
an overlap covered piecewise by several narrower arms gives every tuple a
unique least arm, yet is rejected because no single arm equals the overlap.

Admission does not require coverage. A route set may miss; coverage is a
property of a call (section 10).

## 9. Least-arm selection

```text
          a ∈ RS      a admits t⃗      ∀ b ∈ RS. b admits t⃗ ⟹ a ≤ b
(SELECT)  ───────────────────────────────────────────────────────────
                              select(RS, t⃗) ⇓ a
```

**Theorem 9.1 (coherence).** If `RS` is admitted and some arm admits `t⃗`, then
`select(RS, t⃗) ⇓ a` for some `a`, and any two such arms have the same `id`.

Proof sketch. The admitting arms form a finite nonempty set closed under MEET:
if `a` and `b` admit `t⃗` then `t⃗` witnesses `Overlap(a, b)`, the meet arm `m`
admits `t⃗` because `P_a ⊓ P_b ≤ P_m`, and `m` is below both. Folding MEET over
the set gives a lower bound that is itself admitting. Two least arms are
mutually `≤`, so DISTINCT identifies them.

**Theorem 9.2 (selector correctness).** The executable selector, which returns
the first arm satisfying the SELECT premises, returns `a` only if
`select(RS, t⃗) ⇓ a`, and returns some arm whenever the hypotheses of 9.1 hold.

## 10. Static coverage and result

A call contract is `q = ⟨σ, G, A, R, k⟩` with caller pack `A`, caller result
`R`, and mode `k ∈ {proven, checked}`.

```text
Cover(RS, A, R, C)  iff  C ⊆ RS
                         ∀ t⃗ ∈ ⟦A⟧. ∃ c ∈ C. c admits t⃗
                         ∀ c ∈ C. R_c <: R
```

`C` is the covering evidence. The ROUTE-RESULT static result is the union of
the results of `C`; any `R` above that union satisfies the third clause.

**Lemma 10.1 (selected refines admitting).** If `RS` is admitted,
`select(RS, t⃗) ⇓ b`, and `a ∈ RS` admits `t⃗`, then `R_b <: R_a`.

## 11. Proven call evidence

`Site ⊨ Call<S>` is modeled as a retained `Cover(RS, A, R, C)` for the route
set that `S` promises. The evidence names declared arms, never a selected
method. `Arm ⊨ Intercepted<S>` is the event-local fact
`select(RS, t⃗) ⇓ Arm`; it is not derivable from descriptor equality.

A checked site holds `q` with `k = checked` and no `Cover`. A successful
checked event produces one result and no reusable `Cover`.

## 12. Checked boundary

`Dynamic` marks a boundary, not a region. Crossing it recovers the exact tag
and tests it:

```text
            test(R, tag(v)) = true                  test(R, tag(v)) = false
(DELIVER)  ──────────────────────────   (REJECT)   ───────────────────────────────
            boundary(R, v) ⇓ Return(v)              boundary(R, v) ⇓ Raise(TypeError)
```

**Theorem 12.1 (checked-boundary safety).** If `boundary(R, v) ⇓ Return(v′)`
then `v′ = v` and `v′ ∈ ⟦R⟧`.

## 13. Operational semantics

Outcomes:

```text
o ::= Return(v) | Raise(e) | Fatal(f) | Decline
```

`Decline` exists only under a private bilateral-probe context and is never a
value.

Dispatch step for a send with captured world `W` and runtime tuple `t⃗`:

```text
            select(RS_W, t⃗) ⇓ a                      no arm admits t⃗
(SEND)     ─────────────────────────      (MISS)    ──────────────────────────────
            send@W(σ, t⃗) → invoke(a)                 send@W(σ, t⃗) → Raise(TypeError)
```

World compatibility. Let `D` be a set of retained dependencies. For a route
dependency `d = Cover(RS_W₀, A, R, C)`:

```text
W₀ ⪯_d W₁   iff   RS_W₁ is admitted and Cover(RS_W₁, A, R, C') for some C'
W₀ ⪯_D W₁   iff   W₀ ⪯_d W₁ for every d ∈ D
```

The relation does not mention `RS_W₀`: arms may be removed or replaced, and
the covering set `C'` may differ from the one found in `W₀`. Only `(A, R)` is
retained. Over an admitted `RS_W₁` the brute-force call check decides it.

Publication of `W₁` is legal only if `W₀ ⪯_D W₁` for all live `D`, or the
dependents are rebuilt first (WORLD-PROOF-STABLE).

**Lemma 13.1 (additive publication).** If `RS_W₀ ⊆ RS_W₁`, `𝒯` and `inst` are
unchanged, and `RS_W₁` is admitted, then `W₀ ⪯_d W₁` for every route
dependency `d`. Admission of the candidate is the only check an additive
publication needs for existing route proofs.

The full small-step machine (ANF bodies, continuations, leases, publication
steps) is mechanized for the nominal fragment in `MixedWorldMachineOutline.v`
and is not repeated here. A reduced machine over regions (proven and checked
sends, frames, a live dependency set, and publication of any `⪯_D`-compatible
world) is mechanized in `RegionMachine.v` with preservation, progress, and
safety. Invoking a method adds its own dependencies, computed at its arm
domain, to the live set.

## 14. Progress theorem

**Theorem 14.1 (proven-send progress).** If `RS` is admitted and
`Cover(RS, A, R, C)` holds, then for every `t⃗ ∈ ⟦A⟧` the SEND rule applies. The
MISS rule is unreachable from a proven site (SOUND-PROVEN-NO-ROUTE-TYPEERROR).

Body-level errors raised by the selected arm remain legal outcomes.

## 15. Preservation theorem

**Theorem 15.1 (proven-send preservation).** Under the hypotheses of 14.1, if
`select(RS, t⃗) ⇓ a` and `a` returns `v` with `v ∈ ⟦R_a⟧`, then `v ∈ ⟦R⟧`. No
outer result check is needed (SOUND-PROVEN-SEND).

**Theorem 15.2 (world preservation).** If `W₀ ⪯_D W₁` then 14.1 and 15.1 hold
in `W₁` for every route dependency in `D` (SOUND-WORLD-PERSISTENT-PROOF).

**Theorem 15.3 (Proceed reselection).** Let `Proceed` retain declared arm `a`.
In any admitted world whose route set still contains `a`, for every `t⃗` that
`a` admits, `select(RS, t⃗) ⇓ b` for some `b` with `R_b <: R_a`
(SOUND-PROCEED-RESELECT, SOUND-PROCEED-WORLD).

## 16. Coverage-selection-result theorem

**Theorem 16.1.** If `RS` is admitted, `Cover(RS, A, R, C)`, and `t⃗ ∈ ⟦A⟧`, then
there is `a` with `select(RS, t⃗) ⇓ a` and `R_a <: R`.

Proof. Some `c ∈ C` admits `t⃗`. Theorem 9.1 gives the selected `a`. Lemma 10.1
gives `R_a <: R_c`, and `R_c <: R` by `Cover`.

14.1, 15.1, 15.2, and 15.3 are corollaries of 9.1, 10.1, and 16.1.

## 17. Decidability boundary

Decidable in this calculus, by total structural recursion over a finite `𝒯_W`:

| Judgment | Procedure | Cost bound |
|---|---|---|
| `t ∈ ⟦r⟧` | recursion on `r` | `O(|r|)` oracle calls |
| `r₁ <: r₂`, `Empty`, `Disjoint` | test every tag | `O(|𝒯_W| · |r|)` |
| `a ≤ b`, `Overlap` | componentwise | `O(n · |𝒯_W| · |r|)` |
| admission of `RS` | all pairs, search meet | `O(|RS|³ · n · |𝒯_W| · |r|)` |
| `select` | scan | `O(|RS|² · n · |𝒯_W| · |r|)` |
| call check | enumerate `⟦A⟧` | `O(|𝒯_W|ⁿ · select)` |

These are decision procedures: they terminate with the correct verdict. A
resource budget in an implementation is a separate matter. Exceeding a budget
yields no semantic conclusion (ROUTE-BUDGET-NO-GUESS) and must not be reported
as either verdict.

Preconditions the calculus relies on and does not discharge:

1. `𝒯_W` is finite and enumerable per world. Open-world tag creation is a
   world transition, not a relation query.
2. `inst_W` is total and decidable. This holds for nominal ancestry and exact
   variants. For ground applied generics it requires a terminating variance
   check. For protocol surfaces it requires decidable structural conformance,
   which is **not yet argued** for recursive surfaces.
3. Arm packs have fixed arity. Rest slots are not modeled.

Outside the decidable fragment, with no argument yet:

| Construct | Missing |
|---|---|
| Type variables and binders (`ROUTE-RIGID`) | admission for all `G` satisfying bounds; needs symbolic `<:` under assumptions or a syntactic uniformity restriction |
| Structural rows, tuples, records | row-theory emptiness |
| Recursive types | coinductive subtyping with termination argument |
| Callable types | contravariant domains inside regions |
| Conditional guards | guard entailment |
| Viewer-relative surfaces | proof that `V` is irrelevant for nominal facts |

For these the symbolic relation stays three-valued (proven, refuted, stuck),
and only `proven` and `refuted` carry soundness claims.

## 18. Mechanization status

Historical checked receipt from `formal/gate.sh` plus `formal/audit.sh` (Coq 8.20.1, no axioms). The proof sources remain in the repository; the gate was not rerun for this migration:

| Statement | File | Theorem |
|---|---|---|
| `<:` reflects denotation inclusion | `RegionRouteCore.v` | `subb_reflects_inclusion` |
| `<:` decidable | `RegionRouteCore.v` | `sub_decidable` |
| `<:` is emptiness of difference | `RegionRouteCore.v` | `sub_is_empty_difference` |
| 9.1 existence | `RegionRouteCore.v` | `least_exists` |
| 9.1 uniqueness | `RegionRouteCore.v` | `least_unique` |
| 9.2 | `RegionRouteCore.v` | `select_sound`, `select_complete` |
| 10.1 | `RegionRouteCore.v` | `selected_refines_admitting` |
| 12.1 | `RegionRouteCore.v` | `checked_boundary_safe` |
| 13.1, 15.2 (additive case) | `RegionRouteCore.v` | `additive_publication_stable` |
| 14.1, 16.1 | `RegionRouteCore.v` | `proven_send_safe` |
| 15.1 | `RegionRouteCore.v` | `proven_send_result_member` |
| 15.3 | `RegionRouteCore.v` | `proceed_reselection_safe` |
| brute-force call checker sound | `RegionRouteCore.v` | `call_checkb_sound` |
| meet neither operand; unordered overlap rejected; widening meet rejected | `RegionRouteCore.v` | `RegionWitness` examples |
| nominal selector soundness | `FiniteDispatchCore.v` | `select_arms_selected_least` |
| nominal machine preservation, progress, mixed-world safety | `MixedWorldMachineOutline.v` | `preservation`, `program_progress`, `mixed_world_safety` |
| region machine preservation, progress, safety under compatible publication (removal and replacement included) | `RegionMachine.v` | `preservation`, `progress`, `region_machine_safety` |
| 15.2 (general case): compatible world keeps retained sends safe and typing preserved | `RegionMachine.v` | `compatible_send_safe`, `publication_preserves_typing` |
| live dependencies hold in every reachable world | `RegionMachine.v` | `live_deps_hold` |
| `⪯_D` decidable over admitted candidates | `RegionMachine.v` | `deps_compatibleb_reflect`, `dep_holds_reflect` |
| additive publication is a compatible publication | `RegionMachine.v` | `additive_compatible`, `additive_publish_step` |
| halted value inhabits the final result region | `RegionMachine.v` | `halted_value_in_result` |
| failure only at a checked boundary | `RegionMachine.v` | `failure_only_at_checked_boundary` |
| brute-force call check yields a retained call proof | `RegionMachine.v` | `call_checkb_call_proof` |
| typed run through the explicit meet arm; non-additive replacement accepted; proof-breaking removal refused and would miss | `RegionMachine.v` | `MachineWitness` examples |

Independent executable oracle: `research/paper/probes/model/regions.py`,
exercised exhaustively over small universes by `test_regions_model.py`.

Differential evidence, not a refinement proof:
`telos-semantic/tests/semantic/capabilities/route_oracle_differential.rs`
replays 811 oracle-decided nominal and union route sets against
`form_declared_route_set` and `apply_route`.

Not mechanized:

- Any construct listed as outside the fragment in section 17.
- Leases, the code registry, exact-call encoding, and captured historical
  worlds over regions. `RegionMachine.v` has one route set per world and
  variable operands; its live dependency set only grows (no collection of
  dead dependencies). The richer machine remains nominal.
- `Decline` confinement, authority non-expansion over regions, attenuation
  confinement, transformation provenance.
- Any refinement from this calculus to the Rust checker, VM route metadata,
  `TypeTestPlan`, dispatch plans, or artifacts.

Known gaps between the production implementation and this calculus (source rechecked 2026-11-30):

- `telos-semantic/src/routes.rs` rejects generic multi-arm route sets.
- Route slot predicates are nominal ancestry or `Always`. Slot meets are
  computed over union members of runtime classes, where every member pair is
  ordered or provably disjoint; a meet between types that are neither stays
  unknown and the pair is rejected. Single inheritance means the
  `Animal ∩ Pet = Dog` case of section 8 arises only through unions.
- Static coverage is atom enumeration, bounded by ROUTE-SPLIT-LIMIT.
