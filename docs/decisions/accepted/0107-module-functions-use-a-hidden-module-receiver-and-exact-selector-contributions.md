# TDR-0107 — Module functions use a hidden module receiver and exact selector contributions

- Ratified: 2026-11-10
- Status: Accepted
- Supersedes: none
- Amends:
  - [TDR-0099](./0099-module-functions-are-receiverless-methods-of-a-closed-module-class.md) §3 activation and §4 collision wording.
  - [TDR-0102](./0102-module-function-exports-are-selector-aware-routes.md) only where its “receiverless” description could imply that activation has no runtime receiver; exact export routes remain unchanged.
- Depends on: [TDR-0002](./0002-metaclass-tower-parallel-rule.md), [TDR-0005](./0005-function-as-abstract-callable-root.md), [TDR-0011](./0011-selector-signature-encoding-and-dispatch.md), [TDR-0038](./0038-module-import-relative-path-whole-module-binding.md), [TDR-0099](./0099-module-functions-are-receiverless-methods-of-a-closed-module-class.md), [TDR-0100](./0100-const-is-the-static-call-contract.md), [TDR-0102](./0102-module-function-exports-are-selector-aware-routes.md)
- Related specifications: [Module Functions](../../spec/lang/callables/functions.md), [Dispatch](../../spec/lang/dispatch/README.md), [Execution Contexts](../../spec/lang/callables/execution-contexts.md), [Methods](../../spec/lang/dispatch/typed-callables.md), [Selectors](../../spec/lang/dispatch/selectors.md)
- Program: [LANG014](../../implementation/LANG014/CHECKPOINT.md)

## Context

TDR-0099 calls module functions receiverless and defines duplicate-name conflicts by base
name. The implementation model now gives each module a selector-keyed behavior surface and
uses the ordinary Method invocation lane. The phrase “receiverless” obscures the runtime
receiver required by that lane, and a base-name collision rule rejects distinct operations
that the selector model can represent independently.

TDR-0102 establishes exact selector routes as the public authorization surface. This
decision keeps that authority and clarifies the receiver and contribution rules needed to
consume those routes.

## Decision

### Hidden runtime receiver

A module function runs as an instance Method on its module's synthetic behavior holder. Its
hidden receiver is the canonical `ModuleObject` for the defining module. The reserved
expression `module` denotes that receiver, so inside the function:

```telos
module === __module__
```

The function remains source-self-less: `self`, `Self`, and `super` are unavailable. A
nested closure captures the lexical environment and does not acquire a source-level receiver
from the module function.

### Exact selector contribution

The module behavior surface is keyed by exact `Selector`. Two contributions conflict when
they have the same exact selector, regardless of parameter types or implementation kind.
Different selectors may share a base name. For example, a class binding with Getter
selector `Parser` may coexist with a module function whose selector is `Parser=(_)`.

### Identity and route authority

The hidden receiver and runtime holder do not create a new callable identity. A module
function retains its canonical `CallableId`, owned by the module's synthetic
`<module-behavior>` declaration, with its exact selector and instance dispatch side.
Aliases and re-exports preserve that identity.

`LinkedModuleInterface.routes` remains the public authority for exact exported selectors.
An installed holder Method does not by itself authorize external access. A statically known
module and exact route may use direct resolved invocation. A dynamic module send uses the
synthetic holder and ordinary Method lookup after export authorization. A failed exact
authorization is an access failure, not a lookup miss or `doesNotUnderstand` fallback.

## Consequences

- “Receiverless” describes source-level receiver availability only; it does not remove the
  hidden runtime receiver.
- Module functions, bindings, declarations, and child modules contribute to one exact
  selector surface.
- Static exact calls retain canonical callable identity and do not need a `Family`,
  `BoundMethod`, or closure wrapper.
- Dynamic sends and reflection use the ordinary module-holder Method model, subject to the
  same exact export routes.
- The normative Module Functions specification defines these rules; TDR-0099 and TDR-0102
  remain historical decision records with the amendments above.
