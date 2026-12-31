# Subtype decisions and type identity in Rust

[Reproduction and inputs](evidence/README.md) · [Audit index](README.md)

## SA-01. A true key disappears from its own singleton domain

For each of the four [field key kinds](../../../spec/lang/typing/type/type.record-row.md#L53)
the engine proves a false inclusion. Take a key `k`, its classifier `C` and
a domain `K`. These are semantic types, with brackets denoting a concrete
field key in the fixed positions.

```text
Literal = { [k]: Unit }
Source  = { **[K]: Unit }
Target  = { [k]?: C, **[C]: Any }
```

When `K = exact(k)`, the value with just the field `k` holding `()` belongs
to Source. Target rejects it because `Unit` fails the declared field
constraint. The target tail only covers other keys. This follows from
[exact membership, T0352–T0354](../../../spec/lang/typing/type/type.exact.md#L43),
[Record compatibility](../../../spec/lang/typing/type/type.record-row.md#record-compatibility-model)
and [structural typing §§10.3–10.4](../../../spec/lang/typing/tuple-and-record-typing.md#L511).
The false proof violates [T1000](../../../spec/lang/typing/type/type.inference-solver.md#L38).
The rejection of Literal against Source separately violates T1001.

The [original Bool probe](evidence/rows.rs) exposes the [underlying mismatch](evidence/rows.txt).
The [extended probe](evidence/boundaries/record_graph.rs) uses `true/false`,
`7/8`, Strings `"x"/"y"` and Symbols `#x/#y`. The first key in each pair is
the one queried. Each group gives the [same three results](evidence/boundaries/record_graph.txt).

| Domain K | Static membership of k | Lookup | Literal <: Source | Source <: Target | Literal <: Target |
|---|---|---|---|---|---|
| C | Member | Optional Unit | Proven | Refuted | Refuted |
| Exact first key | Member | **Absent** | **Refuted** | **Proven** | Refuted |
| Exact second key | NotMember | Absent | Refuted | Proven | Refuted |

Only the three bold cells disagree with the oracle. They should read
`Optional Unit`, `Proven` and `Refuted` in that order. The second singleton
is a genuine absence control. The target accepts the rest of that domain.

### Where the key disappears

[Checked construction](../../../../telos-semantic/src/types/store.rs#L3710)
checks both tail operands. [Static membership](../../../../telos-semantic/src/static_value/membership.rs#L113)
compares exact values. [Field classification](../../../../telos-semantic/src/types/relation.rs#L2412)
discards the key value. Both [membership functions](../../../../telos-semantic/src/types/relation.rs#L2442)
ask whether `C <: K`. A proof covers every value of C. A refutation
only rules out that universal claim. It cannot decide whether `k : K`.

[Lookup](../../../../telos-semantic/src/types/relation.rs#L2631) turns that
refutation into absence. [Optional-field checking](../../../../telos-semantic/src/types/relation.rs#L2523)
uses it to skip the payload check. The remaining checks succeed because
`K <: C` and `Unit <: Any`. [Fixed-field admission](../../../../telos-semantic/src/types/relation.rs#L2471)
uses the same approximation in the opposite direction. Confidence in this
cause is high. The probe changes only the domain for a given key.

A second consumer, [contextual field typing](../../../../telos-semantic/src/checker/expression.rs#L5061),
calls [lookup_record_field](../../../../telos-semantic/src/checker/composition.rs#L251).
Required and optional fields provide a type. Both absence and uncertainty
yield unchecked expression knowledge. This path can lose an expectation.
The probe demonstrates the subtype error independently of contextual typing.

### Substitution and two import paths

All twelve [substitutions](../../../../telos-semantic/src/types/substitution.rs#L661)
into a generic key slot produced the same IDs as direct construction in
that store. The probe checks that no type parameter remains. It introduces
no inference variables. Twenty closed Record roots cross the process
boundary, five per key kind. [Export](../../../../telos-semantic/src/types/artifact.rs#L2199)
keeps both typed-tail operands. Relocation restores the [tail](../../../../telos-semantic/src/types/artifact.rs#L3467)
and [exact type](../../../../telos-semantic/src/types/artifact.rs#L3750).

1. [Standalone decoding](../../../../telos-semantic/src/types/artifact.rs#L4561)
   verifies the relocation and looks up each exported root in a fresh store.
2. The [world probe](evidence/boundaries/record_world.rs) embeds that graph in
   a minimal `SemanticWorldV4`, validates and encodes it, then decodes it in a
   new process. [Production import](../../../../telos-semantic/src/artifact/import.rs#L8411)
   [relocates the graph](../../../../telos-semantic/src/artifact/import.rs#L8996).
   The probe checks that the published snapshot shares the imported store,
   verifies the relocation and queries a fork. The separate adapter in
   `artifact/type_import.rs` is [test-only](../../../../telos-semantic/src/artifact/mod.rs#L72).

Both paths [reproduced the pre-export matrix byte for byte](evidence/README.md#record-boundaries).
The probes recompute judgments on restored types. They do not serialize a proof.
The world fixture has no callable, module graph or executable. Successful
world import establishes that the operand types survive. It cannot establish
that a compiled program can use the false proof.

The [existing absence test](../../../../telos-semantic/tests/semantic/foundations/record_rows_field_keys.rs#L687)
separates Symbol and String domains. A regression must also distinguish
values within each kind. Require agreement among membership, lookup and
both inclusion checks before and after substitution and each import.
Keep a genuinely absent key and separate incomplete queries as controls.

## SA-02. A meet fails to project to either operand

Take `L = Int | String`, `R = Int | Bool` and `M = L & R`. Both `M <: L`
and `M <: R` follow immediately from
[T0506 and T0507](../../../spec/lang/typing/type/type.intersection.md).
The program returns false for both. It also reports `Int <: M` and
`M == R & L` as true. No assumption about disjoint nominal classes or
distribution is needed.

The cause is the order and strength of the decomposition rules in
[check_subtype_impl](../../../../telos-semantic/src/types/relation.rs#L1190).
The code handles a target union before a source intersection. It tries to
put the whole meet inside one alternative of the target. In turn it tries
to put one factor of the meet inside that alternative. Either successful
witness would suffice. Exhausting those searches does not disprove inclusion.

| Judgment | Valid use of member checks | What a complete set of member failures establishes |
|---|---|---|
| `A \| B <: X` | Both operands must fit | A counterexample in one operand refutes the whole |
| `X <: A & B` | Both obligations must hold | A counterexample against one factor refutes the whole |
| `X <: A \| B` | One covering operand suffices | The alternatives might cover different parts of X |
| `A & B <: X` | One included factor suffices | The common part might fit even if neither factor fits alone |

[RelationReducer::finish](../../../../telos-semantic/src/types/relation.rs#L778)
returns a mismatch for an exhausted `Any` without a retained blocker.
[RelationFailure](../../../../telos-semantic/src/types/outcome.rs#L515)
classifies it as definitive. The comment at lines 1217–1221 of the relation
file actually describes the missing distinction. The reducer can implement
a genuine disjunction correctly even when the caller has only a sufficient
proof search.

The same decision reaches the following consumers.

- [Traversal memoization](../../../../telos-semantic/src/types/relation.rs#L1681)
  retains a definitive failure. The [scoped cache](../../../../telos-semantic/src/types/relation.rs#L644)
  admits and replays it. [Checker control](../../../../telos-semantic/src/checker/context.rs#L1859)
  uses this wrapper. The probe observes a cold insert and one hit for the
  empty Boolean meet below. The original decision is already wrong on a miss.
- [Constant evaluation](../../../../telos-semantic/src/static_eval/machine.rs#L10998)
  converts a normalized refutation into false.
  [Runtime dispatch](../../../../telos-core/src/typing/relation.rs#L358)
  calls the bounded kernel and [maps classified failures](../../../../telos-core/src/typing/relation.rs#L213)
  to false as well. Agreement between those consumers is an insufficient
  oracle for [reflection consistency](../../../spec/lang/typing/type/type.reflection-pattern.md).
- The existing [intersection regression](../../../../telos-semantic/src/types/relation.rs#L3151)
  covers nominal projections. Its sibling case asserts only the absence of
  a proof. That assertion accepts both a blocker and a definitive mismatch.

[Constant source](evidence/constant.telos) · [Output](evidence/constant.txt) ·
[Runtime source](evidence/runtime.telos) · [Output](evidence/runtime.txt)

### Closed-domain check

The [finite probe](evidence/relations.rs) assigns a bit for each of `true`,
`false` and `()`. Each of the following twelve expressions has a complete
denotation inside this set. Inclusion of bit sets supplies an independent
oracle for all 144 ordered pairs. The nominal hierarchy is empty. The probe
obtains Bool from the classifier of a Boolean singleton. No inheritance
assumptions enter the answers.

| Label | Type | Inhabitants |
|---|---|---|
| T, F | `exact(true)`, `exact(false)` | One Boolean each |
| B, TF | `Bool`, `T \| F` | Both Booleans |
| U, E | `Unit`, `exact(())` | Unit value |
| N, I, P | `Never`, `T & F`, `(Bool, Never)` | None |
| L, R | `T \| U`, `F \| U` | The indicated Boolean and the Unit value |
| M | `L & R` | Unit value |

The [result](evidence/relations.txt) contains 134 correct decisions, zero
false proofs, ten false refutations and zero other outcomes. All ten failures
are listed below. The sample does not measure prevalence in real programs.

| Source | Incorrectly refuted targets | Reason |
|---|---|---|
| B | TF | Boolean partition, T0465 and T0561 |
| I | U, E, N, P | Distinct exact values are disjoint, T0359, T0560 and T0561 |
| M | U, E, L, R | Membership intersection, T0464 and T0514. L and R are direct factors. |
| U | E | Separate singleton defect SA-03 |

[T1001 and T1004](../../../spec/lang/typing/type/type.inference-solver.md)
rule out a definitive negative from incomplete search. A blocker can preserve
soundness where reasoning is incomplete. [T1021](../../../spec/lang/typing/type/type.inference-solver.md)
also requires positive proofs for the equalities in the closed examples.
Retest both directions, both operand orders, nested contexts and scoped replay.
Include a real non-subtype and a zero-step query. A blanket change from
refutation to success would fail those controls.

## SA-03. Unit identity depends on direction

[T0562](../../../spec/lang/typing/type/type.algebra.md)
identifies `Unit` with `exact(())`. The reverse subtype succeeds through
[exact source classification](../../../../telos-semantic/src/types/relation.rs#L1369)
and [the Unit classifier](../../../../telos-semantic/src/types/store.rs#L2323).
The forward direction reaches the [default mismatch](../../../../telos-semantic/src/types/relation.rs#L1677).
[Bounded equality](../../../../telos-semantic/src/types/type_form_identity.rs#L176)
therefore decides false. This case uses no compound relation. Fixing only
union and intersection search cannot resolve it. Check the singleton against
Unit and against an unrelated exact value in both directions.

## SA-04. Equal type values produce different hashes

[T0668](../../../spec/lang/typing/type/type.tuple.md)
gives `(Bool, Never) == Never`. Both subtyping directions succeed and
`equal_bounded` decides true. The [tuple rule](../../../../telos-semantic/src/types/relation.rs#L1108)
recognizes an empty domain while retaining the Tuple shape.
[Hashing](../../../../telos-semantic/src/types/type_form_identity.rs#L577)
visits that shape, includes each element and remainder and combines them
under the Tuple tag. Never takes the leaf path at line 783.

| Type | Kernel hash | Low 53 bits returned to Telos |
|---|---|---|
| `(Bool, Never)` | 14761215875192009801 | 7423495926264905 |
| `Never` | 18352780062698693692 | 5115180791292988 |

The results violate the [identity module's equal-hash contract](../../../../telos-semantic/src/types/type_form_identity.rs#L1).
[Static evaluation](../../../../telos-semantic/src/static_eval/machine.rs#L8394)
and [runtime hashing](../../../../telos-core/src/typing/relation.rs#L416)
both consume this result. The [existing law test](../../../../telos-semantic/src/types/type_form_identity.rs#L908)
covers absorption and permutation. Include an empty product, its nesting
in another type and a control whose optional or repeatable slot may be empty.

### A missed lookup in IndexedDict

The [key probe](evidence/keys.telos) inserts a value under A, checks both
keys, then inserts under B. The [output](evidence/keys.txt) contains six
lines per case. Every lookup under the original key succeeds.

| A then B | Equal | Same hash | B found | Replaced existing entry | Final size |
|---|---|---|---|---|---|
| Same Tuple value twice | Yes | Yes | Yes | Yes | 1 |
| Permuted union | Yes | Yes | Yes | Yes | 1 |
| Empty Tuple type then Never | Yes | No | No | No | 2 |
| Never then empty Tuple type | Yes | No | No | No | 2 |
| Bool then Int | No | No | No | No | 2 |

The [hashing specification](../../../spec/lang/traits/hashing.md)
distinguishes public equality from key equivalence. For this particular
collection the [surface](../../../../packages/universe/src/collection/indexed_dict.telos#L15)
admits Type. [Insertion](../../../../telos-core/src/primitive/indexed_dict.rs#L41)
and [lookup](../../../../telos-core/src/primitive/indexed_dict.rs#L134)
both call [locate_key](../../../../telos-core/src/primitive/ordered_hash.rs#L117).
It searches only the selected hash bucket and uses `send_eq` for these
non-numeric candidates. The different hashes prevent the comparison.
This demonstrates a collection consequence without assuming how a separate
Hash-bounded Map or Set chooses its key witness.

## SA-05. Required Never fields behave differently across products

[T0720](../../../spec/lang/typing/type/type.record-row.md)
gives `{ x: Bool, y: Never } == Never`. The last line of the
[Record probe](evidence/rows.txt) refutes the subtype toward Never. The
early empty-product check at [relation.rs line 1110](../../../../telos-semantic/src/types/relation.rs#L1110)
covers Tuples. A Record against Never falls through to the mismatch at
line 1677.

The [source program](evidence/products.telos) constructs proper type values
as generic arguments and [prints six decisions](evidence/products.txt).
The VM returns false for the required Record below Never, true for the
reverse and false for equality. The optional Record correctly fails the
first inclusion because a value can omit the field. Both directions succeed
for the Tuple. Keep the optional control and repeat the equality and hash
checks after any change in equality.

## SA-14. A closed identity application fails at a return boundary

The [minimal program](evidence/reduce.telos) uses one local type function
and a single ordinary call.

```telos
type Id<A: Type>: Type { A }
fn unbox(_ x: Id<Int>) -> Int { x }
print(unbox(7))
```

[Static evaluation §19](../../../spec/lang/typing/static-evaluation.md#L550)
defines a type declaration as a type-level function normalized as a type
term. Substituting Int for A gives Int. [T0917](../../../spec/lang/typing/type/type.projection-type-function.md#L174)
requires the application and its result to be identical. The [only diagnostic](evidence/reduce.txt)
is `type.return.mismatch` at line 2, with assumed `Id<Int>` and required
`Int`. The argument 7 receives no mismatch.

| Experiment | Result |
|---|---|
| [Reify the applications](evidence/reified.telos) | [Equality and both subtype directions](evidence/reified.txt) hold for Id and Int. The different type String compares unequal. |
| [Accept 7](evidence/id.telos) | [Four calls print 7](evidence/id.txt), including an identity through `Id<Int>` and a parameter of type `First<Int, Bool>`. |
| [Supply a String instead](evidence/id_wrong.telos) | [All four fail](evidence/id_wrong.txt) at their argument. |
| [Vary the return boundary](evidence/normalize.telos) | [Four return mismatches](evidence/normalize.txt) for First, Id, Meet with identical operands and Meet with Any. Only the two Meet calls also reject 7. The ordinary Int control has no diagnostic. |
| [Project a named Meet](evidence/project.telos) | [Two return and two argument mismatches](evidence/project.txt). The parameter is displayed as a type application. These diagnostics alone cannot isolate the relation error in SA-02. |

The [tail-expression check](../../../../telos-semantic/src/checker/body.rs#L638)
calls [apply_knowledge_against_type](../../../../telos-semantic/src/checker/context.rs#L5037),
which normalizes both sides before recording the relation. The
[normalizer](../../../../telos-semantic/src/checker/context.rs#L4609)
can retain a static application if reduction returns no result.
[Evaluation](../../../../telos-semantic/src/checker/context.rs#L4510)
needs the definition, a body or canonical program, matching arguments
and an evaluator result of the right kind. Several failures return the
same `None`. The [tracking resolver](../../../../telos-semantic/src/checker/context.rs#L1036)
can also register a deferred definition demand.

The diagnostic establishes a disagreement at the return boundary. It
does not identify an internal representation or the first missing input.
Capture the actual type node entering normalization, definition availability,
evaluation outcome and final replay for this exact callable. Compare
against the successful call and reification paths before attributing it
to the evaluator or to demand scheduling. A direct `&` in the parameter
annotation failed parsing in an exploratory fixture and supplies no
semantic evidence. The supported examples use the operator in a type body.

Trace evidence strength at the same boundary. When normalization changes
the type ID, [the checker](../../../../telos-semantic/src/checker/context.rs#L5045)
constructs established flow knowledge. [The inner check](../../../../telos-semantic/src/checker/context.rs#L5067)
has a similar path. Check which incoming knowledge variants can reach
either conversion and whether evidence is preserved. The rejected Id
example alone cannot demonstrate an upgrade of an assumption.
