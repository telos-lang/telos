# Fixed-Parameter Constructor

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

A generic composition abstraction needs a unary type constructor even though Result has two parameters.

## Design

Bind the error parameter through an admitted type-level function so applying the resulting constructor to A yields Result<A,E>. Check kind formation and parameter substitution before attempting higher-kinded constraints.

## Demonstration contract

Applying the fixed-error constructor to Int and String yields two success domains with the same E. Wrong arity or a proper type used as a constructor is rejected.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

A type function does not automatically supply map or sequencing behavior. Use explicit Result signatures if no constructor abstraction is needed.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/typing/type-level-domains.md)
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
