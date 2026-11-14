---
id: CLIT003.C1
category: CLIT
program: CLIT003
checkpoint: CLIT003.C1
kind: checkpoint-record
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# CLIT003.C1 — Standalone System Browser Frontend

## 1. Acceptance objective

Deliver `apps/telos-system` as a standalone React/TanStack browser app with a versioned, runtime-validated same-origin client contract for session environments, package browsing, member signatures, semantic/artifact queries, explicit code cells, and read-only live-object snapshots. Missing host support must appear as disconnected/error state without invented package, semantic, or runtime data.

This checkpoint accepts the frontend integration boundary only. Live session and execution behavior belongs to `CLIT003.C2`, after a compatible host exists.

## 2. Plan ledger

| Plan | Objective | Status | Completion | Verification |
|---|---|---|---|---|
| `CLIT003.C1.P1` | Standalone browser shell, typed System API client, session and inspection UI | COMPLETE | IMPLEMENTED | FOCUSED_TESTED |

## 3. Durable invariants

1. `apps/telos-docs` remains independent and unchanged.
2. The browser uses only host-issued package identity keys; it does not scan files or resolve package closures.
3. Declarations and package relations are compiler/artifact products; runtime objects and loaded classes are session-scoped runtime facts.
4. Class inheritance, metaclass inheritance, proper-type subtyping, trait conformance, and member overrides remain separate published relations. The browser renders separate graph views with an equivalent accessible relation table.
5. Only an explicit cell submission may execute Telos code. Typing, navigation, queries, and inspection do not run source initializers or user getters.
6. Query responses preserve snapshot version and tagged uncertainty/outcome categories.
7. No Rust package or generated artifact is modified by this checkpoint.

## 4. Established interfaces

| Concept | Owner | Interface | Invariant |
|---|---|---|---|
| Browser API | `apps/telos-system` | same-origin `/_telos/system/v1/` | validate responses at the boundary |
| Package choices | future local host | environment catalog and host-issued package keys | no browser-built identity or dependency closure |
| Semantic browser facts | compiler/artifact products | versioned browser snapshot | `QueryImageV4` is provenance/reuse data, not a class catalog |
| Live objects | selected VM session | versioned runtime snapshot | read-only inspection must not invoke user code |

The client contract is in `apps/telos-system/src/lib/system-api.ts`. Static package, module, declaration, member, and artifact-product IDs use distinct branded key types. Member lookup and override checks use canonical member identities. Callable and field signatures retain the host-published structured facts and tagged type evidence; their display strings do not establish identity or type meaning. Runtime IDs use a separate session-scoped type. Query responses carry tagged result values or tagged non-success outcomes. Runtime objects expose own data slots as scalar, reference, or truncated values.

## 5. Verification evidence

- `pnpm --dir apps/telos-system typecheck`: passed.
- `pnpm --dir apps/telos-system build`: passed.
- The local browser showed the unavailable-host state with the API path, error, and retry action. No sample semantic or runtime data appeared.

No automated tests or Rust commands were run. The current host does not expose the API, so session creation, semantic queries, code execution, and live reflection are not verified with a real host. Reconcile the frontend contract with a compatible host in `CLIT003.C2` before claiming those behaviors.
