# Sixth pass — immutable publication and indexed lookup

## Published products

- Scope becomes a class with private FrozenList of ScopeBinding and name buckets. Its existing constructor takes List; id and parent are exposed read-only. Scope.bindings returns FrozenList; linker copies it explicitly for new import overlays. BindingOrigin/namespace filtering and same-tier merge rules remain unchanged. Each lookup returns fresh ambiguity lists; no bucket is exposed.
- ModuleIndex and PackageIndex remain data products, but their collection fields are FrozenList. ModuleSurface and ExternalModuleBindings bindings are FrozenList; the existing WorkspaceIndex.bindingsFor List adapter returns a fresh copy. Constructors now require immutable inventories. Linker reuses all unchanged frozen fields and builds only a replacement root scope and scopes sequence. Standalone elaborateType and RelationAuthority adapters still accept List; consumers use explicit toList where necessary.
- Do not claim a deeply immutable workspace: DeclarationHead.typeParameters, semantic source/path inputs, parser-owned products and other authority lists still have mutable backing. Owners must not mutate published products; further migration is separate.

## Lookup costs and behavior

Package indexing uses seen IDs/paths and first-wins path-to-module lookup instead of rescanning the growing module list for each input or dependency. Duplicate modules still form declarations and diagnostics as before. LinkDirectory captures source ID and raw path resolution in original encounter order. SurfaceDirectory captures one prior-round snapshot. No partially derived surfaces become visible during a round. The full-round fixed point and final diagnostic pass remain unchanged. This reduces repeated linear lookup work but does not replace whole-round recomputation; a dependency-driven worklist requires proven publication monotonicity and exact differential tests. IndexedDict lookup complexity must be measured against the actual runtime, not assumed from its API.

Scope buckets preserve binding encounter order. Declared > local/external imported > prelude remains the governing precedence. Same-tier duplicate targets deduplicate without altering candidate order, including the existing merge asymmetry between Found and Ambiguous. External and prelude lookup still scan their supplied lists; hoist indexed overlays to generation-owned authority in a later pass.

## Qualification

Compile all changed constructors and public consumers (including standalone tests). Compare exact binding and diagnostic products against baseline; include duplicate IDs/paths, imports and reexports, missing targets, empty modules, cycles and ambiguous names in distinct namespaces. Verify scope builder and returned copy mutation cannot change lookup. Verify shared DAG normalization of singleton and absorbing sets without requesting expanded serialization. Profile bucket/index allocation versus repeated queries and repeated linking rounds; no runtime speedup claimed.

Seventh pass supersedes the earlier external/prelude scan limitation for workspace semantic consumers. See [alias worklists](alias-worklists.md). The standalone List-based resolver remains for compatibility; full dependency-driven module linking is still pending.

Eighth pass supersedes whole-round recomputation: [module worklists](module-worklists.md) retains synchronous barriers, historical convergence and the final diagnostic pass while using dirty reverse-dependency scheduling. No monotonicity assumption is introduced.
