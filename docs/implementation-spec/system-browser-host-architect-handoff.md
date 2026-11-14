# Telos System host: architect handoff

## Purpose

Plan `CLIT003.C2`: the local host that connects `apps/telos-system` to real Telos packages, semantic facts, cell results, and runtime data. This document records the current contract and repository evidence so the architect can write a patch-grade plan without rediscovering the browser work.

This is a planning handoff. It does not implement the host, revise the frontend contract, or mark `CLIT003.C2` started. The immediate output should be an architecture decision and a bounded plan that names the owning layer for each operation, reconciles the plan with live interfaces, and gives implementers clear verification gates.

## Repository state and constraints

Prepared in the `next` worktree at `7aa51ddecf91a59a47ff2988f5f390bb3c20f7d3`. The shared worktree has many uncommitted changes, including changes under `telos-core` and `telos-semantic`. Treat the revision as a reference point, not a clean baseline. Recheck mutable source before finalizing a plan, preserve other work, and do not overwrite or revert it.

`CLIT003.C1` is complete as a frontend checkpoint. `CLIT003.C2` is deferred and not started. Repository search found no implementation of `/_telos/system/v1/` outside the frontend and its documentation. The browser therefore reports an unavailable host; it does not show fabricated package or runtime data.

The user has restricted the current work: do not modify essential Rust code, and keep all operations in `telos-core` and `telos-semantic` read-only while another implementation brings up the runtime and Universe. The architect may inspect these packages and identify the integration work, but the resulting plan must preserve this boundary until the user authorizes host implementation. Do not alter generated artifacts as a shortcut.

## Existing product contract

The TypeScript schemas and client in [`apps/telos-system/src/lib/system-api.ts`](../../apps/telos-system/src/lib/system-api.ts) are the browser-side contract. All routes use the same-origin base `/_telos/system/v1/`.

| Operation | Route | Request | Response |
|---|---|---|---|
| List available environments | `GET environments` | none | Environment catalog with host-issued package identity keys |
| Create a session | `POST sessions` | Environment ID and selected package identity keys | Opaque session ID, environment ID, selected keys |
| Read static browser data | `GET sessions/{id}/browser` | none | Versioned packages, modules, declarations, members, signatures, and relation edges |
| Run a query | `POST sessions/{id}/queries` | Tagged semantic or artifact-product query | Tagged result or outcome, tied to a semantic snapshot version |
| Evaluate one cell | `POST sessions/{id}/cells` | Source text | Succeeded, failed, cancelled, or budget-exceeded outcome; diagnostics and runtime version |
| Read live runtime state | `GET sessions/{id}/runtime` | none | Runtime version, loaded classes, and objects with own data slots |
| Close a session | `DELETE sessions/{id}` | none | Empty response or JSON body accepted by the client |

The Zod schemas are strict objects. A host response with unrecognized fields or an invalid discriminant fails protocol validation. The host must produce the wire shapes or propose a coordinated contract amendment; it must not silently return display strings where the browser expects semantic identity.

### Contract details that constrain the host

