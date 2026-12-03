# Current-state analysis

## 1. Package semantic core

packages/cli is already shaped as a typed command-construction library rather than a host wrapper.

The core pipeline is:

~~~text
List<String>
   |
   v
scanner + CliSchema
   |
   v
RawMatches
   |
   v
Decoder<T>
   |
   v
CliOutcome<T>
~~~

Cli<T>.parse accepts an explicit argument list. This makes parsing deterministic and unit-testable without a process host. It is the correct foundation for self-hosting and embedding.

### Implemented package products

- CliSchema validates option/positional/subcommand structure and constraints.
- RawMatches records schema-assigned raw occurrences and protects backing state through snapshot reads.
- ValueParser<T> and CliValue convert one argv token into typed values.
- bindings model flags, count flags, required/optional/default/repeated options, and required/optional/rest positionals.
- Decoder<T> maps raw matches into application types and supports fallible/validated composition.
- Cli<T> handles leaf parsing and typed subcommand groups.
- help and completion are schema projections.
- CliArguments is an ordinary type-level contract.
- attributes.telos defines passive metadata for future compiler derivation.
- command.telos integrates @command with ATTR001 registration.
- CommandCatalog validates descriptive registrations.

## 2. Package-local inconsistencies on the baseline

### 2.1 test world path

packages/cli/Archon.toml declares tests/runtime/src, but current test source is directly under packages/cli/tests and tests/runtime/src does not exist.

This makes manifest reconciliation a first-order verification task.

### 2.2 decoder naming

builder.telos imports and calls decode2 through decode8. decoder tests import decode3. Package docs describe decode2…decode8.

decoder.telos, however, declares a family of overloaded export fn decode functions.

This must be resolved by compile evidence and a single public API.

### 2.3 semantic-analysis budget risk

scanner.telos is a large function combining:

- special requests;
- -- termination;
- long option parsing;
- short clusters;
- value attachment/consumption;
- positional dispatch;
- rest collection;
- schema validation.

Even when runtime complexity is reasonable, very large generic/control-heavy Telos functions can stress semantic update budgets. If the compiler reports a budget failure, split scanner work into private long-option, short-option and positional helpers while retaining one explicit outer argv loop and identical error semantics.

This is a compiler scalability concern, not a reason to move parsing to Rust.

## 3. Rust telos driver

telos-cli is a separate Rust command-line program using clap. This is appropriate: the compiler driver parses tool commands; packages/cli parses guest application commands.

The relevant integration already exists structurally:

- telos-cli/src/cli.rs::RunArgs includes a trailing program_args Vec<String> with last=true.
- telos-cli/src/input.rs::run_package explicitly rejects a non-empty program_args vector with a usage error.

Therefore the host syntax boundary is partly implemented:

~~~text
telos run <artifact/tool options> -- <guest args>
~~~

but transport stops before VM creation.

The required change is not to replace clap. It is to preserve the already-parsed guest vector and install it into the VM launch context before executable initialization.

## 4. Archon

Archon is the package-facing run command. On the baseline, Command::Run uses the shared run/build options model and does not carry a trailing program argv vector.

The run path eventually creates a VM and already installs host variables for testing/harness contexts. That is useful architectural precedent: embedder-owned context is installed before guest execution.

Archon needs a run-specific argument struct:

~~~text
RunArgs
  common/project target options
  program_args after --
~~~

and must pass those arguments through every standalone/workspace run path to the same VM launch-context API used by telos-cli.

No duplicated argument encoding is allowed between the two drivers.

## 5. VM and native System surface

VM currently carries embedder-owned state including host_variables and exposes set_host_variables. System.hostVariable(_) reads that state.

This proves the runtime already accepts per-VM host context. Program argv should follow the same ownership principle but not reuse a string map or magic variable name.

There is no System.args/argsBytes native surface on this baseline.

The proposed process/environment decision specifies:

~~~text
System.args       -> List<String>
System.argsBytes  -> List<Bytes>
~~~

with lossy/exact semantics. Because that decision remains proposed, implementation must coordinate with decision ratification rather than treating this plan as normative authority.

## 6. Process exit

A CLI library can parse and render usage, but a real CLI application also needs to determine process status.

The intended System.exit surface belongs to the general process runtime. CLI should consume it, not implement a fake exit mechanism.

End-to-end CLI readiness therefore requires both argv and exit.

## 7. ATTR001 boundary

@command registration is structurally sound because the attribute validates its static command name and publishes typed registration metadata only when the argument type conforms to CliArguments.

CommandCatalog deliberately stores RegistrationTargetIdentity as descriptive identity. It cannot execute handlers.

That is an important safety boundary. The future invocation path must reuse a general checked identity-to-callable capability from ATTR001/callable infrastructure.

## 8. Static tooling opportunity

CliSchema is already descriptive enough to drive:

- help;
- shell-independent completion metadata;
- command reference documentation;
- CLI compatibility diffing.

However, manual CliArguments is executable code. Static tools cannot safely discover arbitrary manually constructed schema by initializing an application.

Compiler-derived CliArguments can produce a separate persisted descriptive schema because the compiler owns the derivation. That is the correct initial path for artifact-level CLI inspection.

## 9. Readiness conclusion

The package is architecturally viable as Telos's core CLI library. The immediate work is not a parser rewrite.

The critical path is:

~~~text
C0 package coherence
   ->
process decision / launch-context contract
   ->
VM argv storage
   ->
System.args + argsBytes
   ->
telos run transport
   ->
archon run transport
   ->
real typed CLI fixture
   ->
exit semantics
~~~

Derivation, registered-command execution and static tooling then layer on top.
