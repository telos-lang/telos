# Transaction Decorator

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Coordinate commit and rollback around a unit of work whose effects share a transaction.

## Design

The coordinator acquires a transaction, invokes the target through its transaction-scoped dependencies, commits only on the defined success outcome, and rolls back on failure. Define nesting, rollback errors and ownership before exposing a generic wrapper.

## Demonstration contract

Successful work commits once; rejected or raised work rolls back; a nested call does not accidentally commit its parent's transaction.

This is a specification-level design. The scenario describes the intended contract without introducing an unverified API or claiming a working implementation.

## Guarantees, obligations and alternatives

An arbitrary send can perform nontransactional effects. A wrapper cannot roll them back; use explicit domain orchestration for distributed effects.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/interception.md)
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
