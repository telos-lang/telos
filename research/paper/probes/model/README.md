# Finite dispatch reference model

**Status:** planned executable probes; none of the commands below has been run. This package uses only the Python standard library. It is a small reference artifact for the research claims, not a Telos runtime, compiler, or proof assistant model.

Run commands from this directory (`research/paper/probes`) with Python 3.10 or later. Each command is listed separately so the smoke checks can be run narrowly. There is intentionally no run-all script.

## Files

| File | Purpose |
|---|---|
| [`core.py`](core.py) | Immutable finite type graph, route/world values, independent selectors, call/direct/absence certificates, atomic code registration/publication, and a route-key dependency index. |
| [`fixtures.py`](fixtures.py) | Fixed nominal hierarchy and valid starting worlds used by examples. |
| [`test_selector.py`](test_selector.py) | Specificity, incomparable minima, meet-arm, unknown-guard, duplicate-domain, and selector differential cases. |
| [`test_certificates.py`](test_certificates.py) | Coverage, caller result covariance, world-level result monotonicity, empty domains, callable parameter contravariance/result covariance, exact receiver and generic identities, unknown guards, and direct-body identity. |
| [`test_transactions.py`](test_transactions.py) | Atomic load/publication, exact old-state preservation on rejection, duplicate-code rejection, direct-body dependency protection, epoch behavior, and retention of newly registered dependencies. |
| [`test_incremental.py`](test_incremental.py) | Full/indexed verdict/reason/state equivalence, changed-key locality, negative-lookup insertion, exact-binding mutation, global world-invalid controls, and fixed-universe rejection. |
| [`test_history.py`](test_history.py) | Reproducible safe/unsafe candidate-history control. |
| [`enumerate.py`](enumerate.py) | Exhaustive selector comparison over bounded unary route families; emits one JSON object. |
| [`history.py`](history.py) | Seeded edit history; emits a JSON object with each attempted edit and verdict. |

`select_reference` defines the denotational rule directly: among admitting arms, a selected arm must be a subtype of every other admitting arm. `select_minima` separately computes pairwise strict dominance and retains the undominated set. It accepts only one minimum. The tests compare these definitions and include an incomparable-minima example with and without a meet arm; no false counterexample is asserted between a unique minimum and a least element in a finite partial order.

## Planned commands

Run the smallest focused selector and certificate checks:

```sh
python3 -m unittest model.test_selector
python3 -m unittest model.test_certificates
```

The transaction and incremental checks are separate. They are still model-level controls: transaction tests exercise sequential atomic state values, while incremental tests compare the selective dependency path with the full validator and retain a full world-coherence check:

```sh
python3 -m unittest model.test_transactions
python3 -m unittest model.test_incremental
```

The history control is deterministic for a chosen seed:

```sh
python3 -m unittest model.test_history
python3 -m model.history --seed 314159 --steps 40
```

The small exhaustive bound is the initial smoke-sized selector check; a larger bound covers every subset of the nine unary parameter/result arm shapes in the fixture:

```sh
python3 -m model.enumerate --max-arms 3
python3 -m model.enumerate --max-arms 9
```

At `--max-arms 3`, the enumerator visits 130 arm subsets and compares seven exact argument tags for each (910 selector comparisons). At `--max-arms 9`, it visits all 512 subsets and compares 3,584 selector cases. These are planned bounds, not acquired results. The larger command is still small; it is not a benchmark.

## Output schemas

`model.enumerate` writes one JSON object with these fields:

```json
{
  "artifact": "finite-selector-enumerator-v1",
  "status": "executed",
  "type_graph": "demo_graph",
  "runtime_types": 7,
  "possible_unary_arms": 9,
  "max_arms": 3,
  "worlds_checked": 130,
  "invalid_worlds": "computed integer",
  "selector_cases_compared": 910,
  "oracle_algorithm_disagreements": "computed integer"
}
```

The integer examples reflect configured bounds, not a recorded execution. When run, the CLI includes `status: "executed"`; `model.history` writes that field plus `artifact`, `seed`, `steps`, accepted-covariant and rejected-widening counts, final epoch, and a per-step history containing the operation, verdict, reasons, and epoch. Preserve the JSON verbatim if commands are later run; add source revision, Python version, exact command, and timestamp in the experiment manifest that consumes it. Do not report a model output as a Telos result.

## Model boundary

The finite subtype universe is fixed across a publication history. Route entries are keyed by exact receiver type and selector; this model does not implement inherited receiver-table construction or the production dispatch pipeline. Argument route specificity uses componentwise nominal subtyping. World formation also requires covariant declared results along comparable arm domains: a more-specific arm's result must be a subtype of every broader comparable arm's result. The finite condition table returns `unknown` for absent evidence, and all validators fail closed. Exact generic descriptor identity is part of each selection key. World coherence is checked over the fixture's finite exact argument types.

Arms contain a declared result type, binding identity, and body digest, but their bodies are opaque. This package cannot prove that a body returns the declared type, that bytecode matches the metadata, or that a compiler emitted a complete dependency certificate. It does not model parsing, source typechecking, object layouts, state migration, structural types, unbounded generic inference, reflective handles, proxies, caches, concurrency, garbage collection, or actual send capture. The finite reference model therefore supports bounded selector and metadata-validation hypotheses only.

`publish_incremental` deliberately retains a full world-coherence check and selectively rechecks dependencies by changed route key. `SelectorAbsentCert` makes missing keys explicit in the reverse index so insertion of a previously absent route is visible. The model does not benchmark this path, prove index completeness for arbitrary future dependency kinds, or replace the separate implementation-level concurrency and artifact-conformance plans.
