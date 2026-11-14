---
id: CLIT003.C1.P1
category: CLIT
program: CLIT003
checkpoint: CLIT003.C1
kind: implementation-plan
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
depends_on: []
follows: null
supersedes: null
---

# CLIT003.C1.P1 — Standalone System Browser App

## 0. Executor contract

Implement the browser-side slice described in `docs/implementation-spec/system-browser-design.md`. Adapt local details to the live frontend tree. Keep host/runtime ownership separate, preserve all unrelated work in the shared `next` worktree, and do not modify Rust sources or generated artifacts. Use only focused frontend proof.

## 1. Goal

Create a standalone React/TanStack System app with a validated versioned API boundary, accessible session and browser controls, explicit code-cell submission, typed query outcomes, and honest disconnected behavior when no host is available.

## 2. Checkpoint acceptance

This is the first and only plan currently in `CLIT003.C1`. It implements the complete browser-side checkpoint. A compatible service is a separate `CLIT003.C2` dependency; this plan must not imply live session support until that service exists.

## 3. Repository grounding

```text
repository: /Users/altunhasanli/telos-lang/.worktrees/next
branch: next
revision: e52d15922
relevant predecessor: docs/implementation-spec/system-browser-design.md
```

Verified: the existing `apps/telos-docs` is a separate static schema-2 artifact browser; the REPL has no browser API; no browser session service exists; the approved design selects a separate `apps/telos-system`; the shared worktree contains extensive unrelated in-progress edits.

Re-read scoped live paths before editing. Adapt mechanical drift locally. Treat architectural drift as escalation.

## 4. Required reads before implementation

- `AGENTS.md` supplied for this worktree
- `docs/workflow/implementation-record-lifecycle-convention.md`
- `docs/workflow/luna-patch-grade-plan-schema.md`
- `docs/implementation-spec/system-browser-design.md`
- `apps/telos-docs/package.json` and its existing UI/API patterns (reference only)
- scoped `apps/telos-system` files

## 5. Normative authority

- The approved `system-browser-design.md` fixes a new app, `/_telos/system/v1/`, host-validated package choices, explicit evaluation, and distinct semantic/runtime data authority.
- The accepted class model and reflection specifications govern the meaning of class identity, hierarchy, and runtime typing. The UI may present host-published facts but does not recreate their semantics.
- Current implementation fact: there is no browser session host. The frontend must show that absence without sample success data.

## 6. Takeover state

No `apps/telos-system` application code exists at plan start. The design document and approval are established. `apps/telos-docs` and all Rust work are out of scope.

## 7. Architecture

```text
React/TanStack browser shell
    ↓ typed request
same-origin SystemApi client
    ↓ Zod response validation
host-owned `/_telos/system/v1/` service (not implemented here)
    ↓
compiler/artifact semantic snapshot OR session VM runtime snapshot
```

The frontend renders only validated host responses. It does not use docs fixtures as semantic data, does not merge declaration and runtime identities by name, and does not evaluate code except on explicit submission.

## 8. Ownership boundaries

### Owns

- `apps/telos-system`: routing/view state, accessible UI, same-origin HTTP client, runtime response validation, loading/disconnected/error presentation.

### Does not own

- package discovery or dependency resolution;
- semantic analysis or canonical type/identity computation;
- VM creation, evaluation policy, runtime reflection authority, or session lifetime;
- static documentation routes or any Rust crate.

| Fact | Canonical owner | Consumers | Forbidden duplicate |
|---|---|---|---|
| Package identity and valid package choices | host environment catalog | session picker | browser path scanner or name-derived key |
| Declaration/type/relation data | semantic/artifact products | package browser and semantic query view | UI-inferred relationships |
| Query reuse provenance | query image/host | product query results | treating it as a declaration database |
| Runtime object and loaded class identity | active VM session | live-object browser | name-only cross-session identity |

## 9. Global invariants

