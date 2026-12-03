# C9 — checked execution of @command registrations

## Objective

Allow a CLI launcher to discover and invoke registered handlers while preserving ATTR001's capability boundary.

## Current contract

packages/cli/src/command.telos publishes only handlers matching the typed RegistrationDerive specialization for unary methods whose argument A satisfies CliArguments and whose return is Unit.

CommandCatalog stores RegistrationTargetIdentity.

packages/universe/src/attribute.telos explicitly defines RegistrationTargetIdentity as descriptive and non-invocable.

## Hard prerequisite

A general ATTR001/callable bridge must exist that resolves a validated registration identity into checked executable authority.

C9 must not invent a CLI-specific bypass.

Before implementation trace:

~~~text
packages/universe/src/attribute.telos
telos-semantic/src/attribute_publication.rs
attribute staging/export
telos-compiler-artifact/src/attribute.rs
runtime registration materialization
callable identity -> runtime callable resolution
~~~

## Required authority checks

The resolver must verify:

- declaration owner identity;
- selector identity;
- dispatch side;
- overload/arm identity;
- artifact/module provenance;
- callable availability;
- expected callable shape.

A display name or selector string alone is insufficient.

## Desired dispatch flow

~~~text
CommandCatalog.discover(module)
  -> select descriptor by command name
  -> resolve target through checked callable bridge
  -> recover certified argument type A / CliArguments evidence
  -> parse remaining argv with A.cli
  -> invoke exact registered unary handler
~~~

## The type-erasure problem

CommandDescriptor currently stores target identity but not an executable typed witness for A.cli.

A correct runtime design needs one of:

1. persisted registration metadata retaining certified argument type identity and conformance evidence;
2. checked callable resolution that returns parameter-type authority plus the CliArguments witness;
3. compiler-emitted executable command-entry adapter closing over the typed parse/invoke sequence.

Recommendation: prefer a compiler-certified adapter or retained conformance evidence over runtime reflection. The registration artifact already carries typed registration products; extend that system rather than rebuilding type discovery in CLI code.

## Package API direction

Keep CommandCatalog descriptive.

If executable dispatch needs runtime authority, add a separate dispatcher/launcher abstraction that receives a resolver capability from the runtime/compiler layer.

Documentation and tooling can continue to use CommandCatalog without acquiring execution power.

## Error classes

Keep distinct:

- unknown command;
- command argument CliError;
- duplicate registration name;
- stale/unresolvable registration identity;
- callable contract mismatch;
- handler runtime failure.

Do not render an invalid registration target as an unknown command.

## Tests

Positive:

- one registration;
- multiple commands;
- exact overload/arm chosen;
- class-side/instance-side identity as specified;
- typed argument parse;
- handler called exactly once;
- artifact-backed registration.

Negative:

- duplicate command name;
- corrupted/stale target identity;
- wrong side;
- wrong arm;
- missing callable;
- parameter type without CliArguments;
- return/arity mismatch;
- descriptor/callable provenance mismatch.

All authority failures must happen before arbitrary invocation.

## Forbidden shortcuts

No selector-only lookup, Module.send(commandName), unchecked reflection, call method added to RegistrationTargetIdentity, or CLI-specific bypass around ATTR001.

## Exit criteria

Execution uses the general checked callable bridge, preserves typed parser evidence, fails closed on bad identity, and leaves CommandCatalog itself non-capability.
