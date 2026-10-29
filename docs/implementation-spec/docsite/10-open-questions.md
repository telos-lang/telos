# 10 — Open questions

Each question lists the **recommended default**, which the plan assumes unless the owner
rules otherwise, and the task that is blocked or reshaped by the answer. None of them
blocks starting Slice A.

| ID | Question | Recommended default | Affects |
|---|---|---|---|
| OQ-1 | **RESOLVED 2026-10-27 (owner): change `PRESENTATION_SCHEMA_V1` in place, conditional on A1 proving stale artifacts are rejected; otherwise bump.** Remaining obligations: A1 records the proof (AT-PRES-5) or performs the bump, and the Telosdoc consultation happens before A1 merges. Original question: change `PRESENTATION_SCHEMA_V1` in place, or bump to a new schema constant? The brief says in place (no installed ecosystem; the committed Universe artifact has no `PRESENTATION`). An in-place layout change makes a stale V1 artifact fail structurally instead of by version. This is also a consultation with the Telosdoc program, which owns the wire schema per ARTF004's boundaries. | **In place**, conditional on A1 showing the producer fingerprint rejects stale artifacts before decode; otherwise bump. Raise the consultation with the Telosdoc owner before A1 merges. | A1, W1 |
| OQ-2 | Final names of the new wire types (`…V1` suffix on new types, existing names retained). | As written in 02. Mechanical to change. | A1 |
| OQ-3 | Is `Self.` ever stored? | No. Context-rendered only (DS-I5). Revisit only if a non-web consumer needs it stored. | A6, B6 |
| OQ-4 | How does the compiler publish the proper-type lattice? A new `Subtypes` kind restricted to the finite universe (covering edges), with class inheritance contributing nominal subtyping and conformance not contributing? | Yes, as in 06 §6.1. Needs the type-system owner to confirm that class inheritance implies a proper-type subtype edge in the published lattice. | D3, E |
| OQ-5 | **RESOLVED 2026-10-27 (D1): only `Class` declarations have a metaclass entity.** Verified from `VM::create_class` that runtime class objects and metaclasses are created only for class declarations. `data` and `trait` declarations do not have class objects; their class-side callables render under "Static members" on their declaration page. | Classes only. | D1, D2 |
| OQ-6 | Comma policy in expanded `data` product declarations. | Follow the canonical source formatter; the renderer does not choose. | A4, B6 |
| OQ-7 | ELK + React Flow versus a lighter layout dependency. | ELK for port control and edge routing; reconsider only if the chunk-size gate (AT-PERF-1/2) fails. | E1, E3 |
| OQ-8 | **RESOLVED 2026-10-27: Follow policy strictly.** The configured minimum release-age policy blocks dependency installs. Version pinning must only select versions >= 2 weeks old; never bypass the policy. Frontend tasks requiring new packages (@radix-ui/react-hover-card for B4, @xyflow/react and elkjs for E1) remain deferred until permissible under the policy; tasks B2, B3, and all compiler/bundle tasks proceed. | Pin only versions >= 2 weeks old; never bypass. | B4, E1 |
| OQ-9 | Does the static HTML site adopt the declaration shell? | Deferred. A9 keeps it building; it renders the new data with the existing templates. | none now |
| OQ-10 | Which component test runner (if any) for React DOM tests? | None added silently. Pure-logic tests run on `node --test`; DOM assertions verified in the built-in browser until a runner is approved. | B-slice verification |
| OQ-11 | **RESOLVED 2026-10-27 (D1): Stable `Metaclass` and `Class` exist in the Universe.** `Class` is in `packages/universe/src/object/class.telos` and `Metaclass` is in `packages/universe/src/object/metaclass.telos`. `Object class -> Class` is a direct superclass edge; every metaclass emits `InstanceOf -> Metaclass`. | Direct `Class` target for `Object class`, `Metaclass` target for `InstanceOf`. | D1, D2 |
| OQ-12 | Threshold values: variant elision count (default 8), local-hierarchy child cap (12), worker layout node threshold (150), tree virtualisation threshold. | Defaults as stated; the last two are set from measurements on the Universe bundle, not guessed. | C4, E3 |
| OQ-13 | Should `Dynamic` appear in the explorer at all? | Yes, as a separate `outside` node with a legend entry, so the gradual boundary is visible but never mistaken for a lattice element. | D3, E4 |
| OQ-14 | `:class` suffix for metaclass doc ids; `<project>::<dotted>` for cross-package ids. | As in 04 §2; task A8 checks the lexer keyword set so `class` cannot be a declaration name. | A8 |

## Status notes (2026-10-27)

- **OQ-4:** implemented as the default (see 06 §6.1 status). Owner confirmation still wanted.
- **OQ-8:** still in force. Hover cards and the explorer were built by hand, so no new dependency was added. Installing in this worktree is impossible while its `node_modules` links to the main checkout.
- **OQ-9:** static HTML site does not adopt the new shell; the two-lane hierarchy is plain `<ol>` markup and works without script.
- **OQ-10:** still no DOM test runner; rendered acceptance checks were made by hand in the in-app browser and are recorded in `CHECKPOINT.md`.
- **OQ-13:** implemented: `Dynamic` is a separate dashed node flagged `outside`, with an inspector note.
