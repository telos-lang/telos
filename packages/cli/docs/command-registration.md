# Command registration

## Command attribute

```telos
@command("build", "Build the current package")
build(_ options: BuildOptions) -> Unit {
  ...
}
```

The supported handler family is:

```text
UnaryMethodTarget<R, A, Unit>
where A |= CliArguments
```

The shape is intentionally narrow and type-directed.

## Static validation

Because `command(...)` is a static attribute value, malformed command names are rejected in the `RegistrationDerive` hook rather than deferred to runtime discovery. Empty names, option-like names, names containing `=`, and whitespace-containing names are rejected.

Target-shape validation remains supplied by ATTR001's exact `UnaryMethodTarget<R,A,Unit>` protocol match and the `A |= CliArguments` bound.

## ATTR001 publication

`@command` publishes:

- `CommandKey(name)`;
- a capability-free `RegistrationTargetIdentity`;
- `CommandMetadata(summary)`.

No callable capability is published.

## CommandCatalog

`CommandCatalog.discover(module)` reads typed module registrations and constructs a validated catalog.

Every constructor path:

- copies descriptor membership;
- rejects empty/malformed names;
- rejects duplicate names;
- builds an indexed name lookup.

Observation includes `size`, `contains`, `descriptor(named:)`, `names`, and a copied `descriptors` list.

## Execution boundary

The catalog does not execute commands. `RegistrationTargetIdentity` explicitly carries no invocation capability in Universe. A future general reflection/registration bridge may resolve a validated registration identity into an executable typed callable, but `cli` does not bypass that authority model.
