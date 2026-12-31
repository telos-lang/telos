# Six-plan promotion and retirement review

## Decision

The six workspaces do not support a blanket completion or retirement claim. Printing has already been copied into the specification tree. CLI and Ecom have useful executable receipts with narrower scope than their full plans. Stable Tuples has a release receipt alongside later open implementation gates. Expectations and the self-hosted semantic frontend retain substantial delivery and qualification work.

Keep the active records until their individual exit criteria are met or explicitly revised. Promote settled language rules through their existing owners. Admit architecture pages only for source-backed, verified slices. The [specification root](../../../spec/README.md) and [architecture policy](../../../spec/arch/README.md) govern those decisions.

This review covers the consolidation candidate at HEAD `e25334796`, branch `candidate/foundational-consolidation-20261216`. The checkout contained 204 status entries at the initial inspection, including package test changes. The checks below use an existing debug Archon built on December 22 in live-Universe mode, reporting source revision `849ef0e79016beec53418c6b3006d0829280067b`. They do not certify a binary built from this dirty tree. No implementation, specification, ticket, or historical evidence is changed by this review.

## Disposition by workspace

### CLI — partial, with substantial implemented scope

[Status](../../plans/tooling/cli/STATUS.md) records 680 package tests passing in its last batch, source-free invocation and schema inspection, and focused tooling tests. Its M10 release gate remains incomplete, workspace Clippy exited 101, and T0236 remains open. The package has [API and architecture documentation](../../../../packages/cli/docs/architecture.md). The process contract already lives in [process.md](../../../spec/universe/process.md).

1. Reconcile the final C9/M7 and M8 evidence with the current package tests and the exact registered dispatch contract. Recheck source-free schema/registration invocation, identity-first diff, completion and LSP update cases against a coherent build.
2. Keep process and environment rules in `docs/spec/universe/process.md`. Put host command and artifact rules in the relevant `docs/spec/toolchain/` pages. Keep the library API in `packages/cli/docs/`. Promote verified VM, artifact and registration mechanisms into the relevant `docs/spec/arch/` owners, with source paths and scoped receipts. Do not copy the whole roadmap into architecture.
3. Resolve or explicitly retain the failing package and workspace gates. Record the final Q1–Q16 and requirement-to-test mapping. Close T0236 only after its agreed acceptance gates pass or its scope is formally revised. Archive the historical patches and handoff with links to the new owners and receipts.

