# Consolidation baseline and planning migration

## Semantic failure triage

The [semantic failure ledger](semantic-failure-triage.md) records the 161
failures from the handoff log, their source locations and proposed next steps.
It is a source review; the ledger does not certify a new test run.

The starting revision was `dbaf71907a66540d6aaca9a1c695d8b2295f051c` on `candidate/foundational-consolidation-20261216`. The existing working changes include the conversion to TelosDoc. The figures below describe that working tree. They are inventory counts, independent of test outcomes.

## Test inputs

- [Corpus before cleanup](corpus-before.tsv) lists 968 files. There are 967 drivers with `@!test` and expectation lines, with 832 run, 91 check and 44 parse headers. The sole helper is `classes/lib/point_holder.telos`. No language sidecars remain. Run includes both success and runtime failure. Phase counts cannot be used as positive and negative counts.
- The separate tuple workspace contained 40 Telos sources. Its runner registered 38 plus separate package qualification for two. The prior walkthrough reported four passing Rust tests under the tuple filter. The negative and runtime-error helpers accepted a mode parameter without setting the corresponding compilation option. Recheck both modes after migration.
- [Rust source leads](rust-sources-before.tsv) contains 3,629 candidate test functions in six crates using string and source-keyword searches. The host hint looks for operations such as heap, bytecode, snapshot, artifact and span access. Both categories require reading the assertions. The scan misses macros, shared helpers, escaped strings and sources without the keywords. It can include unrelated text.
- [Rust name leads](rust-names-before.tsv) lists 353 file, module and function hits from milestone and tuple spellings. Line numbers refer to the starting checkout. Keep real version numbers and check additional filenames and selectors manually.

The previous implementer reported unresolved `universe.pack` imports, iteration disassembly, display output isolation and while-let truncation. The local December 21 integration record also reports `ReplImportRequiresProjectContext` for a raising tuple subscript. Reproduce each before classifying it. No new executable pass is claimed here.

## Planning migration

The two former roots contained 2,673 tracked files. One obsolete Ecom implementation plan was retired. Its [walkthrough](../planning/packages/ecom/telos-patch-1-luna-walkthrough.md) records the implementation and the [later certification report](../../plans/packages/ecom/ecom-runtime-certification.md) records focused passing tests and remaining gaps. The other 2,672 paths were relocated, including the replaced top-level index. Ownership now follows the [topic index](../../plans/README.md). Evidence, journals and implementation logs moved under [planning history](../planning/). The tuple release validator still consumes its qualification schema. The corpus and package test temporarily follow the moved inputs until the runner migration.

The former 145 workflow tickets had 27 planned, 74 open and 44 closed files. The 43 individual Archon tickets now use `opt.compile.archon.<subject>`, preserve the old identifier and have codes T0156 through T0198. The initial split is 29 completed scopes, nine partial and five planned. See [completed work](../planning/optimization/compiler/archon/closed.md) and [remaining work](../../plans/optimization/compiler/archon/tickets/README.md). This classification uses the documented structural, measured or census result for each bounded ticket. Broader performance claims still need their named evidence. Recheck mixed scopes before final sign-off.

Some historical logs and IDE measurements were absent at the starting revision. Their locations are retained in text where no live link target exists. Existing untracked integration notes remain owned by their author. Use the active plan index to translate old paths in those notes.

## Checks before parallel implementation

All 2,672 surviving paths were present and visible to Git. The 130 ignored local files stayed ignored. The task census found 188 unique codes and 188 distinct filenames. The collections Markdown checker passed for plans, tasks, relocated history and this directory. The scoped tracked diff passed whitespace checks. Moved shell and Python scripts passed syntax checks.

`python3 -B scripts/validate_release_gate.py --check-tdrs --check-schemas` passed. The default Python lacked jsonschema, so the initial unit run failed 11 of 12 tests. With the declared dependency, `uv run --no-project --with-requirements scripts/requirements-release-gate.txt python -B scripts/test_validate_release_gate.py` passed all 12. No Cargo build, language execution or release certification was part of the planning migration.
