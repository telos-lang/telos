# Status

## Baseline

Repository: telos-lang/telos  
Branch: feat/const-data  
Remote baseline HEAD: 7633aed0b02751e8645f6ce86c323e309b3857ce

This status records the remote repository state observed while creating the plan.

## Current state summary

| Area | State | Evidence / consequence |
|---|---|---|
| packages/cli semantic model | substantial | CliSchema, RawMatches, Decoder<T>, Cli<T>, builders, constraints, help and completion exist |
| package host independence | correct | Cli.parse accepts explicit List<String> |
| package test source | present | tests are physically under packages/cli/tests |
| declared test world | inconsistent | Archon.toml points to tests/runtime/src, which is absent on the baseline |
| fixed-arity decoder API | inconsistent source surface | builder/tests refer to decode2…decode8 while decoder.telos declares overloaded decode forms |
| scanner compilation cost | risk requiring gate | scanner is a large semantic-analysis function on the remote baseline; keep a budget gate and split by token class if needed |
| CliArguments manual contract | implemented | Self.cli -> Cli<Self> |
| deriving CliArguments | absent | compiler-owned integration still required |
| @command registration | descriptive registration implemented | CommandCatalog can discover descriptors |
| @command invocation | absent | RegistrationTargetIdentity is deliberately capability-free |
| System.args / argsBytes | absent | process/environment decision remains proposed and native primitive surface does not expose argv |
| telos run program args | partially modeled | RunArgs contains trailing program_args |
| telos run transport | explicitly rejected | run_package returns a usage error when program_args is non-empty |
| archon run program args | absent | Command::Run currently uses common build/project options and has no trailing argv field |
| VM host context precedent | present | VM has host_variables and set_host_variables, demonstrating embedder-owned immutable host context |
| process exit | not available for CLI applications | no completed System.exit path for application-controlled process status |
| shell completion scripts | absent | completion metadata exists, generators do not |
| static CLI artifact product | absent | no persisted derived CliSchema product yet |

## Immediate blockers

### B0 — package manifest/test-world mismatch

packages/cli/Archon.toml declares:

~~~toml
[tests]
namespace = "cli_tests"
path = "tests/runtime/src"
~~~

but the baseline source lives directly under packages/cli/tests. The first implementation checkpoint must reconcile the manifest or layout and then execute the suite.

### B1 — decoder naming mismatch

packages/cli/src/builder.telos imports decode2 through decode8, and tests import at least decode3. packages/cli/src/decoder.telos declares overloaded functions named decode.

Do not guess compiler aliasing behavior. Compile evidence decides the repair:

- if numbered aliases are language/compiler-generated and intentionally supported, document that contract and test every arity;
- otherwise normalize the implementation/export surface to the documented numbered names, or consistently change builders/tests/docs to overloaded decode.

The package API must have one truthful shape.

### B2 — no guest argv capability

The core package can parse argv but ordinary Telos programs cannot obtain process argv. The runtime/toolchain integration is therefore the primary end-to-end blocker.

### B3 — tool drivers stop before the guest

telos-cli already captures arguments after -- but run_package rejects them. Archon does not yet parse a trailing program argument vector for run.

### B4 — process status cannot be application-controlled

CLI applications need conventional success/help/usage/application failure statuses. Process exit must be resolved together with the runtime process surface; packages/cli should provide policy helpers only if useful, not own process termination.

## Current non-blockers

The following are useful but must not block the first end-to-end manual CLI path:

- deriving CliArguments;
- automatic data/sum command derivation;
- @command execution;
- shell-specific completion generators;
- artifact-persisted CLI schema;
- LSP/Phaldoc integration;
- global/inherited group options;
- alias/deprecation metadata.

## Next boundary

Implement C0 first: prove packages/cli is a coherent package under Archon and capture exact compiler/runtime evidence. Do not start argv transport while the library's own manifest/API surface is unresolved.
