# Execution design

## One builtin image per run

The subject is the Universe defined by the selected checkout. Compile
`universe_tests` as an ordinary client of that **one** builtin image.
Property generators are test dependencies of the client. Loading the library
under its own namespace as a second package risks distinct protocol and type
identities even when every byte came from the same source tree.

```text
packages/universe/src  ── builtin build ──► selected Universe image
                                               │
                                  ┌────────────┴─────────────┐
                                  ▼                          ▼
                         Hypothesis (dev)           test world compiler
                                  └─────────────────────────►│
                        ┌────────────────────────────────────┴────────┐
                        ▼                                             ▼
              owned callable registrations                 independent module tests
              catalog + private entries                    header + frozen source
                        └──────────────────┬──────────────────────────┘
                                           ▼
                                  Archon plan and report
```

1. Establish identity from the canonical manifest resolver, including the
   physical root check. Resolve the workspace member individually. A mixed
   workspace selection can contain an ordinary package named `universe`.
   Never dispatch on a name string. Carry the canonical selection through
   the existing typed build context so the builder and scheduler agree.
2. For development runs, build into a private toolchain directory from live
   sources, then use that image throughout the invocation. Use
   [the artifact store](../../../../../telos-core/src/modules/universe_artifact_store.rs)
   to check source freshness and toolchain compatibility before using an
   existing image. Record source and artifact digests. Reject mismatches
   with the path and rebuild instruction. Do not rewrite the user's selected
   toolchain or accept a stale image to make a run succeed.
3. For this root only, omit the ordinary self-library build, self edge and
   dependency artifact from the overlay. Supply the canonical builtin through
   the existing toolchain field. Preserve the version, namespace, source
   directory, normalized target entry, development edges and cache ownership
   of the overlay. The test world has no right to private builtin state.
   Apply this rule to checks, builds for `--no-run`, tests and benchmarks
   that use this overlay. Leave ordinary packages' library edges intact.
4. Keep `Manifest::test_topology` generic. It describes the library unit
   variant because the package has `[lib]`. For the canonical builtin,
   the proposed default collection omits that synthetic build and selects
   the test world. An explicit `--lib` must diagnose the unsupported
   builtin unit variant and point to `--tests` until a genuine builtin unit
   lane exists. No silent empty pass. Test the default, `--tests`, `--test`,
   repository `-p universe` and multi-member routes.
5. Build Hypothesis through the existing development graph against the same
   image. Keep normal dependencies, prelude, library graph and bootstrap free
   of this edge. Verify development-only resolution in both workspace and
   standalone paths. Inspect lockfile changes and prove a production-only
   client compiles without the generator package. Receipt authority must
   follow the chosen image into fresh worker processes.
6. For a source-denied replay, retain the validated image, compiled client,
   dependencies and trusted receipts. Deny access to provider source and
   fallback compilation. Replay callable entries from artifacts where
   supported. Module discovery, parsing and source diagnostics still need
   their test sources. Record source-present client tests against a denied
   provider separately from fully source-free entry invocation.

[CLI selection](../../../../../archon/src/cli.rs),
[overlay assembly](../../../../../archon/src/build.rs),
[workspace scheduling](../../../../../archon/src/scheduler.rs),
[resolution](../../../../../archon/src/resolve.rs) and
[toolchain loading](../../../../../archon/src/toolchain.rs) are the first
places to inspect. Keep the creation of Universe authority in the existing
compiler and toolchain path. If direct execution already works on a newer
revision, prove the graph above and skip redundant changes.

## One test world with two forms of registration

Preserve the existing manifest and the eight behavior targets. New targets
follow the same structure. A proposed fragment of the tree looks like this.

```text
packages/universe/
  src/                                  shipping declarations, including testing
  tests/testing/
    .telos                              exposes target modules
    assertions/
      .telos                            imports both assertion modules
      user-assertions-test.telos
      extended-assertions-test.telos
    option/
      .telos                            imports callable modules only
      combinators-test.telos
      laws-test.telos
      examples-test.telos
      bench-test.telos
      observations/
        combinators/option_chain_none_short_circuits.telos
        negative/absence_none_no_constructor.telos
    iteration/
      .telos
      constructors-test.telos
      observations/
        negative/from_next_wrong_result_type.telos
```

