# Requirements traceability

This table connects authoritative rules and observed repository behavior to the implementation checkpoints. It is the primary defense against “fixing” one layer while silently violating another.

| Requirement | Authority / evidence | Current implementation owner | Gap / risk | Checkpoint |
|---|---|---|---|---|
| Exact variant identity | `objects/enums.md`; live `ResolvedVariantPattern` | `checker/pattern.rs`, `match_semantics.rs` | generally implemented; must remain canonical | C0–C5 invariant |
| Exact-case / GADT refinement | `objects/enums.md`; `BranchProofEnvironment` | `checker/pattern.rs`, `checker/expression.rs` | recursive proof aggregation is variant/or centric | C4 |
| Type pattern `name is T` | `typing/type-tests.md §28.1` | absent from Pattern | normative surface missing | C1 |
| One membership kernel | `TT-ONE-MEMBERSHIP-KERNEL`; `checker/type_test.rs` | type-test analysis + core membership | pattern path absent | C1 |
| Proper target formation | type-test spec; `form_target` | `checker/type_test.rs` | pattern must reuse, not clone | C1 |
| Runtime membership evidence | type-test spec | `TypeTestRuntimeEvidence`, core membership | executable pattern form absent | C1 |
| Pattern coverage from type algebra | `type.reflection-pattern.md` | coverage engine | no TypeTest coverage constructor | C1/C4 |
| Char exact pattern | `objects/characters.md` | AST, checker, static eval, Bytecode::Same | implemented; keep identity semantics | C2 regression |
| Or pattern common bindings | existing pattern implementation | `checker/pattern.rs` | implemented; proof commonization needs generalization | C4 |
| Tuple positional/labeled lanes | tuple/record typing spec | parser, resolver, executable tuple entries | class/size runtime fast path must remain representation-safe | C2 |
| List exact/rest semantics | accepted destructuring decision + live match code | parser/resolver/compiler | static rest child incomplete; sequence-family policy under-specified | C0/C2 |
| Record patterns | live syntax + Record type specs | parser/resolver/compiler/static eval | exact/open/rest semantics need explicit contract | C0/C2 |
| Map patterns | live syntax | parser/resolver/compiler | static evaluator returns NoMatch; totality/rest policy unclear | C0/C2 |
| Product decomposition authority | product decomposition/components specs | no dedicated nominal product pattern IR | legacy StaticValueData::Data handled under variant static path | C3 |
| Slot-only invisibility | product components spec | product metadata | must be enforced in new product matching | C3 |
| Contextual/qualified nominal patterns | DATA-DECOMP-NOMINAL, DATA-DECOMP-EMPTY | parser and checker | syntax ratified; implementation missing | C3 |
| Ordered projected lanes | DATA-DECOMP-LANES | structural projection, checker | exact variant labels and positional admission need agreement | C3/P10 |
| Projected variant candidate sets | SUM-PATTERN-PROJECTED-CANDIDATES | checker/pattern.rs | preserve canonical candidates and compatible common bindings | C3/P10 |
| Exact-case slot authority | DATA-CASE-SLOT-AUTH, DATA-SLOT-CANONICAL | semantic checker and core lowering | direct VariantFieldId read missing | P10 |
| Observable witness privacy | DATA-WITNESS-PROJECTED | coverage and tooling | separate internal proof from safe presentation | C4/P10 |
| Scoped reflection evidence | STRUCT-SYMBOLIC-SCOPE, STRUCT-EVIDENCE-NO-FABRICATION | structural reflection | preserve symbolic and blocked outcomes | P10 |
| Ordered projection prefix | product components spec | product metadata/reflection | must constrain matching and diagnostics | C3 |
| Match exhaustiveness before lowering | current `project_match_resolution` | semantic lowering | implemented and must remain | C1–C5 |
| Staged binding commit | compiler patterns implementation | `compiler/lib/patterns.rs` | new patterns must integrate without partial commits | C1/C3 |
| Scrutinee evaluate once | current match compiler | `compiler/lib/match_expr.rs` | preserve under decision-DAG optimization | C5 |
| For mismatch raises | current compiler | `compiler/lib/loops.rs` | plan previously treated as open; current behavior must be explicit | C0/C2 |
| Static budget/cancellation | static pattern evaluator | `static_eval/pattern.rs` | new product/type/rest paths must charge | C1–C3 |
| Artifact persistence | current proof artifact machinery | proof/export/import/roots/fingerprint | every new pattern enum variant broadens blast radius | C1/C3/C4 |
| Tooling semantic ownership | `tooling/patterns.rs` | missing-case + Generate Match | current witness formatting has generic placeholders; new forms need semantic formatting | C4 |
| No guard syntax | TDR-0106 | no AST guard field | keep gated | Deferred |
| Range/extractor/alias patterns | no accepted authority | absent | do not implement | Deferred |

## Traceability rules

1. Every implementation patch should cite one or more rows from this table in its checkpoint receipt.
2. A checkpoint cannot close a row by changing a normative rule to match current implementation behavior.
3. If implementation evidence contradicts a cited authoritative rule, stop and record the discrepancy in `QUESTIONS.md` or a task ticket rather than silently choosing one.
4. When a gate is ratified, move it from “Deferred” / C0 into a concrete checkpoint and update this table before coding the new surface.