- Package, module, declaration, member, and artifact-product keys have distinct opaque host-issued types. Session IDs are opaque path segments. Runtime object/class keys use a separate session-scoped identity type.
- A `BrowserSnapshot` carries one `snapshotVersion`. Its relation kinds distinguish containment, class and metaclass inheritance, metaclass-of, instance-of, proper subtype, trait conformance/refinement/requirements/implementation, and member override. Do not collapse these into one generic inheritance edge.
- Members include canonical owner, package/module identities, kind, and a structured callable or field signature. In the semantic layer, a source callable is identified by owner, dispatch side, exact selector, and a local disambiguator when several source callables contribute typed arms; a field is identified by owner, side, and name. The host key hides this encoding, but it must preserve the full identity. Type text is for display. References, evidence, and the tagged known/unknown/dynamic cases carry meaning.
- The current type fact DTO contains display text, declaration references, and evidence; it does not expose a portable structural type graph. The artifact presentation product can contain a type graph, but its node references are graph-local, not semantic identities. The plan must decide whether class/type relations and signature summaries satisfy the intended browser slice or whether generic type expressions, arguments, and constraints need a coordinated wire-contract extension.
- Semantic queries cover declaration lookup, member lookup, relation checks, and conformance checks. Artifact queries inspect a product selected by host-issued package/product identity. Results preserve `known`, `unknown`, `unavailable`, `blocked`, `cancelled`, and `budgetExceeded` outcomes and include the snapshot version.
- Cell diagnostics carry severity, code, message, and optional source range. The cell response includes a runtime version on every outcome. The plan must define how versions advance when evaluation fails, is cancelled, or exceeds a budget.
- Runtime snapshots expose loaded classes and object own data slots. Object references are links by runtime identity; values can be scalar, reference, or truncated. A class may optionally link to a static declaration identity, but the two identities remain distinct.
- Browser inspection must not execute package initializers, getters, or methods. Submitting a cell is an explicit user action and the only browser operation that evaluates Telos code.

The existing [system browser design](system-browser-design.md) also requires loopback-only serving in live mode, validation of `Host` and `Origin`, no wildcard CORS, and safeguards around session creation and cell evaluation. A separately published static app is not the local host; it cannot claim a local session and currently shows the unavailable-host state.

## Current implementation map

| Concern | Existing owner or candidate | What it supplies | Gap for this host |
|---|---|---|---|
| Browser UI and DTO validation | `apps/telos-system` | Session, query, cell, and runtime views; strict schemas; same-origin `FetchSystemApi` | No compatible server implementation |
| Persistent interactive evaluation | `telos-repl/src/repl.rs`, `ReplSession` | A retained VM/module/context, ordered cell history, and `eval` on the same session | The current result is a small `CellOutcome`; parse/compile/runtime diagnostics are rendered to stderr rather than returned as structured DTOs. Its initialization and package composition do not yet establish the browser's exact environment contract. |
| REPL completion snapshot | `telos-repl/src/snapshot.rs`, `ReplSnapshot` | Globals mapped to classes, class names, and inherited member summaries for completion | It is not a catalog of all live objects or own data slots, nor the complete class/metaclass and typed semantic browser snapshot. |
| Static semantic facts | `telos-semantic::SemanticSnapshot` | Immutable published declaration surfaces, callable and field signatures, type hierarchy, traits/conformance, module products, diagnostics, and related products | The host needs a read-only projection into stable browser DTOs and explicit handling of partial/unavailable facts. The architecture must use canonical products instead of reconstructing them from names or source strings. |
| Persisted query evidence | `telos-compiler-artifact::query::QueryImageV4` | Supported query roots and dependency evidence used for reuse/provenance | It is not a standalone declaration or class catalog. It cannot directly satisfy the browser snapshot endpoint. |
| CLI entry points | `telos-cli` and `telos-repl` | Existing command dispatch and developer/run paths | The developer command creates a VM for a command run; it is not a browser session manager or HTTP server. Whether to extend a current executable or create a host entry point is an architectural choice. |
| VM runtime state | `telos-core` VM and heap | Runtime class/metaclass links and object storage live in a VM | The browser-safe projection, identity lifetime, rooting, and non-dispatching reads must be established without changing core during the current restriction. |

One inspection trap matters for the runtime endpoint: `ValueExt::to_string_guarded` in the REPL intentionally sends `toString`. It is a cell echo behavior, not a passive reflection primitive. The runtime browser must read raw object/class/storage state through an approved read-only path and must not call it while listing values.

These are findings from the shared working-tree snapshot. In particular, the Rust paths above are concurrently modified. The implementation plan must verify their current signatures and behavior again before relying on them.

## Decisions the architect must settle

The handoff deliberately does not choose a host crate or rewrite Rust APIs. Resolve the following questions in the architecture and plan.

