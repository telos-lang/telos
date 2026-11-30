# Ecom compiler verification

This directory is deliberately outside the production source tree. The
negative fixtures are intended to fail semantic analysis independently.
They are not normal runtime tests, and they must not be imported into src.

## Blocker register

See [blockers/README.md](blockers/README.md) for the individually tracked compiler, Universe, library and verification issues, with evidence, reproduction targets, and closure criteria. The register distinguishes source-confirmed gaps from historical failures and unverified candidates.

## Run only once the compiler worktree is ready

Use a mutually compatible Archon binary and Universe artifact:

    python3 examples/ecom/verification/run-negative.py --archon /path/to/archon --toolchain /path/to/toolchain --candidates

The runner first checks the positive ecom package, then builds one temporary
consumer package per fixture using ecom as a path dependency. It requires
Archon's semantic-error exit status (65), a semantic error whose primary
source is the consumer main module, and a primary range overlapping a line
marked ERROR. A parser error, dependency failure, crash, wrong source location,
or arbitrary nonzero exit never constitutes a successful negative test.

Candidate mode is intentionally not a passing suite. Review each diagnostic
against the language contract and write its code and marker line to
expected-diagnostics.json:

    {
      "currency-mismatch": {
        "code": "actual-reviewed-diagnostic-code",
        "line": 4
      }
    }

The example code is a placeholder, not an actual compiler diagnostic.
Run again without --candidates for strict regression checks. The expectation
file is empty until compiler verification is authorized and evidence reviewed.
Cases can be selected with repeatable --case arguments.

## Feature and verification inventory

| Workload | Compiler surfaces exercised | Evidence |
| --- | --- | --- |
| fiscal | Static value classifiers, recursive static evaluation, const data, generic const calls, static getter Family | Inline tests |
| dispatch_pricing | Multi-arm routes, runtime exact cases, overlap resolution, structural protocol, pattern and unbound Families | Inline tests + ambiguity fixture |
| report_packs | Variadic generic parameters, heterogeneous Pack, empty rest, complete and split-lane expansion | Inline tests + arity fixture |
| capability_workflow | Associated types, projected equality constraint, generic pipeline | Inline test + mismatch fixture |
| schema | Applied and value-indexed type reification, descriptor equality/hash, sum/product structural observation | Inline tests; observer implementation pending compiler alignment |
| historical_pricing | Live, unbound, frozen, associated and separately acquired exact implementation | Inline tests |
| logistics_measure | Cross-package const arithmetic, associated dimensions, runtime materialization | Inline test |
| auditing | User-defined attribute, generic implementation transform, Family activation | Inline test |
| product_shapes | Shape composition, slot-only state, default order, const/runtime construction | Inline tests + slot/getter fixtures |
| properties | Bounded exhaustive invariant checks | Inline tests |
| generated_properties | Hypothesis generation, shrinking configuration, seeded test context, captured closures | Inline tests |
| stress | Bound Family dispatch and arithmetic at 100/1000/10000/100000 iterations | Inline test and benchmark registrations |

## Future verification gates (not implemented or executed)

1. Compile the positive library and its dependencies; resolve source defects
   separately from compiler defects. Refresh the generated dependency lock.
2. Run all registered tests, ensuring none are silently omitted.
3. Review negative diagnostic identities and source locations; populate the
   expectation file and run the strict negative suite.
4. Compare optimized/unoptimized and source-backed/artifact-backed results.
5. Establish cross-package incremental mutation fixtures with explicit
   invalidation assertions. Keep these in disposable worktrees.
6. Add capability restriction, viewer-authority negative cases, and live
   dispatch-world replacement once their public APIs are stable.
7. Implement general variadic query projection (current report packs are a
   typed row carrier, not yet a replacement for the GADT projection evaluator).
8. Extend scale profiles to complete order-to-cash workflows and independently
   vary generic and dispatch graph complexity. The current benchmarks are
   microbenchmarks, not a full enterprise performance claim.

## Numeric suffix and static algebra extension

See [numeric-literals.md](numeric-literals.md) for custom measure kinds, currency tariffs, affine points, compile-time production assertions, and the known lexer conflicts. Seven additional negative cases cover incompatible dimensions, coefficients, currencies, affine arithmetic, noncallable bindings and static eligibility. The harness supplies a direct measure dependency for these consumer fixtures.