* [Module topology](../../../../../telos-modules/src/testing.rs) infers direct
  child targets. The world marker uses `expose .option`. The target marker
  uses `import .combinators_test` for `combinators-test.telos` and analogous
  imports for the rest. A helper lives under its consuming target, contributes
  no registration and cannot become a separate empty test target. Reuse
  module resolution for imports and physical hyphen/underscore normalization.
* A suite module may use `@!suite`, `@!suite("option.combinators")` or its
  implicit module identity. A suite groups cases for reporting and filtering.
  Its compiler-owned registrations come from the target's checked module
  graph. A helper import must not cause duplicate registration or include
  dependency tests. The reflective `TestCatalog.discover` API has a separate
  purpose in framework self-tests.
* An independent `@!test` module contributes one case. Register it through
  lexical header discovery under the admitted tests world, even with an
  invalid body. The `observations/` directory is an organization convention,
  never registration authority. Do not import these files from the suite
  marker. A standalone module may import normal helpers. Reject a module
  test imported into a suite, another module test, or a second target.
* Use the same module path rules as the production resolver for nested
  observation directories. Verify that a nested standalone entry is
  resolvable without making its siblings members of the executable closure.
  Where directory markers are required, use declaration-free markers.
  Reject ambiguous roots, duplicate canonical paths and escapes across
  package boundaries. Report an observation file missing its header in the
  inventory gate. Leave the legacy `tests/source` descriptor lane unchanged.
* Reject duplicate primary attributes, conflicting headers, malformed suite
  names and callable registrations in `@!test` modules. Surface unsupported
  policy at discovery or planning. An invalid policy cannot satisfy an
  expected parser or checker error. Empty suites and excluded files must
  remain distinguishable from executed cases.

## Discovery, identity and selection

Extend `WorkspaceTestCatalog` and the immutable execution plan. Store the
execution form on an entry. Do not invent a guest callable for a source file.

| Form | Logical identity | Execution authority |
|---|---|---|
| Callable | Existing `StableTestId::derive` over target, registration kind, module, owner and selector | Validated private `TestEntryId` bound to this executable and adapter |
| Module test, proposed | Existing stable-ID infrastructure with a distinct module domain over canonical package, target and module path | Authenticated header, exact revision, admitted graph and matching compile and observation products |
| Legacy descriptor | Existing `StableTestId::derive_source` and fixture path | Existing validated descriptor and materialization path |

Keep the logical ID stable across comment-only edits, suite label changes
and artifact regeneration for unchanged logical declarations. Module or
target moves require an explicit old-to-new mapping. A revision changes
execution validity even when the logical ID stays the same. Bind the plan
to the image, effective policy, source and dependency digests, compiler
configuration and selected sites. A stale plan must fail or replan before
guest execution. Reuse existing catalog validation. If new portable fields
are needed, version them in the artifact crate and test compatibility.

* Merge for listing and selection before launching any body. Report kind,
  form, target, suite, canonical ID and location. `--list` and `--catalog`
  run zero user bodies. A discovered source case has no implied semantic
  success. `--no-run` builds valid callable targets and validates module
  plans without entering guest code or treating intentional rejections
  as successfully executed cases.
* Default `archon test` covers tests, standalone examples and properties.
  Represent a module as kind `test` with a distinct execution form. Match
  implicit and named suites, target and text filters, tags, exact IDs,
  history and shards once. Sort deterministically before partitioning.
  A missing ID, duplicate identity or empty required selection fails.
  Distinguish filtered, skipped, unchanged and missing cases.
* Today `run_test_command` narrows `--tests`, `--test`, `--kind`, `--seed`
  and other runtime-only options to the runtime lane. Collect module tests
  as part of the selected tests-world targets, including check-only cases,
  so these selectors cannot silently drop them. Leave `--lane source` for
  legacy descriptors during coexistence. Reject incompatible options and
  keep replay restricted to one property. Test `--failed` and `--changed`
  with changed expected payload, provider image, policy and missing history.