**Follow-up on the consolidation candidate.** The [current CLI status](../../plans/tooling/cli/STATUS.md#consolidation-candidate-verification-2026-12-23)
records a fresh build, 40 unique package tests, source-free invocation and
breaking-change diff, and three LSP completion tests. The
[CLI architecture page](../../../spec/arch/cli-platform.md) links the promoted
contracts. Project-backed LSP hover verification and workspace Clippy remain
blocked. T0236 and the historical plan records remain open.

### Expectations — partial compiler and runner integration

[Delivery index](../../plans/tooling/expectations/README.md) and [TE-01/A1 receipts](../../logs/planning/tooling/expectations/logs/te-a10-recovered-source-policy-request.md) distinguish parsing and recovered requests from authenticated policy admission. The [December 21 checkpoint](../checkpoints/2026-12-21-consolidation-closure.md) records selected runtime oracles, while explicitly deferring full corpus migration. The proposed [specification](../../plans/tooling/expectations/spec/00-overview-and-authority.md) still calls itself proposed.

1. Complete authenticated header policy admission, canonical getter/duration construction, module discovery and effective mode handling. Test spoofing, stale input, malformed bodies and negative isolation.
2. Qualify diagnostic, semantic/static and exactly-once runtime observations, output and error attribution, and ordinary callable test coexistence. Verify actual selected counts and debug/release behavior.
3. Run representative old/new corpus comparisons before deterministic migration. Preserve exact spans, related labels, warning policy, pending status and genuine output/effect tests. Retire readers and sidecars only after the coverage ledger and direct consumers are reconciled.
4. Ratify language-level attribute and testing policy rules with the testing owners in `docs/spec/next/testing/` until accepted. Adopt TelosDoc directive grammar and attachment into `docs/spec/telosdoc/` after resolving overlap. Document implemented compiler/Archon mechanisms in `docs/spec/arch/testing/` and appropriate semantic/VM owners as each slice qualifies. Preserve remaining delivery plans.

### Printing — specification placement done, implementation qualification unproven

The four files in the plan's `lang-spec/` and two in `arch/` compare byte-for-byte with their counterparts in `docs/spec/lang/printing/` and `docs/spec/arch/`. Source contains `PreludeFamilyMap`, console intrinsics, format-spec parsing and lowering, paired `RuntimeIo`, and deprecated diagnostic/LSP handling. These observations establish mechanisms, not full conformity. The architecture pages retain prospective wording such as “Add” and “we introduce” and lack current slice receipts.

1. Treat the existing language pages as the single owner. Review the four decisions against the decision registry and add links to accepted owners; correct stale “Future Location” labels during the review.
2. Reconcile each architecture claim with actual code and tests. In particular check direct and first-class calls, stream routing and flushing, pretty layout/TTY behavior, interpolation format errors and fusion, and deprecation diagnostics/LSP. Record gaps and narrow the architecture pages to established behavior.
3. Link the printing and architecture pages from their indexes. Retire duplicate plan copies after links and any unique history are preserved. Keep unverified implementation work in a scoped open record.

### Stable Tuples — conflicting closure evidence

The [roadmap](../../plans/language/tuples/implementation/README.md) records a December 20 G8 closure and 11/11 source-denied witnesses, then explicitly leaves full G1/G2/G3 qualification open. [Spec 43](../../plans/language/tuples/spec/43-normative-supersession-and-release-gates.md) requires a frozen snapshot, validated obligation evidence, coherent artifacts and ratification. The December 21 checkpoint records 47/48 core tests, with `stable_tuple_g4_native_raising_subscript_routes` failing with `ReplImportRequiresProjectContext`. T0233 remains open. These receipts have different scopes. The G8 manifest declares Pass for `1fa80a7b1`, but four distinct referenced paths still use the old `plans/stable-tuples/` prefix. Their files exist at `plans/language/tuples/` and match the recorded hashes after that substitution. The current tracked Universe hash differs from the historical manifest. Preserve the old receipt and document the relocation before generating a new manifest.

1. Reconcile G1–G8 and every 00–43 invariant against the current source and evidence manifest. Keep focused passes separate from full gate passes. Resolve the failed G4 witness and remaining open-lane, runtime, static and artifact obligations.
2. Rebuild a coherent compiler/Universe/native dependency set and run source-denied, hostile artifact, incremental/cold and independent oracle checks. Verify proper Pack retirement while preserving legitimate private lanes. Requalify physical P01–P13 and performance claims on matched snapshots.
3. Merge settled rules into the existing `docs/spec/lang/product/`, `lang/typing/`, `lang/reflection/` and `universe/collection/` owners as applicable. Keep `type.tuple` and related registry laws linked. Review TDR amendments and supersession edges under `docs/decisions/`, preserving unrelated central rulings.
4. Promote verified representation, VM and artifact mechanisms into `docs/spec/arch/data-representation/`, `arch/vm/` and compiler artifact documentation. Close T0233 and retire the draft family only after the final Spec 43 manifest and authority review pass.

### Self-hosted telos-semantic — package promoted, frontend goal open

The [handoff](../../plans/packages/telos-semantic/implementation/HANDOFF.md) cites 133 runtime tests and a facade check for a recorded debug binary. It explicitly leaves S1–S8 reconciliation, differential parity, bounded tracing and deterministic self-analysis open. The [ecosystem gates](../../plans/packages/telos-semantic/implementation/05-self-hosted-ecosystem.md) define G1–G5. The Rust compiler remains the production frontend.

1. Map S1–S8 to source and discriminating tests. Establish decision/derivation agreement with zero proof allocation for decision-only queries, complete conformance authority, canonical purity, and incremental/cold equivalence.
2. Run the certified Rust/Telos differential profile and two fresh normalized self-analysis runs. Record exact inputs and binary/Universe identities. Recheck package and facade on the same generation.
3. Keep self-hosted package API documentation with the package. Promote verified self-hosted mechanisms under a clearly scoped package architecture owner such as `docs/spec/packages/telos-semantic/` if the package API pages cannot own the verified mechanisms, cross-linking `docs/spec/arch/semantic/` for the Rust engine. Do not describe target architecture as production Rust behavior or change language semantics to match the port.
4. Retire the implementation roadmap only when G5 and its recorded package scope pass. Compiler replacement remains a separate decision.

### Ecom — application execution evidence, no new language authority

[Certification](../../plans/packages/ecom/ecom-runtime-certification.md) records 84/84 runtime tests on the audited debug binary, 84/84 on an older release binary and three benchmark registrations. The default debug stress timeout required an unbounded retry. The same record leaves exact-head release, tracked Universe runtime admission, A-P03/A-P05/A-P10, hostile A-N13/N14/N16/N18, and specific Dynamic specialization assertions open. The patch plans describe historical implementation contracts.

1. Add the exact provenance and hostile fixtures and Dynamic assertions at the owning semantic/artifact/runtime layers. Preserve fail-closed validation and genuine conflict tests.
2. Build matched debug/release hosts and compatible Universe artifacts from the same frozen inputs. Run focused tests, source-denied admission and the full Ecom catalog. Record release artifact profile and distinguish compilation from benchmark execution timing.
3. Keep Ecom domain behavior in `examples/ecom/` and its certification record. Promote only verified general mechanisms into the existing semantic, VM and `docs/spec/compiler/telosc.md` owners. Ecom examples do not define language rules.
4. Mark Patch 2/3 plans historical with links to the final qualification record. Preserve open host/semantic obligations under their actual owners until they pass.

## Common retirement procedure

1. Freeze the relevant source, including dirty and untracked inputs, and record toolchain, binaries, Universe and dependency digests. Preserve unrelated work.
2. Create a clause-to-owner and gate-to-receipt ledger. Resolve contradictions with existing accepted owners and record decisions. Keep proposals, implementation status and language authority distinct.
3. Promote and review canonical pages and index links. Record source ownership, tests, limitations and verification provenance for architecture pages. Validate registry references and documentation links.
4. Update the owning ticket and workflow indexes. Keep historical implementation evidence under `docs/workflow/logs/planning/` and retain decision history with its owning record. Move retired architecture designs to `docs/implementation-spec/architecture-history/` where appropriate. Use `docs/work/history/buildwork/` for proposal history that belongs to that corpus. Keep active blockers in `docs/workflow/`. Preserve IDs, raw receipts and incoming links or redirects.
5. Retire duplicate copies only after checking references and unique content. Use the accepted/retired decision registry rules for TDRs. Archive and release approval are separate from Git branch promotion.

## Current verification

See the following section for the bounded checks performed during this review. Existing binaries were used with isolated target and Universe-state paths and offline mode. Their results are observations of the current source through those binaries, not fresh-build certification.

| Check | Result |
| --- | --- |
| CLI package check | Exit 0, no errors |
| CLI `dispatcher_test` | Exit 1, 34 passed and 2 failed. The failures reported “class method resolves separately” and “exactly one invocation”. |
| Self-hosted semantic package check | Exit 0, no errors |
| Self-hosted semantic runtime tests | Timed out after 150 seconds with no captured result. No pass count established. |
| `packages/telos` facade check | Exit 0, no errors |
| Ecom library runtime tests | Exit 1 during lowering with `UnknownType(InferenceBlocked)`. No test cases ran. |
| Existing core test binary, `console_intrinsic::tests::` | 8 passed, 0 failed. Build revision was not established. |
| Type registry validator | Passed, 23 specifications, 408 laws, 0 dangling references. This checks registry consistency, not compiler conformance. |

Raw outputs are in [the evidence directory](2026-12-23-six-plan-evidence/). The semantic runtime log is empty because the process timed out before producing output. The package commands used `target/debug/archon`, `--toolchain . --offline -j 2`, separate temporary `--target-dir` paths, and temporary `TELOS_UNIVERSE_STATE` and `TELOS_UNIVERSE_ARTIFACT` paths. Archon also wrote ignored dependency build outputs under package `.telos/build` directories. The test selectors were `--test dispatcher_test` for CLI and `--lib` for Ecom. The semantic runtime command used `archon test` with its package manifest and no target selector.

The Archon binary SHA-256 was `40e08cf8699256198dd622a5b8321ee8cdaed544c2597985adadaa850b0710dd`. The core test binary was `/Users/altunhasanli/telos-lang/.build/target/debug/deps/telos_core-52412bd03219ba01`, SHA-256 `e353b80d7e4adbb082f1788edbd7b52ec9abc21830c4591a82d5d288b1986dd0`, run with `console_intrinsic::tests:: --test-threads=1`. The checkout's tracked Universe file had SHA-256 `13790e5bac394e83f50a4aee71a16248235889000bbf09d3dc2240f44b17b423`. Live-Universe mode does not establish admission of that file. The CLI and Ecom failures need reproduction with a coherent current build before their causes can be attributed.

### Reproduction

The package checks used the following commands with the environment and paths described above. Substitute a fresh temporary directory for `$review` when rerunning.

~~~sh
export TELOS_UNIVERSE_STATE="$review/state"
export TELOS_UNIVERSE_ARTIFACT="$review/universe.telosc"
target/debug/archon check --manifest-path packages/cli/Archon.toml --toolchain . --offline --target-dir "$review/cli-check" -j 2
target/debug/archon test --manifest-path packages/cli/Archon.toml --test dispatcher_test --toolchain . --offline --target-dir "$review/cli-dispatcher" -j 2
target/debug/archon check --manifest-path packages/telos-semantic/Archon.toml --toolchain . --offline --target-dir "$review/semantic-check" -j 2
target/debug/archon test --manifest-path packages/telos-semantic/Archon.toml --toolchain . --offline --target-dir "$review/semantic-runtime" -j 2
target/debug/archon check --manifest-path packages/telos/Archon.toml --toolchain . --offline --target-dir "$review/facade-check" -j 2
target/debug/archon test --manifest-path examples/ecom/Archon.toml --lib --toolchain . --offline --target-dir "$review/ecom-runtime" -j 2
~~~

The semantic runtime command was stopped at 150 seconds in this review. The other commands completed. A fresh-build run is needed for a release decision.
