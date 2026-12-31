# VM-to-language error mapping plan

Status: **non-normative accepted migration design**, migrated 2026-11-16 from
the former `docs/work/history/buildwork/ratified/core-errors.md`.

This table is the retained target mapping for consolidating VM `RuntimeError`
variants into the planned language-level diagnostic taxonomy. It is not a claim
that every mapping is already implemented.

| VM variants / condition | Target surface |
|---|---|
| `Raise` | ordinary guest raise envelope |
| divide-by-zero, numeric overflow/conversion, non-finite, invalid shift/bit-index, undefined numeric operation, numeric limit | `ArithmeticError` cases |
| numeric-text failure | `ValueParseError` |
| runtime type/type-conversion/invalid comparison return | `TypeError` at the matching site |
| invalid hash result | `TypeError(site: Result(#hash))` |
| arity/argument/star-expansion/record-key/product-label failures reachable only dynamically | `TypeError` or `ArgumentError` |
| selector-pattern mismatch | Dynamic-family argument `TypeError` |
| associated-family no matching candidate | dynamic/reflective argument `TypeError` |
| instantiate-non-class, access-fields-non-instance, abstract/constructorless/direct-enum-root instantiation | static rejection; Dynamic/reflective boundary `TypeError` |
| strict zip mismatch | `ZipLengthMismatch` |
| pattern mismatch | `MatchError` |
| unsupported bilateral exhaustion | `Unsupported::Operands` |
| managed resource/list/byte-buffer/depth/option/send-arity limits | `ResourceExhausted` cases |
| recoverable managed allocation rejection | `ResourceExhausted::Memory` |
| dead frame | `FiberError::DeadFrame` |
| concurrent/frozen/immutable-variant mutation | `MutationError` cases |
| undefined/uninitialized lexical binding/field reaching VM | fatal malformed/stale executable state |
| invalid superclass/class mutation, frozen namespace, access/layout/rest-family declaration failures | tooling/declaration rejection or tooling `AccessError` |
| invalid registered variant payload/id | fatal VM invariant |
| residual legacy catch-all `Message` | must disappear; any residual execution is fatal |
| internal VM invariant | fatal |

## Typed-away rule

A runtime failure that the accepted type system makes impossible in typed code
must not be preserved as a bespoke recoverable error merely because an old VM
variant exists. If the operation is reachable only through Dynamic or
reflection, the boundary reports the appropriate structured type/argument
failure.

## Fatal boundary

Host OOM and internal invariants are outside the guest Error plane. The mapping
must never recursively allocate a catchable error after an unrecoverable host
allocator failure.

## Current runtime divergence

`Class::allocate()` (`telos-core/src/primitive/class.rs`) currently rejects
runtime instantiation of `abstract base` classes by raising `Error` with
symbol kind `abstractClass` and message `"cannot instantiate abstract class <name>"`
rather than `TypeError`.
