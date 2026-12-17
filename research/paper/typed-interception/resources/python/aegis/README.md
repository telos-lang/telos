# Aegis — Python comparison for arm-indexed interception research

This is the Python counterpart of `../../java/aegis`. It models the same three
heterogeneous build requests and distinct artifacts, generic retrieval, two
receivers, explicit authority restriction and revocation. It does not perform
actual compilation, network I/O or security confinement.

## Run

Requires Python 3.12+ and uv. Runtime code is standard-library-only; development
tools are locked in uv.lock.

```bash
uv sync --locked --python 3.12
uv run python -m aegis
uv run pytest -q
uv run mypy
uv run pyright
bash verify.sh
```

Open this directory in PyCharm or IntelliJ IDEA with Python support. Select
`.venv/bin/python` as the interpreter after uv sync, mark src as a source root
if needed, and run the module `aegis`. The typing_tests/negative directory
contains intentionally rejected source, not application code.

## Baselines and reading order

| Baseline | File under src/aegis | Mechanism |
|---|---|---|
| Domain | domain.py, services.py | Frozen records, disjoint unions, overloads and structural protocols |
| Dispatch | dispatch.py | Standard-library singledispatch on the first runtime argument |
| P1 | mediation/dynamic.py | Generic erased invocation; protocol cast is a trust boundary |
| P2 | mediation/validated.py | Explicit arm/result registry and argument normalization |
| P3 | mediation/decorator.py | Explicit mapped protocol and typed per-arm forwarding |
| P4 | mediation/callable.py | ParamSpec and generic result mapping |
| P5 | mediation/operations.py | Structural result-indexed operation algebra |
| P6 | mediation/correlated.py | Explicit overloads yielding a union of homogeneous pairs |
| Authority | capabilities.py | Restricted wrapper, typed/dynamic admission and captured receivers |

## Evidence categories

- tests/: runtime observations (pytest), including invalid dynamic results,
  selected-arm validation, logging, forwarding and revocation.
- typing_tests/positive/: exact assert_type contracts checked by both mypy and Pyright.
- typing_tests/negative/: diagnostic-specific static rejection controls.
- typing_tests/probes/: exploratory inference and overload-body checks, reported
  without assuming an outcome.

An annotation does not perform runtime conversion. The dynamic proxy may advertise
a protocol while violating its contract; the cast is explicit. The validated
proxy checks both components using workload-specific metadata. In particular a
Key carries its value, which supplies a concrete runtime witness, not generic
reification. Static @final does not seal classes at runtime.

The typed implementations are substantive alternatives. ParamSpec preserves
ordinary callable parameter lists; the overloaded callable probe measures whether
the checker also preserves all overloads. A manually declared union of homogeneous
pairs is more precise than a pair of artifact unions. Overload signatures do not
necessarily prove the implementation body preserves input/result correlation.

Wrapper restriction is an API property, not sandboxing against arbitrary
introspection. Budgets are single-threaded and do not refund failed calls.
Deferred computation is repeatable and observes revocation only if it retains
the gate. Neither the Python nor Java fixture models Telos world-aware reselection.

No performance claims are made. A fourth-arm extension and generated-interface
baseline are follow-up experiments, not part of this initial implementation.


## Qualified results

See [evidence/README.md](evidence/README.md) for the observed checker-specific
results and [evidence/verification.log](evidence/verification.log) for the
complete successful verification run.

Both checkers accept the explicit arm-correlated union and reject all five
intentional static violations. Importantly, Pyright also preserves the full
tested overload family through the generic ParamSpec mapper, while mypy
selects only its first overload in this formulation. Both checkers accept
a deliberately inconsistent overload body whose runtime results contradict
the declared overloads. These are separate observations, not a claim that
Python cannot express typed transformation.
