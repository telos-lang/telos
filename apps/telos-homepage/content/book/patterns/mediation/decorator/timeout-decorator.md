# Timeout Decorator

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Bound the caller's waiting policy without promising that unfinished underlying work has stopped.

## Design

Define whether the time budget covers one attempt or an entire logical operation. Require a clock and a real execution/cancellation boundary; distinguish timeout from successful cancellation, and specify the admitted failure or transformed result.

## Demonstration contract

A fast operation returns normally. A slow operation reaches the timeout boundary, and tests separately observe whether underlying work continues or is cancelled.

This is a specification-level design. The scenario describes the intended contract without introducing an unverified API or claiming a working implementation.

## Guarantees, obligations and alternatives

A measured duration is not a timeout, and a timeout is not rollback. Do not claim that the current synchronous interceptor API provides scheduling or cancellation.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/interception.md)
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
