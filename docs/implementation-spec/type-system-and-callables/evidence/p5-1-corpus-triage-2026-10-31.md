# P5.1 corpus triage, 2026-10-31

Command: `RUSTFLAGS='' RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test language-corpus -- --nocapture`.
Result: **23 passed, 49 failed**, 0 ignored, 72 selected, 242.28 seconds.
Each corpus group stops at its first failing fixture. This result does not
classify later fixtures in those groups. The earlier handoff reports that a
clean HEAD checkout cannot build its Universe artifact, so this is not a
baseline comparison.

| First-failure family | Groups or examples | Classification |
|---|---|---|
| Missing iteration lowering | `bindings`, `bytes`, `control_flow`, `iteration`, `iteration_negative`; `iteration_disasm` also reports a disassembly failure | C: missing canonical loop products; cause relative to this shared tree is unconfirmed. |
| Missing collection methods | `blocks` (`fold`), `collections` (`toList`), `iterator` (`map`), `list` (`each`), `membership` (`contains`), `rest_dispatch` (`each`), `sequence` (`all`); negative groups also encounter earlier missing methods | C: failures occur before the intended fixture assertions; ownership and causation are unconfirmed. |
| Constructor and inheritance | `dispatch`, `inheritance`, `output::display_override_stays_on_fixture_sink`, and `classes` | C: constructor products and superclass calls fail; the `classes` result also invalidates the catch fixture evidence below. |
| Diagnostic renderer panic | `bytes_negative`, `decorators`, `functions_negative`, `strings_negative`, `time_negative` | C: `telos-diagnostics/src/snippet.rs:151` indexes an empty source string. The underlying diagnostics remain unclassified. |
| Type or semantic product failure | `booleans`, `functional`, `random`, `random_syntax`, `static_data`, `strings`, `time`; generic underconstraint also masks a collections negative test | C: distinct diagnostics need separate causal analysis. |
| Missing bindings, links, or other dispatch | `arithmetic` (`SelectorPattern` runtime read), `concurrency` (`Future`), `functions` (`Unit`), `math` (`degrees`), `path` (`Path`), plus `errors`, `family`, `streams`, and other negative groups | C: first failures do not establish cause or behavior of later fixtures. |
| Expected diagnostic or failure phase mismatch | `classes_negative`, `compile_errors`, `indexing_negative`, `runtime_errors`, `syntax_errors`, and several negative groups listed above | C: compare each actual diagnostic and phase before assigning ownership. |
| Sequence-literal lowering | `absence` | C: the first fixture lacks a sequence literal lowering specification. |

The `classes/catch_override_immune.telos` fixture expected `catch-all: boom`,
but printed `catch-all: <Oops instance> does not understand 'new(_)'`. The
catch-all handles an error raised during construction, so this run does not
exercise matching an `Oops` against `Other` and does not prove override immunity.
The `membership` group stops at `bytes_membership.telos`, before the new
`is in` fixtures. Neither group establishes whether its later fixtures pass.

The failure list also includes `concurrency_negative`, `iterator_negative`,
`path_negative`, `sequence_negative`, and `streams_negative`; their first
reported expected-error mismatch is not a baseline classification. No failed
group is attributed to P5.1 solely from this run.
