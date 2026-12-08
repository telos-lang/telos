# Correctness matrix

| Area | Key fixture | Canonical obligation | IASR acceptance |
| --- | --- | --- | --- |
| local Data projection | E001 | exact values | no semantic delta; expected allocation removal |
| dead product | E002 | argument/effect execution | storage may disappear; effects remain |
| nested product | E003 | correct component coordinates | direct nonzero nested paths correct |
| CFG join | E004 | every reaching predecessor defines value | leaf join matches canonical paths |
| conditional materialization | E005 | materialize only executed consumer path | cold path allocation remains zero |
| mutable loop | E006 | old value during RHS; atomic publish | stage then commit; aliases snapshot |
| calls | E007 | universal Value ABI unless inlined | no hidden ABI semantic change |
| real workload | E008 | existing tests/results | structural win before timing claim |
| represented Data | E009 | initialize/read effects/errors | gate or preserve exact effects |
| while deopt | E010 | fallback closure sees whole binding | forced deopt correct |
| shadowing | E011 | initializer resolves outer binding | private destination until publish |
| Tuple/Record | E012 | public dispatch semantics | no selector-spelling shortcut |
| generic variant | E013 | case type/evidence environment | gate or preserve opened-case state |
| product destructuring | E014 | exact shape + staged binding publication | direct leaf binding only when irrefutability/coordinates are proven |
| GC | cross-cutting | every reference rooted | forced collections pass |
| exact type | cross-cutting | phantom/generic identity retained | reflection/sameness parity |
