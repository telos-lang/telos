# Runtime optimization semantic invariant matrix

## Purpose

Every fast path removes dynamic work. This matrix identifies the semantics that can be accidentally removed with it.

An implementation ticket should copy the relevant rows into its test plan.

| Semantic invariant | 002 | 003 | 004 | 005 | 006 | 007 | 008 | 009 | 010 | 011 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| exact selector kind/labels | ✓ |  | ✓ | ✓ |  |  |  |  |  |  |
| getter vs zero-arg method | ✓ |  | ✓ | ✓ |  |  |  |  |  |  |
| setter lane | ✓ |  | ✓ | ✓ |  |  |  |  |  |  |
| rest fallback order | ✓ |  | ✓ | ✓ |  |  |  |  |  |  |
| doesNotUnderstand | ✓ |  | conditional | Family-specific |  |  |  |  |  |  |
| interception | ✓ | ✓ | ✓ | ✓ |  |  |  |  |  |  |
| access/viewer authority | ✓ |  | ✓ | ✓ |  |  |  |  |  |  |
| current dispatch world | ✓ | ✓ | ✓ | **critical** |  |  |  |  | ✓ |  |
| historical/frozen binding |  |  | ✓ | **critical** |  |  |  |  |  |  |
| route-arm snapshot | ✓ |  | ✓ | ✓ |  |  |  |  | ✓ |  |
| checked argument boundary | ✓ |  | ✓ | ✓ |  |  |  |  |  |  |
| checked result boundary | ✓ |  | ✓ | ✓ |  |  |  |  |  |  |
| runtime generic environment | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |  | ✓ |  |  |
| conformance evidence | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |  | ✓ |  |  |
| bilateral direct/reflected order |  | **critical** |  |  |  |  |  |  |  |  |
| Unsupported decline |  | **critical** |  |  |  |  |  |  |  |  |
| exact numeric overflow/limits |  | **critical** |  |  |  |  |  |  |  |  |
| data nominal identity |  |  |  |  | ✓ |  |  | **critical** | ✓ | ✓ |
| data allocation identity unobservable |  |  |  |  | ✓ |  |  | ✓ |  |  |
| ProductStorage representation |  |  |  |  | **critical** |  |  | **critical** |  | ✓ |
| represented-slot Rep.read semantics |  |  |  |  | **critical** |  |  | ✓ |  |  |
| GC rooting |  |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |  | **critical** |
| fiber frame state |  |  |  |  |  | **critical** | ✓ |  |  |  |
| non-local return |  |  |  |  |  | **critical** |  |  |  |  |
| exception source location | ✓ | ✓ | ✓ | ✓ | ✓ | **critical** |  |  |  |  |
| cancellation/resource limits |  |  |  |  |  | ✓ | **critical** |  |  |  |
| reactor event ordering |  |  |  |  |  | ✓ | **critical** |  |  |  |
| source-free artifact parity | **critical** | ✓ | **critical** | ✓ | **critical** | ✓ | ✓ | ✓ | ✓ | ✓ |
| reflection/debug identity | ✓ |  | ✓ | ✓ | ✓ | ✓ |  | **critical** | ✓ |  |

## Selected invariant details

### Live Family versus frozen BoundMethod

A live `FamilyObject` retains contract/publication authority and observes live dispatch according to its specification.

A `BoundMethodObject` retains a frozen method/route binding.

opt.call.bound-exact-call-fast-path must preserve this distinction.

### Data allocation identity

LANG005's product optimizer relies on the project decision that `data` allocation identity is not observable, permitting rematerialization/scalar replacement.

This does **not** automatically apply to all enum/ADT cases.

### Represented physical storage

A Data component may be backed by a `StorageRepresentation` and require asynchronous/`Rep.read` behavior.

A direct component optimization cannot synchronously load such a slot merely because the logical component index is known.

### Route heads

An inline cache or bound method storing a route head is not necessarily self-contained. Route-arm snapshots/world association must retain the existing semantics.

### Source-free artifacts

Compiler-only proof objects cannot be required at execution.

Any new executable metadata must be persisted or reconstructed from portable validated semantic data.

## Use in review

Before merging an optimization:

1. mark every relevant invariant;
2. name the test that covers it;
3. note which generic fallback remains authoritative;
4. record whether the fast path can observe world publication;
5. record GC roots introduced/retained by new caches.


## DispatchKey metadata invisibility

opt.runtime.dispatch-key-inline-cache-guard adds an invariant not captured by the original table: optimization metadata must not become guest value state.

For unwrapped Values:

```text
same semantic value + embedded DispatchKey
===
same semantic value + UNKNOWN key
```

must produce the same guest-visible result.

Audit `Value::same_bits`, semantic `===`, equality, Hash, rendering, wrapper transitions and artifact capture.

When `some_depth > 0`, bits 40–63 retain their existing Some-specialization meaning and are not DispatchKey metadata.

## opt.bytecode.interpreter-frame-registerization staged invariant

opt.bytecode.interpreter-frame-registerization Stage A does **not** change canonical-IP synchronization. It only removes the source-level full `CallFrame` copy.

The stronger frame-transition synchronization rows apply only if Stage B local-IP work is separately authorized by profile/assembly evidence.
