# Completion gate

Worktree: `const-data`, branch `feat/const-data`, 2026-11-30.

The package is a substantial native Telos frontend, not yet a verified complete
replacement for the Rust frontend. The following gate is deliberately explicit.

| Gate | Status |
| --- | --- |
| Package migration and removal of obsolete example | Done |
| Test root migration and modular source layout | Done; 38 source modules, 9 test modules |
| Local dependency and grammar route structure | Passed (53 routes) |
| Telosdoc and formatting pass | Done at source level |
| Source-syntax check, implementation and tests | Passed (47 files) |
| Reference-syntax check, isolated probes and fixtures | Passed (8 files) |
| Reference corpus classification | Passed (259 files) |
| Semantic package check | Blocked by canonical Universe |
| Native Testkit and malformed corpus | Blocked before execution |
| Self-hosted corpus acceptance/token coverage | Blocked before execution |
| Shared expression normalization | Rust oracle verified (33 cases); native blocked |
| Logical token comparison | Rust oracle verified (14 fixtures, 228 expectations); native blocked |
| Local syntax-shape audit | Passed (335 explicit lane checks, 2 declined) |
| Full normalized AST comparison | Shared expression subset only |
| Full grammar and lexical parity | Not established |
| Advanced capability integration | Gates authored, not executed |

## Re-entry sequence

1. Repair the external toolchain publication through the compiler task. Do not
   change the parser to hide the missing `UnboundFamily` native binding proof.
2. Run Archon check and runtime target in the package, fix semantic diagnostics
   and every reproducible failing test. Source syntax acceptance is insufficient.
3. Run corpus fixtures, then self corpus, then Universe corpus. Keep both
   reference failures and Telos failures classified, with isolated shrunk input.
4. Run registered normalized expression and lexical comparisons; expand to declarations, types, patterns, selectors and decoded literal payloads. Corpus acceptance is not AST equality.
5. Close unresolved grammar contracts: data/behavior result heads, attached
   GADT behavior, arbitrary static classifier/value forms, selector/reference
   edge cases, explicit collection heads and expansion, context-specific
   declaration legality, nested interpolation conformance and absolute diagnostic rebasing, remaining
   logical newline and recovery parity. See coverage ledger for details.
6. Execute the five advanced capability probes. Integrate only verified
   capabilities, retaining a deterministic baseline until then.
7. Require successful semantic/runtime tests, self corpus and Universe corpus,
   malformed-input termination and normalized comparison before claiming full
   self-hosted parser conformance.

## Decisions and limits

The parser preserves unresolved result-only data heads rather than inventing
an authoritative disambiguation rule. Sum phase validation is performed only
where no unresolved signature candidate can change the classification. The
string scanner exposes decoded text and interpolation spans. The parser now
parses embedded expressions in bounded, separate fragment arenas, so physical
token coverage is not duplicated and nested diagnostics are rebased. Runtime
correctness of this design remains unverified. Protocol/storage and
modifier legality checks are partial syntax-level checks, not semantic formation.
The corpus runner does not silently treat a blocked compiler as a pass.

## Modular refactor gate

The production parser now depends on a typed grammar context implemented by
the concrete session. This deliberately avoids cross-module inherent impls,
which the owning behavior rules prohibit. The layout checker proves a
source-level acyclic dependency graph and matching route declarations; semantic
compilation must still establish every import, conformance, generic route and
cross-domain activation. Do not mistake the source-level structure check for
compiler evidence. The facade preserves parse function signatures and adds
the interpolation fragment table to ParseOutput.

The test tree is now rooted at \`tests/\` and both corpus and syntax tooling
follow that layout recursively.
