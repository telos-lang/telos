# Telos current IASR state

Status: source audit checkpoint on `feat/const-data` at HEAD `89fa9338f45d5be29527602568db8453853e3abb`.

This directory distinguishes **implemented optimization behavior**, **representation infrastructure**, **known correctness gates**, and **planned extensions**. A type appearing in `VirtualProductKind` does not by itself prove useful scalar replacement is reachable.

## Capability matrix

| Capability | Live status | Evidence / limitation |
| --- | --- | --- |
| Nullary Data | Already immediate | `LoadDataSingleton` / singleton representation; no positive-arity allocation to remove |
| Immutable local Data projection | Implemented | Direct `GetDataComponent` chains can read virtual leaves |
| Ephemeral `Data(...).component` | Implemented | Short-lived virtual scratch path |
| One delayed whole-value use | Implemented | Virtual local can materialize at the single whole-value consumer |
| Branch-local materialization | Structurally implemented | Materialization opcode is emitted at consumer; dynamic path qualification is E005 |
| Nested direct products | Intended but unsound | E003 nested offset convention double-adds nonzero child offsets |
| Virtual-let lexical publication | Implemented but unsound | E011: source symbol is published before initializer compilation |
| Represented Data | Incorrectly admitted | E009: virtualization can skip/delay effectful `StorageRepresentation.initialize/read` |
| Immutable alias propagation | Not implemented | T0024 |
| Mutable product rebinding | Not implemented | T0145; current planner rejects mutable/reassigned bindings |
| Same-shape CFG joins | Not implemented | T0147 |
| Source closure capture | Conservatively rejected | T0152 |
| Semantic-while synthesized capture | Unsound edge | E010: planner misses codegen-created fallback closure capture |
| Sacred literal-block capture | Conservatively rejected | Safe but loses fast-path virtualization; later narrow T0152 recovery possible |
| Tuple shape/rematerialization | Infrastructure implemented | `VirtualProductKind::Tuple`, static build/rematerialize available |
| Top-level Tuple scalar projection | Effectively absent | `at(_)` is an ordinary behavioral call; planner has no Tuple projection use |
| Record shape/rematerialization | Infrastructure implemented | `VirtualProductKind::Record`, canonical key mapping/build available |
| Top-level Record scalar projection | Effectively absent | `get(_)` is an ordinary behavioral call; planner has no Record projection use |
| Pack first-class scalar replacement | Absent | No `VirtualProductKind::Pack`; separate argument/rest transport program |
| Dynamic argument Pack avoidance | Partly implemented | `InvokePack` consumes private builder vectors without final Pack root |
| Rest Pack view | Not implemented for activation window | Current rest paths copy/materialize Pack; spec allows view/virtual representation |
| Simple exact variant payload | Implemented under strict rules | Zero whole-value use; known exact variant |
| Generic variant retained case env | Unsound edge | E013: type-binding-only case state can be discarded |
| General structural equality/hash/=== | Not virtualized | T0153; represented reads add effect obligations |
| Exact class/type virtual observation | Planned candidate | T0153; result can often derive from retained semantic identity |
| Static/const aggregate folding | Separate domain | T0029; canonical static evaluator + lazy cached runtime materialization already exist |
| Product destructuring without intermediate aggregate | Not implemented | E014; exact product patterns already carry useful coordinates/irrefutability authority |
| Exact live Family capability virtualization | Not implemented | T0023/E015; current MakeFamily allocates and forces receiver Value |
| General exact inline, source-backed | Planned | T0070 -> T0022; needed for imported Ecom Money.plus in workspace/source-backed lane |
| General exact inline, source-free SourceBody | Body unavailable today | Imported CallableAnalysis has proofs/facts but no general executable runtime body program |
| Inlined product result propagation | Not implemented | T0026 |
| Out-of-line unboxed product ABI | Not implemented / deferred | T0031 after inline/devirtualization profiling |
| Native-width materialized slots | Partial live infrastructure / planned broadening | T0148 |
| Native-width VM virtual leaves | Not implemented | T0151; requires typed scalar local lane architecture |
| General SSA product representation | Not present | Current evidence does not justify it for first T0145/T0147 slice |

## Default-mode correctness containment

Product optimization is enabled by default. The source audit therefore treats these as production/default-mode correctness gates rather than optional research limitations:

1. **C0 / E011** — defer virtual binding publication until initializer success;
2. **C1 / E003** — use subshape-relative nested coordinates;
3. **C2 / E009** — conservatively exclude represented Data;
4. **C3 / E013** — exclude generic variants needing retained constructor case environment/evidence;
5. **C4 / E010** — conservatively treat semantic-while fallback use as capture until the leaf-upvalue bridge is implemented.

See `../09-decisions/correctness-containment.md`.

## What current LANG005 really optimizes

The strongest currently reachable, intended case is:

    small immutable non-global Data
      + exact resolved construction
      + direct component projections
      + no unsupported capture/reassignment
      + at most one whole-value use
      + no repeated deeper-loop whole-value use

with the additional correctness exclusions identified by this research.

The current implementation should **not** be summarized as universal scalar replacement for Data/Tuple/Record/Variant. The infrastructure spans more product kinds than the use analysis and correctness proof currently support.

## Representation economics

Current virtual leaves are universal 16-byte `Value` frame slots.

Canonical materialized products can be denser:
- Bool/Float/Symbol physical slots can be one 64-bit word;
- `ProductStorage` stores up to two words inline;
- Tuple object payload is embedded directly in the arena object;
- Record/Data payload objects are boxed;
- larger product storage uses a secondary boxed word slice.

Consequently the temporary eight-leaf ceiling is a safety bound, not an empirically justified profitability threshold.

## Measurement blind spots

Current low-cardinality counters are insufficient:

- compiler product counters report aggregate virtualized/materialized totals only;
- ephemeral virtual projection bypasses the binding decision counters;
- declared runtime product counters are incompletely incremented;
- guest heap allocation counters do not count Data/Record boxes, ProductWords boxes, anonymous-build temporary vectors or other host allocations;
- Tuple/Record guest allocations are lumped into `other_allocations`.

T0019-class attribution must be implemented before performance ranking.

## Separate compilation

The semantic artifact retains enough authority for:
- represented component identity/effects;
- checked generic case-call certificates;
- exact construction/call identities.

One incremental issue remains: AttributePublication's reusable product digest omits the exact privileged application/storage target identity even though provider input fingerprinting sees it. A reusable represented-component eligibility query should not depend on that incomplete product fingerprint until corrected.

## Static values

Compile-time static aggregates already use the canonical static evaluator and recursive runtime descriptors. `LoadStaticConstant` lazily materializes and caches one runtime value per static constant.

T0029 owns folding static construction/projection. IASR should not duplicate static evaluation.

## Immediate implementation implication

Before broadening optimization scope, repair/contain current default-enabled correctness edges. After that:

    T0019 attribution
      -> M3 dynamic baseline
      -> T0145/T0026 on one-leaf Ecom Money
      -> T0024/T0025/T0147 as measured causes require
      -> re-profile
      -> T0152/T0153/T0031/T0151 only from residual evidence

The current source audit does not justify a general SSA rewrite or a universal unboxed ABI.
