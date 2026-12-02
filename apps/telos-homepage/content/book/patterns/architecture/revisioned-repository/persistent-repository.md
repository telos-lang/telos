# Persistent Repository

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Make repository updates return a new repository state rather than mutating a prior snapshot.

## Design

MemoryRepository owns an immutable Entries structure. A write returns a WriteOutcome that contains the accepted row and updated repository, or a typed failure. Keep entity identity and revision policy explicit.

## Demonstration contract

After a successful replacement, reads from the new repository see the new revision and the previous repository retains its previous row.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Persistence of the model does not establish efficient structural sharing or durable disk storage. A production adapter must honor the same update semantics.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/product/model.md)
- [Repository reference](../../../../../../../examples/ecom/src/repository.telos); locate `export data MemoryRepository` (line 18).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
