# Module functions: implementation draft

**Status:** Draft  
**Implements:** [TDR-0099](../../decisions/accepted/0099-module-functions-are-receiverless-methods-of-a-closed-module-class.md)  
**Normative owners:** [Module Functions](../../specs/callables/functions.md), [Dispatch](../../specs/callables/dispatch.md), [Execution Contexts](../../specs/callables/execution-contexts.md), [Methods](../../specs/callables/methods.md)

## 1. Current state

| Concern | Today | Location |
|---|---|---|
| `fn` token | lexed as `Token::Fn`; used only in diagnostics that reject behavior members in `data` and enum bodies | [`telos-ast/src/lexer.rs:577`](../../../telos-ast/src/lexer.rs), [`parser.rs:5140`](../../../telos-ast/src/parser.rs), [`parser.rs:5389`](../../../telos-ast/src/parser.rs) |
| Top-level statements | `Statement::{Class, Data, Trait, Impl, TypeDefinition, Let, …}` | [`telos-ast/src/ast.rs:28`](../../../telos-ast/src/ast.rs) |
| Module object | `native primitive class Module is Object`; every send first tries the export table (`try_module_export_send_with_environment`), which decodes the selector string on each module send, before inline-cache and class lookup; `Module#doesNotUnderstand(_)` only forwards to `Object`; the checker types export sends as `Dynamic` | [`packages/universe/src/reflection/module.telos:15`](../../../packages/universe/src/reflection/module.telos), [`telos-core/src/vm/send.rs:1655`](../../../telos-core/src/vm/send.rs), [`telos-core/src/vm/dispatch.rs:1660`](../../../telos-core/src/vm/dispatch.rs), [`telos-core/src/primitive/module.rs:24`](../../../telos-core/src/primitive/module.rs) |
| Module runtime class | every module value answers `vm.universe.classes.module_class` | [`telos-core/src/value/mod.rs:150`](../../../telos-core/src/value/mod.rs) |
| Current-module value | the `__module__` context intrinsic is materialized as a module binding | [`telos-core/src/modules/materialize.rs`](../../../telos-core/src/modules/materialize.rs) |
| Unqualified calls | local binding, then implicit `self` dispatch | [`telos-semantic/src/checker/expression.rs:4738`](../../../telos-semantic/src/checker/expression.rs) (`synthesize_unqualified_call`) |
| Module globals | `ModuleObject::globals` / `name_to_slot` | [`telos-core/src/chunk.rs:370`](../../../telos-core/src/chunk.rs) |
| Workaround in use | `let erf = &SpecialKernel.erf(_)`; `data Gamma()` plus `@class` methods | [`packages/numerics/src/special/.telos:6`](../../../packages/numerics/src/special/.telos) |
| Name resolution | lexical value binding first, then implicit receiver (`DSP-NAME-RESOLUTION-BEFORE-APPLICATION`) | [Dispatch](../../specs/callables/dispatch.md) |

## 2. Syntax and AST

- Add `Statement::Function(FunctionDef)`. `FunctionDef` reuses the method declaration node (selector signature, generics, `where`, return type, body, modifiers, attributes), plus the `fn` keyword range. Preserve the shared `ImplementationKind` and `is_const` fields; do not introduce a module-function-specific implementation-kind enum.
- The parser accepts `fn` only at module top level. Inside class, `impl`, `data`, and enum bodies the existing diagnostics stay, and `declaration.fn-not-top-level` is added for nested `fn` in blocks.
- REPL: a top-level `fn` cell is complete when its body is balanced, the same parser signal as for methods ([TDR-0058](../../decisions/accepted/0058-repl-completeness-is-a-parser-signal.md)).

### 2.1 Implementation kinds

The module-function declaration retains the common implementation provenance alongside
the independent `const` static-call contract:

| Form | Stored implementation | Body | Static behavior |
|---|---|---|---|
| `fn` / `const fn` | `ImplementationKind::Telos` | required | only `const fn` declares public static-call eligibility |
| `native fn` | `ImplementationKind::Native` | forbidden | not statically callable unless also `const` and registered |
| `intrinsic fn` | `ImplementationKind::Intrinsic` | forbidden | accepted only when an owning spec and canonical intrinsic implementation exist |
| `const native fn` | `ImplementationKind::Native` | forbidden | requires both the runtime native binding and an exact static registry entry |

Reject `foreign fn` for module functions. Diagnose a missing Telos body, a forbidden body
on `native`/`intrinsic`, and a requested implementation kind without an owning
implementation. Module-level intrinsic declarations with no current semantic owner are
rejected until such an owner is specified; they are not routed through the native
registry. `const` remains orthogonal to implementation provenance.

`native` means the canonical native substrate implements the callable itself. A Telos
body that forwards to another Telos callable remains `ImplementationKind::Telos`, even
if the compiler binds it directly, tail-calls, or inlines it. Do not add a forwarding or
alias implementation kind. Reflection and tooling report declaration provenance, not
the optimized bytecode shape.

## 3. The module class

- During module declaration collection, synthesize `ClassDecl` `Module⟨m⟩` (display name `Module⟨<module path>⟩`) as a direct subclass of `Module` for ordinary modules, with its metaclass under the parallel rule. Its stable identity is derived from the module identity, so it is stable across builds.
- Each `FunctionDef` becomes a `MethodDecl` held by `Module⟨m⟩`. The holder anchors access authority (module visibility), selector uniqueness, and reflection.
- Callable identity is the module-function holder plus exact selector and dispatch side. It does not include implementation kind, generic signature, `const`, native/intrinsic provenance, or optimized lowering form. Implementation associations attach to this canonical `CallableId`; they are not keyed by base-name strings.
- The module value is allocated as an instance of `Module⟨m⟩` instead of `Module`. `Module#doesNotUnderstand` stays the fallback for non-function members.
- Closedness: the class is sealed at module compile time. Lowering may therefore bind calls statically. The REPL module's class is the exception: it is open, and its calls are compiled as sends guarded by the override epoch ([TDR-0016](../../decisions/accepted/0016-sacred-selector-inliner-and-override-guard.md), [TDR-0043](../../decisions/accepted/0043-runtime-decorator-interception-reuses-override-epoch-guard.md)).