### 1. Process and serving model

- Which executable owns the loopback listener and session manager: an extension to an existing CLI/REPL, a new host binary, or another existing owner?
- How does the host serve the built `apps/telos-system` assets from the same origin as the API? Define the development path as well as the local production/install path. The current Vite app uses port `3001`; its API client is bound to the page origin.
- Which startup/shutdown signals and browser launch behavior are part of this checkpoint, if any?

Select the smallest host boundary that can own listener security, static assets, session state, and API routing without putting HTTP concerns in semantic authority or VM internals.

### 2. Environment catalog and package composition

- What repository/project inputs make an environment available, and how are package choices discovered and validated?
- What exactly does a selected package set mean: requested roots, full resolved closure, or both? How are identity keys scoped to a catalog generation and how are stale keys rejected?
- Where do source packages, the Universe package, and compiled/artifact packages enter the environment? How are version conflicts, missing dependencies, and invalid packages reported?
- Can a semantic snapshot be built for that exact closure without executing module initialization? Distinguish static package preparation from VM startup and module loading.

The browser must never pass filesystem paths or calculate dependency closure. The host validates both selected keys and their dependency authority.

### 3. Static browser snapshot and query projection

- Name the canonical producer for each DTO field: packages/modules, declarations, class and metaclass facts, signatures, trait relations, override relations, and artifact products.
- Determine how source-backed analysis and validated artifacts contribute, including incomplete semantic snapshots and source-free artifact cases.
- Specify canonical identity conversion, version formation, and cache invalidation. Keep local snapshot type IDs and VM handles from becoming durable browser identities.
- Decide whether the initial full `BrowserSnapshot` is adequate for expected package sizes or whether the API contract needs pagination. Do not add pagination preemptively; use package size and measured serialization as evidence.
- Check whether the UI needs to navigate structured generic types, aliases, constraints, and type arguments. If it does, define a portable type-graph projection and map graph-local references to stable per-snapshot references without presenting those references as declaration identities.
- Map each query variant to an owning canonical query/product and preserve unknown/unavailable/blocked/cancelled/budget outcomes rather than turning them into false/empty results.
- Use the stored-property product for backing storage/accessor relationships where needed; do not derive them from a property's spelling. Treat `QueryImageV4` only as reuse/provenance evidence.

The plan should include a field-to-producer table and show how every displayed relation gets its authority. Existing `apps/telos-docs` rendering can inform layout and graph behavior, but its build-time documentation bundle is not a live semantic source for this host.

### 4. Persistent session and cell evaluation

- Define the relationship between a host session and `ReplSession` or another VM owner. Establish exactly how the selected package set is made available to each cell.
- Preserve cell ordering and state across requests. Specify what survives a failed cell, how cell history works, and whether a retry can execute a cell twice.
- Convert syntax/compiler/runtime outcomes into structured diagnostics without losing error codes, ranges, severity, or causal detail. Do not depend on parsing terminal-rendered diagnostics after the fact if an owning API can return structured values.
- Define output conversion for a cell result. Distinguish a safe data summary from a display operation that sends user code such as `toString`.
- Tie cell completion and runtime snapshots to a well-defined runtime version. Bound source size, execution time/steps, memory, and concurrent sessions; explain cancellation and budget outcomes.

The UI client has no idempotency token or explicit snapshot precondition on cell/query requests. Decide whether serialization by session is sufficient, whether the protocol needs request/version tokens, and what the browser should do after a network timeout whose cell outcome is unknown.

### 5. Runtime reflection, identity, and lifetime

- Define what `GET runtime` includes: session globals, reachable objects, all heap objects, or another bounded set. The schema permits objects and loaded classes but does not define the root set or traversal policy.
- Decide how own data slots are distinguished from inherited fields, computed properties, static fields, internal VM objects, and unavailable values. Use only raw storage inspection for this endpoint.
- Specify cycle handling, reference identity, truncation, ordering, maximum graph size, and how snapshots avoid exposing unstable heap handles.
- Establish how a runtime class maps, when possible, to a canonical static declaration identity. Do not infer identity from a class name. A VM class does not prove erased generic arguments or a static type judgment.
- Review rooting and garbage collection: snapshot traversal must not hold invalid VM handles or race cell evaluation/session disposal.

