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
| OQ-5 | Which declaration kinds have a metaclass entity? Classes certainly. Do `data` and `trait` declarations have a class object at runtime? The tower is maintained by `VM::create_class`; the semantic snapshot has no metaclass data. | Metaclass symbols only for declarations whose runtime class object D1 confirms; the presentation derives them by rule and cross-checks against the VM (AT-GRAPH-3). Other class-side callables render under "Static members". | D1, D2 |
| OQ-6 | Comma policy in expanded `data` product declarations. | Follow the canonical source formatter; the renderer does not choose. | A4, B6 |
| OQ-7 | ELK + React Flow versus a lighter layout dependency. | ELK for port control and edge routing; reconsider only if the chunk-size gate (AT-PERF-1/2) fails. | E1, E3 |
| OQ-8 | The configured minimum release-age policy blocks dependency installs. May it be satisfied by pinning versions that are old enough? | Pin only versions at least two weeks old; never bypass the policy. If a needed version is too new, wait or choose an older one. | B4, E1 |
| OQ-9 | Does the static HTML site adopt the declaration shell? | Deferred. A9 keeps it building; it renders the new data with the existing templates. | none now |
| OQ-10 | Which component test runner (if any) for React DOM tests? | None added silently. Pure-logic tests run on `node --test`; DOM assertions verified in the built-in browser until a runner is approved. | B-slice verification |
| OQ-11 | Does a stable `Metaclass`/`Class` declaration exist in the Universe to name as the target of `InstanceOf`/`Object class → Class`? | If not stable, omit `InstanceOf` and render `Object class` with no superclass row rather than inventing a target. | D1, D2 |
| OQ-12 | Threshold values: variant elision count (default 8), local-hierarchy child cap (12), worker layout node threshold (150), tree virtualisation threshold. | Defaults as stated; the last two are set from measurements on the Universe bundle, not guessed. | C4, E3 |
| OQ-13 | Should `Dynamic` appear in the explorer at all? | Yes, as a separate `outside` node with a legend entry, so the gradual boundary is visible but never mistaken for a lattice element. | D3, E4 |
| OQ-14 | `:class` suffix for metaclass doc ids; `<project>::<dotted>` for cross-package ids. | As in 04 §2; task A8 checks the lexer keyword set so `class` cannot be a declaration name. | A8 |
