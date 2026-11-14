# Telos browser system

## Intent

Build a standalone browser application for exploring Telos packages and running code in explicit sessions. A user should be able to choose a validated package environment, browse its modules and declarations, inspect class and metaclass relationships, query published semantic products, run Telos cells, and inspect live objects and types.

The package browser and the running VM answer different questions. Package declarations and type relations come from compiler-owned semantic snapshots or validated artifact products. Live classes and objects come from the selected session's VM. The UI must show which source answered each query.

## Existing pieces

- `apps/telos-docs` renders package and module pages, declaration details, a class/metaclass graph, a type lattice, and trait relationships from schema-2 documentation bundles. The bundle is imported at build time.
- `telos-repl` executes persistent cells and captures a small runtime snapshot for completion. It has no browser API or general live-class browser.
- `SemanticSnapshot` publishes canonical declaration, hierarchy, member, signature, module, and editor products. `QueryImageV4` records reusable query roots and dependency fingerprints; it is not a standalone semantic database.
- The class model defines canonical class identity. Class and metaclass inheritance, proper-type subtyping, trait conformance, and reified type values remain distinct. Runtime typing queries have explicit capability and outcome contracts.
- Implementation work is in the `next` worktree. Rust packages, including `telos-core` and `telos-semantic`, are read-only while the parallel runtime bring-up proceeds.

## Goals

1. Create `apps/telos-system` as a standalone browser app for live Telos sessions.
2. Let a user create a session from packages offered by a validated host environment.
3. Browse package/module/declaration data and the class tower without executing source initializers.
4. Offer typed semantic and artifact-product queries without introducing a parallel type or identity model.
5. Run Telos code only after an explicit user action, retain the session state, and show results and diagnostics.
6. Inspect live objects and loaded classes through read-only runtime snapshots, including their actual class and metaclass relationships.
7. Keep static documentation builds and routes working without a live session host.

## Non-goals

- Changing Telos language semantics, VM representation, package resolution, or the runtime typing API.
- Editing or reopening classes through the browser. Telos classes are closed; a later declaration may shadow a binding but does not mutate existing class identity.
- Loading modules just to populate a browser tree. Source initialization may execute code.
- Inventing a query language, SQL layer, or browser-owned semantic cache.
- Treating a runtime class as proof of erased generic arguments or a static type judgment.

## Approaches

### Create a separate `apps/telos-system` app — selected

Create a standalone React/TanStack app with its own session shell, browser routes, and local API client. Use the existing docs app as a reference for package and graph behavior, but keep its static documentation build independent. Render only compiler/artifact products returned by the host; the new app must not import its own semantic truth from the docs app's compile-time bundle.

This gives the live system a separate build and runtime lifecycle. Its package browser must still use canonical identities and compiler-published graph edges.

### Add a System workspace to `apps/telos-docs`

This would reuse existing package and graph UI, but would mix a live local session client into the static documentation app and its compile-time bundle model. It does not match the requested app separation.

### Keep the existing artifact-only browser

This reuses the current app without a runtime host, but cannot create sessions, evaluate cells, or inspect live objects. It does not meet the requested behavior.

The separate `apps/telos-system` app is the chosen approach. `apps/telos-docs` remains the static artifact browser.

## Product shape

The System workspace has four linked areas:

- Environment: create a session from package choices supplied by the host and show each selected package identity.
- Browser: navigate packages, modules, declarations, members, and published semantic relations. Keep the object-model, type-lattice, and trait graph modes separate.
- Queries: choose typed operations such as declaration lookup, member lookup, relation checks, conformance, and artifact-product inspection. Preserve result outcomes such as `Unknown`, `Unavailable`, `Blocked`, `Cancelled`, and `BudgetExceeded`.
- Code and live objects: submit cells explicitly, retain results and diagnostics, and browse values and loaded classes from the active VM session. Browsing must not invoke user getters or methods.

The package browser may show declarations that are not loaded in the VM. The live-object browser may show classes and instances created by evaluation. The interface must label these origins and must not merge their identities by name alone.

