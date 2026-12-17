# Multidimensional dispatch and overlapping applicability

This experiment adds a separate two-argument scheduling domain to temporary
snapshots of the qualified Java and Python applications. It reuses their Pair
representation and Python ParamSpec mapper. It does not change either original
application or implement the corresponding Telos witness.

## Dispatch contract

| Arm | Job type | Target type | Result contract |
|---|---|---|---|
| General | Job | Target | Plan |
| Vector | VectorJob | Target | VectorPlan |
| Accelerated | Job | Accelerator | AcceleratedPlan |
| Intersection | VectorJob | Accelerator | IntersectionPlan |

VectorJob extends Job; Accelerator extends Target. VectorPlan and
AcceleratedPlan independently refine Plan. IntersectionPlan refines both
specialized contracts (Java interfaces and Python multiple inheritance).

Applicability is checked in both argument dimensions. Strict dominance is the
product of the input subtype orders, with at least one strict coordinate.
The resolver requires a unique maximal applicable arm; it does not use
registration order, argument precedence, or a scalar specificity score.
Duplicate signatures, missing arms and incompatible specialization result
contracts are rejected before receiver execution. The missing intersection
leaves the two incomparable parents maximal on vector/accelerator inputs.
The registries are explicit fixture metadata, not native dispatch evidence.

## Baselines

- Java: ordinary overloaded Service, plus an explicit generic Arm<J,T,R>
  descriptor with typed method references, runtime selection, capture and
  replication. A broad Java call uses its statically selected overload.
- Python: explicit runtime Arm registry and SelectedService receiver protocol;
  full overloaded Service with its explicit meet; portable generic TypedArm
  objects preserving both argument indices and the result index independently
  of overloaded-callable inference. A broad call on the runtime Worker can
  select the intersection even though the declared return type is Plan.
- Generic callable mapping: existing Python ParamSpec replicator applied to
  the complete overlapping schedule overload family.

The broad Pair<Plan>/Pair[Plan] contract permits one vector result and one
accelerated result. Neither component satisfies the intersection contract.
The selected-arm validator rejects that pair. The portable typed arm controls
also reject an incorrectly typed pair and incorrectly typed arguments
statically. A deliberately invalid meet result declaration is rejected by the
runtime registry's monotonicity check before either worker runs.

This is not the earlier disjoint-union theorem witness: the general arm is
reachable and its result is a supertype of the specialized results. In
particular, a covariant union containing Pair[Plan] is not an exact disjoint
union of homogeneous pairs. The relevant property here is selected-arm
authority, not an exact finite union at a broad call site.

## Reproduction

From resources/:

```bash
export JAVA_HOME=$(/usr/libexec/java_home -v 17)
python/aegis/.venv/bin/python experiments/multidimensional/qualify.py
```

The harness snapshots both application trees and records their SHA-256 input
manifests. It runs Java 17 strict compilation and runtime witnesses, compiles
three separate negative controls, qualifies the portable Python implementation
with both strict checkers, then adds and measures the full overload family
without suppressing any diagnostics. Exploratory rejection is distinguished
from positive-gate failures. It reuses the original locked Python environment.

## Recorded findings

| Gate or probe | javac 17 | mypy 2.4.1 | Pyright 1.1.414 |
|---|---|---|---|
| Explicit typed arm contracts | Pass | Pass | Pass |
| Full overlapping overload family with meet | Pass | 3 overlap diagnostics | Pass |
| Missing meet | Ambiguous static call rejected | 1 overlap diagnostic | Declaration accepted |
| Generic mapping of complete diamond | Not applicable | 7 diagnostics | Pass |
| Wrong intersection pair | Rejected | Rejected | Rejected |
| Wrong explicit arm inputs | Rejected | Rejected | Rejected |

Runtime qualification passed: Java checked all 24 registration permutations
with four arms and all six permutations with the missing intersection;
Python passed 11 test cases, including corresponding permutation checks.
Both detect runtime ambiguity before receiver execution. The resolver also
checks duplicate signatures, an empty registry, nonmonotone result tokens,
explicit fallback execution and selected-result validation.

Mypy reports an incompatible overlap between the two parent declarations
even when an earlier explicit intersection overload is present. Its generic
callable mapping probe retains the first intersection overload only. Pyright
accepts the full overload family and all four exact result assertions after
generic callable transformation. The missing-meet Python probe tests only
the overload declaration and its body, not a native runtime dispatch
ambiguity rule; Pyright acceptance is not a proof of correct dispatch.
The portable arm-object implementation passes both checkers without ignores.

These results are specific to the recorded checker versions and formulations.
The runtime Worker is synthetic, and the explicit typed arm objects construct
fixture results rather than provide a general multimethod framework.
No performance or arbitrary-world correctness claim is made.

## Evidence

- evidence/inputs.json — fingerprints of original source snapshots
- evidence/results.json — machine-readable outcomes
- evidence/verification.log — commands, diagnostic categories and raw output