If safe object layout reads, roots, GC stability, or identity lifetime require a material core change, stop at the plan boundary and get user authorization; do not implement a workaround in an HTTP adapter.

### 6. Request ordering, resource ownership, and cleanup

- Choose the session concurrency model based on actual VM `Send`/`Sync` and reentrancy properties. Serialize mutating operations for a VM; define whether static queries and runtime snapshots can overlap evaluation.
- Specify idle expiry, explicit close behavior, cleanup on browser exit, memory/resource limits, and shutdown behavior.
- Define monotonicity and meaning of `snapshotVersion` and `runtimeVersion`, including how snapshots relate to each other when a cell changes live state but not static package facts.
- Bound simultaneous session creation, active sessions, query work, and serialization sizes. Preserve cancellation and budget-exceeded as distinct outcomes.

Avoid designing a distributed service, database, or background job queue unless measured host requirements demand one. The current contract is a local single-origin browser host.

### 7. Local browser security

- Bind only to loopback. Validate the request `Host` against the actual bound address and reject hostile or mismatched `Origin` values, including DNS-rebinding cases.
- Do not enable wildcard CORS. Require the expected same-origin request context for mutations and apply a concrete CSRF defense to session creation, evaluation, and deletion.
- Treat an opaque session ID as a locator, not automatically as authorization. Decide whether an additional host-owned secret/cookie or equivalent browser-bound mechanism is required.
- Prevent path traversal and origin confusion in static asset routing. Keep API routes outside static fallback behavior.
- Define the capability boundary for executed Telos code. A local browser action authorizes evaluation by the user, but web content must not gain an unreviewed path to cause that action or reuse an existing session.

Record the threat model and mitigations in the plan. Do not make the local listener reachable on LAN interfaces for convenience.

## Fixed invariants for the plan

1. The compiler/semantic layer owns static declarations, type relations, member identity, signatures, and published query facts. The VM owns live session state. The browser renders returned facts and does not create a parallel semantic model.
2. Static browsing does not initialize modules or run user code. Runtime inspection does not invoke getters or methods.
3. Class inheritance, metaclass inheritance, metaclass-of, instance-of, proper subtyping, trait relations, and member overrides remain distinct.
4. Static identities are canonical and host-issued. Runtime identities are separate and scoped to a live session. A display name or path is never identity authority.
5. Each semantic query result identifies the snapshot that answered it. Each runtime result identifies the runtime version it reflects.
6. Evaluation requires an explicit cell request and is stateful within one session. Session ordering, failure behavior, and resource bounds are part of the host contract.
7. Missing or partial evidence remains explicit. Do not convert `Unknown`, `Unavailable`, `Blocked`, `Cancelled`, or `BudgetExceeded` into a negative semantic fact.
8. The frontend's strict DTO schema is the starting wire contract. Amend it only with a coordinated, reviewed change to frontend and host.
9. `apps/telos-docs` remains an independent static artifact browser.
10. Until the user changes the current restriction, `telos-core`, `telos-semantic`, and generated artifacts stay read-only.

## Shortcuts the plan must rule out

- Returning fixture data or a fake connected state when the host is unavailable.
- Treating names, source paths, object debug output, or display type strings as canonical identities or formal semantic evidence.
- Using `QueryImageV4` as a declaration catalog.
- Loading source modules just to populate package, declaration, or graph panels.
- Rebuilding type/member/relation truth in the HTTP layer from parsed source or browser labels.
- Reflecting objects by invoking methods, getters, or `toString`.
- Creating a fresh VM per cell when the session contract requires persistent state.
- Exposing VM heap handles as stable API IDs.
- Running cells concurrently on one mutable VM without an established safe execution model.
- Binding to all interfaces, allowing wildcard CORS, or treating a guessable session ID as sufficient request authorization.
- Expanding into semantic or VM implementation before the user lifts the read-only boundary.

