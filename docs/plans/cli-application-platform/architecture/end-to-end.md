# End-to-end architecture

## 1. Host/tool boundary

A host command line contains two syntactic domains:

~~~text
archon run --bin server -- --port 8080 -vv
|-----------------------| |--------------|
       Archon args            guest args
~~~

Archon parses only its domain. The delimiter is consumed by the host parser. The VM receives:

~~~text
["--port", "8080", "-vv"]
~~~

The same invariant applies to telos run.

## 2. Launch context

Recommended shape:

~~~rust
pub struct ProgramLaunchContext {
    // exact platform-preserving representation chosen by the process decision
    pub args: ProgramArgVector,
}
~~~

VM should own or immutably retain the launch context for one run.

Requirements:

- deterministic;
- independent between VMs;
- no process-global mutation;
- no dependence on std::env::args after construction;
- exact representation captured before lossy conversion;
- cheap read projection for repeated System.args calls;
- guest code cannot mutate host backing state.

Avoid storing argv in host_variables. A map of string diagnostics/test variables is not an argv data model.

## 3. Guest System surface

Under the accepted process contract:

~~~telos
System.args      -> List<String>
System.argsBytes -> List<Bytes>
~~~

The returned collections should be guest-owned snapshots or immutable views that cannot mutate VM launch state.

System.args performs the documented lossy text conversion from exact launch arguments. System.argsBytes preserves exact argument contents.

Do not include the host executable/program name unless the accepted spec explicitly changes the contract. The preferred contract for Telos tools is program arguments only.

## 4. packages/cli consumption

The library remains simple:

~~~telos
let result = AppArguments.cli.parse(System.args)
~~~

No hidden native callback is required.

A reusable application runner may later reduce boilerplate:

~~~telos
runCli(
  AppArguments.cli,
  System.args,
  using: |arguments| { app(arguments) },
)
~~~

but such a helper must be ordinary Telos code layered over Cli<T>, System.args and System.exit.

## 5. Typed outcomes and process policy

Cli.parse returns:

~~~text
Result<CliOutcome<T>, CliError>

CliOutcome<T>:
  Value(T)
  Help(String)
  Version(String)
~~~

Recommended executable policy:

~~~text
Value(value) -> application(value)
Help(text)   -> stdout, status 0
Version(text)-> stdout, status 0
CliError     -> stderr, status usage
~~~

The package may provide rendering/policy helpers, but actual termination remains System.exit or normal executable completion.

## 6. Runtime failure separation

These must remain distinct:

- host tool usage error;
- guest CLI usage error;
- artifact/load incompatibility;
- VM runtime failure;
- application-selected nonzero exit;
- internal compiler/runtime failure.

Do not collapse guest CliError into a Rust clap error. Once argv crosses the VM boundary, application parsing is guest behavior.

## 7. Compiler derivation

Manual:

~~~text
type A
  |
  +-- impl CliArguments
          |
          v
        Cli<A>
~~~

Derived:

~~~text
data A + cli metadata
        |
        v
compiler derive
        |
        +--> generated CliArguments implementation
        |
        +--> optional persisted descriptive CliSchema product
        |
        v
      Cli<A>
~~~

The generated implementation must call the same library constructors and honor the same schema invariants as manual code.

## 8. Registered commands

Desired eventual flow:

~~~text
@command handler
      |
      v
ATTR001 registration
      |
      v
validated registration target identity
      |
      v
general checked callable-authority bridge
      |
      +--> argument type must conform to CliArguments
      |
      +--> parse selected command argv
      |
      v
invoke handler
~~~

CommandCatalog remains useful as a descriptive index. Invocation capability is a separate authority.

## 9. Static schema tooling

Compiler-derived schemas can be serialized into artifact metadata:

~~~text
source declaration + cli attributes
        |
        v
compiler derive
        |
        +--> generated executable parser
        +--> descriptive schema record
                     |
                     +--> telos inspect cli
                     +--> completion scripts
                     +--> documentation
                     +--> LSP
                     +--> compatibility diff
~~~

Manual dynamic parser construction cannot always be statically projected. Tooling must report that distinction rather than executing application code.

## 10. No Rust mirror of CliSchema

Rust may need a stable serialized descriptor reader for artifact tooling. That descriptor is an artifact schema, not a second live parsing model.

Rust must never be the semantic authority for whether an application option conflicts, requires a value, or maps to a field. Those are compiler/library facts.
