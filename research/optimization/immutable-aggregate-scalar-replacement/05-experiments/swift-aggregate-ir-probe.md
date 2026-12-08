# Swift aggregate/ownership IR probe — IASR-R004

Date: 2026-12-08. Compiler: Apple Swift 6.3.2 (swiftlang-6.3.2.1.108 clang-2100.1.1.101), swift-driver 1.148.6, target arm64-apple-macosx26.0. Pinned research source Swift 6.2.3 at 484e622d1c0afcae5b12a31c090a74ad0901e44f; version mismatch is intentional and documented. Full pipeline IR observations, not isolated pass attribution or runtime benchmark.

Fixture: [IASRSwiftProbe.swift](../fixtures/local/IASRSwiftProbe.swift). Raw outputs retained locally under .artifacts/swift-source/probe/. The fixture is stored under a unique name but compiled as IASRProbe.swift.

## Reproduce

```bash
cp /path/to/IASRSwiftProbe.swift IASRProbe.swift
swiftc -version
swiftc -module-name IASRProbe -parse-as-library -emit-silgen IASRProbe.swift -o raw.sil
swiftc -module-name IASRProbe -parse-as-library -Onone -emit-sil IASRProbe.swift -o onone.sil
swiftc -module-name IASRProbe -parse-as-library -O -emit-sil IASRProbe.swift -o optimized.sil
swiftc -module-name IASRProbe -parse-as-library -O -emit-ir IASRProbe.swift -o optimized.ll
```

All four compiler commands completed successfully. No executable was run. No standalone sil-opt pass or pinned regression suite was executed.

## Static SIL sites

Counts below refer to the named function bodies only, not called initializers or dynamic execution. Struct constructions are filtered by semantic product type in interpretation; Int wrapper and overflow tuple instructions may remain.

| Function | Raw alloc_stack | -Onone alloc_stack | -O alloc_stack | -O user product construction |
|---|---:|---:|---:|---|
| local | 3 | 0 | 0 | none |
| nested | 3 | 0 | 0 | none |
| join | 0 | 0 | 0 | none |
| loop | 7 | 2 | 0 | none |
| consume | 3 | 0 | 0 | none in consumer; producer returns typed Point |
| borrowedField | 0 | 0 | 0 | none |
| ownedField | 0 | 0 | 0 | none |
| boundary | 0 | 0 | 0 | Point before call (SSA value, not heap object) |

## Normalized observations from emitted SIL

```text
join:
  cond_br flag, yes, no
yes: br merge(x)
no:  br merge(y)
merge(chosen: Int): return chosen

loop header:
  bb3(y: Builtin.Int64, x: Builtin.Int64, i: Builtin.Int64)
  ... scalar arithmetic and backedge ...
```

The loop preserves both demanded fields across the backedge. The branch fixture forwards only the field consumed by its continuation. Debug fragment information may still describe the source product even though the actual aggregate instruction is gone.

Reference-field comparison: -Onone borrowedField contains 3 strong_retain, 1 strong_release and 1 release_value sites, plus initializer call; -O contains none and directly loads Ref.n. -Onone ownedField contains 3 strong_retain and 1 release_value sites; -O contains one strong_retain and directly returns the first reference. Counts are local static IR, not dynamic retain counts across calls. The borrowed argument is @guaranteed; the returned reference is @owned.

## Normalized observations from emitted optimized LLVM IR

```llvm
; Symbols simplified for explanation; actual output in optimized.ll.
; The identical functions produce and opaque were merged/redirected.
define swiftcc { i64, i64 } @opaque(i64 %x, i64 %y) {
  %p0 = insertvalue { i64, i64 } undef, i64 %x, 0
  %p1 = insertvalue { i64, i64 } %p0, i64 %y, 1
  ret { i64, i64 } %p1
}

define swiftcc i64 @consume(i64 %x, i64 %y) {
  %p = tail call swiftcc { i64, i64 } @opaque(i64 %x, i64 %y)
  %a = extractvalue { i64, i64 } %p, 0
  %b = extractvalue { i64, i64 } %p, 1
  %r = add i64 %a, %b
  ret i64 %r
}
```

The typed aggregate return becomes a two-i64 LLVM value. No heap product construction is present in this path. This does not establish actual physical register assignment; machine assembly not inspected. In ownedField, LLVM IR calls swift_retain and returns the pointer. In borrowedField, LLVM IR computes the field address, loads i64 and returns it, without swift_retain.

The function named opaque is @inline(never), not a true opaque optimization barrier. The probe is not evidence for arbitrary opaque or resilient layouts. Swift's full optimized pipeline, including IRGen/backend optimizations, contributes to these observations.

## Limitations

No runtime correctness differential, allocation measurements, elapsed-time benchmark, disassembly or pinned-version test run. Swift value structs can already be non-heap values even at lower optimization levels; never equate struct or alloc_stack counts with Telos heap product allocation. Results establish structural evidence and motivate Telos ABI/leaf representation research, not performance parity.
