# Historical Snapshot

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Retain a prior value for reporting or replay while the live model advances.

## Design

Keep the prior repository or revisioned row as an explicit value. Perform updates by returning new state rather than mutating the retained snapshot. Choose whether historical retention is bounded or durable.

## Demonstration contract

After writing revision 3, a held revision-2 snapshot still reports its original contents; live reads return revision 3.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

A snapshot is not automatically a full event history or a deep freeze of referenced objects. Define retention and visibility policies.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/product/model.md)
- [Repository reference](../../../../../../../examples/ecom/src/repository.telos); locate `export data Revisioned` (line 6).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
