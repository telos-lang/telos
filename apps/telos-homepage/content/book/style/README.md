# Telos style and engineering conventions

Status: proposed; reconcile with existing package conventions and formatter.

| Chapter | Proposed guidance |
|---|---|
| STY-01 Naming | PascalCase types/cases, lowerCamelCase operations, capability-oriented trait names |
| STY-02 Declaration choices | data for semantic values, class for identity/state, trait for law-bearing capability, protocol for surface |
| STY-03 Labels and calls | Use labels for roles, directions and policy; distinguish getter and method semantics |
| STY-04 Organization | Group by semantic owner; separate inherent impl, conformance, algorithms, external adapters |
| STY-05 Formatting | Consistent indentation, trailing commas where supported, readable blocks and spacing; follow actual formatter |
| STY-06 Telosdoc | Explain invariants, mutability, errors, effects, dispatch and examples rather than restating signatures |
| STY-07 Failure handling | Expected alternatives as typed results when appropriate, contract violations explicitly distinguished |
| STY-08 Abstraction | Direct code first; introduce generic/reflective machinery only with clear payoff |
| STY-09 Review | Minimal bounds, authority flow, no unnecessary erasure, static/runtime cost, test coverage |

Do not ratify a stylistic spelling until verified against language syntax and existing conventions. Prefer names and labels that communicate domain meaning. Treat the guide as advice, not an alternative parser grammar.

References: [arguments](../../../../../docs/spec/lang/callables/arguments.md), [source declarations](../../../../../docs/spec/lang/objects/source-declarations.md), [Telosdoc](../../../../../docs/spec/telosdoc/README.md).
