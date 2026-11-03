# LANG009.C1.P1 handoff

## Current state

`LANG009.C1.P1` is implemented but unverified. Its initial AST check failed
during partial integration and was not rerun. No tests or build checks were run
after the final edits. The repository tree remains shared and dirty; preserve
all existing changes.

## Stable interfaces

- `telos-ast` owns `MemberSideSyntax`; semantic formation maps it to canonical
  `DispatchSide`.
- `ClassMember::Initializer(InitializerDef)` represents class-only,
  block-bodied initialization. Primary initialization publishes class-side
  `call(...)`; named initialization uses its name.
- `StoredPropertyDef` carries `Implicit`, `Existing`, or `Fused` backing.
  `StoredPropertyProduct` links the backing `FieldId` to generated accessor
  identities. Backing identity formation is centralized in
  `stored_property_backing_field_id`.
- Tuple patterns preserve `TuplePatternCoordinate` and an optional proven
  `component_index`. Runtime matching uses the coordinate; static tuple
  matching may use the canonical component projection. Exact total arity is
  unchanged.
- Semantic-world schema V10 carries coordinate-aware tuple proofs. The
  positional V8/V9 wire variant remains supported.

## Remaining Gate A work

1. Remove `BuiltinAttr::{Class, Constructor, Construct}` and their compiler
   expanders. Retain only targeted migration diagnostics for the retired
   attribute spellings.
2. Close remaining semantic-token, completion, signature, and API presentation
   paths that still describe the old declaration model.
3. Complete the maintained-source declaration migration and exact census. The
   Universe, UUID/NanoID, SheetCalc, and several package/example slices have
   already been migrated; check the live tree before selecting additional
   files.
4. Keep all `Type.new(...)` and `super.new(...)` call-site changes for Gate B,
   using semantic construction-product identity.

## Must preserve

- Do not infer class side from attributes or spelling.
- Do not create a second property-storage or constructor-identity authority.
- Do not weaken tuple exact-shape semantics.
- Preserve ordinary user-defined `new` selectors.
- Do not run tests or build checks during this continuation unless the user
  explicitly asks for verification.
