# Current matching implementation state

This file records observed repository behavior. It is evidence, not language authority.

For source ownership, see `architecture/implementation-map.md`. For normative/plan choices, see `DECISIONS.md`.

## 1. Source pattern AST

Current `Pattern` variants:

| Variant | Source examples | State |
|---|---|---|
| Wildcard | `_` | live |
| Char | `'a'` | live |
| Name | `x` | live; may resolve contextually to singleton case |
| Tuple | `(a, b)`, `(a, name: b)` | live |
| List | `[a, b]`, `[head, *tail]` | live |
| Variant | `Owner::Case(...)`, `Case(...)`, `Case*`, selector gap | live |
| Or | `p | q` | live |
| Record | `{name, **rest}` | live AST |
| Map | `Map {#name: value}` | live |
| TypeTest | `name is T` | **missing despite normative spec** |
| Nominal Product | contextual and qualified forms ratified 2026-12-01 | **missing implementation** |

No match-arm guard field exists.

## 2. Parser behavior

The parser has a single recursive pattern entry path with or-pattern composition.

Important Telos-specific behavior:

- `|` combines pattern alternatives;
- Tuple labels are syntactically distinct from positional entries;
- `_: name` is supported labeled punning;
- List `*rest` must be trailing;
- Record has `**rest`;
- Map has a distinct AST and static key grammar;
- constructor-shaped identifiers become VariantPattern syntax before semantic owner resolution;
- TypeTest expression parsing already exists separately for `subject is T`, so C1 can reuse RHS grammar concepts.

## 3. Semantic PatternResolution

Current forms:

- Wildcard
- Char
- Binding
- Variant
- Or
- Tuple
- List
- Record(fields only)
- Map

### 3.1 Binding model

Pattern bindings carry:

- BindingId;
- name;
- TypeKnowledge;
- optional LocalType;
- source range.

Or-pattern alternatives resolve into detached bindings and commit a compatible common binding set.

### 3.2 Contextual cases

A bare Name pattern first attempts contextual singleton resolution from the subject semantic domain. If no canonical case is justified, it becomes a binding.

This is semantic expected-domain resolution, not capitalization.

### 3.3 Variant products

Resolved Variant retains canonical:

- owner/family where determined;
- owner candidates;
- selector constraint;
- exact Variant candidates;
- exact-case TypeId;
- payload field identities/types;
- GADT/case proof;
- blocked applicability.

This is one of the strongest existing parts of the subsystem.

## 4. Match analysis

`synthesize_match_expr` currently:

1. analyzes the scrutinee;
2. derives canonical/local coverage subject;
3. resolves each arm pattern;
4. classifies usefulness;
5. updates residual coverage;
6. computes common branch proof;
7. applies exact-case flow refinement for stable scrutinee bindings;
8. checks branch under local equalities;
9. joins reachable branch result types/flows;
10. emits non-exhaustive/blocked diagnostics;
11. records MatchResolution.

Only proven exhaustive matches project to executable MatchLoweringSpec.

## 5. Coverage engine

CoveragePattern currently supports:

- Wildcard
- Char
- Variant
- Or
- Tuple
- List
- RecordPredicate
- MapPredicate

The engine has explicit Blocked state and witness generation.

Record/Map are intentionally coarse/opaque predicates in current coverage.

TypeTest and nominal Product coverage constructors are absent.

## 6. Branch proof implementation

`BranchProofEnvironment` carries:

- canonical generic bindings;
- canonical equalities;
- local rigid bindings;
- local equalities.

Current common-proof aggregation is primarily specialized for Variant and Or recursion. It needs generalization once TypeTest/Product/nested richer forms land.

## 7. Declaration patterns

Declaration validation rejects currently recognized refutable forms including:

- Char;
- Or;
- Variant;
- Map.

Tuple/List/Record recursively participate in declaration binding under existing rules.

This path is separate from executable staged pattern matching.

## 8. Executable pattern projection

`ExecutablePattern` mirrors current semantic forms:

- Wildcard
- Char
- Binding
- Variant
- Or
- Tuple
- List
- Record
- Map

Pattern bindings are projected to indexed staging slots.

Missing semantic PatternResolution forms necessarily have no executable counterpart.

## 9. Runtime pattern engine

`compiler/lib/patterns.rs::emit_executable_pattern` is the central runtime matcher.

