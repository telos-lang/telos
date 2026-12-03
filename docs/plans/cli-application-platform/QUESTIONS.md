# Open questions

Questions are ordered by leverage. Resolve higher items before committing cross-layer APIs.

## Q1 — process TDR ratification and exact platform argv representation

The process-and-environment record is still proposed on the baseline. Before adding native System.args/argsBytes, decide whether it is accepted as written or amended.

Required concrete answers:

- Unix: exact bytes representation and ownership.
- Windows: mapping from wide process arguments to Bytes, or whether exact means a platform-neutral encoded form.
- whether argv excludes argv[0] at the guest System surface; this plan recommends that the launch context carry program arguments only, after host/tool stripping.

## Q2 — VM launch-context shape

Should argv be:

1. dedicated VM fields such as program_args_bytes;
2. a ProgramLaunchContext struct owned by VM;
3. a broader immutable HostContext shared with future cwd/env/pid surfaces?

Recommendation: use an explicit launch-context type if multiple process facts are imminent, but avoid prematurely bundling unrelated capabilities.

## Q3 — decoder fixed-arity naming

Is decode2…decode8 intended language surface, or are overloaded decode functions intended?

The current source disagrees. C0 compile evidence must settle one public API and update package docs/tests consistently.

## Q4 — CLI application entry convention

For an executable using CliArguments, should ordinary application code explicitly perform:

~~~telos
AppArgs.cli.parse(System.args)
~~~

or should a future compiler/Archon convention recognize a typed entry function and inject parsed arguments?

Recommendation: ship the explicit form first. Automatic typed entry injection is a later ergonomic layer.

## Q5 — help/version/error exit policy

Recommended defaults:

| Outcome | status |
|---|---:|
| Value / normal success | application-defined |
| Help | 0 |
| Version | 0 |
| CliError usage/parse failure | 2 |
| internal impossible parser state | runtime/internal failure |

Confirm whether Telos standardizes status 2 or uses a sysexits-derived usage class.

## Q6 — global/inherited group options

Current Cli groups choose a child from the first command token and do not provide a mature inherited-global-option model.

Decide whether global options are:

- schema properties on groups inherited by descendants;
- parsed by a root layer before dispatch;
- explicitly duplicated into child schemas.

Recommendation: model them descriptively at the group level and define deterministic shadow/conflict rules before implementing.

## Q7 — aliases and deprecations

Should options/subcommands support:

- visible aliases;
- hidden aliases;
- deprecated spellings with diagnostics;
- replacement hints?

These affect schema compatibility and completion generation, so add them only with persisted-schema semantics.

## Q8 — value-source precedence

The package already declares passive env metadata but runtime environment access is absent. If defaults can come from CLI, env and declaration defaults, define precedence explicitly.

Recommended order:

~~~text
explicit argv > environment fallback > typed declared default > missing/error
~~~

No configuration-file source should be added until a consumer proves it belongs in the core CLI package.

## Q9 — response files

Should @file argument expansion be supported?

Recommendation: defer. It introduces file IO, escaping, recursion and security policy into a currently pure parser. If added, make expansion a separate preprocessor that produces List<String>, not scanner behavior.

## Q10 — persisted CLI schema location

If compiler-derived schemas are stored in .telosc, define:

- section schema/version;
- whether only exported executable targets get records;
- compatibility hashing;
- whether user-authored manual CliArguments can be statically projected or only compiler-derived forms.

Recommendation: persist only compiler-proven descriptive schemas; never execute arbitrary application code during artifact construction to discover manual schemas.

## Q11 — registered command invocation bridge

What general runtime/compiler capability turns a validated registration target identity into callable authority?

This must be solved in the callable/ATTR001 architecture and then consumed by CLI. CLI must not create a bespoke privileged bridge.

## Q12 — shell completion API

Decide whether packages/cli owns:

- shell-independent completion model only; and a separate package/tool owns Bash/Zsh/Fish generation,
- or both model and script generators.

Recommendation: keep CompletionItem in cli; put shell escaping/script generation in a tooling layer if it grows materially.

## Q13 — large command-tree indexing

At what command count should child lookup become indexed?

Recommendation: index children in frozen groups once it can be done without complicating generic ownership. Add benchmarks only after an actual large generated CLI fixture exists.

## Q14 — Unicode short options

Current short options are exactly one byte. Decide whether this is intentionally ASCII-like CLI policy or an implementation simplification.

Changing to one Unicode scalar affects clustering semantics and should be deliberate.
