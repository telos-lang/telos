# Uniform Value representation

Source: `telos-core/src/value/repr.rs`.

`Value` is a C-layout pair of unsigned 64-bit words, payload and metadata.
The unit test checks its size is exactly 16 bytes. Metadata bits 0–7 contain
the tag, 8–39 contain the Some wrapper depth and 40–63 contain specialization
information when used. There are no unused reserved bits in the current
mask, despite the older module header.

| Tag | Code | Payload role |
|---|---:|---|
| Nil | 0 | Internal sentinel |
| Unit | 1 | Immediate empty tuple |
| Bool | 2 | Boolean |
| Int | 3 | Immediate signed 64-bit integer |
| Float | 4 | IEEE binary64 bits |
| Symbol | 5 | Interned symbol ID |
| Obj | 6 | Opaque heap handle |
| None | 7 | Native Option empty case |
| AdtSingleton | 8 | Runtime variant ID; optional specialization |
| DataSingleton | 9 | Runtime data descriptor ID |
| EmptyRecord | 10 | Immediate empty record |
| UninitializedBinding | 11 | Internal uninitialized sentinel |
| EmptyPack | 12 | Immediate empty pack |
| Char | 13 | Unicode scalar |
| Existential | 14 | Opaque existential carrier handle |

Some wrapping is represented by depth in the metadata; specialization
metadata can accompany native Option and singleton construction. The
specialization encoding is not an unbounded stack of type descriptors.
`gc_obj_ref` checks the underlying Obj or Existential tag irrespective of
Some wrapper depth. Large integers use separate heap storage, not an
enlarged Value word.

Rust `Value::eq` and `Hash` are representation-level operations: compare
tags/depth and tag-specific payloads; floating equality uses f64 equality
and hashing normalizes signed zero and NaN. They are not Telos structural
equality or semantic identity. `same_bits` compares both words exactly;
guest equality/identity must use their VM-level dispatch/semantic paths.
The uninitialized sentinel is not a guest value.

See [product layout](02-product-layout-and-storage.md) and
[language value semantics](../../lang/objects/values.md).
