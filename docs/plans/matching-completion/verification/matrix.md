# Matching verification matrix

This matrix is the executable completion ledger. “Required” means a checkpoint cannot close without evidence for that cell. “N/A” must be justified by site/language semantics, not convenience.

## 1. Pattern-form matrix

| Pattern | Parse | Resolve | Coverage | Match runtime | If-let | While-let | For required-match | Static eval | Artifact round-trip | Tooling |
|---|---|---|---|---|---|---|---|---|---|---|
| Wildcard | baseline | baseline | baseline | baseline | baseline | baseline | baseline | baseline | baseline | baseline |
| Binding | baseline | baseline | wildcard space | baseline | baseline | baseline | baseline | baseline | baseline | baseline |
| Char | baseline | baseline | required | required | required | required | required if admitted | required | required | missing-case |
| Variant singleton | baseline | required | required | required | required | required | required if admitted | required | required | required |
| Variant constructor | baseline | required | required | required | required | required | required if admitted | required | required | required |
| Selector-family | baseline | required | required | required | required | required | required if admitted | required | required | completion |
| Or | baseline | required | required | required | required | required | required if admitted | required | required | source round-trip |
| Tuple positional | baseline | required | required | required | required | required | required | required | required | witness |
| Tuple labeled | baseline | required | required | required | required | required | required | required | required | witness |
| List exact | baseline | required | required | required | required | required | required | required | required | witness |
| List rest | baseline | required | required | required | required | required | required | **C2 gap** | required | witness |
| Record fields | baseline | required | conservative | required | required | required | required if declaration/site legal | required | required | completion |
| Record rest | baseline | **C2 gap** | contract-dependent | **C2 gap** | gap through executable IR | gap | gap | **C2 gap** | **C2 gap** | gated by contract |
| Map | baseline | required | conservative | required | required | required | current required policy if admitted | **C2 gap** | required | completion |
| TypeTest | **C1** | **C1** | **C1** | **C1** | **C1** | **C1** | required if site admits | **C1** | **C1** | **C1/C4** |
| Nominal Product | **C3** | **C3** | **C3** | **C3** | **C3** | **C3** | contract/site dependent | **C3** | **C3** | **C3/C4** |

## 2. Semantic identity cases

Every identity-bearing pattern must test:

### Variants

- same selector spelling under two owners;
- contextual versus qualified spelling;
- generic owner application;
- variant-local generic;
- GADT applicable/impossible case;
- selector-family with multiple candidates;
- blocked candidate applicability.

### TypeTest

- target alias normalization;
- union/intersection;
- class ancestry;
- applied generic with evidence;
- applied generic with missing evidence;
- runtime reified target;
- surface/protocol target if supported by expression `is`;
- Dynamic/invalid target;
- user method named `is`/ `matches` cannot alter result.

### Product

- same component name under different owners;
- getter name differing from constructor label;
- generic specialization;
- public/private/internal/package/module projection;
- slot-only;
- ordered prefix visibility;
- unordered keyed visibility;
- representation specialization;
- contextual and qualified ordered/unordered patterns, including applied generic targets;
- all-hidden empty projection versus explicit empty construction;
- ordered label/positional mismatch and duplicate coordinates;
- projected-equivalent overloaded variants, compatible and incompatible binding joins.

## 3. Binding transaction cases

Required for runtime and static where applicable:

1. first child binds, second child fails -> no binding commit;
2. first or-alternative binds then fails -> second alternative sees clean staging;
3. nested variant/list child fails -> outer arm fails cleanly;
4. rest capture created then nested child fails -> rest does not leak;
5. Product projection binds multiple children then final child fails -> no commit;
6. TypeTest false after sibling staging -> no commit.

## 4. Coverage cases

For each precise domain:

- first pattern useful;
- exact duplicate redundant;
- disjoint impossible;
- partial overlap useful with residual;
- complete cover exhausts;
- wildcard after complete cover redundant;
- blocked proof yields blocked analysis, not impossible;
- GADT impossible case removed from required domain;
- or-alternative redundancy inside one arm;
- nested coverage subtraction.

## 5. Flow/refinement cases

- stable scrutinee exact-case narrowing;
- unstable expression does not create durable unrelated binding fact;
- TypeTest positive narrowing;
- mutation invalidates refinement;
- alias/effect boundary invalidation;
- or-pattern common proof only;
- GADT equality visible in branch;
- local rigid/equality cannot escape branch;
- loop backedge recomputes while-let facts.

## 6. Sequence parity cases

Once C0 decides domain:

- every admitted owner succeeds/fails identically in semantic/runtime/static;
- non-admitted owner rejected or non-match consistently;
- fixed length;
- too short;
- too long without rest;
- empty rest;
- nonempty rest;
- nested rest child;
- rest binding type/value;
- cancellation/budget during static tail creation.

## 7. Record cases

After C0 contract:

- missing required key;
- extra key with/without rest;
- optional field absent/present;
- open row;
- closed row;
- symbol/string identity;
- rest value content/type;
- nested child failure;
- declaration destructuring if legal;
- artifact preservation of rest child.

## 8. Map cases

After C0 contract:

- key present/missing;
- exact/subset behavior;
- Symbol/String/Int key forms;
- nested child;
- static/runtime agreement;
- open coverage remains conservative.

## 9. Artifact/incremental cases

For every new semantic form:

- source analyze -> freeze -> export -> import;
- imported form equals canonical semantic meaning;
- executable projection from imported product;
- source-denied compile;
- irrelevant edit preserves fingerprint/product;
- relevant edit invalidates;
- cold final equals incremental final;
- artifact version mismatch fails closed.

## 10. Tooling round-trip

For every generated pattern:

1. generate syntax;
2. parse;
3. semantic resolve under same expected type;
4. compare canonical identity/coverage intent.

No snapshot-only acceptance for generated syntax.

## 11. Security/authority cases for Product

From less privileged viewer:

- hidden component not suggested;
- hidden component not named in missing-case witness;
- hidden count not leaked through exactness error;
- slot-only not suggested;
- rest does not contain hidden state;
- imported artifact does not widen visibility;
- no hidden selector labels or arity through fallback formatting;
- generated projected overload patterns round-trip and do not duplicate coverage;
- exact-case owner slot access succeeds; sibling, sum-root and unrelated access fails;
- symbolic/existential reflection preserves scope or remains stuck without fabricated types.

## 12. Optimization differential

For C5, run each representative case through:

- generic executable matcher;
- virtual/scalar-replaced fast path;
- any decision-DAG path;
- static evaluator where applicable.

Compare selected arm and bindings exactly.
