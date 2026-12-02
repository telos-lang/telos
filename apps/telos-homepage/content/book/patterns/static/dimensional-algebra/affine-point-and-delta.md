# Affine Point and Delta

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Distinguish a temperature observation from a temperature difference so invalid operations cannot masquerade as arithmetic.

## Design

Model affine points and interval quantities as different domains. Point minus point yields a delta; point plus delta yields a point; point plus point has no meaningful admitted route. Conversion of a point may include an offset while delta conversion uses scale only.

## Demonstration contract

Subtracting two compatible temperature points yields an interval; adding that interval to a point is valid; adding two points is rejected.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Dimension equality alone does not establish affine operation validity. Use an explicit affine algebra rather than treating all temperatures as vectors.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/typing/type-level-domains.md)
- [Repository reference](../../../../../../../examples/ecom/src/cold_chain.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
