# S01-R — Const Declaration Semantic Closure

**Status:** READY_FOR_IMPLEMENTATION  
**Program:** Static callable execution completion  
**Baseline repository:** `telos-lang/telos`  
**Baseline revision:** `354308559e4d3d8172521390ffa5b782093fad18`  
**Primary subsystem:** callable declaration semantics  
**Predecessor:** S01 AST/parser slice landed in `352e7e8dd18426d2687ddb834569fd4a366d4cad`  
**Depends on:** accepted C00 contract C-01  
**Blocks:** S04 static eligibility/public-entry policy; A01 portable public `const` body authority

---

## 1. Objective

Complete the semantic half of the source-level `const` callable contract.

The AST/parser slice is already present. S01-R must close the remaining semantic gaps:

1. normalize `const` into canonical callable semantic authority keyed by exact `CallableId`;
2. validate `const` legality for resolved implementation targets, where parser syntax cannot know the target kind;
3. enforce const-preserving class-side override compatibility;
4. make the declaration contract durable through fingerprints and source-free semantic artifacts;
5. keep the declaration contract distinct from computed static eligibility.

The work is complete when later static work can ask:

```text
what is this callable's source/API static-call contract?
```

using semantic authority only, without rescanning AST syntax.

---

# 2. Predecessor status

Commit `352e7e8dd18426d2687ddb834569fd4a366d4cad` landed the source representation.

Current implemented facts include:

- `MethodDef`, `GetterDef`, `SetterDef`, and `IndexMethodDef` carry:
  - `is_const`;
  - `const_range`.
- `FunctionDef` reuses the embedded method contract rather than duplicating it.
- member structural/signature hashing includes `is_const`;
- `const_range` is excluded from semantic structural identity;
- `const` parses in class, trait, and `impl` member positions;
- `const` on fields is rejected rather than silently discarded;
- parser-level/source-shape diagnostics include:
  - `const.no-static-receiver` where class instance ownership is syntactically known;
  - `const.illegal_target` for disallowed source categories such as trait requirements/fields.

This is not yet the complete C00 C-01 gate.

---

# 3. Normative contract

Primary specifications:

- `docs/spec/lang/objects/source-declarations.md`;
- `docs/spec/lang/typing/static-evaluation.md`, especially §15;
- relevant class/member/implementation specifications.

The established source contract is:

| Callable category | `const` rule |
|---|---|
| module function | legal as `const fn` |
| instance method on `data` | legal |
| instance method on enum | legal |
| class-side method | legal |
| class instance method | `const.no-static-receiver` |
| trait requirement | illegal/deferred by current specification |
| native callable | `const native` only under canonical Universe/static registry rules |
| override of const class-side member | override must also be const |

The key C00 distinction is:

```text
declaration contract
    RuntimeOrdinary | DeclaredConst

computed static eligibility
    NotQueried | Eligible(program) | Blocked(site)
```

These are separate properties.

---

# 4. Semantic model to introduce

## 4.1 Add an explicit semantic declaration contract

Do not leave the normalized semantic model as a raw `bool`.

