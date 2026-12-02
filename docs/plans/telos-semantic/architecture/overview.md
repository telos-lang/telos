# Architecture overview

```text
package input
  |
  v
source/package graph
  |
  v
declaration heads --------> source index
  |                            |
  v                            v
scope graph --------------> reference resolution
  |
  v
type elaboration
  |
  v
canonical TypeStore <----> relation kernel
  |                            |
  |                            v
  |                      conformance authority
  v
constraints/inference
  |
  v
call/body/pattern checking
  |
  +--> diagnostics/explanations
  +--> typed semantic products
  +--> query dependency graph
```

## Ownership

**Source/package** owns module inputs, provenance and dependency structure.  
**Symbol** owns declaration identities/heads, scopes, bindings and references.  
**Type** owns canonical types, rows, formation, normalization and relations.  
**Constraint** owns solver-local terms and constraints.  
**Checker** coordinates syntax, resolution, calls and inference without mutating parser syntax.  
**Workspace/query** owns orchestration, caching, dependency recording, generations and instrumentation, not semantic algorithms.

## Error boundary

User errors produce diagnostics. Blocked queries produce structured blocked outcomes. Internal invariant violations remain developer-visible.

## Transitional execution

C1-C5 may evaluate queries eagerly using simple stores, but APIs remain key/product oriented so C6 incrementalization does not require a semantic rewrite.
