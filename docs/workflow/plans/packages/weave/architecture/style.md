# Telos library style (candidate general guide)

Adopt in Weave; promotion to docs/dev is a separate reviewed change. Distinguish package conventions from language grammar.

| Construct | Convention |
|---|---|
| Types, traits, data variants | PascalCase |
| Attributes and attribute backing declarations | lower snake_case: @lru, @cached, @retry, @quota, @rate_limit, @circuit_breaker, @handles |
| Functions, methods, properties, parameter labels | lower camelCase: deferring, rateLimiting, recordFailure, maxAttempts |
| Modules/files | lower snake_case |
| Private stored fields | _name |
| Generic type parameters | T/R/S for conventional roles; Args/Out/Surface when clearer |
| Boolean observations | isEmpty, hasHandler, canRetry, matches |
| Mutations | explicit method call: clear(), revoke(), flush(), take(), recordSuccess() |

Do not use inconsistent concatenation (@ratelimit) for established separate words. Preserve canonical acronym spellings where meaningful. Use nouns for meaningful object constructors, verbs for operations, participles for behavior wrappers. Avoid artificial namespace classes, factories merely named of/standard/named, obligatory build steps, and methods encoding fixed arity.

Direct construction: Spy(on: target), Budget(100), Registry(), Inspector(depth: 2), Multimethod<R>("collide"), Tracer(), Histogram(), Mirror(value). Named factories are appropriate for genuinely different semantics: Mirror.reflect<T>(), parsing, conversion, dimensional construction. Choose positional primary argument; on: observed target, for: match/recipient, into: sink, via: mechanism, using: collaborator, from: conversion. Do not use labels for decoration.

Use typed values for duration/rate/measurement instead of cooldownMs/perSecond wherever possible. Conventional defaults should remove ceremony (SystemClock); injectable clocks, sleepers, observers and explicit scope remain possible. Do not make dangerous behaviors implicit. Prefer validated product data/constructors over builders; incremental fluent registration is appropriate for Registry.discover, Contracts.requires, Multimethod.on, Stub.when.

Properties observe; command operations use parentheses. Internal caching is permissible when observational behavior is unchanged; Circuit.state should not require externally observable mutation to query. Standardize find/get/require/resolve/try* by documented absence and error semantics; never imply complete error capture if only missing handlers are handled.

Use weakest sufficient abstraction: callable for one operation; protocol for structural multi-operation contract; trait for evidence; product data for immutable config; sum data for closed choices; class for mutable identity; base class only for shared implementation/lifecycle; interceptor for cross-cutting behavior; transformer for type-level mappings. Keep type evidence until genuine heterogeneous boundary.

Prefer immutable snapshots and narrowly scoped control capabilities to raw mutable maps/lists. Explicit sharing and ownership. Documentation: TelosDoc /// for every exported declaration, concise semantics, @param/@typeparam/@returns as supported, errors, state ownership, order, limits, runnable usage; examples formatted with clear grouping/spacing. Avoid stale spec links and compiler workaround prose unless tracked with blocker.
