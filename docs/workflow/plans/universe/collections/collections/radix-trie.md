# String prefix maps

Use [StringPrefixMap and MutStringPrefixMap](../source/universe/collection/string_prefix_map.telos)
when a query needs the longest stored prefix or every key below a prefix.
Use Map for exact hash lookup. HTTP routing adds segment boundaries,
wildcards and precedence to this problem. Those policies stay in the router.

```telos
from universe.collection import MutStringPrefixMap

let handlers = MutStringPrefixMap<String>()
handlers[""] = "fallback"
handlers["/docs"] = "index"
handlers["/docs/api"] = "reference"
let saved = handlers.freeze
let route = saved.longestPrefix(of: "/docs/api/types").unwrap
let docs = handlers.entries(startingWith: "/doc")
handlers.remove("/docs")
```

Here `route.key` is `"/docs/api"`. The cursor still yields both matching
entries in key order. The empty key matches every query and sorts first.
A prefix can end inside a compressed edge. An exact lookup for `"/doc"`
still misses. Likewise `"/docs"` matches the start of `"/docs2"`. Test the
next separator in the caller if the application needs a path boundary.

## Operations

| Request | Persistent map | Writable map |
| --- | --- | --- |
| Read | `get(key)`, `containsKey(key)`, `map[key]` | Same |
| Add or replace | `setting(value, for: key)` returns a version | `insert(value, for: key)` returns the previous option. Assignment discards it |
| Remove | `removing(key)` preserves identity on a miss | `remove(key)` returns the previous option |
| Search | `longestPrefix(of: text)` returns an optional labeled entry | Same |
| Enumerate | `iter` and `entries(startingWith: prefix)` | Each cursor holds a snapshot |
| Convert | `thaw`, `collect` from labeled pairs | `freeze`, `clone`, `clear`, `collect` |

Both peers expose `size` and `isEmpty`. Subscripts throw KeyError on a
miss. An absent mapping and a stored `Option::None` have distinct outer
options. Collection processes pairs in encounter order. The last assignment
wins and the first equal key remains the representative until removal.

## Representation and cost

Keys compare by exact UTF-8 bytes. There is no normalization, case folding,
locale comparison, hashing or retained ordering callback. A node stores a
byte depth and a complete sample key from its live subtree. Two scalars
can share some leading bytes. A split inside one scalar stores an integer
offset, so the tree never constructs invalid partial text. An edit refreshes
the sample along the path to avoid retaining a deleted key.

A 256-bit membership mask selects a dense immutable child array. Counting
set bits below the requested byte gives the slot. A split builds one array
with one or two children in byte order. A deletion removes empty children
and bypasses unary nonterminal branches. The root can remain unary.

Lookup compares at most the query bytes plus one failed edge test. An
edit records the descent on an explicit stack, then copies the child spans
on that path. Each span has at most 256 slots. Sibling subtrees are shared.
The writable owner publishes the new root after construction. Snapshot,
freeze and thaw take constant time. Traversal visits terminals before their
children and pushes child nodes in reverse byte order. It visits only the
matched subtree after the initial descent. Its stack holds pending siblings,
bounded by tree depth times the byte alphabet size.

The [public consumer](../probes/contracts/src/main.telos) checks multibyte
splits, mid-edge queries, empty keys, snapshots, removal and a deterministic
edit history against a hash map. See [status](../STATUS.md) for the executed
checks. A byte-buffer key domain would need a separate ownership contract.
