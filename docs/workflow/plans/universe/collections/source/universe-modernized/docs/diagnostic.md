# `universe.diagnostic`

This package contains the base `Error` type, common argument and indexing
errors, contract errors, iteration and type errors, `Unimplemented`, and
`Tracer`. `Unsupported` is a root Universe module.

The package root groups errors used by collections and runtime operations.
Error construction and raising follow the language's exception semantics.

```telos
from universe.diagnostic import Error, ArgumentError, IndexError
```
