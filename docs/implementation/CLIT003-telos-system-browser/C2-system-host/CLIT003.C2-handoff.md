---
id: CLIT003.C2-handoff
checkpoint: CLIT003.C2
program: CLIT003
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# CLIT003.C2 Handoff — System Host Backend (`next` worktree)

## 1. Where Things Stand

All implementation patches for `CLIT003.C2` (Patches 1–9) have been written and compile cleanly under `RUSTFLAGS='' cargo +nightly-2026-07-10 check -p archon --all-targets`. The remaining work is **Patch 10** (`archon/tests/system_host.rs`), behavioral verification of Patches 6/7/8/9, and updating `CLIT003` status records once tests pass.

Worktree location: `/Users/altunhasanli/telos-lang/.worktrees/next` (branch `next`).

> [!IMPORTANT]
> The checkout contains pre-existing dirty/untracked WIP changes unrelated to `CLIT003.C2` (`telos-ast/`, `telos-semantic/`, `packages/universe/`, `packages/weave/`, `docs/work/history/buildwork/`, `docs/spec/`, `artifacts/universe.telosc`, `telos-core/src/method/object.rs` adding `MethodKind::ProxyStub`). Do **not** revert, format, or reset unrelated files.

---

## 2. Reference Plans & Specifications

- **Primary Patch Plan**: [CLIT003.C2-system-host-patch-grade-implementation-plan.md](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/implementation-spec/system-browser/CLIT003.C2-system-host-patch-grade-implementation-plan.md)
- **System Browser Design**: [system-browser-design.md](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/implementation-spec/system-browser/system-browser-design.md)
- **Architect Handoff**: [system-browser-host-architect-handoff.md](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/implementation-spec/system-browser/system-browser-host-architect-handoff.md)
- **Host/Browser Architecture**: [system-host-browser-architecture.md](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/implementation-spec/system-browser/system-host-browser-architecture.md)
- **Backend Implementation Spec**: [system-host-backend-implementation.md](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/implementation-spec/system-browser/system-host-backend-implementation.md)
- **Protocol, Session & Runtime Spec**: [system-protocol-session-runtime.md](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/implementation-spec/system-browser/system-protocol-session-runtime.md)
- **Program Tracking**: [PROGRAM.md](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/implementation/CLIT003-telos-system-browser/PROGRAM.md), [STATUS.md](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/implementation/CLIT003-telos-system-browser/STATUS.md), and [CHECKPOINT.md](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/implementation/CLIT003-telos-system-browser/C2-system-host/CHECKPOINT.md)

---

## 3. Code Inventory by Patch

