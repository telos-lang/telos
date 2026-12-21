# B0 baseline and producer qualification

Baseline Rust revision `66f908426`. The branch decision commit changed
documentation only. [Archive inventory](b-archive-delta-ledger.md).

Debug, shared target, incremental off, strict Universe, 32 MiB stack.
The artifact and generation state came from the final A6 cold build.
The combined filter used two test threads and the substrings
`stable_tuple_`, `tuple_projection`, `sequence_publication::tests`,
`const_native` and `header_witness`. Subset counts overlap.

| Target | Result |
| --- | --- |
| [Semantic integration](telos-semantic_--test_semantic.txt) | 72/72 including 65 stable Tuple, 9 projection and 17 G4 matches |
| [Semantic unit](telos-semantic_--lib.txt) | 20/20 including 5 publication tests |
| [Core unit](telos-core_--lib.txt) | 32/32 including 7 checked-Pack tests, view GC and stale getter prefix |
| [Core integration](telos-core_--test_core.txt) | 35/45 |
| [Caller-frame controls](frame.txt) | 5/5 using the same pre-change test binary |
| [G4 artifact rerun](strict-g4.txt) | 3/10 of the failures passed with TELOS_TEST_G4_ARTIFACT explicitly bound and one test thread |

The two endpoint admission controls and raising subscript import require
the explicit G4 artifact. Four environment conflicts, broad open-receiver
Option identity, computed-key subtype activation and Range codec rejection
remain active. The original integration target remains failed.

B1 already has same-frame immutable parameter aliases at the checked
binding boundary. The artifact controls reject a forged initializer,
alias bypass, a same-typed spare and a substituted span. The chain tests
authenticate primitive values, getters, Range endpoints and final builder
mutations. B3 already substitutes the active replay frame across different
arities, checks empty captures, authenticates qualified and imported module
receivers and rejects provider substitution. Preserve these candidate
paths. Further portable and mixed-lane qualification belongs to B5/B6.
