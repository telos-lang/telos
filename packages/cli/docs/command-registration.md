# Command registration

A method annotated with `@command` takes one positional argument and
returns `Unit`. The argument type must implement `CliArguments`.

```telos
class Commands {
  @command(name: "greet", summary: "Print a greeting")
  greet(_ args: GreetArgs) -> Unit {
    print("Hello, " + args.name)
  }
}
```

The registration hook rejects an empty name. When the module initializes,
`CommandCatalog.discover(module)` reads published keys, summaries and
target identities. It rejects duplicate names, leading hyphens, equals
signs and whitespace. The catalog copies its descriptors and exposes
`size`, `contains`, `descriptor(named:)`, `names` and `descriptors`.

## Dispatch

The [registered example](../examples/registered-commands/src/main.telos)
imports its handlers as a module. It passes the command name separately
from the arguments for that command.

```telos
let dispatcher = CommandDispatcher(handlers)
let result = dispatcher.dispatch<GreetArgs>(
  "greet", ["--name", "Telos"], receiver: Commands(),
  env: |name| { System.env(name) },
)
```

The launcher supplies the parser type and receiver. The module resolves
the registered method and checks the argument type before parsing.
For a class method the module selects the registered class. Help and
version requests print text and return without invoking the handler.
A successful value parse invokes the bound handler once.

Keep the initialized module available for dispatch. A
`RegistrationTargetIdentity` or a copied descriptor cannot invoke a
handler. Dispatch requires closed argument evidence and non-forwarded
conformance witnesses materialized in the same dispatch world.
Artifact-backed dispatch also requires registration entries that match
the module, application declaration, handler, arm, and exact witness
identities from the executable attributes and callable signatures.

## Classification and heterogeneous dispatch

`CommandDispatcher(module)` preserves duplicate registrations so
`dispatch<A>(name, ...)` can return `DuplicateRegistration` rather
than throwing during construction. `CommandCatalog.discover(module)`
continues to reject empty, malformed, and duplicate command names on
construction. When `bindRegisteredUnary` rejects a stale or mismatched
artifact target identity, `dispatch<A>` returns `StaleTargetIdentity`;
other binding rejections return `ContractMismatch`.

Heterogeneous automatic dispatch (where a launcher knows only a command
name and does not supply `A`) is intentionally deferred for C9. The
current contract keeps type authority explicit at the launcher call
site via `dispatch<A>`, avoiding any unverified dynamic parser lookup
from a descriptor or registration handle.
