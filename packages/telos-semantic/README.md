# Telos semantic

`telos-semantic` is the self-hosted semantic frontend library. It consumes the
immutable syntax products from `telos-parser` and owns semantic identities,
module and declaration analysis, canonical types, relations, conformance and
workspace authority.

```telos
from telos_parser import SourceDocument, parseModule(_)
from telos_semantic import ModuleInput, analyzeWorkspace(_, _, _)
```

The package is also available through `telos.semantic` in the unified
`telos` frontend package. Both entry points use this implementation.
