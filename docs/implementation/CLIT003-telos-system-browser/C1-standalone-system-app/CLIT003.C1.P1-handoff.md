---
id: CLIT003.C1.P1
kind: implementation-handoff
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# CLIT003.C1.P1 — Handoff

## Current state

`apps/telos-system` is a standalone frontend with a strict versioned client contract in `apps/telos-system/src/lib/system-api.ts`. It browses published member identities and signatures, renders distinct semantic relation graph views with a matching accessible table, and supports member-identity lookup and override queries. Typecheck and production build pass. The repository has no compatible host API, so the app displays an unavailable-host state and has no package, semantic query, code execution, or runtime data to show.

## Next work

`CLIT003.C2` owns the local host integration and full verification. Reconcile the wire DTOs in `system-api.ts` with the actual service before claiming session, query, evaluation, or reflection support. Keep the browser client same-origin at `/_telos/system/v1/`.

The intended operations are:

- `GET environments`
- `POST sessions`
- `GET sessions/{id}/browser`
- `POST sessions/{id}/queries`
- `POST sessions/{id}/cells`
- `GET sessions/{id}/runtime`
- `DELETE sessions/{id}`

The host must supply validated package choices and own dependency closure, session lifetime, evaluation order, semantic query authority, and runtime reflection. Follow `docs/implementation-spec/system-browser-design.md` for the host's loopback binding, Host/Origin validation, same-origin protection, and mutation safeguards.

Semantic browsing must consume compiler-published snapshots or validated artifact products. `QueryImageV4` is reuse/provenance data; it is not a class catalog. Preserve distinct class, metaclass, subtype, and trait relations. Runtime object browsing must expose session-scoped identities and own data slots without calling user methods or getters.

## Verification limits

No automated tests were added or run. No Rust source or tracked generated product was modified. Full session verification belongs to the host integration checkpoint.