### Patch 1 — Frontend Wire Alignment (`apps/telos-system/`)
- [system-api.ts](file:///Users/altunhasanli/telos-lang/.worktrees/next/apps/telos-system/src/lib/system-api.ts): Updated API client (`FetchSystemApi`), `POST /_telos/system/v1/sessions` status expectations, and response schemas.
- [vite.config.ts](file:///Users/altunhasanli/telos-lang/.worktrees/next/apps/telos-system/vite.config.ts): Dev proxy configuration for `/_telos/system`.
- [app.tsx](file:///Users/altunhasanli/telos-lang/.worktrees/next/apps/telos-system/src/app.tsx): Wired session creation/runtime/query/browser panels to the host contract.
- Prebuilt SPA output already exists at `apps/telos-system/dist/index.html`. Re-verify with `corepack pnpm --dir apps/telos-system typecheck && corepack pnpm --dir apps/telos-system build` before delivery.

### Patch 2 & Patch 3 — Archon Session Opening & Non-Executing Package Analysis
- [project_session.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/project_session.rs): Reusable `ProjectContext` and `open_project_context_with_details` extracted from CLI commands.
- [cli.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/cli.rs): Uses `ProjectContext`, adds `Command::System(SystemArgs)` (lines 151–152, 753–795, 1216) delegating to `crate::system::run_system_command`.
- [build.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/build.rs): Added `Builder::analyze` calling `telos_core::toolchain::analyze_package` so system sessions compile and typecheck package closures without booting a VM or running package initializers.
- [package_executable.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/modules/package_executable.rs), [execute.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/toolchain/execute.rs), [mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/toolchain/mod.rs): Expose `analyze_package`.

### Patch 4 — Semantic API Surface Functions & Static Constants
- [api_surface.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-semantic/src/api_surface.rs): Projects module functions (`PortableApiEntityRefV1::Callable`) and static constants (`PortableApiEntityRefV1::ModuleBinding`) alongside declarations and metaclasses.
- [documentation.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-semantic/tests/semantic/documentation.rs): Added regression test `api_surface_projects_module_functions_and_constants` (passed when run immediately after Patch 4; re-run at final gate).

### Patch 6 — Shared `telos-interactive` + Thin `telos-repl`
- [Cargo.toml](file:///Users/altunhasanli/telos-lang/.worktrees/next/Cargo.toml): Added `"telos-interactive"` workspace member.
- [lib.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-interactive/src/lib.rs), [cell.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-interactive/src/cell.rs) (`CellOutcome`), [diagnostic.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-interactive/src/diagnostic.rs) (`InteractiveFailure`), [session.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-interactive/src/session.rs) (`InteractiveSession`).
- [repl.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-repl/src/repl.rs): Refactored `ReplSession` to wrap `pub inner: InteractiveSession` with `Deref`/`DerefMut`.

### Patch 7 — Cooperative VM Execution Control & Passive Class Visitor
- [execution_control.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/vm/execution_control.rs): `ExecutionBudget`, `ExecutionCancellation`, `ExecutionControl`.
- [error.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/error.rs): Added `VmResourceTermination` (`Cancelled`, `StepBudgetExceeded`, `AllocationBudgetExceeded`, `DeadlineExceeded`) and `VmDriveError::Resource(VmResourceTermination)`.
- [mod.rs (heap)](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/heap/mod.rs): Added `live_estimated_bytes`, `estimated_object_bytes`, `live_estimated_bytes()`, and `refresh_live_estimated_bytes()` in `collect()`.
- [mod.rs (vm)](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/vm/mod.rs), [dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/vm/dispatch.rs), [api.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/vm/api.rs), [bootstrap.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/vm/bootstrap.rs), [gc.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/vm/gc.rs), [send.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/vm/send.rs): Cooperative execution checks, `VM::run_cell_quiet`, and `VM::visit_loaded_classes`.
- [vm_execution_control.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/tests/core/vm_execution_control.rs) (registered in [mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/tests/core/mod.rs)): 3 tests covering step budget + VM recovery, cancellation, and allocation budget.

### Patches 5, 8, 9 — `archon::system` Host Server (`archon/src/system/`)
Exported from [lib.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/lib.rs) and configured in [archon/Cargo.toml](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/Cargo.toml):
- [mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/system/mod.rs): `run_system_command` entrypoint for `archon system`.
- [server.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/system/server.rs): Loopback-only (`127.0.0.1`) HTTP/1.1 server (`start_system_server`, `SystemServerHandle`), bounded body reads (`http_body_util::Limited` -> `413 resourceLimit`), strict UUID validation on `POST /cells`, strict JSON 404 on unknown `/_telos/system/v1/*`, SPA fallback otherwise.
- [security.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/system/security.rs): `SecurityPolicy`, `validate_request_headers`, `build_auth_cookie_header` (`HttpOnly; SameSite=Strict`), Host/Origin/Fetch-Metadata/token/Content-Type guards.
- [assets.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/system/assets.rs): `locate_dist_dir`, `serve_static_asset` with path traversal prevention.
- [limits.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/system/limits.rs): `HostLimits` (max sessions, pending cap, idle TTL, body/source caps, cell step/alloc/time budgets, query ops/timeout, runtime snapshot caps).
- [protocol.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/system/protocol.rs): Serde DTOs matching `apps/telos-system/src/lib/system-api.ts`.
- [identity.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/system/identity.rs): `generate_random_token`, `is_valid_session_id`, `is_valid_uuid`, `IdentityBimap<T>`, `StaticIdentityRegistry` (using `ProjectIdentity` for packages), `RuntimeIdentityTable`.
- [catalog.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/system/catalog.rs): `CatalogSourceConfig`, `EnvironmentCatalogState`, `EnvironmentEntry`, `CatalogRootPackage`.
- [static_world.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/system/static_world.rs) & [static_projection.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/system/static_projection.rs): `StaticWorld::build_for_root` (`Builder::analyze`, zero VM/initializer execution), `project_static_browser_snapshot`, `build_artifact_product_payloads`.
- [query.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/system/query.rs): `QueryExecutionBudget`, `execute_query` (checks `expectedSnapshotVersion`, supports declaration/member/relation/artifact queries).
- [runtime_worker.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/system/runtime_worker.rs): Dedicated OS thread owning `InteractiveSession`, `requestId` idempotency cache, conflict/stale-runtime detection, bounded execution.
- [runtime_projection.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/system/runtime_projection.rs): `inspect_runtime_passive` & `project_cell_value_passive` strictly via `VM::visit_loaded_classes` and `Heap::try_get` (never calls `toString`, getters, methods, or `Heap::iter_objects`).
- [session_manager.rs](file:///Users/altunhasanli/telos-lang/.worktrees/next/archon/src/system/session_manager.rs): `SessionManager`, `ActiveSession`, `HostApiError`, staged pending reservation, active cap, idle eviction, clean `DELETE /sessions/:id` worker drop.

---

## 4. Exact Failures / Gaps Observed Right Before Stop

1. **`archon/tests/system_host.rs` has NOT been written yet** (Patch 10).
2. **`cargo check -p archon --all-targets`** exited `0` (all `archon/src/system/*` code compiled cleanly), **but**:
   - `archon` runtime behavior has not yet been tested end-to-end.
   - `telos-repl` focused tests (`repl_session_intelligence`, `repl_imports`) have not been run yet after refactoring `ReplSession` onto `InteractiveSession`.
   - `telos-core --test core vm_execution_control` failed to compile because **two unrelated baseline tests** in `telos-core/tests/core/` fail exhaustive match on pre-existing `MethodKind::ProxyStub`:
     - `telos-core/tests/core/language/compiler/lowering_scenarios.rs:429`
     - `telos-core/tests/core/execution/compiler_authority.rs:64`
     *(Also previously observed: `telos-core --lib` fails in pre-existing `telos-core/src/vm/send.rs:2671`.)*
3. **Code review items worth quick spot-checking while testing `archon/src/system/`**:
   - In `static_projection.rs` lines 139–145 & 208–212: check that metaclass declarations vs class declarations in `StaticIdentityRegistry::declarations` and `member.parent` two-pass resolution behave cleanly under `query.rs` (`memberLookup`, `declarationLookup`, `relationCheck`).
   - Check `runtime_worker.rs` when `InteractiveSession::eval_cell` hits `VmResourceTermination::StepBudgetExceeded` / `AllocationBudgetExceeded`: confirm whether subsequent valid cells continue cleanly (especially stack/frame reset in `VM::run_cell_quiet`).

---

## 5. Step-by-Step Instructions for Next Agent

1. **Create `archon/tests/system_host.rs`** covering Patch 10 via real `start_system_server` on `127.0.0.1:0` and temporary Archon projects (plus a test helper sending raw HTTP/1.1 requests over `TcpStream` so `Host`, `Origin`, `Sec-Fetch-Site`, cookies, malformed paths, and oversized bodies are tested faithfully):
   - Security guards & asset serving: bad `Host` (`403 invalidHost`), foreign/null `Origin` & `Sec-Fetch-Site: cross-site` (`403 forbiddenOrigin`), missing/wrong token (`403`), `GET /` `Set-Cookie` (`HttpOnly; SameSite=Strict`), non-JSON POST (`415`), oversized body (`413 resourceLimit`), unknown `/_telos/system/v1/missing` JSON `404`, path traversal `/assets/../../../etc/passwd` rejected, absent wildcard CORS.
   - Catalog & session lifecycle: `GET /environments`, `replace_catalog` -> stale `environmentId` / `rootPackageIdentityKey` returns `409 staleCatalog`, `max_active_sessions` limit -> `429 resourceLimit`, `DELETE /sessions/:id` -> `204` frees slot and causes subsequent requests to return `404 unknownSession`.
   - Static world & zero initializer execution: package with runtime-failing/side-effectful top-level code (or class initializers) analyzes via `create_session` + `GET /browser` without executing any VM code.
   - Queries: `expectedSnapshotVersion` mismatch -> `409 staleSnapshot`; distinct `classInheritance`, `metaclassInheritance`, `properSubtype`, and `traitConformance` relation checks; declaration/member lookup and artifact product inspection.
   - Cell evaluation, idempotency, conflict & budgets: state progression across cells, `runtimeVersion` mismatch -> `409 staleRuntime`, retry with identical `(requestId, expectedRuntimeVersion, source)` does NOT double-execute stateful mutations, reuse of `requestId` with modified payload -> `409 requestIdConflict`, infinite loop cell -> `200 { outcome: "budgetExceeded" }` and next valid cell still succeeds.
   - Passive runtime inspection: instantiate an object with a side-effecting `toString` / getter method stored in a global, call `GET /runtime`, assert `ownDataSlots` & class links are returned, and assert a subsequent cell confirms the side-effect flag is still `false`; test `runtime_max_objects` / `runtime_max_slots_per_object` truncation flags.
2. **Run focused test verification (serially)**:
   - `RUSTFLAGS='' cargo +nightly-2026-07-10 test --manifest-path /Users/altunhasanli/telos-lang/.worktrees/next/Cargo.toml -p archon --test system_host`
   - `RUSTFLAGS='' cargo +nightly-2026-07-10 test --manifest-path /Users/altunhasanli/telos-lang/.worktrees/next/Cargo.toml -p telos-semantic --test semantic documentation::api_surface_projects_module_functions_and_constants`
   - `RUSTFLAGS='' cargo +nightly-2026-07-10 test --manifest-path /Users/altunhasanli/telos-lang/.worktrees/next/Cargo.toml -p telos-repl --test repl_session_intelligence --test repl_imports`
   - `corepack pnpm --dir /Users/altunhasanli/telos-lang/.worktrees/next/apps/telos-system typecheck && corepack pnpm --dir /Users/altunhasanli/telos-lang/.worktrees/next/apps/telos-system build`
   - *(Note on `vm_execution_control`)*: Unless baseline `MethodKind::ProxyStub` exhaustive matches in `telos-core/tests/core/` are fixed upstream first (do not alter baseline code without checking user intent, or run via an isolated smoke test in `telos-interactive`/`archon` as well), document `BASELINE_BLOCKED` for `telos-core --test core` if those two baseline errors persist.
3. **Update docs**: Once Patch 10 passes, update [CHECKPOINT.md](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/implementation/CLIT003-telos-system-browser/C2-system-host/CHECKPOINT.md), [PROGRAM.md](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/implementation/CLIT003-telos-system-browser/PROGRAM.md), [STATUS.md](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/implementation/CLIT003-telos-system-browser/STATUS.md), and create the walkthrough record.
