# First-wave implementation change register

This register is the concise production work inventory behind the detailed implementation packages.

| ID | Change | Primary owner(s) | Kind | Blocks docs | State |
| --- | --- | --- | --- | --- | --- |
| A1 | Root `Any` class owns canonical top proper type; remove duplicate intrinsic declaration. | `telos-semantic`, Universe source, artifacts | Semantic/bootstrap | Wave A | Planned / implementation-ready |
| A2 | Split `Object.identityHash` from structural value hashing. | `telos-core`, native surface, Universe source | Runtime/native/API | Wave A | Planned / implementation-ready |
| A3 | `Behavior.superclass -> Option<Behavior>`. | Universe source, `telos-core`, native surface | Type/native signature | Wave A | Planned / implementation-ready |
| A4 | Promote Wave A comments after A1–A3. | Universe source, Telosdoc | Documentation | — | Staged |
| B1 | Type Bool branch helpers as zero-arg callables with generic result/Option lifting. | Universe source, native metadata, semantic checker | Type/native signature | Wave B | Planned / implementation-ready |
| B2 | Sacred-call vs ordinary-dispatch Bool parity tests. | `telos-semantic`, `telos-core` | Verification | Wave B | Planned |
| B3 | Promote Wave B comments. | Universe source, Telosdoc | Documentation | — | Staged |
| H1 | Reconcile inherent `hash` members with lawful `Hash` evidence across generic/value types. | Type system + Universe | Separate capability program | No | Separate follow-up |
| C1 | Parse/retain/enforce `intrinsic trait`; reject authored conformances while preserving compiler evidence. | `telos-ast`, `telos-semantic`, artifacts | Language/semantic | Wave C | Planned / implementation-ready |
| C2 | Family `selector`/`pattern` return Options matching runtime. | Universe source, `telos-core`, native surface | Type/native signature | Wave C | Planned / implementation-ready |
| C3 | Preserve `Site::Sel`; make mapped source provenance `ArmOf<S>`. | Universe source, semantic evidence, artifacts | Type/evidence | Wave C | Planned / implementation-ready |
| C4 | Implement canonical SelectorPattern parse/helpers over `telos-common` representation. | `telos-common`, `telos-core`, Universe source, native surface | API/runtime | Wave C | Planned / implementation-ready |
| C5 | Promote Wave C comments. | Universe source, Telosdoc | Documentation | — | Staged |
| D1 | Promote products/collections docs. | Universe source | Documentation-only | — | Staged / patch audited |
| E1 | Promote concurrency docs. | Universe source | Documentation-only | — | Staged / patch audited |
| M1 | Shared strict ReleaseVersion + `@since` parser/resolution. | `telos-common`, `telos-doc`, `telos-semantic` | Tooling/docs metadata | No | Planned / implementation-ready |
| M2 | Portable `@since` PRESENTATION metadata/schema. | compiler artifact, semantic export/import, doc-site | Artifact/presentation | No | Planned / implementation-ready |
| M3 | Builtin `@deprecated` syntax with labeled schema. | `telos-ast`, parser | Language metadata | No | Planned / implementation-ready |
| M4 | Semantic lifecycle index and deprecation validation. | `telos-semantic` | Semantic metadata | No | Planned / implementation-ready |
| M5 | Use-site deprecated warnings + incremental invalidation. | `telos-semantic`, editor | Diagnostics | No | Planned / implementation-ready |
| M6 | Portable deprecation + native lifecycle normalization. | artifact/native metadata/semantic import | Artifact/API | No | Planned / implementation-ready |
| M7 | Render Since/deprecation metadata. | doc-site/editor presentation | Documentation UI | No | Planned / implementation-ready |

## Explicit policy holds

- List mutation visibility during active iteration remains unspecified.
- Future direct settlement versus CompletionSource ownership remains unresolved.
- FutureSubscription public construction/delivery remains unresolved.
- `DispatchSide::Class` naming remains unchanged until separately ratified.
- Deprecation replacement references are deferred from v1.
- No first-wave `@since` values are populated without real provenance.

## Promotion invariant

Once a semantic prerequisite is landed, refresh the corresponding shadow so the subsequent documentation-transfer patch itself becomes comment-only. Any new non-comment diff discovered during documentation promotion is a new semantic change and must return to this register.