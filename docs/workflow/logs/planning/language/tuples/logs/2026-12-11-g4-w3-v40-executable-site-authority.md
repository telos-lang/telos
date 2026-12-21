# G4 / W3 — V61 prefix authentication and first V40 executable site

Status: **partial G4; focused-qualified broad-equivalent transport profile**.
No ordinary checker result narrowing has been enabled.

## Semantic prefix admission

`validate_tuple_at_observation_prefix` in
`telos-semantic/src/core_surface/tuple_calls.rs` validates each local V61
observation against the composed admitted prefix, including exact current
Tuple.at declaration revision/native row, checked operand identity/status,
constant binding/dependency/value, canonical signed-literal native identity,
and bounded shared G3 integer-lookup replay. Concrete disagreement fails;
symbolic evidence remains a candidate, not an executable certificate.
The composed prefix now includes static constants and data semantics, and
package executable validation requests it when local Tuple observations exist.

## V40 first profile

Executable schema 40 adds an optional Tuple-at descriptor to a proven send
row (callable-local expression ordinal, receiver parameter slot, literal
bits, receiver/key/payload/result recipe indices). ABI 19 remains unchanged.
Older schemas do not encode these rows. Capture selects V40 only when
needed, and image validation rejects missing recipe indices and downgrades.

The source profile is intentionally restricted to a primary nongeneric
Telos callable, immutable annotated receiver parameter, closed scalar Tuple
or Unit, immediate nonnegative i64 key, resolved lookup, and broad-equivalent
payload. Both the result candidate and the expression's already published
result must agree. The initial body profile contains exactly three checked
expressions and uses entry instructions GetLocal, Constant, Invoke or
InvokeSpecialized. The assumption on a parameter is not promoted to
Established; the runtime verifier independently checks its declared bound.

Lowering collects canonical runtime roots and projects the closed recipes.
The proven boundary result for this restricted profile uses the already
published normalized expression result. Capture carries the canonical
caller identity explicitly, rather than guessing a nested prototype's
owner or relying on a detached-method lookup. Source/portable attachment
uses the same ordinal and recipe authority. Validation checks canonical
owner, parameter binding and frame layout, literal producer and selector,
source ranges, absence of jumps into the producer region, and canonical
recipe digests. Materialization restores the descriptor; native activation
checks the exact registered Tuple.at method and routes the descriptor and
caller environment to the existing defensive checked-result kernel.

## Qualification

- `/tmp/telos-g4-prefix-semantic-all.log`: 6/6 focused semantic tests
  (prefix rejection of missing/changed native declaration and constant
  owner, invalid native id and zero budget).
- `/tmp/telos-g4-v40-source-denied.log`: 6/6 focused core integration tests
  with TELOS_DENY_SOURCE_BOOTSTRAP=1 and existing admitted Universe artifact.
  The open-receiver package test asserts V61 literal, signed literal,
  module-constant and runtime key rows survive export. The new package
  fixture asserts exactly one V40 site, rejects older schema and missing
  recipe, removes package source and executes Some(7).
  Seven rebuilt, digest-valid hostile containers reject wrong expression
  ordinal, receiver slot, literal, payload recipe, result recipe, literal
  producer and source span.
- `/tmp/telos-g4-v40-codec.log`: 55/55 executable codec tests.
- Compiler check passed; temporary diagnostic traces removed.
  `git diff --check` passed.

## Remaining authority gates

This is a broad-equivalent **transport** slice, not general precise
publication. The positive fixture alone cannot distinguish broad and
precise carriers by output; there is no independent activation counter
in this integration test. A missing descriptor may still use the broad
result. Before enabling a narrower checker result, require an explicit
mandatory publication marker and one-to-one executable site census,
including rejection of missing/downgraded rows, validate exact installation
and activation ownership (not only prototype owner and entry-role shape),
and qualify producer/control-flow provenance beyond the entry sequence.
Ensure the complete composed prefix, caller lexical environment, selected
native arm, interception/attribute routes, recipe roots, and checked call
result all agree. Do not relax profile restrictions to make a heterogeneous
fixture pass before these conditions are met. Allocation/performance and
full suites remain unqualified. General dependent/open/union/constant key
executable paths and remaining G4 callable APIs remain open.

The worktree includes pre-existing staged and unstaged changes.
No changes were staged, committed, reset, or cleaned during this tranche.
