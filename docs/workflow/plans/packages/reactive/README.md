# Telos Reactive Package Plan (`reactive`)

The implementation lives in [pkg/](pkg/README.md). See the [implementation and verification record](STATUS.md) for the current milestone gates, working APIs and open compiler contracts. The [upstream patch plan](upstream/REACTUP.C1.P1.md) includes a [reproducer ledger](upstream/REACTUP.C1.P1.md#reproducer-ledger), owning files and acceptance gates. Promotion to `packages/reactive/` remains pending.

The runtime uses Universe, `slotmap` and `state`. The tests also use `hypothesis`. All modes share the same dependency graph.

## 1. Directory Map

| Path | Ownership |
|---|---|
| [spec/](spec/README.md) | Authoritative package specifications: semantic profile, data model, push-pull propagation algorithms, public/package-private APIs, proxy/interception semantics, transforming proxies, ATTR001 attributes, and conformance/verification contracts. |
| [design/](design/README.md) | Vision for developer ergonomics, enforced reactive style, relationship to `packages/state`, and detailed architectural trade-off discussions (ADRs). |
| [pkg/](pkg/README.md) | Staged Telos library, runtime tests, compiler probes, examples, benchmarks and guides. |
| [upstream/](upstream/PROGRAM.md) | Proposed compiler, Universe, state and attribute work with a [checkpoint](upstream/CHECKPOINT.md) and [patch-grade plan](upstream/REACTUP.C1.P1.md). |

## 2. Incremental Planning & Specification Work Packages

| Turn | Work Package | Target Files | Status |
|---|---|---|---|
| **Turn 1** | Foundation, Semantic Profile, Core Types, Errors & Vision | `spec/README.md`, `spec/core-types-and-errors.md`, `design/vision-and-ergonomics.md` | **Complete** |
| **Turn 2** | Graph Engine, 3-Color Push-Pull Algorithms & Scope Ownership | `spec/graph-and-propagation.md`, `design/propagation-and-ownership.md` | **Complete** |
| **Turn 3** | Typed Proxy Interception, Selector Routing & Capability Attenuation | `spec/proxy-interception.md`, `design/proxy-and-capability-design.md` | **Complete** |
| **Turn 4** | Higher-Kinded Transforming Proxies & ATTR001 Attributes | `spec/transforming-proxies.md`, `spec/attributes.md`, `design/architecture-decisions.md` | **Complete** |
| **Turn 5** | Verification, Conformance, Benchmarks & Skeleton Consistency Audit | `spec/verification-and-conformance.md`, `pkg/src/{proxy,transform}/README.md`, `README.md` | **Complete** |

## 3. Staged Implementation Milestones (Post-Planning)

| Milestone | Scope | Primary Artifacts | Exit Criteria |
|---|---|---|---|
| **M1 — Core Graph & Ownership** | `reactive.error`, `reactive.core`, `reactive.scope`, `reactive.graph` (`SlotMap` arenas, 3-color push-pull, `batch`, `untracked`, `ReactiveScope`) | `pkg/src/error/`, `core/`, `scope/`, `graph/` | Diamond glitch-freedom, early cutoff, cycle detection, and `hypothesis` DAG property tests passing. |
| **M2 — Typed Proxy Interception & Attenuation** | `reactive.proxy` (`ReactiveInterceptor<S>`, 5-way `SelectorKind` partition, `ReactiveHandle<S>`, `forward`-backed `ObservableCarrier`, `Capability.attenuate` `ReadOnlySurface<S>`) | `pkg/src/proxy/` | `PROXY-TARGET-PROOF` positive/negative tests, `SelectorPattern` watcher tests, and `CAP-DYNAMIC-CONFINED` tests passing. |
| **M3 — Transforming Proxies** | `reactive.transform` (`Signalized<S>`, `ReactivePipeline<S>`, `LowerArguments<ReadSignal>`) | `pkg/src/transform/` | `XFORM-ADMISSION-TRIVIAL` and `XFORM-ADMISSION-PREMISE` positive/negative suites passing. |
| **M4 — ATTR001 Attributes** | `reactive.attr` (`@reactive`, `@computed`, `@action`, `@untracked`) | `pkg/src/attr/` | Nominal identity preservation (`x is T`), `LayoutSlot` per-receiver isolation, and interop with proxy/explicit graphs verified. |
| **M5 — Examples, Benchmarks & Promotion** | End-to-end e-commerce reactive demo, micro-benchmarks, CLI runner (`src/bin`), promotion to `packages/reactive/` | `pkg/examples/`, `pkg/bench/`, `pkg/src/bin/` | All examples and benchmarks reproducible; zero regressions across workspace suites. |
