# Implementation order

This is a proposed work sequence for the [Universe test world](README.md).
The task and gate numbers are local to this proposal. They do not allocate
a program ID or claim a checkpoint. Use the [implementation hierarchy](../../../../implementation/README.md)
and [record convention](../../../../agents/implementation-record-lifecycle-convention.md)
when commissioning numbered work. Keep the shared runner work with the
[expectations effort](../../tooling/expectations/impl-spec/13-delivery-checklist-and-qualification.md).
The [testing foundation](../../../../implementation/test/TEST004-testing-foundation/PROGRAM.md)
explains older package and descriptor assumptions. Verify those against
the current built-in ownership.

## Scope and choices

Universe owns tests for its declared behavior.
Core owns language features and low-level guarantees. Use the canonical
testing API, remove `Check` and run TelosDoc expectations through the
package test command.

This plan keeps `tests/testing` and `universe_tests` to preserve existing
case names. It proposes an overlay against
the selected builtin, a development-only Hypothesis edge, and independent
module tests in the same world. The exact helper names, file subdivisions,
case labels and bounded generator sizes can change. If a revision already
meets a gate, attach the evidence and advance.

```text
T1 baseline → T2 direct builtin client → T3 discovery and assertions
                                          ├─ T4 examples, properties, benchmarks
                                          └─ T5 independent modules → T6 callable observations
T3 + T4 + T5 → T7 paired pilot and family moves → T8 retirement and CI
T6 is required before retiring any case that depends on callable observations.
```

## T1 · Freeze the live comparison

Read [the baseline](baseline.md) and refresh the four inventories
from disk, including untracked sources, hidden markers, pending drivers and
ignored probes. Record HEAD, relevant staged and unstaged changes, selected
manifest, compiler mode, toolchain and image digest. Inspect active work on
ordered collections and errors before changing their fixtures. Compare the
real overlay to the temporary consumer using the same image.

### G1 · Record the starting result

Record the outcome of listing `assertions` from the canonical
manifest, even if it fails. Establish the old Option driver result and
the exact first diagnostic for any baseline failure. Include an ordinary
package as a control. A manifest rejection, duplicate builtin,
missing import, empty catalog and failing test are distinct observations.
Do not repair unrelated failures or rebuild a shared artifact.

## T2 · Run the canonical manifest

