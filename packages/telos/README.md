# Telos frontend

`telos` provides one package namespace for the self-hosted parser and semantic
frontend while preserving their standalone packages and ownership boundaries.
The facade modules re-export the public APIs from `telos-parser` and
`telos-semantic`; they do not maintain duplicate implementations.

```telos
from telos.parser import SourceDocument, parseModule(_)
from telos.semantic import ModuleInput, analyzeWorkspace(_, _, _)
```

Use `telos.parser` for source documents, lexing and syntax. Use `telos.semantic`
for package indexing, semantic types, relations, conformance and workspace
analysis. The semantic API consumes parser-owned syntax values directly.