* Keep `archon bench` and `--kind bench` explicit. They use the existing
  benchmark adapter and separate history. No benchmark on the default path.
  A manifest `[[bench]]` target is independent of a callable registration.

## Share the expectation verifier

Move reusable host verification into a library surface in `telos-core`
alongside [compilation](../../../../../telos-core/src/modules/compile.rs) and
[policy authentication](../../../../../telos-core/src/modules/testing_policy_authority.rs).
Keep Archon above core. Leave filesystem inventory, Cargo selectors,
product-mode matrices, disassembly and tuple-specific assertions in the
corpus adapter. Leave selection, deadlines, reporting and scheduling in
Archon. The two clients must call the same evaluator on equivalent inputs.

| Step | Owner and required result |
|---|---|
| Recover | [Testing header](../../../../../telos-modules/src/testing_header.rs) reads the valid lexical prefix without requiring a correct body. Freeze module, source ID, revision, original bytes and header digest. Authenticate canonical testing authority before trusting mode or phase. |
| Attach | [TelosDoc](../../../../../telos-doc/src/directive.rs) parses directives and options. [Semantic expectations](../../../../../telos-semantic/src/expectations.rs) attach them to the exact checked owner and range and resolve expected types in an isolated store. Parse failures use recoverable module docs. |
| Check | Use the existing compiler session, admitted module graph and selected debug, release or unchecked mode. Preserve contract metadata policy. Inspect original checked products, including static values and tuple facts. Expectations never influence inference, dispatch or proof. |
| Compile | Lower only when required. Produce observer sites only for selected owners under an explicit verification profile. Bind sites to module and body identity as well as ranges. Equal offsets in different files must remain distinct. |
| Run | Use the selected image and [VM observer](../../../../../telos-core/src/vm/expectation_observer.rs). Start each independent module in a fresh VM with private sinks. Evaluate each expression once per natural execution. Require at least one hit and a match on every hit. Preserve exceptions, order, rooting and cleanup. |
| Report | Return per-case and per-observation outcomes, phase reached, expected and actual evidence, source span, hit count and first mismatch. Include origin and guest-started status. A failed, blocked or unexecuted required site prevents success. |

For negative cases match the intended phase and structured diagnostic code,
severity, count, attached span, requested message and extra-error policy.
Reject unrelated errors and prefix-only matches. A warning cannot satisfy a
rejection. Match uncaught guest errors by available typed identity, cause and
requested message. Setup failure, stale image, resource exhaustion, host
crash or a different phase never counts. Retain host-only evidence for exact
related labels and typed cause chains until representable. Preserve pre-error
observations and output on the failure path.

Capture stdout and stderr as separate byte streams. Apply the declared exact
flag. Default text matching removes at most one final LF or CRLF from each
side. Keep whole-case output separate from nested expression output. Use
frame and fiber attribution for expression scopes. Reject expression
attribution when the only evidence is a shared buffer. Keep the existing
[independent VM sink tests](../../../../../telos-core/tests/language_corpus/output.rs).

Begin with independent modules. Then support expectations attached to a
selected callable and its lexical closures. Do not activate expectations in
deselected siblings, shared initialization, unrelated helpers or production
dependencies. Keep failing compilation examples independent. Verify
instrumented callable artifacts separately from ordinary private entries.
Until per-draw and shrink attribution is specified and tested, use canonical
assertions inside properties and reject active runtime observations there.
Keep timed benchmark code free of probes. Ordinary documentation comments
and fenced examples create no cases or production instrumentation.

Follow the shared [discovery](../../tooling/expectations/spec/01-module-registration-and-discovery.md),
[activation](../../tooling/expectations/spec/04-attachment-and-activation.md),
[output](../../tooling/expectations/spec/07-output-and-failure-observations.md)
and [artifact](../../tooling/expectations/spec/08-archon-execution-and-artifacts.md)
proposals when implementing these slices. Reconcile any change to accepted
identity, visibility or artifact semantics with its owner before proceeding.
