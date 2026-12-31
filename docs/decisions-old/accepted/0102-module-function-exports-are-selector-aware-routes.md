# TDR-0102 — Module-function exports are selector-aware routes

- Proposed: 2026-10-30
- Ratified: 2026-10-30
- Status: Accepted
- Date: 2026-10-30
- Supersedes: none
- Amends: [TDR-0099](./0099-module-functions-are-receiverless-methods-of-a-closed-module-class.md) module-function declaration and export-surface assumptions
- Depends on: [TDR-0011](./0011-selector-signature-encoding-and-dispatch.md), [TDR-0038](./0038-module-import-relative-path-whole-module-binding.md), [TDR-0099](./0099-module-functions-are-receiverless-methods-of-a-closed-module-class.md)
- Related specifications: [Module Functions](../../spec/lang/callables/functions.md), [Selectors](../../spec/lang/dispatch/selectors.md), [Dispatch](../../spec/lang/dispatch/README.md), [References](../../spec/lang/callables/references.md), [Reflection](../../specs/callables/reflection.md)
- Implementation plan: [P3 — Module Functions](../../implementation-spec/type-system-and-callables/plans/P3-module-functions.md)

## Context

Module functions are represented as receiverless methods held by a module's closed
behavior class. Treating that representation as a second source-level visibility system
would duplicate access policy and leave imports, qualified sends, references, and
reflection with different rules. Exporting a base name as an implicit overload family
would also widen authority beyond the selector specification the module author wrote.

## Decision

### 1. Module ownership defines internal availability

Module-function declarations have no source visibility modifier or synthesized
`Visibility` product. A function declared in a module is available to that module's
lexical code. External availability is controlled only by the module's explicit export
surface. An unexported function remains callable through same-module lexical authority.

### 2. Exports authorize exact selector routes

An export reuses the language's selector and selector-pattern semantics:

- `export parse` exports the exact Getter selector `parse`;
- `export parse(_)` exports only the exact Method selector `parse(_)`;
- `export parse(...)` exports matching Method selectors only;
- `export parse...` exports the applicable named selector family, including its
  Getter/Setter/Method kinds as defined by the selector-pattern specification.

Exporting one selector never widens implicitly to same-base overloads. Linked module
interfaces carry the exact authorized callable routes; imported bare-name family views
are filtered to those routes. A failed external route check is an access failure and must
not become a miss or fallback dispatch.

### 3. Export state does not change callable identity

Export status is authorization metadata, not part of `CallableId`, selector identity,
method family identity, or runtime installation. Internal and external calls resolve to
the same canonical callable when authorized. Reflection and callable references expose
only routes reachable under the caller's authority. Module functions do not acquire a
source visibility field through their method representation.

## Consequences

The P3 implementation must validate export selectors against the provider's declared
functions, persist exact route sets in linked interfaces/artifacts, and check authority
before external activation or direct-call execution. Existing selector identities and
closed module-holder identity remain unchanged.

