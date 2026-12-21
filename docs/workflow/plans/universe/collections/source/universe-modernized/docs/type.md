# `universe.type`

This package defines the public algebra for canonical type forms and domains.
It exports `Kind`, type `Parameter`s and `BinderMode`s, `Boundary` and
`Dynamic`, `TypeForm`, `Type`, `SubtypeOf`, `TestOf`, `Narrow`, `Meta`, `Any`,
and `Never`. It also groups type shapes and dispatch forms such as `CallShape`,
`Responds`, `Understands`, `Accepts`, `Applies`, and `Invocation`.

```telos
from universe.type import Type, Kind, Boundary, Responds
```

Type relations and identity rules are defined by the language and typing
specifications; this package provides their source-level forms.
