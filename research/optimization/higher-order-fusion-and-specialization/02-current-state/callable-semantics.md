# Telos callable semantic dimensions

Preliminary source-backed decomposition, `feat/const-data` HEAD `89fa9338f45d`, 2026-12-08.

Telos callable execution currently spans multiple representations and proof dimensions. Higher-order optimization must not collapse them into a single "known callable" property.

## Independent dimensions observed

### Code identity

A `Callable` / semantic callable identity determines compiled code and parameter metadata.

### Runtime callable representation

Execution may be reached through a Block, Closure, BoundMethod, Family or other callable capability. These representations carry different semantic state.

### Capture identity

A closure instance carries concrete upvalue-cell handles. Multiple closures can share a cell.

### Lexical/member context

A closure may retain lexical class, super anchor, foreign-receiver guard and intrinsic member context.

### Home activation

A Block carries a `FrameToken` used by non-local return.

### Generic evidence

A Block also carries runtime type and conformance environments.

### Invocation boundary

Activation performs argument-shape handling and may participate in checked/intercepted/authority-sensitive call behavior elsewhere in the call system.

## Required HOF rule

A proof of exact code target may authorize direct target selection. It does not by itself authorize:

- closure allocation removal;
- block allocation removal;
- capture-cell removal;
- environment omission;
- frame omission;
- body inlining;
- fusion.

Those transformations require additional facts.
