# TASK-0454 event log

- 2026-11-30 — Created as needs-triage.

2026-11-30 — Inspected d7cde8d1c, dirty feat/const-data.
Authoritative docs/spec/lang/product/components.md sections 3–6 specify
slot-only state and getter/decomposition exclusion. DataComponentSyntax
currently has local_name, external_label, annotation and attributes, not a
projection policy field. parse_data_component treats FieldIdentifier as an
ordinary name. This is an architectural inspection, not a verified complete
compiler census. PersistentVector draft now uses a private primary product
constructor with four slot-only components. Do not publish the module
until its constructor, owner access and hidden-projection behavior are
verified. Evidence: COLL007.C1.P6 receipt and source draft.

2026-12-01 — P7: corrected default constructor label for slot-only
tuple and record product components, retaining actual backing names.
32/32 data syntax tests passed, including slot-only labeled/positional
addressing. Existing product owner access and getter suppression retained;
variant getter generation now excludes slot-only names. Full decomposition,
reflection and variant slot-only syntax not certified.

2026-12-01 — P8: separate full product layout from observable product shape,
enforce ordered slot-only suffix, and select static iteration values using
canonical component IDs. Correct unordered iteration mode and record
constructor external label mapping. Apply current private storage metadata
authority intersection to slot-only declaration descriptors. Remaining gaps:
nominal product patterns, variant payload syntax/projection, nonpublic getter
visibility, authority-aware static value diagnostic formatting, portable and
checked source integration. See COLL007 C1 P8 receipt.

P8 verification: four structural tests, three static iteration tests and one generic runtime owner-access/exactness test passed. Reflection fixture failed at inline import boundary; converted to a project fixture, not rerun.

2026-12-01 — P9: case payload slot-only syntax and ordered suffix validation;
shared exact/prefix/suffix projected field mapping retains original
VariantFieldIds. Structural variant shape omits hidden fields.
33 parser tests and two focused semantic regressions passed.
Native metadata caller/viewer intersection passed. Guest P8 reflection
project fails semantic analysis (missing declaration-backed Option evidence,
unresolved panic); fixture explicitly ignored pending repair. See P9 logs.

P9 final: 74 distinct passing tests including runtime variant projection. Remaining guest metadata, nominal product decomposition, visibility and diagnostics gates remain open.

2026-12-01 — P10 partial: ratified projected selectors enforced; overload and empty projection regressions pass. Public-safe tooling removes hidden selector fallback. Owner-checked VariantSlotRead semantic and core lowering implemented; direct field identity and sibling denial tests pass. Scoped reflection retains stuck constructor-local binder evidence. Universe rebuild exposed legacy labeled patterns in Unsupported.message and LocalTimeResolution.resolve; both source sites migrated, last migration unverified. Nominal Product, complete viewer-scoped witnesses, static and portable slot evidence remain open. See P10 receipt.

2026-12-01 — V32 continuation: portable semantic and static operational slot read evidence implemented and verified (30 artifact tests, static and runtime direct slot reads). Universe artifact regenerated, prior labeled-pattern blockers cleared. Source-denied provider exports slot evidence successfully; consumer compilation blocked by ImplCallableMismatch(0..0). Static suite 32/33; Family getter authority failure remains. C3 nominal product and complete scoped witness privacy remain open. See P10 receipt and logs.

2026-12-01 — Source-denied exact-case slot regression passes after unconditional dispatch classification fix. Static matching now rejects missing canonical field evidence and removes Data-as-Variant fallback. Diagnostic witness counts/debug proof reasons removed. Nominal projection kernel implemented with caller visibility relation and exact coordinate admission; 6 structural reflection tests passed. C3 source/IR/lowering and complete witness presentation remain open.

2026-12-01: C3 dedicated Product pattern path implemented for fixed nominal shapes. Contextual runtime/static and source-denied artifact regression passed; hidden field mutation rejected. Named parenthesized semantic regression passed. Viewer-aware witnesses and upstream relocated authority remain open. See COLL007.C1.P10 continuation receipt.

2026-12-01 — Qualified nominal Product syntax, exact applied target recipes and V34 declaration pattern sites implemented. Parser, semantic, static and artifact authority focused checks pass; finalized lowering projection passes. Guest runtime blocked by canonical Universe bootstrap missing callable metadata (see TASK-0453 log; exact missing method not established). C3 remains open.
