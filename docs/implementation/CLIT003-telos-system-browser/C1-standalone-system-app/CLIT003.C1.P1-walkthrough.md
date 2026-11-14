---
id: CLIT003.C1.P1
kind: implementation-walkthrough
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# CLIT003.C1.P1 — Walkthrough

## Delivered

Created `apps/telos-system` as an app-local React/Vite/TanStack Router project. It has its own package manifest, lockfile, ignore rules, run instructions, and client-side route.

The Environment view requests only environments offered by the host. It lets the user choose host-issued package identities, create a session, and close it. The Browser view covers packages, modules, declarations, members, and published callable or field signatures. It presents class inheritance, metaclass, proper-subtype, trait, and member-override edges in separate graph views, with a matching accessible relation table. The Queries view offers declaration lookup, canonical member lookup, relation checks, conformance checks, and artifact-product inspection. The Workspace view runs code only from the explicit cell action and displays result, diagnostics, loaded classes, and read-only object slots separately.

The API client validates request and response JSON with Zod, uses only the page origin under `/_telos/system/v1/`, and surfaces connection, HTTP, cancellation, and protocol errors. Package, module, declaration, member, and product keys use distinct types. Member queries use published canonical member identities; type display text remains a host presentation backed by explicit identity references and evidence tags. Runtime identities remain separate from static identities. When the host is absent, the app shows its status and retry action without fixture data.

## Verification

- `pnpm --dir apps/telos-system typecheck`: passed after member/signature and relation-graph integration.
- `pnpm --dir apps/telos-system build`: passed after member/signature and relation-graph integration.
- Opened the local app and confirmed the 404 host response is shown as unavailable, with the configured endpoint and retry action.

No automated tests or Rust/Cargo commands were run. The host API is not implemented, so only the frontend boundary and unavailable-host state were verified.

## Scope

Changed only `apps/telos-system` and the `CLIT003` implementation records. No Rust source, generated artifact, or `apps/telos-docs` file was changed by this plan.
