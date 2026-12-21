# CLI plan inconsistency audit — 2026-12-03

Source revalidation baseline: `c4a9498eea37fbfab478afa6788c94e05dc7827f`

## Purpose

This audit records contradictions found while re-reading the entire CLI planning workspace against the current source tree. It distinguishes corrected planning defects from genuine unresolved design questions.

## Corrected inconsistencies

| Area | Earlier ambiguity/inconsistency | Verified correction |
|---|---|---|
| checkpoint order | README diagram serialized C2 before C3/C4 while implementation prose treated all three as C1 children | canonical DAG is `C0 -> C1 -> {C2,C3,C4} -> C5 -> C6` |
| decoder API | plan treated overloaded vs numbered decoder names as equally plausible | package root explicitly imports/exports `decode(...)`; overloaded API is preferred, numbered names are fallback only on compiler failure evidence |
| test world | first audit left relocation vs manifest repair too open | package-model spec defaults tests world to `tests`; remove stale `tests/runtime/src` override |
| launch representation | some prose used abstract ProgramArgVector | concrete host-preserving recommendation is private `Box<[OsString]>` or equivalent immutable `Vec<OsString>` |
| System source | older context referenced a previous System location | current owner is `packages/universe/src/system.telos` |
| native install | older assumptions could imply manual tables | current primitives are descriptor-driven through native registry/install |
| exit modeling | previous patch used a conceptual ProgramTermination without grounding it in current VM control types | current failure plane is `VmDriveError::{Guest,Resource,Fatal}`; valid exit requires a distinct non-error termination design |
| exact bytes | "OsString preserves exact bytes" could be read cross-platform | OsString preserves host-native data; exact Telos Bytes encoding still requires explicit platform ABI, especially Windows |
| artifact section | dedicated CLI schema had no exact wire slot/capability mechanics | current tags end at 11; recommended `CLI_SCHEMA = 12`, capability bit `1 << 8`, symmetric container validation |
| C2 allocations | instructions spoke generically about building guest collections | existing owners are `alloc_string_value`, `Heap::alloc_list`, and `Heap::alloc_bytes(BytesObject::from_vec)` |

## Source-proven facts added to implementation instructions

### VM execution

`LoadedPackageArtifact::install_into` returns `VmDriveResult<()>`. The VM failure enum is explicitly host-facing and classifies guest failures, resource/cancellation stops, and fatal faults.

The guest control stack separately models returned values, raises, non-local returns, and private operator decline. A process exit therefore needs its own semantics rather than being smuggled through a catchable raise.

### Process shutdown

The proposed process decision requires reactor shutdown, resource drain, and leak reporting. Those owners already exist in runtime code. The remaining semantic gap is how requested exit propagates to an embedder and whether language-level `ensure` executes.

### Artifact container

The container validates known section schema versions centrally and already enforces capability/section relationships for other products. C8 must plug into those exact mechanisms rather than merely append opaque bytes.

## Remaining open questions

These are not documentation inconsistencies and must not be "fixed" by implementation guesswork:

1. accepted Windows representation of `System.argsBytes`;
2. whether `System.exit` runs language-level `ensure`;
3. final public Rust shape of non-error requested exit;
4. language/compiler authority model for `deriving CliArguments`;
5. whether `CLI_SCHEMA` needs a dedicated compatibility digest beyond the ordinary section/artifact digest;
6. eventual policy for Unicode short options, global options, and aliases.

## Verification rule

Future plan edits should rerun this audit against the live branch and distinguish:

- source facts;
- accepted specification;
- plan recommendation;
- unresolved decision.

A recommendation must never be restated as if it already exists in source.
