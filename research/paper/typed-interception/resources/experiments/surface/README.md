# Generated and inferred service surfaces

## Purpose

A fair comparison must include alternatives to handwritten decorators. This experiment tests two such alternatives against both the original three-arm and extended four-arm Aegis services.

### Java: generation at build time

GenerateSurface reads BuildService method metadata, including generic method parameters and bounds, and emits an ordinary statically checked mapped interface and decorator. The emitted forwarding calls use the existing Typed.twice combinator. Reflection occurs during generation only. The generated source is compiled with strict warnings; no unchecked cast or reflective invocation is used for result forwarding.

The supported scope is the Aegis service's reference-returning, non-varargs, non-throwing instance methods. Unsupported forms are rejected. This is not a general Java generator for every possible signature or API. Generic method load is supported.

The original service generates four mapped methods (three builds and load); the extended service generates five. Neither the generator nor the existing replication combinator changes between runs. The generated interface rejects assignment of an expression result to a statement pair in both variants.

### Python: member-wise inference

InferredSurface maps two members once:

    self.build = replicate_callable(primary.build, secondary.build)
    self.load = replicate_callable(primary.load, secondary.load)

There is no explicit transformed overload list in this wrapper. It names each member, so it is not an arbitrary interface-wide mapping operator. The underlying source overloads remain explicitly declared.

Pyright 1.1.414 accepts both the three-arm and four-arm experiments: concrete result contracts, broad correlated union, generic load at different artifact types, and structural conformance to the mapped protocol. Runtime output and invocation counts also pass. Mypy 2.4.1 rejects the same probe (16 and 20 diagnostics respectively); those counts include cascading call-site errors, not independent language limitations.

## Evidence

| Variant | Java generation and compilation | Python runtime | mypy probe | Pyright probe |
|---|---|---|---|---|
| 3 arms | Pass | Pass | 16 diagnostics | Pass |
| 4 arms | Pass | Pass | 20 diagnostics | Pass |

The raw diagnostics and generated files are retained under evidence/. Each Java generated variant has its own directory and should be compiled separately. Inputs are SHA-256 fingerprinted; both variants are copied from a single frozen snapshot. The Python probe is copied into the temporary project so the checkers resolve the corresponding version of the domain.

## Research implications

Automatic build-time source generation is a viable Java alternative; Pyright's callable inference provides a viable Python member-wise transformation alternative. These results narrow the Telos claim to native dispatch, implementation-side branch authority, whole-surface transformation semantics, and typed continuation/forwarding behavior, rather than suggesting that generic mapped service results are impossible elsewhere.

The experiment does not establish verification of arbitrary implementation bodies, runtime enforcement by Python annotations, automatic arbitrary surface discovery in Python, performance superiority, or equivalence with Telos world-aware continuations.