### 9.1 Staging

Bindings are written to staging slots. Site code commits them only after complete pattern success.

This prevents partial binding leakage.

### 9.2 Current forms

- Char -> direct Same comparison.
- Variant -> IsVariant + GetVariantPayload.
- Or -> ordered alternative retry.
- Tuple -> exact Tuple class test + size/coordinate projections.
- List -> exact List class test + size/prefix/rest.
- Record -> exact Record class test + keyed lookup.
- Map -> exact Map class test + keyed lookup.

### 9.3 Important semantic/runtime mismatch

Semantic `sequence_pattern_types` recognizes List, Array, Vector.

Runtime `ExecutablePattern::List` exact-tests List.

Therefore checker acceptance can currently be broader than runtime success. C2 must close this.

## 10. Match runtime control

`compile_match_expr`:

- evaluates scrutinee once;
- stores it;
- tries arms in order;
- creates a staging frame per arm;
- commits bindings on success;
- evaluates one branch;
- jumps to end;
- uses MatchInvariantFailure after all arms because semantic lowering promised exhaustiveness.

There is also a specialized virtual Variant path with a narrower supported ExecutablePattern subset.

C5 audits whether this secondary matcher can be unified.

## 11. Other executable sites

- if-let: consumes PatternSiteLoweringSpec.
- while-let: consumes PatternSiteLoweringSpec.
- for: consumes executable patterns but currently raises on mismatch.

See `architecture/pattern-sites.md`.

## 12. Static pattern execution

Supported:

- Wildcard;
- Binding;
- Char;
- Tuple;
- Variant;
- Or;
- Record fields;
- List prefix.

Known defects/gaps:

### S1 — Map

`PatternResolution::Map(_)` currently returns `NoMatch` unconditionally.

### S2 — List rest

Only wildcard rest is accepted. A binding/nested rest returns UnsupportedExpression.

### S3 — Product/Variant conflation

The Variant static arm also accepts `StaticValueData::Data` and matches by owner. This must be split under the nominal Product model.

### S4 — Record rest

PatternResolution::Record does not retain rest, so static execution cannot materialize/match it as a resolved child.

Static matching is already budgeted/cancellation-aware.

## 13. Record rest semantic loss

AST Record contains `rest: Option<Box<Pattern>>`.

During semantic resolution, the rest child is recursively resolved so bindings can be created, but the returned child PatternResolution is discarded; `PatternResolution::Record` stores only fields.

Consequences to audit/fix:

- executable Record has no rest projection;
- static Record has no rest projection;
- a rest binding can exist in the binding list without a durable executable node that stages its value;
- artifact/fingerprint representation cannot preserve rest child semantics because it is absent from PatternResolution.

This is a concrete C2 correctness item.

## 14. Map pattern parity

Runtime executable Map performs actual keyed lookup.

Static Map always NoMatch.

Coverage is opaque.

C0 decides subset/exact semantics; C2 aligns static/runtime without overclaiming coverage.

## 15. Type-test authority already exists

Expression `subject is T` has a mature checker-owned implementation:

- target formation;
- static true/false/undecided proof;
- runtime evidence;
- trusted flow predicate;
- diagnostics;
- semantic TypeTestAnalysis.

C1 should factor/reuse this rather than design new membership semantics.

## 16. Persistence

Pattern resolutions already participate in:

- proof freezing;
- artifact export/import;
- roots;
- fingerprints;
- phase evidence;
- static callable/body products.

Therefore adding PatternResolution variants has broad but well-defined compile-time closure work.

## 17. Tooling

Current semantic tooling supports:

- pattern completion;
- missing-case plans;
- Generate Match.

Known quality issue:

- witness formatting uses ad hoc source strings, including list placeholder `[...]`, which should not be treated as canonical live Telos rest syntax.

C4 adds parse/resolve round-trip requirements.

## 18. Overall assessment

The subsystem does not need replacement.

The correct strategy is:

1. preserve existing semantic identity/proof/coverage architecture;
2. add TypeTest as a first-class resolved pattern;
3. repair parity/lost semantics in existing live forms;
4. add nominal Product as a distinct semantic form after syntax ratification;
5. close cross-cutting proof/artifact/tooling;
6. optimize the central executable matcher and specialized virtual paths.