Introduce an enum in the canonical callable semantic layer:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum StaticCallContract {
    RuntimeOrdinary,
    DeclaredConst,
}
```

The exact name may be `CallableStaticContract` or equivalent, but it must represent only the source/API contract.

Recommended canonical storage:

```rust
pub struct CallableSemanticSignature {
    ...
    pub static_call_contract: StaticCallContract,
    ...
}
```

Rationale:

1. `CallableSemanticSignature` is already keyed by exact `CallableId`;
2. it is already the canonical transported semantic record for callable declaration facts;
3. it already carries declaration metadata beyond pure function type, including implementation/effects/lifecycle facts;
4. source-free consumers need to know whether a foreign callable is declared `const`;
5. later S04 can consume one uniform semantic property for module functions and members.

Do not create separate long-term authorities such as:

```text
ModuleFunctionDecl.is_const
member AST is_const
impl member syntax is_const
artifact public_const bit
```

that later code must reconcile.

Those may remain input/cached source products, but the normalized semantic signature is authoritative after formation.

## 4.2 Preserve source provenance separately

`const_range` is diagnostic/source provenance.

It must not be part of:

```text
callable semantic identity
public stable callable identity
semantic signature hash except through the contract bit itself
execution hash
```

Retain the range only where needed to emit:

```text
const.no-static-receiver
const.override-not-const
const.illegal_target
```

## 4.3 Do not encode eligibility here

Do not add:

```rust
is_static_eligible: bool
```

to the semantic signature.

Later S04 owns static eligibility.

The valid combinations remain:

| Contract | Eligibility | Meaning |
|---|---|---|
| ordinary | not queried | normal runtime callable |
| ordinary | eligible | same-package inferred helper |
| ordinary | blocked | runtime callable unavailable statically |
| declared const | eligible | valid const callable |
| declared const | blocked | `const.body-not-static` definition failure |

---

# 5. Formation rules

Every source callable that reaches canonical semantic signature formation must receive one `StaticCallContract`.

## 5.1 Module functions

`telos-semantic/src/module_functions.rs` currently constructs `ModuleFunctionDecl` with:

```rust
is_const: function.method.is_const
```

Update semantic signature formation so that the AST bit becomes:

```text
is_const == true  -> DeclaredConst
is_const == false -> RuntimeOrdinary
```

`ModuleFunctionDecl.is_const` may remain as a source/module staging fact if needed, but downstream static/publication code must use canonical semantic signature authority.

## 5.2 Direct class/data/enum members

`telos-semantic/src/checker/declaration_signature.rs` already receives `CallableSyntaxRef`.

Add a single helper:

```rust
fn static_call_contract_for_syntax(syntax: CallableSyntaxRef<'_>) -> StaticCallContract
```

or equivalent.

Do not duplicate category-specific mapping across getter/setter/index/method paths.

## 5.3 Inherent `impl` members

`telos-semantic/src/impls.rs` must form the same contract from the source member syntax after resolving the `impl` target.

This is also where semantic owner-kind legality must be enforced, because:

```telos
impl X {
    const f() { ... }
}
```

cannot be classified as legal/illegal from syntax alone until `X` resolves.

## 5.4 Generated/synthetic callables

Compiler-generated callables must receive an explicit contract.

Default:

```text
RuntimeOrdinary
```

unless the generating language rule explicitly defines a declared const contract.

Do not infer `DeclaredConst` because the generated body happens to be static-eligible.

---

# 6. Resolved owner-kind legality

S01-R must enforce `const` legality after canonical owner resolution.

## 6.1 Required table

For a declared const member:

| Resolved semantic owner | Dispatch side | Result |
|---|---|---|
| `data` | instance | legal |
| enum/root behavior | instance | legal |
| exact enum-case behavior | instance | legal if ordinary enum member rules admit the callable category |
| class | instance | `const.no-static-receiver` |
| class | class side | legal |
| disallowed target/member category | any | `const.illegal_target` or existing more-specific declaration error |

The parser may have already rejected obvious direct-class instance uses. The semantic rule still matters for:

```text
impl target aliases
resolved generic/nominal target classification
indirect declaration forms
future source forms where syntax does not expose kind
```

S01-R must not rely on parser diagnostics as the sole semantic invariant.

## 6.2 Exact enum-case members

Exact-case behavior is still behavior owned by the enum semantics.

S01-R should allow the same const contract categories that ordinary enum instance behavior allows, subject to existing exact-case member legality.

Do not create a new special static contract for exact cases.

## 6.3 Trait requirements

Current specification treats const trait requirements as illegal/deferred.

If parser rejection already guarantees this for source declarations, semantic formation should still fail closed if an invalid AST fixture/generated source bypasses the parser.

No trait-level const requirement semantics are introduced here.

---

# 7. Class-side override compatibility

## 7.1 Required rule

For an override relation:

```text
base: DeclaredConst
derived override: RuntimeOrdinary
```

emit:

```text
const.override-not-const
```

The contract is one-way.

The following are legal:

```text
base ordinary -> derived ordinary
base ordinary -> derived const
base const    -> derived const
```

The latter means the derived member preserves the public/static contract.

`ordinary -> const` is a strengthening and must not be rejected solely because the base is ordinary.

## 7.2 Exact selector identity

Override comparison must use the canonical callable/member identity used by ordinary override dispatch:

```text
selector category
dispatch side
class hierarchy
ordinary signature compatibility
```

Do not compare method names as strings.

Getter, setter, index getter/setter, and ordinary method categories must not be conflated.

## 7.3 Correct insertion point

The check belongs after:

```text
derived callable has canonical semantic signature
base/overridden callable has been identified by ordinary hierarchy semantics
```

and before publication of the derived callable as a valid complete declaration.

S01-R must reuse the existing class hierarchy/override relation.

Do not perform a new superclass source scan.

## 7.4 Diagnostic range

Prefer the derived callable's `const`/modifier region if available.

For the error where `const` is absent, use the declaration/member header range that best identifies the offending override according to current diagnostic conventions.

The diagnostic should identify the overridden const member in related information where supported.

---

# 8. `const native` declaration semantics

S01-R owns the declaration contract, not the deterministic native execution registry.

Required distinction:

```text
const native source declaration is syntactically/semantically marked DeclaredConst
S05 proves that the canonical native identity has an authorized static implementation
```

S01-R should preserve existing Universe-only native placement rules.

If current normative validation requires `const native` without a registry entry to fail Universe construction, the enforcement may remain in S05/Universe validation. Do not duplicate the registry in S01-R.

The semantic signature must retain:

```text
implementation kind
native identity
StaticCallContract::DeclaredConst
```

as separate fields.

---

# 9. Artifact transport

Foreign-package static entry later requires a source-free consumer to know whether a callable is declared `const`.

Therefore S01-R must make the contract part of canonical semantic-world callable metadata.

## 9.1 Wire representation

Add a stable wire enum, conceptually:

```rust
tagged!(StaticCallContractV1 {
    0 => RuntimeOrdinary,
    1 => DeclaredConst,
});
```

and include it in:

```rust
CallableSignatureRecordV1
```

or the next version of that record according to repository schema conventions.

Do not use an optional Boolean whose absence has version-dependent semantics.

## 9.2 Schema/versioning

Current semantic-world schema is V6 at the baseline.

Adding a required field to the callable signature wire representation requires an explicit compatibility decision:

- bump the semantic-world schema/version that owns the changed record;
- writers emit the new version;
- readers either:
  - accept older versions with `RuntimeOrdinary` as the historical default only if that is semantically safe for old artifacts; or
  - reject old semantic-world versions for static-call-contract use.

Do not silently interpret an old artifact as declaring foreign callables const.

The safest compatibility rule for static authorization is:

> Absence of a serialized declared-const contract never grants cross-package static entry.

If older artifacts remain readable for runtime use, they may reconstruct old callables as `RuntimeOrdinary` for static authorization.

## 9.3 Artifact validation

Validate:

```text
exact StableCallableRef identity
contract record belongs to the same callable signature
no duplicate conflicting callable signature records
```

No separate const-contract table is necessary if the canonical signature record carries the field.

---

# 10. Fingerprinting and incremental semantics

Changing only:

```text
ordinary -> const
const -> ordinary
```

is a semantic API change.

It must invalidate products that depend on callable declaration semantics.

Update:

```text
callable semantic signature fingerprint
public semantic/API fingerprint as appropriate
artifact semantic-world fingerprints
```

The hash input must include:

```text
StaticCallContract discriminant
```

and exclude:

```text
const_range
source offset
diagnostic wording
```

Required regression:

```text
same callable body, add const
    -> semantic signature/public contract fingerprint changes

same contract, move declaration/source range
    -> contract fingerprint does not change because of the range alone
```

The existing AST structural signature hash already includes `is_const`; S01-R must ensure the canonical semantic fingerprint does too.

---

# 11. Implementation tasks

## S01-R.T0 — Baseline lock

Capture:

```text
HEAD
existing S01 tests
known F-007/F-008/F-009 failure ledger state
```

Run focused parser/AST and semantic declaration tests before production changes.

Do not attribute existing failures to S01-R without a baseline comparison.

## S01-R.T1 — Introduce `StaticCallContract`

Add the canonical semantic enum.

Add it to `CallableSemanticSignature`.

Update constructors/builders/tests so no signature relies on an implicit default.

Generated/test fixture constructors should explicitly use `RuntimeOrdinary`.

## S01-R.T2 — Normalize source syntax into semantic signature

Update:

```text
module functions
direct behavior members
inherent impl members
generated callable definitions
```

so every exact `CallableId` has one semantic contract.

Remove or document downstream reads of raw AST `is_const`.

After this task, raw syntax is an input, not semantic authority.

## S01-R.T3 — Semantic resolved-owner legality

Add a helper that validates:

```text
owner declaration semantic form
dispatch side
callable category
StaticCallContract
```

at/after impl target resolution.

Cover class instance methods in `impl` even when parser syntax alone could not know the owner kind.

Keep the diagnostic code `const.no-static-receiver`.

## S01-R.T4 — Override compatibility

At the canonical class-side override relation:

```text
if base.static_call_contract == DeclaredConst
and derived.static_call_contract != DeclaredConst
    emit const.override-not-const
```

Do not implement name-only matching.

Add method/getter/setter/index coverage according to ordinary override categories.

## S01-R.T5 — Artifact semantic-world transport

Add the contract to callable semantic wire authority.

Update:

```text
writer
validator
reader/reconstructor
compatibility tests
schema/version constants
```

Use stable callable identity.

Older artifacts must never gain const authorization by default.

## S01-R.T6 — Fingerprints

Hash the normalized contract in the canonical callable semantic fingerprint.

Verify source ranges are excluded.

Audit any public API/module fingerprint that uses a reduced callable signature and ensure the const contract is included where dependents need to react.

## S01-R.T7 — Source-free round trip

Build a small provider artifact containing:

```text
ordinary callable
declared const callable
```

remove provider source, load the semantic world, and assert the two exact `StableCallableRef`s reconstruct the correct contracts.

This is declaration metadata proof only; do not require A01 static bodies.

## S01-R.T8 — Downstream read audit

Search for:

```text
.is_const
method.is_const
function.method.is_const
```

outside parser/AST/source formation.

Classify each use.

Static eligibility/publication code must be redirected to the normalized semantic contract when S04/A01 land.

Tooling that intentionally presents source syntax may still read source products.

---

# 12. Required test matrix

## 12.1 Formation

| Source | Semantic contract |
|---|---|
| `fn f` | `RuntimeOrdinary` |
| `const fn f` | `DeclaredConst` |
| data instance ordinary | ordinary |
| data instance const | const |
| enum instance const | const |
| class-side const | const |
| generated ordinary helper | ordinary unless explicitly specified otherwise |

## 12.2 Legality

| Case | Result |
|---|---|
| direct class instance const | `const.no-static-receiver` |
| class instance const through inherent `impl` | `const.no-static-receiver` |
| data inherent impl const member | legal |
| enum inherent impl const member | legal |
| exact enum-case const member | legal if ordinary exact-case behavior admits category |
| trait requirement const | `const.illegal_target` / existing rule |
| const field | existing illegal-target/retired-field diagnostic |
| class-side const | legal |

## 12.3 Override

| Base | Derived | Result |
|---|---|---|
| ordinary | ordinary | legal |
| ordinary | const | legal |
| const | const | legal |
| const | ordinary | `const.override-not-const` |

Repeat for supported member selector categories.

## 12.4 Artifact/fingerprint

- source-built semantic signature contains exact contract;
- source-free reconstructed semantic signature contains same contract;
- adding/removing const changes semantic contract fingerprint;
- changing only `const_range` does not;
- old compatible artifact never reconstructs `DeclaredConst` without explicit serialized authority.

---

# 13. Diagnostics

S01-R uses the existing normative diagnostics.

### `const.no-static-receiver`

Emit when a declared const member requires runtime class-instance receiver state under the current language contract.

This includes resolved inherent-impl targets even when syntax could not classify the owner.

### `const.override-not-const`

Emit when a class-side member overriding a declared const base member omits the const contract.

### `const.illegal_target`

Retain for source/declaration categories that do not admit the modifier under the current specification.

### `const.body-not-static`

Not owned by S01-R.

S04 owns eligibility and emits this when a declared const body is semantically ineligible for static execution.

---

# 14. Interaction with S04

S01-R must expose exactly one semantic query/property:

```text
callable.static_call_contract
```

S04 later computes:

```text
callable.static_eligibility
```

Required downstream rules:

```text
DeclaredConst
    -> S04 checks eagerly
    -> foreign-package direct static entry allowed only when eligible

RuntimeOrdinary
    -> may be checked lazily/inferred inside package
    -> no direct foreign static entry
```

S01-R must not precompute S04's result.

---

# 15. Interaction with A01

A01 later publishes portable static bodies.

It should consume:

```text
StableCallableRef
StaticCallContract
StaticEligibility
```

from semantic authority.

S01-R is responsible for the contract bit being available source-free.

A01 is responsible for:

```text
PublicEntry
ReachableHelper
ProjectOnly
```

body transport.

Do not put body-lane semantics into `StaticCallContract`.

---

# 16. Prohibited fixes

1. **Leave `const` authoritative only on the AST.**
2. **Create separate unrelated const flags for module functions and members.**
3. **Use `bool` throughout artifact/static code when a semantic enum can make the contract explicit.**
4. **Conflate `DeclaredConst` with `Eligible`.**
5. **Reject ordinary same-package helpers because they are not declared const.**
6. **Allow foreign static entry merely because a callable is inferred eligible.**
7. **Infer const from a pure-looking body.**
8. **Use method name strings to implement override compatibility.**
9. **Treat `ordinary -> const` override as an error.**
10. **Include `const_range` in semantic/public fingerprints.**
11. **Grant old artifacts const authorization because the field is absent.**
12. **Make S01-R depend on the future static evaluator.**

---

# 17. File-level implementation map

## AST/source: audit only

### `telos-ast`

The source fields already landed. Only fixture/constructor adjustments should be required unless a missing callable category is discovered.

## Semantic signature

### `telos-semantic/src/signature.rs`

- add `StaticCallContract`;
- add contract to `CallableSemanticSignature`;
- update constructors/projections.

### `telos-semantic/src/checker/declaration_signature.rs`

- derive normalized contract from `CallableSyntaxRef`;
- do not duplicate category-specific mapping.

### `telos-semantic/src/module_functions.rs`

- project module function syntax contract into canonical signature.

## Impl/member semantic closure

### `telos-semantic/src/impls.rs`

- resolved target-kind validation;
- impl-member signature contract;
- class-side override compatibility at the ordinary hierarchy relation or call into the canonical override checker.

If the actual override relation is owned by another semantic module, place the compatibility rule there rather than duplicating hierarchy lookup in `impls.rs`.

## Fingerprints

### `telos-semantic/src/db/fingerprint.rs`

- hash normalized semantic contract;
- exclude source range.

## Semantic artifact

### `telos-compiler-artifact/src/semantic/world.rs`

- wire enum/field;
- schema compatibility/validation.

### `telos-semantic/src/artifact/export.rs`

- write contract.

### semantic artifact import/reconstruction modules

- reconstruct exact contract into canonical signature.

### `telos-semantic/src/artifact/compatibility_tests.rs`

- version compatibility and source-free reconstruction tests.

---

# 18. Verification commands

Focused:

```bash
cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test -p telos-ast

cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test -p telos-semantic --test semantic

cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test -p telos-compiler-artifact
```

Final closure:

```bash
cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  build --workspace --all-targets

cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test --workspace --all-targets

cargo +nightly-2026-07-10 fmt --all -- --check

cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  clippy --workspace --all-targets --all-features -- -D warnings
```

Regenerate `artifacts/universe.telosc` only if the semantic-world/schema/signature changes require it under the repository's artifact policy. Verify a second rebuild is byte-stable where determinism is expected.

Do not claim the full gate passed unless it was actually run.

---

# 19. Exit criteria

S01-R is complete only when:

- [ ] `StaticCallContract` or equivalent normalized enum exists.
- [ ] every canonical `CallableSemanticSignature` carries the declaration contract.
- [ ] module functions, direct members, and inherent impl members use the same semantic model.
- [ ] raw AST `is_const` is no longer downstream static/publication authority.
- [ ] class instance const members are rejected after resolved impl target classification.
- [ ] const class-side override compatibility is enforced.
- [ ] ordinary -> const override remains legal.
- [ ] member selector categories use ordinary exact override identity.
- [ ] semantic fingerprints include the contract but exclude `const_range`.
- [ ] source-free semantic artifacts preserve the contract by `StableCallableRef`.
- [ ] older artifacts cannot gain const authorization by omission/default.
- [ ] `DeclaredConst` remains distinct from S04 static eligibility.
- [ ] focused and final verification evidence is recorded.

---

# 20. Downstream handoff contract

After S01-R, S04 may consume:

```rust
match signature.static_call_contract {
    StaticCallContract::DeclaredConst => { /* eager eligibility + foreign entry contract */ }
    StaticCallContract::RuntimeOrdinary => { /* optional same-package inferred eligibility */ }
}
```

S04 must not inspect AST `is_const`.

A01 may serialize body lanes using the same semantic contract and stable callable identity.

S05 may authorize `const native` only after matching the exact canonical native callable identity in its static registry.

---

# 21. Completion statement

The final declaration pipeline is:

```text
source `const`
    │
    ▼
AST source contract + source range
    │
    ▼
resolved callable/owner semantics
    │
    ├── owner-kind legality
    ├── override compatibility
    │
    ▼
CallableSemanticSignature.static_call_contract
    │
    ├── fingerprint/API dependency
    ├── semantic artifact transport
    └── input to S04 eligibility/public-entry policy
```

The source keyword becomes durable semantic authority without being confused with the later question of whether the body is actually statically executable.