The package-root holder superclass remains unresolved. TDR-0099 requires `Module⟨m⟩ is
Module`, and this draft previously specified a direct `Module` superclass for every
holder. The P3 plan also preserves `Package` behavior for package values, while the
canonical Universe source declares `Package is Module`. A package holder subclassing
`Package` would preserve both runtime predicates but would not be a direct subclass of
`Module`. Resolve this in the normative callable/module specs before implementing the
package-root superclass; P3 T5 must not choose one silently.

## 4. Activation

Function bodies are compiled as methods whose `self` slot is the module value but is not nameable. The checker rejects `self` and `super` in function bodies. Implicit-receiver sends are disabled (`call.no-implicit-receiver`). Closures inside capture the lexical environment only.

## 5. Resolution

Extend the unqualified-call resolver with step 2 ([Module Functions, resolution](../../specs/callables/functions.md)):

```text
resolve(name, σ, scope):
    if local value binding `name` in lexical scope  -> ValueApplication
    if module(scope).functions contains σ           -> check ambiguity, then ModuleFunction(σ)
    if module value binding `name`                   -> ValueApplication
    if implicit receiver available                   -> ImplicitSend(σ)
    else                                             -> error
ambiguity: enclosing class (static) declares or inherits σ -> call.ambiguous-implicit-receiver
```

`module(scope)` is the module where the code is lexically written, which for `impl` blocks may differ from the target type's module. The function set per module is a closed map from selector to `MethodDecl`, computed during declaration collection.

For `native fn`, associate the runtime implementation with the canonical module-held
callable identity and exact selector family member. `const native fn` additionally
requires a registered static implementation and `SE-CONST-AGREEMENT`. A host native
without `const` is never made statically callable merely because it is native.

The `module` expression: in expression position the parser produces `Expr::CurrentModule`, which lowers to a load of the module value. The visibility modifier `module` is unaffected, since it appears only before declarations.

## 6. Imports and exports

- `from .math import clamp` binds the function family for base name `clamp`: the set of exact selectors exported under that name. Resolution step 2 consults imported families by exact selector as well. Imported function families sit with lexical module bindings in precedence (by name for the family, by selector for the match).
- `export clamp` exports the family (the export grammar is `export Name, Other as Alias`, by name). The export table records each selector.
- `.telosc` `MODULE_WORLD` gains a function-family row per exported base name, with exact selectors and `MethodDecl` references.

## 7. Lowering

| Call | Lowering |
|---|---|
| in-module or imported call, closed module | new `CallFunction { module: ModuleSlot, method: MethodIndex, argc }`: a direct call with the module value as hidden receiver; no lookup and no inline cache |
| `math.clamp(…)` / `module.clamp(…)` | ordinary `Send` with inline cache; hits the real method on `Module⟨m⟩` |
| REPL module call | `Send` guarded by the override epoch |
| `&clamp(_, min: _, max: _)` | exact Family bound to the module value |

`CallFunction` reuses the method-frame layout. There is no `SendExact` opcode today; `CallFunction` activates the method directly, like the cache-hit path of `Invoke` (`call_method_with_selector_as_and_environments`), but with no receiver-class lookup, no inline cache, and no export-table probe.

## 8. Reflection

`m.class.methods` lists the functions. `Method.bind(m)` works unchanged. Callable
reflection reports holder `Module⟨m⟩`, exact selector, `const` status, and implementation
provenance (`Telos`, `Native`, or `Intrinsic`) as separate facts, subject to ordinary
reflection authority. Optimization does not rewrite provenance.

## 9. Migration

1. `packages/numerics/src/special/.telos`: replace function-like aliases such as `erf`, `erfc`, `logErfc`, `logFactorial`, and `logChoose` with ordinary Telos `fn` declarations whose bodies call `SpecialKernel`. These remain Telos implementations even if optimized to direct calls or inlined. Keep the `Gamma`/`Beta`/`Normal`/`Combinatorics` namespaces as data with class-side methods, since the spec defines them as family namespaces.
2. Search Universe and examples for `let name = &X.method(...)` aliases exported as functions; convert those that are documented as functions.
3. The spec claim "no source-level free functions" is gone ([Generic Constraints](../../specs/generic-constraints.md)); remove matching statements in tooling docs as they come up.

## 10. Tests

- Parse: top-level `fn` accepted; nested `fn` rejected; `fn` in class body rejected.
- Identity: selector coexistence (`clamp(_)`, `clamp(_:min:max:)`); duplicate exact selector rejected; name collision with `let` rejected.
- Resolution: a function does not capture an implicit getter of another selector; ambiguity error and both fix-its; `impl`-block lexical module rule.
- Lowering: `CallFunction` emitted for in-module and imported calls; `Send` for qualified calls; REPL redefinition observed by earlier cells.
- Typing: `math.clamp(…)` has a static result type (no `Dynamic`).
- Reflection: holder, selector, and `Method.bind`.
- Implementation provenance: required/forbidden bodies; unsupported intrinsic declarations fail closed; native lookup uses exact callable identity; `const native` requires both registrations; optimizing a forwarding function does not change reflected provenance; native placement remains Universe-only; a deliberately stored bound callable remains a value.
