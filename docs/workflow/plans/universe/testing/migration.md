# Migration ledger and retirement rules

A move transfers a **behavioral obligation**. Keep the old case runnable
until the new one has produced the same evidence. Moving a file, matching
a case count or compiling an unused module cannot close an obligation.

## Package tests already present

[existing.csv](existing.csv) gives each path relative to
`packages/universe/tests/testing`, the target import, outer cases, skipped
methods and assertion counts. Preserve existing names during conversion.
First correct the five missing assertion registrations. Then work in these
groups, using the [assertion rules](authoring.md#replacing-check).

| Targets | Cases to preserve | Particular risk |
|---|---|---|
| assertions | 7 user and 5 extended | Site, relation, rendered operands, labels, raises and evaluation count. Test bad assertions through an independent host control. |
| origin, outcome | 3 assertion, 3 raised, 3 timeout/crash and 1 terminal algebra | Compare typed origins before rendering. Distinguish a raised error from assertion failure, timeout, cancellation and crash. |
| context, events | 4 explicit context, 9 lifecycle and 4 wire | Reject mismatched runs, duplicate starts and terminals without mutating state. Keep instance ordinal, seed and channel identity. |
| harness, registration | 3 harness files with 10 cases and 4 discovery cases | Retain the inner harness and two skipped sample methods. Filters, descriptor listing and construction must not execute deselected bodies. |
| collections | 8 files with 30 outer cases | Snapshot order, callback failures, partial mutations, cursor pull counts, pending zip items, UTF-8 edges and ordered structures. Keep the seven ordered cases visible even if their baseline fails. |

Remove all `universe_tests.support.check` imports, the helper, its directory
marker and `expose .support` together after their last uses. Reconcile the
[collections verification script](../collections/scripts/check-installed.sh)
that still copies the directory, the [error testing work](../../../tasks/universe/errors/universe.errors.testing.md)
and any later source promotion. A draft that still imports `Check` must be
translated when promoted. Historical copies do not become live test sources.
Keep unrelated error-family changes in their owning work.

## Core language corpus

[corpus.csv](corpus.csv) lists every `.telos` file under
`telos-core/tests/fixtures/language`. Destinations are relative to
`packages/universe/tests/testing`. The destination preserves the subject
path when several old subjects feed one target. The `group` column is the
authored `@!group`, independent of the Cargo subject and suite display name.
`directive_lines` counts lines beginning with `/// @expect` or `//! @expect`
after whitespace normalization. It is a review aid. The verifier must
compare actual attachments, payloads and hits.

| Action | Files | Parse | Check | Run | Directive lines | Required disposition |
|---|---:|---:|---:|---:|---:|---|
| `move` | 231 | 0 | 31 | 200 | 1,964 | Migrate the entire program with its phase, group and observations. Retire the core driver after parity. |
| `split` | 84 | 0 | 6 | 78 | 495 | Extract the library fact to the named file. Keep a reduced language witness in core. |
| `keep` | 662 | 56 | 153 | 453 | 3,087 | Retain the language test and its present authority. |
| `pending` | 2 | 0 | 0 | 2 | 9 | Retain `concurrency/pending/{duplicate_queue,root_drive_stale}.telos` as pending. No passing credit. |
| `helper` | 1 | | | | 0 | `classes/lib/point_holder.telos` remains a helper. |

The plan moves 315 files' worth of library obligations, including the
library part of each split. It leaves at least 746 active core witnesses
before any new language cases. These are inventory counts, independent of
product-mode reruns and subcases inside a driver.

### Which part of a split moves

| Source | What Universe must demonstrate | What core must continue to demonstrate |
|---|---|---|
| `option/option_construction_cases`, `option_absence_cases_2` | Deep wrapping, nested absence, rendering, `isSome`, `isNone`, `flatten` and `unwrapOr` | Conditional evaluation, generic match, runtime variant/class identity and the `Object.superclass` observation. The file named `option_absence_cases` checks the result of an empty block and stays. |
| `booleans` and `arithmetic` | Public Bool equality, Number methods, Float classification, signed zero, infinities and conversions | Singleton and literal semantics, operator sends, division and comparison rules, numeric limits. Resolve contradictory comments about Bool from the accepted owner before editing oracles. |
| `collections` literal, set and range mixtures | Receiver operations, bounds, elements, lookup and traversal after construction | Contextual literal type, range syntax, source order, spreads and product formation. A bare array literal and a contextually typed List must remain distinct. |
| `collections` tuple and symbol rows | Public `at`, `labelAt` and related signatures and failures | Label canonicalization, tuple formation, static lookup facts and rejection rules. All 39 `tuples/` drivers retain dual-mode and physical qualification. |
| `membership`, `indexing` | Test the concrete receiver's membership, read, write, replacement and miss behavior | Test lowering, argument order, negation, assignment results, custom receivers and missing dispatch. Prefer a small user-defined receiver where the rule is general. |
| `iteration` | Verify adapter order, exhaustion or refusal of an unbounded terminal, protected/final Cursor API, both inferred `unfold` calls and the explicit control | Keep loop binding and capture, boundedness propagation, access control, generic inference, conformance and emitted instructions. Preserve inferred arguments in the regression. |
| `errors` | Inherited ArgumentError fields, `attempt`, Result transformations and unwrap behavior | Keep inherited constructor mechanics, throw, cleanup override and catch ordering. |
| `strings`, `values` and `printing` | String operand domains, builtin rendering, writer contents, formatting options, color, sorting, layout limits and cycle presentation | Preserve operator selection, interpolation, fusion, fallback, evaluation effects, error timing and exact routing of host streams. Keep intrinsic option diagnostics in core. |
| `functions`, `dispatch` and `reflection` | Selector parsing, rendering, message and method descriptor queries, shape and public lookup results | Keep call equivalence, rest/label selection, exact reflected target identity, visibility, route proofs and invocation authority. |
| `concurrency` | Observable Fiber results and errors, Future outcomes, callbacks, completion and timeout contracts | Preserve suspension points, ownership of failures, cancellation, resumption, frame safety, timer admission, host scheduling and liveness. Do not assert a scheduler trace through wall-clock waits. |

For a single-expression negative, a split can require a new minimal core
example. For instance, keep `cursor_protected_pull_access` as the exact
Universe rejection. Exercise generic protected-member access with an
ordinary local base class in core, or cite the existing equivalent witness.
The same approach applies to `Tuple.at(1.5)` and generic argument mismatch.
Never create a second copy that checks only the same library error.

### Whole groups and exceptions

* `bytes` (14), `functional` (12), `math` (4), `path` (5), `streams` (10),
  `time` (42) and `option/combinators` (2) each move in full. Path, OpenMode
  and buffered readers and writers are declared in
  [collection/bytes.telos](../../../../../packages/universe/src/collection/bytes.telos).
  Import from the real owner. `universe.path` currently contains only prose.
* `random/random_foundation` moves. `random/random_syntax` defines local
  probe types and stays. The `decorators_stdlib_helper_classes` program
  exercises Tracer, OffBehavior and Backoff. Preserve the complete ordered
  stream under `diagnostics` before adding isolated behavior cases.
* The `patterns` collection patterns, user-authored `SearchResult` in
  `collections/product_search_result`, map literal expansion, outgoing packs,
  sequencing of `for` and the two iteration disassembly inputs stay in core.
  A builtin name in a test is insufficient evidence for a move.
* After the final case of a subject moves, update [GROUPS](../../../../../telos-core/tests/support/mod.rs)
  and [subject declarations](../../../../../telos-core/tests/core/language/corpus.rs)
  in the same patch. Recompute longest-prefix ownership before removing a
  subgroup. Update exact selectors, group filters, inventory expectations,
  documentation and CI paths. Keep the segment-boundary checks for group
  matching even after their example subject moves. Preserve the single-case
  driver and tuple mode matrix. No empty subject or zero-match filter passes.

## Rust integration and native probes

[rust.csv](rust.csv) selects **559 named Rust test functions in 60 files**
under `telos-core`. The review covers the collections and audit modules,
selected language files, native contracts, Universe module tests, object
model and reflection,
the output and tuple adapters, primitive unit tests and timezone probes.
The suite column names the planned callable module relative to the test
world. Record the original function as the migration key. Use independent
TelosDoc modules as well when the obligation requires diagnostics or exact
checked results.

| Action | Functions | Treatment |
|---|---:|---|
| `port` | 82 | Replace the public behavior wrapper after equivalence. Reuse an existing package case if every assertion maps. |
| `split` | 48 | Move the public statement. Keep the named host reason with an explicit assertion. |
| `pair` | 76 | Keep the independent host probe intact. Add public coverage or map to an existing package witness. |
| `keep` | 344 | Preserve compiler, VM, native, audit and artifact tests. Includes already ignored storage probes. |
| `external` | 8 | These call `compile_numerics_package`. Keep their package boundary and independent evidence. Their public behavior belongs to `packages/numerics`. |
| `hold` | 1 | Preserve the ignored `R-P7-NUMERIC-HASH-LAW` case and reason. Do not encode the observed divergence as an accepted law. |

Other Rust tests default to retention. In particular keep
`tests/fixtures/universe_v1`, module/linker project trees, artifact chains,
bootstrap and memory tests, proof and typing-integration fixtures, embedded
compiler tests, `tests/reference` and `math_special_reference.tsv`. Their
file names or use of a built-in do not authorize relocation. If a new public
wrapper appears, classify it and add a row before touching it. Preserve
`#[cfg]`, ignored status and platform conditions. A source inventory cannot
tell which Cargo tests actually ran.

### Conversions that need special care

1. [Iteration constructors](../../../../../telos-core/tests/core/collections/iteration_constructors.rs)
   has 21 Rust wrappers. Port 19 and split the inference and `for` cases.
   Reconcile with [protocol drivers](../../../../../telos-core/tests/fixtures/language/iteration/protocols/)
   by comparing pull counts, state after throws, optional items, labeled
   results, versions and sticky exhaustion. Keep the closure forms of
   `cursor_unfold_state_and_inference`. Use project-aware imports. A single
   program that exports `passed` must become separately diagnosable assertions.
2. For Bag, Bijection, IndexedDict, MutableBag and OrderedSet, compare the
   Rust source strings with current package files and corpus drivers. A
   global read through `vm.heap.module` used only to fetch `passed` does
   not justify a permanent host test. Preserve reentrant writes, hostile
   hash/equality callbacks and commit order. Test every saved version.
3. Keep [RangeMap](../../../../../telos-core/tests/core/collections/range_map.rs)
   rotations, node sharing, forced GC, independent random model and growth
   bounds in Rust. Separate the callback atomicity checks from the forced
   collections in both callback tests. Keep trie internals, exact bit reuse,
   VM allocation ceilings and retained comparison authority at their owners.
4. Port the seven text-model behaviors and six public character cases.
   Keep the Unicode version guard, character pattern compilation and native
   byte-return representation. Preserve raw offsets, empty fields, final
   terminators, non-ASCII scalars and invalid boundaries. Replacing a list
   of expected lines with one joined string loses field boundaries.
5. Retain the independent BigInt, binary64, high-precision and backend
   comparisons. Public examples should use the original constants, error
   categories and tolerance. The Rational inverse probe imports
   `universe.numbers` while [the live facade](../../../../../packages/universe/src/numeric/.telos)
   exports `Rational` from `universe.numeric`. Establish the old result first.
   Record a stale import separately from a failing numeric identity.
6. In [the Tuple and Record observers](../../../../../telos-core/tests/core/language/iteration.rs),
   retain the exact `Option<T>` annotations and dynamic slice and zip
   compilation boundary in core. In `products/observers-test.telos` assert
   positive and negative indices, empty endpoints, missing keys, slice
   contents, both heterogeneous pairs and exhaustion individually.
7. When the last case leaves a Rust file, check the explicit paths in
   [core/mod.rs](../../../../../telos-core/tests/core/mod.rs),
   [language/mod.rs](../../../../../telos-core/tests/core/language/mod.rs)
   and [audit_probes/mod.rs](../../../../../telos-core/tests/core/audit_probes/mod.rs).
   Remove only registrations and helpers that have no remaining consumer.

## What authorizes retirement

For each old path or Rust function, capture phase, configuration, expected
value or diagnostic, actual site and count, relevant effects, existing host
checks and baseline outcome. Map every assertion to a new file and case ID,
or to an explicit retained host assertion. Multiple old cases can map to
one new case only with evidence for all distinct inputs and outcomes.
The reverse split needs a recorded owner for each part.

Run the old and new paths on one revision with the same Universe and policy.
Mutate one expectation in a disposable control and require the expected
failure. Compare positive and negative results, selectors and counts.
Only then remove the redundant source, update registrations and rerun the
affected inventories. Retain a failing baseline as a named open case.
Never delete an old failing test on the strength of a new passing one
without explaining the discrepancy. Revert a migration by restoring the
paired test and its registration together, leaving unrelated changes alone.
