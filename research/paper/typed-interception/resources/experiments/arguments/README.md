# Argument-transforming interception

## Objective

This experiment maps both arguments and results of the original Aegis build
service. The exposed input types are nominally distinct from source jobs.
The result transformation remains two-receiver replication. Both implementations
reuse the original deterministic workers, artifacts and Pair representation.

| Exposed arm | Source arm | Mapped result |
|---|---|---|
| ExpressionText, endpoint string | Expression, Backend | Pair<ExpressionArtifact> |
| StatementText, endpoint string | Statement, Backend | Pair<StatementArtifact> |
| ModuleManifest, endpoint string | ModuleJob, Backend | Pair<ModuleArtifact> |
| Ticket<T> | Key<T> | Pair<T> |

Expression/statement text is stripped and rejected if empty. Module manifests
combine two normalized fields into one source string. The endpoint names edge
and cloud lower to LOCAL and REMOTE. A retrieval ticket must have read scope;
its key retains the artifact index. This is a synthetic scope check, not a
security capability or authentication mechanism.

## Implementations

- Java TypedGateway and Python TypedGateway implement the mapped surface
  explicitly. Route<E,J,R> ties an exposed input E to the lowered source job J
  and the selected result R. The reusable transform function lowers once and
  forwards the same job and backend to both receivers.
- Java dynamic uses a standard reflective proxy. Its selected contract comes
  from the exposed Method signature. Python dynamic uses the existing
  DynamicProxy and canonical exposed signatures to normalize invocation
  arguments. Its selected contract is recovered from the exposed request class.
  Both use explicit source/result class metadata and an optional validator.
  The unvalidated handlers can return a valid source result for the wrong arm.
- Python adapt uses ParamSpec to preserve an arbitrary exposed callable
  signature, but maps it to an independently indexed source argument pack A.
  Two source callables consume A and return R, which is mapped to Pair[R].
  The module witness exposes a positional-only name, keyword-only entry and
  default endpoint, then lowers them to a single typed pack. A separate
  retrieval witness uses the same adapter to map Ticket[T] to Key[T].

The typed route declarations and mapped interfaces are hand-written.
ParamSpec mapping is demonstrated on individual typed callables, not inferred
as a general overloaded argument-surface transformation. Java's typed route
combines two source parameters explicitly rather than modeling arbitrary
parameter packs. Python also checks the exact correlated union for a broad
exposed request. Java does not encode the same disjoint union type.

## Failure boundaries

1. A lowerer for the exposed expression arm can dynamically return a valid
   Statement job. Unvalidated mediation executes that other source arm on both
   receivers. Java accepts the erased Pair at the proxy boundary, but a later
   concrete component conversion fails. Python's annotated access does not
   impose that conversion. Checked mediation rejects the wrong lowered job
   before either worker executes.
2. An erased result combiner can insert a StatementArtifact into an expression
   pair even after correct lowering and forwarding. Both checked proxies
   reject before returning the pair, but the worker calls have already
   occurred. The same control exercises generic retrieval. Validation does
   not roll back those effects.
3. Typed routes reject the wrong lowered argument or source result statically.
   Python's adapter also rejects a call that passes a positional-only parameter
   by keyword.
4. Collapsing both exposed request types to identical String/str arguments
   removes the discriminant: Java rejects a duplicate method signature; mypy
   and Pyright reject the corresponding indistinguishable overload declarations.
   This is a deliberately non-injective transformation, not a general
   determination of all possible transformed dispatch ambiguities.

The positive workload compares exact returned values, worker identity, scope
and endpoint validation, and worker invocation counts. The lower-once witnesses
establish that one lowering computation serves both receiver calls.

## Qualification

| Gate | Result |
|---|---|
| Java 17 strict compilation and runtime witness | Pass |
| Java negative compilation controls | 3/3 |
| Python pytest (original + argument experiment) | 30/30 |
| Python new argument cases | 9/9 |
| mypy strict positive suite | Pass (17 source files) |
| Pyright strict positive suite | Pass (0 errors/warnings) |
| Python static negative controls | 4/4 per checker |
| Ruff lint and formatting | Pass |

Checker versions are inherited from the locked Aegis environment: mypy 2.4.1
and Pyright 1.1.414. The total negative-control executions are eleven. The
harness checks diagnostic categories and does not count unrelated errors as
successful rejections.

## Reproduce

From resources/:

```bash
export JAVA_HOME=$(/usr/libexec/java_home -v 17)
python/aegis/.venv/bin/python experiments/arguments/qualify.py
```

The harness creates temporary source snapshots, preserves SHA-256 fingerprints
of the baseline and experimental source, runs the Java witness and original
plus new Python tests, runs both strict checkers, and compiles individual
negative controls. The original applications are not edited.

## Evidence

- evidence/inputs.json: source fingerprints
- evidence/results.json: per-gate results and negative diagnostic categories
- evidence/verification.log: raw commands, outputs and exit statuses

## Research boundary

These are constructive alternatives to native argument-transforming
interception. They show that explicit generic argument/result correlation
and nonidentity callable adaptation are viable in Java and Python. The
remaining comparison must address automatic mapping of arbitrary overload
families, transformed applicability and coherence beyond exact signature
collapse, native selected-arm evidence, and retained continuation/forwarding
semantics. This experiment neither qualifies Telos itself nor demonstrates
transactional effects, concurrent safety, or performance superiority.
