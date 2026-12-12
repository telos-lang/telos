# Stable Tuples source conformance fixtures

The root .telos files are independent positive programs. They retain the historical TelosDoc expectation dialect (value, type, runtimeType, staticValue, tuple.lookup.presence, tuple.lookup.slot). The canonical target is the dotted syntax in ../../telosdoc-expectations/spec/03-telosdoc-syntax-and-metadata.md; see the migration mapping below. The expectation runner is not implemented. Expected types
are canonical checked initializer types, before optimization; value patterns
compare actual structured values rather than display output.

- negative/: independent source rejection cases, with intended phase and reason
  in ordinary header comments. A failure for an unrelated reason does not count.
- runtime-failures/: independent uncaught runtime failures; compile success is
  required before the expected failure. Catchable errors are fused in
  tuple-runtime-errors.telos instead.
- optimization/: ordinary source inputs and a separate physical qualification protocol.
- artifact-roundtrip/: cross-package source fixtures and a qualification protocol.
  Source expectations alone do not prove portable artifact validation or reuse.

Reflection names follow the proposed target Universe API in spec 21.
No physical optimization is asserted by a runtime value observation. Compiler
qualification for virtual tuples, metadata fusion and forged artifact rejection
must examine ordinary uninstrumented checked/lowered products and VM counters.

The independent Python algebra cases live in ../scripts/cases/.

## Verification snapshot (2026-12-10)

- 30 Telos source files: 16 root positive, 9 rejection, 2 uncaught
  runtime failure, 2 artifact modules, 1 optimization input.
- 376 directives attached to 235 initializers; 356
  type/value payloads parsed independently using the existing Telos parser.
- 24 files parse unchanged with the available development binary;
  6 require the future ordinal lexer/parser contract in spec 06.
  A temporary source-only ordinal-to-subscript probe parses for each of
  those 6 files. This is not a semantic substitute for dot projection.
- 37 targeted model checks compared lookup expectations, slice shape rules,
  and fused concrete outputs in the lookup/slicing fixtures.
- The relocated independent Python suite passed 4,187 cases.

Corrected an unrelated reserved-word helper name, exclusive/inclusive range
spellings, and direct subscript-Symbol label syntax (use a computed static
Symbol label). The target semantics have been reviewed against the specs,
but full static type/result, runtime, diagnostic, artifact, and optimization
verification requires the Stable Tuples implementation and expectation
runner. The existing parser is not evidence that a target program type-checks.
The union safe-result fixture requires the canonical Option adaptation in
spec 25. The reflection shape constructors follow the draft target API.

Reproduce parser checks with target/debug/telos dev parse <file> from
the repository root. Run the model with python3 -B
scripts/verify_tuple_shape_calculus.py from the plan root. The historical
specification fingerprint snapshots predate the range spelling and case-path
corrections; they remain historical records, not current hashes.

## Additional verification pass (key authority and runtime contracts)

- 39 Telos files: 20 root positive, 14 negative, 2 uncaught runtime
  failures, 2 artifact modules and 1 optimization input.
- 471 directives, 298 annotated initializers, 448
  independently parsed type/value payloads.
- 32 files parse unchanged; 7 require the target ordinal
  syntax. Their temporary ordinal-substitution parser probes passed.
- 14 additional targeted independent model checks for large integer
  coordinates, range clamping and static keys passed; the 4,187-case model
  suite remains green.

New domains: semantic key classification and erased callable contracts;
specialized Option payload and runtime membership compatibility; extreme
integer/range coordinates; heterogeneous variadic rest captures and
forwarding. Extended runtime failures with labelAt and Unit behavior;
reflection with required Never entries and typed/unconstrained Map
normalization; negative fixtures with invalid key/shape contracts.

Exact generic/rest inference, callable-reference adaptation, symbolic static
indices and Option membership remain target compiler qualification, not
measured production behavior. The model checks do not prove native ABI
correctness. No expectation runner, compiler modifications, or artifact
execution were performed.

## Targeted semantic reconciliation (2026-12-10)

Extended existing source files in place: open-slice crossing and equivalent
inclusive-last upper bounds; two nonempty union Option specializations and
nested absence; mutual top-tail admission and distinct reflected identity;
nonmonotone declared lane transformations; chained ordinals and leading-dot
numeric syntax; literal labelAt runtime failure; repeated rest forwarding.
These are target fixtures, not compiler-qualified results. Duplicate-label
failure timing, generic inhabitance outcomes, forged artifacts, and virtual
overlap safety still require host-level tests or the observational harness.
See the current reconciliation log and fingerprint manifest.

## Final specification tranche inventory (2026-12-11)

Live lexical census: 40 Telos files (21 root positives, 14 negatives,
2 uncaught runtime failures, 2 artifact modules, 1 optimization input),
505 directives (239 value, 208 type, 22 runtimeType, 11 staticValue,
14 presence, 11 slot). Includes the new tuple-static-construction-keys
G2a target fixture. These are lexical counts, not validated attachments
or passing tests. Earlier snapshots remain historical. Spec 40 owns
functional qualification; 41 owns source-denied/incremental tests; 42
owns independent physical qualification; 43 owns release closure.
The focused G1 source-denied package test is implemented separately;
the full fixture harness and expectation runner remain outstanding.

## Canonical expectation migration boundary

The 40 existing source files remain unchanged historical migration inputs.
The general TelosDoc Expectations plan owns target grammar, attachment,
activation, module attributes and runner. Convert @expect(type) to
@expect.type, @expect(runtimeType) to @expect.type.runtime,
@expect(staticValue) to @expect.value.static, and the two tuple.lookup
forms to their corresponding dotted forms. Bare @expect stays valid.
Do not change payloads, subject sites, language syntax or failure
semantics as part of a spelling migration. Preserve header failure
contracts until exact diagnostic/error migration is supported.
No migration or expectation execution is claimed by this consolidation.
