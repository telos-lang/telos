# Command registration

## Command attribute

```telos
@command("build", "Build the current package")
build(_ options: BuildOptions) -> Unit {
  ...
}
```

The current standard handler contract is:

```text
UnaryMethodTarget<R, A, Unit>
where A |= CliArguments
```

This deliberately keeps command registration narrow and type-directed.

## ATTR001 publication

`@command` implements `RegistrationDerive` and publishes:

- `CommandKey(name)`
- `RegistrationTargetIdentity`
- `CommandMetadata(summary)`

No callable capability is published.

## CommandCatalog

`CommandCatalog.discover(module)` reads the module's typed ATTR001 registrations, rejects duplicate command names, and returns descriptive `CommandDescriptor` values.

The catalog does not execute registered commands.

That boundary is intentional: current `RegistrationTargetIdentity` is capability-free. Executable framework binding requires a separately specified general reflection/registration bridge; this package does not bypass that authority model.
