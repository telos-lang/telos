# E002 analysis

## Ordinary Data

The minimal legal transformation is conceptually:

    evaluate required constructor inputs
    preserve their effects/errors
    do not publish/allocate the final aggregate

For current complete-argument Data, source argument order is already explicit in compiler lowering.

## Represented Data

A represented component adds an operational construction obligation:

    logical expression
      -> StorageRepresentation.initialize
      -> Physical value
      -> final ProductStorage/DataObject

If the final object is dead, only the last storage/publication portion is obviously removable. initialize cannot be dropped under the current contract.

A future allocation-elimination implementation could theoretically invoke initialize and discard its Physical result, but must still root any transient values and propagate errors/non-local control exactly as canonical represented construction does. Whether this is profitable is a measurement question.

## Why E002 matters to IASR

Classic scalar replacement literature often treats constructor allocation as separable from expression evaluation. Telos represented storage adds a user-code adapter between the logical value and physical storage. That adapter belongs to the canonical construction path even when allocation identity does not.

Therefore “does not escape” and “not observed” are insufficient proof conditions for deleting all construction work.