## Architecture and ownership

`apps/telos-system` owns browser navigation, URL state, rendering, interaction, accessibility, and a narrow versioned `SystemApi` client. The client validates JSON at the boundary and presents loading, disconnected, and error states. Its API path is `/_telos/system/v1/`; the existing `/api/$symbol` route in `apps/telos-docs` is unaffected.

In live mode, the local Telos host serves the browser assets and JSON API from one loopback origin. Use REST for the initial contract; the UI does not need a WebSocket. Reserve `/_telos/system/v1/` for these operations:

- `GET environments` lists package choices already validated by the host.
- `POST sessions` creates a session from an explicit environment and package selection.
- `GET sessions/{id}/browser` returns package/module/declaration browsing data and a snapshot version.
- `POST sessions/{id}/queries` runs one tagged semantic or artifact-product query.
- `POST sessions/{id}/cells` evaluates one explicit source cell and returns its outcome and the new runtime version.
- `GET sessions/{id}/runtime` returns the current read-only live-object and loaded-class snapshot.
- `DELETE sessions/{id}` closes a session.

Every query and runtime response is tied to a snapshot or runtime version. Query inputs and outputs use tagged JSON variants, not display strings. Session creation accepts host-issued package identity keys; the browser never sends a filesystem path or assembles dependency authority. The host validates the chosen package closure.

The frontend owns the matching TypeScript/Zod schema and client. The host is the wire-protocol producer and must implement these routes and payloads. The browser slice includes the session, query, evaluation, and inspection controls; without a host, it presents a disconnected state instead of sample results.

The local host owns session creation, exact environment composition, the VM, cell ordering, runtime reflection authority, and session lifetime. Package choices come from a validated host catalog; the browser does not scan arbitrary paths, resolve dependencies, or invent package identity. The API must be same-origin and bound to loopback for session mode. It must validate `Host` and `Origin`, avoid wildcard CORS, and protect session creation and cell evaluation.

Semantic queries consume canonical semantic products. Artifact presentation data may supply the published package graph. The persisted query image may identify reusable products and dependencies, but it is not itself the class catalog. A class dossier uses stable declaration identity and compiler-published hierarchy/member/signature facts. Live object inspection uses session-scoped runtime identity and must not claim static generic information that runtime representation does not retain.

Evaluation is the only browser action that executes Telos code. It is never triggered by typing, search, graph selection, hover, or inspection. Read-only browsing does not initialize source modules.

## Implementation boundary for this work

The first implementation slice is browser-side TypeScript/React work in `apps/telos-system`, plus its frontend API schema and client. Do not modify Rust source or generated artifacts in the `next` worktree. Do not invent mock semantic or runtime facts to make an unavailable host appear connected. Until a compatible API is available, the app shows an honest disconnected state and `apps/telos-docs` remains unchanged.

The live service and its Rust ownership are a separate implementation slice. The UI contract must be reconciled with that service before claiming full session support.

## Acceptance

- Static documentation routes continue to render from the compiled schema-2 bundle.
- The System workspace provides an accessible session/environment flow and uses only package choices supplied by the host.
- Package browsing uses compiler/artifact products and displays class/metaclass, type, trait, module, and declaration views without source execution.
- Query results preserve semantic identity and explicit uncertainty/outcome categories; no display-string or debug-string parsing supplies semantic truth.
- Cell evaluation is an explicit action; result, diagnostic, and session state are displayed separately.
- Live objects and loaded classes are clearly session-scoped and inspected without invoking user code during browsing.
- A missing host or failed request is presented as disconnected/error state, never replaced with fabricated success data.
- No Rust package or generated artifact is modified by the browser implementation slice.

## Open integration dependency

The current repository has no browser session API. The UI can define and validate its client boundary, but session creation, package composition, semantic queries, evaluation, and live reflection require a compatible host implementation. The browser slice must stop short of claiming those behaviors until that API exists and is verified.
