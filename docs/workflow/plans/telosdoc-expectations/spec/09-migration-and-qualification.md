# Migration and qualification

**Depends on:** 00–08. **Owns:** transition, acceptance and legacy retirement.

## Baseline and migration scope

The prior inspected language corpus census was 968 .telos and 969 .expected files, 967 pairs; these are historical file counts, not current active cases. Actual discovery is Rust registration-driven and nonrecursive per lane; pending and helper inputs require separate disposition. Existing sidecar path uses with_extension("expected"), not .telos.expected. Archon's separate source fixture directories currently contain fixture.toml and src files, use isolated synthetic packages and check structured semantic diagnostics. Neither corpus may be blindly converted by filename alone.

Inventory live before edits: case identity, registration, files/digests, options, outcome, comparator, phase, helper/module membership, warning policy, exact diagnostic positions and related-label contracts, direct Rust consumers and scripts, pending status and execution baseline. Preserve concurrent work and existing qualification evidence.

## Stages

1. General syntax and header policy: module attributes, getter-based static attribute expressions, variadic tag construction, canonical duration suffix bindings and header admission, TelosDoc dotted directives, local attachment, negative header recovery. Qualify syntax without changing legacy fixtures.
2. Discovery and diagnostic engine: dual format transition, canonical stable identity, structured parser/check/lowering diagnostic extraction and direct attachment. Preserve legacy exact-span and related-label checks in focused Rust tests before replacing their descriptor cases.
3. Semantic/static engine: canonical independently resolved type and actual static product, scoped generics and Tuple evidence. Adapt existing Stable Tuples fixture spellings and headers only after engine parity; update canonical authority and mappings.
4. Runtime engine: observer profile, value/type/class, output and guest-error matching; integrate module tests and conventional callable cases, ensure nonvacuous counts and ordinary execution parity.
5. Representative pilot: arithmetic, rendering, syntax/semantic/runtime rejection, concurrency, shared modules, release/unchecked metadata, property/runtime suite coexistence. Compare old/new outcomes under same compiler/Universe and ordinary source behavior.
6. Mechanical migration: deterministic dry-run converter, ledger with original hashes and explicit disposition; no expectations regenerated from actual production output. Preserve existing executable statements, complete output stream, flags, intended phases, warning policy and active/pending status. Add module registration and inline directives. Treat unsupported byte sequences, absent structured identities and legacy weak negatives as blockers until resolved.
7. Semantic enrichment: independently review changes replacing print with value/type observations. Retain print tests that test rendering, effects or ordering. Strengthen negative contracts and add precise tests separately, not as part of mechanical equivalence.
8. Retire old fixture descriptors, sidecars, source location marker extraction and compatibility readers after all obligations have equivalent coverage and direct consumers migrated. Preserve normal Archon.toml, .telos module files, programmatic tests and independent host tests. No new replacement fixture descriptor.

## Examples

Legacy print-only fixture with sidecar "3" becomes:

~~~telos
//! @expect.stdout "3"
@!test
@!phase.run

System.print(1 + 2)
~~~

After review, a pure arithmetic value test may instead use:

~~~telos
@!test
/// @expect 3
/// @expect.type Int
1 + 2
~~~

Preserve module-level stdout for full-stream equivalence before breaking down into statement observations. Legacy negative substring matching may accept stdout, unrelated phase or bootstrap problems. Do not blindly map substring to diagnostic code or exact guest message. Record intended code/phase from independent source review and test against actual typed evidence. Preserve old reader until intended behavior is qualified.

Archon's legacy initializer-mismatch expects code type.binding.initializer_mismatch at a precise expression and a related declaration location. A direct diagnostic expectation preserves code and construct coverage; a focused host diagnostic regression must preserve exact start/end and related-label assertions. The new syntax deliberately does not encode those location references. Do not delete the old check until this transfer passes.

## Direct consumers and nonmigration

Previously identified direct include_bytes! consumers: telos-core/tests/core/language/compiler/runtime_intrinsic_m6.rs (arithmetic_bilateral_custom.expected and arithmetic_ordering_spaceship.expected), telos-core/tests/core/modules/package_chain.rs (static_data_product_nested.expected). Re-scan repository, build scripts and tooling before deletion. Preserve host-level codec mutations, optimizer/GC/counters, semantic relation identity, source-free acquisition, incremental budgets, package graph and CLI process contracts. Not all .telos inputs are independent tests. Unpaired helpers and orphan sidecars require reviewed disposition, not automatic deletion.

## Acceptance matrix

| Gate | Required evidence |
| --- | --- |
| Syntax | parser positive/negative, getter vs variant distinction, durations, multiline and Markdown boundaries |
| Discovery | implicit/explicit suites, malformed test bodies, helper exclusion, grouped topology, stable identity, policy conflict |
| Semantic | checked initializer vs binding, scoped T, canonical identity, static product vs fold, Tuple root evidence |
| Runtime | single evaluation, every occurrence, zero execution, GC, recursion, closures, fibers, reification, errors |
| Output | legacy terminal newline, exact bytes, multiline, nested calls, concurrent attribution, full stream |
| Negative | exact code, phase, direct primary range, unexpected extras, legacy location transfer, host/resource separation |
| Execution | selection, catalog, skip, timeout, isolation, seed/replay compatibility, profile/cache separation |
| Migration | live inventory, pilot dual outcomes, complete disposition, full applicable suite, no sidecar consumers |
| Performance | runner overhead measured independently; disabled observer code absent; physical tests uninstrumented |

Use independent expected data, not output of implementation under test. Each gate has explicit source revision, commands, compiler/Universe authority and actual result. No unresolved required observation or blocked case may close a gate. Preserve legacy files until parity; user-approved retirement then removes readers and obsolete files together. A spec file, parser success, or authored fixture is not production conformance evidence.

## Open implementation dependencies

General static getter attribute applicability and module-header bootstrap need concrete AST/resolver design; canonical suffix binding/export and header admission require qualification under existing binding-backed grammar; exact runtime observer representation and output attribution need compiler/VM integration; class/type runtime evidence availability and isolation policy enforcement need validation. Library-only module test topology and shared-suite compilation policy partitioning require source-grounded design. These are implementation gates, not permission to silently omit the corresponding contracts.