Trace the G1 outcome through the [execution design](execution.md#one-builtin-image-per-run),
`archon/src/{cli,build,scheduler,toolchain}.rs` and
`telos-modules/src/{manifest,testing}.rs`.

Add an Archon regression exposing the first failing producer.
Preserve canonical root admission through standalone and member selection.
Make the builtin available exactly once when planning the development
overlay. Bypass only the ordinary root library and its self edge. Keep
dependencies, normal package tests, cache keys and failure propagation
intact. Verify the actual graph before changing the scheduler. Do not
disable the ordinary package's unit or integration path.

### G2 · Prove builtin identity

Select the existing `assertions` target. Demonstrate one builtin
authority, no normal package node or self edge for that provider, a nonempty
compiler-issued catalog and an executed named case. Reproduce it with both
manifest and member selectors. A copied reserved manifest must fail. An
ordinary package with the same display name must remain ordinary. A stale
image cannot silently qualify this checkout.

## T3 · Close the existing registration and assertion gaps

Start from G2, [existing.csv](existing.csv), the package test markers,
`packages/universe/docs/testing.md` and current collection and error plans.

Import the missing assertions leaf first. Collect identities by
target, module and selector before adding suite labels. In
`archon/src/test_plan.rs`, match the reported suite name as well as the
canonical module path. Reuse the reporting fallback when no label is
present. Keep the current tag, kind and ID intersections. Migrate framework
self-tests in small groups, then collection files using
[the assertion guide](authoring.md#replacing-check). Add negative controls
outside the passing package. Update the consumers of the old helper before
removing its last references. Preserve tests added by concurrent work.
Update the package guide with the actual commands.

### G3 · Account for every case

The catalog covers every outer case exactly once. The assertion
target has 12 at this snapshot. The two skipped methods have an explicit
skip record and no direct execution. Exercise their reflective paths
separately. Verify assertion failure versus ordinary raise, original
operands, message, site, evaluation count, terminal event and process
outcome. Search active tests and markers for zero remaining `Check` paths.
Verify a uniquely named suite selects just its own cases. No abandoned
target or helper case remains.

## T4 · Add the other registration kinds

Use G3, the [authoring examples](authoring.md#first-five-forms-for-option),
`packages/hypothesis` and the current compiler entry adapters.

Add the Option callable target, a named suite, a tag, standalone
example, bounded property with explicit inputs and a benchmark. Use the
development manifest edge only. Check dependency resolution, receipt
creation and cache behavior in fresh processes. Preserve typed strategies
and callable identity. Add isolated runner controls for a falsifiable
property, discarded draws, replay and a failed benchmark.

### G4 · Prove registration and replay

Default selection runs ordinary tests, examples and properties.
Explicit inputs never appear as independent examples. Replaying a failure
runs only the selected property and reproduces the minimized input.
Measurement occurs only when selected. A normal Universe build and client
with no development dependencies have no test-client or Hypothesis imports.

## T5 · Admit independent TelosDoc cases

Use G3, the [shared verifier](execution.md#share-the-expectation-verifier),
[the first integration design](../../tooling/expectations/impl-spec/14-first-vertical-slice-compiler-integration.md)
and the [verification matrix](verification.md#expectation-matrix).

1. Add a nested `@!test` success, a failing-body compile negative and an
   invalid header as separate runner fixtures. Prove the CLI can list valid
   cases without evaluating siblings and reject the invalid header. Wire
   module entries into the existing selection plan and history.
2. Resolve the actual test-world entry and selected dependencies. Inspect
   [verify_package_module_semantics](../../../../../telos-core/src/modules/package_image.rs),
   which starts with `NoPackageResolver` and an empty dependency list.
   Reuse its isolated semantic check with the validated overlay context.
   Passing the shipping manifest as an ordinary package or copying a file
   into a synthetic package would lose the very identity under test.
3. Authenticate the header and effective configuration before body checking.
   Qualify parser recovery, semantic rejection, accepted warnings and
   positive checked facts before runtime lowering. Reuse the shared
   diagnostic comparison with one-to-one matching. A successful compile
   cannot satisfy an expected error.
4. Bring the VM observation path and stream/error comparison behind the
   same verifier. Add a first value/type pair, then runtime type, class,
   guest error, stdout and stderr controls. Exercise product-specific
   directives where the semantic product exists. Preserve old corpus
   assertions while adapting its caller. Do not move language-specific
   assertions to the generic engine.

### G5 · Compare module evidence

Through *actual Archon CLI selection*, one module passes with its
observations, another passes only on its declared rejection, and mismatched
controls fail. A check-only run starts no VM. Fresh case state, disjoint
sinks, correct phase, original diagnostics and matched hits agree with
the core adapter. Qualify by namespace. A missing feature blocks just
the cases requiring it and full G5 closure. The Option pilot can start
when its own subset passes.

## T6 · Observe selected callables

Use T5's working shared verifier and the direct call path in
[package_executable.rs](../../../../../telos-core/src/modules/package_executable.rs).

Map selected callable IDs to lexical sites in the verified
artifact and guard that binding through import. Test two functions in a
suite, same-offset sites in distinct modules, a nested closure, a repeated
loop, a branch with no hits, a side effect, and a failing assertion after an
observation. Verify no duplicate execution, unrelated module activation or
leakage across selections. Keep negative compiler cases independent. Keep
benchmark artifacts uninstrumented. Test unsupported policy combinations
as explicit errors.

### G6 · Verify observation isolation

Exactly the selected callable and its owned observations contribute
to the result. An observer mismatch cannot be overwritten by an ordinary
return. Guest assertion failure remains visible alongside earlier evidence.
A production compile including documentation introduces no observer calls
or private test roots. A module-only implementation does not satisfy G6.

## T7 · Transfer one family at a time

Start with [the paired Option driver](verification.md#paired-option-pilot).
Require G2 and G3, the relevant G4 registration kinds and the relevant G5
or G6 observation capabilities. Each batch has its own inventory delta.
Stage additions for comparison before deleting any old owner.

| Order | Scope | Decision before retirement |
|---|---|---|
| 1 | Option short circuit, combinators and construction, then Result | Match callbacks and all attached values and types. Keep variant, absence, match and immediate representation evidence. |
| 2 | Scalar behavior, Char, String, text, Bytes, Path and streams | Verify raw byte and error fidelity, writer state and negative diagnostic matching. Keep host and Unicode guards. |
| 3 | Iteration sources, cursors, adapters, indexing and membership | Cross-reference all 21 Rust wrappers with protocol drivers. Retain inferred calls, guarded dispatch, loop capture and disassembly. |
| 4 | Collection families, algorithms, views, ordered structures and Rope | Compare current installed cases with drafts and Rust probes. Hold unresolved families at their existing gates. Keep allocation, GC, retained order and complexity evidence. |
| 5 | Numeric and math APIs, functional abstractions, time and random | Retain independent references and resource boundaries. Require reproducible inputs and calendar transitions. Separate numerics package ownership. |
| 6 | Public products, traits, diagnostics, formatting, reflection, metadata and concurrency | Preserve actual type identities, structured failures, stream separation, package boundaries and scheduler proofs. Require the relevant owner decision where behavior is in flux. |
| 7 | Missing declaration coverage, compatibility cases and benchmarks | Close each public API obligation in [coverage.md](coverage.md) or assign a specific outstanding owner. Keep provisional and private surfaces separate. |

### G7 · Check each family

Every source obligation maps to a package receipt or a
retained host assertion. Compare the affected target and its core counterpart
on identical inputs. Preserve an old failing case until its cause and
resolution are understood. Recheck the old group and exact selectors after
pruning. The [migration ledger](migration.md) controls retirement.

## T8 · Make the ownership split durable

Update package and core test READMEs and the affected CI jobs
when implementation is commissioned. Use one isolated image per job.
Add a drift check between the compiler-issued catalog, selected source
modules, expected owner dispositions and actual results. Report new
unregistered files, duplicate IDs, unowned exports, missing imports,
unexpected skips and zero selections. Require a reviewed owner for
new core tests whose sole subject is a Universe API.

### G8 · Verify the final ownership split

G1 through G7 have receipts for their claimed scope. Fresh, cached
and source-denied checks are separately reported. Core inventories, exact
selection and surviving negative regressions work after removals. CI runs
the canonical package without a temporary consumer. Remove the old consumer
path only after its last distinct probe has a replacement. Keep ordinary
packages and legacy descriptors working. Record remaining failures and
decisions in the owning checkpoint, then create its walkthrough and handoff.

## Limits on implementation

Stop a family if it requires a new language rule, a second compiler,
weaker diagnostics, a second authority for identity or proof, or an
unapproved change to rooting, visibility or artifact compatibility.
Preserve the smallest reproducer, failing producer, expected invariant,
old/new outputs and exact decision needed. Follow the
[consultation protocol](../../../../agents/shared-consultation-escalation-protocol.md).
Mechanically stale paths or renamed private helpers can be corrected locally.
A pre-existing failure in another family stays visible and does not justify
changing this family's oracle.