- `INV-01`: Browser and package views do not execute source initializers.
- `INV-02`: Code executes only from the explicit cell submission action.
- `INV-03`: Package choices and package identity keys come from the validated host.
- `INV-04`: Class, metaclass, subtyping, trait, and member-override relations retain distinct tags.
- `INV-05`: Query and runtime results are tied to their snapshot/runtime version and preserve non-success outcomes.
- `INV-06`: Missing/invalid host responses never become fabricated connected data.
- `INV-07`: No Rust package, generated artifact, or `apps/telos-docs` file is changed.

## 10. Non-goals

- Implementing the host API or any Rust support.
- A mock/demo data mode.
- Arbitrary source/package path selection.
- WebSockets, browser-owned semantic caches, a new query language, class editing, or user-code getters during reflection.

## 11. Expected impact map

### Expected source areas

- `apps/telos-system/.gitignore`, `README.md`, `package.json`, `pnpm-lock.yaml`, `index.html`, `tsconfig.json`, `vite.config.ts`: standalone app shell and run instructions.
- `apps/telos-system/src/main.tsx`, `router.tsx`, `app.tsx`, `components/relation-graph.tsx`, `components/relation-graph.css`, `styles.css`, `lib/system-api.ts`: route, accessible browser UI and graphs, API schema/client, and presentation.

### Expected verification

- `pnpm --dir apps/telos-system typecheck`
- `pnpm --dir apps/telos-system build`

Do not run Rust/Cargo commands. Do not add/run automated tests unless the user explicitly requests them.

### Expected documentation/state

- this plan, `CHECKPOINT.md`, and normal walkthrough/handoff records.

### Unexpected-touch rule

Touch only the app and these implementation records. Stop before touching Rust, generated artifacts, or static docs.

## 12. Implementer decision authority

### FIXED

- separate `apps/telos-system` app;
- same-origin `/_telos/system/v1/` path;
- runtime boundary validation and honest unavailable/error states;
- semantic and live runtime data remain separately owned and labeled;
- no Rust or generated artifact writes.

### MECHANICALLY FLEXIBLE

- local component/helper decomposition, route representation, CSS layout, and dependency versions compatible with the existing toolchain.

### VERIFY-FIRST

| Assumption | Where to verify | If false |
|---|---|---|
| Frontend package manager/tool versions | existing app metadata and lockfiles | use compatible app-local versions; do not rewrite unrelated locks |
| Host API is absent | repository API/routes | if an authoritative compatible API exists, adapt only the client and consult before changing wire authority |

## 13. STOP / CONSULT

Stop before changing package identity semantics, canonical semantic authority, runtime identity/lifetime, API ownership, or the no-evaluation inspection guarantee. Do not resolve those by adding UI heuristics.

## 14. Tasks

### T1 — Standalone app shell

Create the app-local package manifest, lockfile, ignore rules, README, Vite/React/TanStack Router entry, HTML shell, and TypeScript settings. Keep static docs builds independent. Verify typecheck/build once the UI and client land.

### T2 — Typed same-origin API client

Create the Zod-validated `SystemApi` DTOs/client for environments, sessions, browser snapshots, member signatures, tagged semantic/artifact queries, explicit cells, read-only runtime snapshots, and session closure. Preserve opaque canonical identities and distinct relation/outcome discriminants; surface connection, status, and validation failures to the UI.

### T3 — Accessible System workspace

Provide environment selection, package/module/declaration/member browsing, structured signature details, semantic and artifact queries, and an interactive code workspace. Member lookup and override checks select published member identities. Render class, metaclass, subtype, trait, and override relations as separate graph views with an accessible relation table. Include an explicit evaluate action; present the cell result and diagnostics separately. Show session-scoped live objects and loaded classes through read-only inspection, and provide an explicit session-close action. Render actual API data only; communicate when the host is missing or a view is empty.

### T4 — Focused proof and delivery records

Run the two frontend commands above serially. Review the scoped diff and status. Record truthful plan/checkpoint state, verification limits, and host dependency in walkthrough/handoff records. Leave existing uncommitted work untouched.

## 15. Completion evidence

`pnpm run typecheck` and `pnpm run build` passed in `apps/telos-system`. A local browser preview showed the unavailable-host state with no fabricated data. No automated tests or Rust commands were run.