## Required output from the architect

Produce a proposed `CLIT003.C2` plan, not an implementation patch. The plan should:

1. State the acceptance objective and make explicit whether it closes the complete browser flow or stages an initial supported subset.
2. Re-read the current browser schemas, CLIT003 status/checkpoint records, relevant REPL/CLI interfaces, package/environment loaders, semantic snapshot builders, artifact validators, VM heap APIs, and applicable security conventions. Separate verified source facts from assumptions.
3. Choose the host process/entry point and asset-serving model, with explicit reasons and deployment behavior.
4. Map every API operation and DTO field to an owner and producer. Identify required frontend contract changes before implementation begins.
5. Specify session identity, environment closure, snapshot versions, request ordering, concurrency, cancellation/budgets, cleanup, and runtime inspection boundaries.
6. Define the local threat model and route-by-route security checks.
7. Decompose work by ownership, keeping HTTP/DTO projection out of semantic and VM authority. Respect the current no-Rust implementation restriction unless the user explicitly changes it.
8. Name discriminating proof for environment validation, static browsing without module execution, typed query outcomes, persistent cells/diagnostics, raw runtime inspection, version changes, ordering, and security. Do not run broad suites by default.
9. List material unknowns and stop/escalation conditions. In particular, escalate any need to change VM rooting/GC, runtime identity, semantic ownership, or accepted language behavior.
10. Keep `CLIT003.C2` marked deferred until there is an authorized implementation plan and its starting baseline is recorded.

## Evidence index

- Program ledger: [`PROGRAM.md`](../implementation/CLIT003-telos-system-browser/PROGRAM.md) records scope, ownership, and checkpoint status.
- Current status: [`STATUS.md`](../implementation/CLIT003-telos-system-browser/STATUS.md) records C1/C2 completion and verification classifications.
- Completed frontend checkpoint: [`CHECKPOINT.md`](../implementation/CLIT003-telos-system-browser/C1-standalone-system-app/CHECKPOINT.md) records the browser boundary and durable invariants.
- Predecessor handoff: [`CLIT003.C1.P1-handoff.md`](../implementation/CLIT003-telos-system-browser/C1-standalone-system-app/CLIT003.C1.P1-handoff.md) lists the intended routes.
- Product and security decisions: [`system-browser-design.md`](system-browser-design.md) records the API boundary, security requirements, and acceptance.
- Browser wire types and methods: [`system-api.ts`](../../apps/telos-system/src/lib/system-api.ts) contains the authoritative current frontend schemas.
- REPL session behavior: [`repl.rs`](../../telos-repl/src/repl.rs) shows current evaluation state; recheck because the worktree is shared and modified.
- REPL completion state: [`snapshot.rs`](../../telos-repl/src/snapshot.rs) is not the browser runtime reflection contract.
- Semantic snapshot: [`snapshot.rs`](../../telos-semantic/src/snapshot.rs) shows current compiler-owned products; recheck before planning a consumer.
- Artifact query evidence: [`query.rs`](../../telos-compiler-artifact/src/query.rs) defines `QueryImageV4` query roots and dependencies.
- Semantic identities: [`identity.rs`](../../telos-semantic/src/identity.rs) defines source-callable and field identity; preserve typed-arm disambiguation.
- Artifact presentation types: [`presentation.rs`](../../telos-compiler-artifact/src/presentation.rs) defines the optional portable signature type graph and marks its node references graph-local.

This handoff was prepared from repository inspection only. No build, test, or Rust command was run for it. `CLIT003.C2` remains `DEFERRED / NOT_STARTED / UNVERIFIED` until its checkpoint owner records an authorized plan and implementation state.
