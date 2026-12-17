# Retained and forwarded continuations

## Objective

This experiment combines the earlier Aegis argument transformation,
multidimensional dispatch, result replication, and admission examples. It
implements explicit synchronous replayable invocation descriptors in Java and
Python; these are not suspended-stack continuations or native VM dispatch worlds.

## Contract and composition

Retained<S,A,R> stores a receiver of type S, an argument pack of type A, and
a typed body (S,A)->R. Proceed repeats execution. Replacement produces a new
descriptor under the same A, and forward executes on a caller-supplied S.
A result mapping changes R to U; replication changes R to Pair<R> and
captures a fixed secondary receiver. Forwarding the replicated descriptor
changes only its primary. The tested nested result is
Envelope<Pair<ExpressionArtifact>>.

Capture lowers an exposed expression request to BuildArgs<Expression> once,
before any worker executes. Subsequent source-pack replacement is not exposed
request normalization; it retains the already lowered argument contract.
AdaptArguments/adapt_arguments instead changes the descriptor's argument
index and lowers at every invocation. Applied outside replication, it lowers
once per replay and both receivers share the lowered pack. An invalid deferred
lowering fails before either receiver executes. The generic ticket capture
checks the synthetic read scope at capture and retains Key<T>; source-key
replacement preserves T and does not run the ticket check again. This does
not model per-resource authorization.

## Registry publication and selection

The previous product-order scheduling registry supplies applicability,
unique maximal selection, and monotonicity validation. World snapshots retain
entries and bodies; version numbers are descriptive. Java captures a typed
Arm<J,T,R> or an existentially selected arm; Python has the portable typed
ScheduleCapture and a WorldCapture for an actually selected published body.
The latter exposes Plan statically while retaining the precise result token
at runtime. An explicit typed Python arm is a synthetic result constructor.

Replay does not consult the newer registry. Live execution resolves in the
supplied world, checks the new selected result class is a subtype of the
retained result class, invokes the new body, and validates the actual result.
This is a per-invocation result compatibility rule, not proof of compatibility
for all invocations or of general world evolution.

The witnesses cover:
- General -> intersection refinement, retaining Plan.
- Intersection -> general widening rejected before execution.
- Missing intersection ambiguity rejected before execution.
- Same-signature replacement body visible only to live execution or a newly
  selected capture; earlier captures retain their previous body.
- Replacement of broad source arguments changes live applicability while
  the original descriptor and retained replay arm remain unchanged.
- A dishonest published result fails after receiver effects (Java null,
  Python an incompatible parent result).

## Authority and effects

Receiver-local gates are checked when a continuation traverses that receiver.
A retained gate rejects replay, replacement replay and forwarding back to the
revoked gate. Explicitly forwarding to a separately possessed ungated receiver
does not transfer the original gate's policy. A closure issued below a gate
after admission also remains executable after revocation. These are explicit
authority choices, not confinement or a means of acquiring a receiver one
does not already possess.

Replication is sequential, primary then secondary. A primary failure
prevents secondary execution. A secondary failure leaves the primary's
effects intact and prevents the outer result mapper from running. A mapper
failure likewise cannot undo source execution. Repeated proceed calls repeat
effects: no transaction, rollback, deduplication or idempotency is implied.

## Qualification

| Gate | Result |
|---|---|
| Java 17 strict compilation | Pass |
| Original Java scenarios | 12/12 |
| Java continuation witness | Pass (six scenario groups) |
| Python cumulative pytest | 40/40 |
| New Python continuation cases | 8/8 |
| mypy 2.4.1 strict | Pass (22 source files) |
| Pyright 1.1.414 strict | Pass (0 errors, warnings or information) |
| Static negative executions | 12/12 (4 each javac, mypy, Pyright) |
| Ruff lint and formatting | Pass |

The negative fixtures reject wrong replacement arguments, incompatible
forwarding receivers, wrong nested result indices, and incompatible generic
replacement keys. The harness checks the diagnostic categories rather than
accepting arbitrary compilation failures. No ignores or suppressions are used
to pass the new typed code.

## Reproduce

From resources/:

```bash
export JAVA_HOME=$(/usr/libexec/java_home -v 17)
python/aegis/.venv/bin/python experiments/continuations/qualify.py
```

The harness snapshots the original applications and the required modules from
the earlier experiments, checks fingerprints, runs the original Java
application and the continuation witness, and runs the original Python suite
plus argument, portable scheduling and continuation tests. The full
checker-specific overlapping overload experiment remains separately qualified;
its known mypy rejection is not part of this portable positive suite.

Evidence files: inputs.json (SHA-256 manifests), results.json (negative
diagnostic categories), verification.log (commands and raw output).

## Research limitations

Neither language is prevented from encoding typed retained and forwarded
operations: both positive baselines do so without unchecked casts in the
typed continuation combinators. Registry and argument/result evidence is
explicitly modeled rather than derived from native dispatch. The experiment
does not establish VM continuation semantics, arbitrary compatible-world
publication, transitive capability confinement, thread safety, or performance.
The matching native Telos implementation and matched benchmarks remain open.
