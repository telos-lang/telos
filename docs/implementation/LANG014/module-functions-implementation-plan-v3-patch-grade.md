# Module Functions: Implementation Plan (v3 — patch-grade)

**Repository:** `telos-lang/telos`  
**Branch:** `next`  
**Audited revision:** `5e168e6ee9615ed0a79e3df2d29f4ce08f4a4c52`  
**Status:** implementation-ready architectural replacement for v2  
**Primary objective:** close module functions while converging module declarations, imports, exports, qualified member access, runtime holder behavior, static evaluation, reflection, and artifacts on one exact-selector module behavior model.

> **Baseline rule.** This plan is written against the exact `next` revision above. Do not apply line numbers mechanically after rebases. Use the named files and symbols as anchors and re-read every touched function before patching it.

---

## 0. What changed from v1

The original v2 plan corrected the largest v1 mistake: module functions should not become a parallel free-function subsystem. That core judgment remains. This v3 plan preserves the original structure and phase organization, but incorporates the subsequent architectural decisions and the live-source audit.

The important changes are:

1. **Module behavior is one exact-selector surface, not a value-export lane plus a function-export lane.**
   - Classes, bindings, constants, submodules, and authored `fn` declarations all contribute routes to one module behavior surface.
   - The route target retains canonical declaration/storage/callable provenance.
   - Public exports are a filtered/aliased/re-exported view of that surface.

2. **Same-base declarations are legal when their exact selectors are disjoint.**
   - `class FloatKernel {}` contributes Getter `#FloatKernel`.
   - `fn FloatKernel=(_ config: Config)` contributes Setter `#FloatKernel=(_)`.
   - Those declarations coexist.
   - The current `ModuleFunctionTable` base-name collision rule must be removed.

3. **Module `fn` must use the complete applicable selector algebra.**
   - The live AST currently has `FunctionSelectorForm::{Getter, Method}`.
   - That is not a sufficient final representation.
   - Module functions must converge on the existing `BehaviorMember::{Method, Getter, Setter, Index}` machinery; operators remain Method selectors.

4. **Dotted module member access is the canonical surface.**
   - `math.FloatKernel`, `math.pi`, `math.sqrt(x)`.
   - An exported class declaration is exposed as a declaration-backed Getter route.
   - Module-level `::` lookup is not a dependency of this program.
   - Type position `math.FloatKernel` resolves statically to the canonical `DeclarationId`; it does not execute an arbitrary runtime Getter.

5. **Selector-aware import/export syntax is capability syntax.**
   - `export value` → Getter only.
   - `export value=(_)` → Setter only.
   - `export value=` → existing `NamedAccessors` pattern.
   - `export let mut value = 42` → natural declaration surface, Getter + Setter.
   - `from m import value=(_)` → write-only selector capability.
   - Ordinary selective imports must not allocate `Family`/`BoundMethod` objects.

6. **The module function has a real runtime receiver.**
   - The receiver is the canonical module object.
   - Source `self`, `Self`, and `super` are unavailable.
   - Source `module` denotes that hidden receiver.
   - “receiverless” must be retired from architecture and implementation terminology where it implies no activation receiver.

7. **The holder is materialization metadata, not executable prologue code.**
   - `Module⟨m⟩` is allocated before module initializers.
   - It reuses the class-pair/metaclass wiring rules without becoming a source nominal declaration.
   - Cyclic module initialization therefore does not govern whether module behavior exists.

8. **Projection routes are not bytecode closures.**
   - Binding getter/setter, class getter, constant getter, and module getter are non-code projections.
   - A compact runtime `MethodKind::ModuleProjection(...)` (or equivalent) performs them without creating a `ClosureObject` or call frame.
   - Statically exact uses bypass Method dispatch entirely.

9. **Authored module functions should reuse the existing detached-method lane.**
   - The live repository already has `Compiler::compile_detached_methods`, `VM::detached_method_objects`, stable detached callable metadata, and artifact detached-method capture.
   - This is a better seam than synthesizing a fake source class or emitting `Bytecode::Class` in every module initializer.

10. **Static constants must not be materialized merely because an export exists.**
    - Preserve `RuntimeStaticConstantRef`.
    - Resolve/materialize on first actual runtime read.
    - The route itself is just authority/reference metadata.

11. **Callable-valued binding forwarding is deliberately retired.**
    - Today `module.binding(args)` can mean “read binding, then forward to `call(...)`”.
    - In the final model it means exact module Method selector lookup.
    - Explicit value invocation remains `(module.binding)(args)`.

12. **Exact module identity must be a semantic fact.**
    - A broad `Module` type is insufficient to infer module-specific members.
    - Add an exact module denotation such as `SemanticDenotation::ModuleDescriptor(ModuleId)`.

### Revised end-state

```text
canonical module `math`
│
├── declarations/storage
│   ├── class FloatKernel
│   ├── const pi
│   └── let mut precision
│
├── authored callables
│   ├── fn sqrt(_)
│   └── fn FloatKernel=(_)
│
└── ModuleBehaviorSurface(math)
    ├── #FloatKernel       -> DeclarationGetter(math::FloatKernel)
    ├── #pi                -> StaticConstantGetter(math::pi)
    ├── #precision         -> BindingGetter(math::precision)
    ├── #precision=(_)     -> BindingSetter(math::precision)
    ├── #sqrt(_)           -> Callable(Module⟨math⟩#sqrt(_))
    └── #FloatKernel=(_)   -> Callable(Module⟨math⟩#FloatKernel=(_))
```

The runtime holder is one embodiment of this surface, not its semantic source of truth.

---

## 1. Design model

### 1.1 Source model

The target language surface is:

```telos
// math.telos

export class FloatKernel {
    ...
}

export const pi: Float = 3.141592653589793

let mut precision = 16
export precision

export fn sqrt(_ value: Float) -> Float {
    ...
}

export fn FloatKernel=(_ config: KernelConfig) -> Unit {
    ...
}
```

A consumer writes:

```telos
import math

let kernel: math.FloatKernel = math.FloatKernel(...)
let p = math.pi
let q = math.sqrt(4.0)

math.FloatKernel = config

// rejected: Setter #precision=(_) was not exported
math.precision = 32
```

Selective capability imports are:

```telos
from math import FloatKernel
from math import sqrt(_)
from math import precision
from settings import value=(_)
```

No special `type` import lane is needed for `FloatKernel`; the route preserves declaration provenance.

### 1.2 Module holder

Every canonical module gets one synthetic runtime behavior class:

```text
ordinary module  : instance of Module⟨m⟩, where Module⟨m⟩ <: Module
package module   : instance of Module⟨p⟩, where Module⟨p⟩ <: Package <: Module
```

`Module⟨m⟩` is:

- compiler/runtime generated;
- not source spellable;
- not inserted into the module's source global namespace;
- not registered as a user nominal declaration;
- not a field-bearing source class;
- stable for the lifetime of the `ModuleObject`;
- the holder of authored module MethodObjects and projection MethodObjects.

### 1.3 Callable identity

Keep the existing semantic owner:

```rust
pub fn module_behavior_declaration(module: ModuleId) -> DeclarationId {
    DeclarationId::new(module, "<module-behavior>".into())
}
```

An authored module function is:

```text
CallableId {
    owner: Declaration(module, "<module-behavior>"),
    selector: exact Selector,
    side: DispatchSide::Instance,
}
```

Do **not** introduce a new `CallableOwnerId::Module` variant unless a later architectural need independently justifies it. The reserved synthetic declaration already integrates with callable metadata, stable identity, artifact ownership, and signature tables.

### 1.4 Hidden receiver semantics

A module function activation is:

```text
runtime receiver       = canonical ModuleObject
source `module`         = receiver
source `self`           = unavailable
source `Self`           = unavailable
source `super`          = unavailable
lexical module          = defining module
normal `return`         = local return
```

The receiver is not a generic-inference premise in the way an instance receiver is. It is a fixed execution context.

### 1.5 Declaration-backed Getter semantics

An exported class:

```telos
export class FloatKernel { ... }
```

contributes:

```text
public selector #FloatKernel
target           canonical declaration math::FloatKernel
runtime value    canonical Class object
```

Therefore:

```telos
math.FloatKernel
```

in value position behaves like a Getter route.

But:

```telos
let x: math.FloatKernel
```

resolves through static symbol/declaration lookup and obtains the canonical `DeclarationId`; it must not evaluate a runtime Getter.

An arbitrary authored getter returning `Type`:

```telos
fn CurrentType -> Type = ...
```

does not become a nominal type path.

### 1.6 Internal versus public surface

Maintain two distinct but connected products:

```text
ModuleBehaviorSurface
    every valid internal selector route

LinkedModuleInterface.routes
    public selector routes after export filtering/aliasing/re-export
```

The public interface targets canonical internal identities. It must not reconstruct semantics.

### 1.7 Route target categories

At the **semantic** layer, a useful shape is:

```rust
pub enum ModuleBehaviorTarget {
    Callable(CallableId),
    DeclarationGetter {
        declaration: DeclarationId,
        symbol: telos_modules::SymbolId,
    },
    BindingGetter {
        symbol: telos_modules::SymbolId,
    },
    BindingSetter {
        symbol: telos_modules::SymbolId,
    },
    StaticConstantGetter {
        id: crate::static_constant::StaticConstantId,
    },
    ModuleGetter {
        module: ModuleId,
    },
}
```

`telos-modules` must not depend on `telos-semantic`, so the **linker-owned** equivalent must use only module-layer identities:

```rust
pub enum LinkedModuleRouteTarget {
    Function {
        module: ModuleId,
        selector: Selector,
    },
    Binding {
        symbol: SymbolId,
        semantics: ModuleBindingSemantics,
        access: ModuleBindingAccess,
    },
    Module(ModuleId),
}
```

where:

```rust
pub enum ModuleBindingAccess {
    Get,
    Set,
}
```

Static constants and declarations are distinguished from ordinary runtime bindings by `ModuleBindingSemantics`.

The public selector lives on the route separately from the canonical target selector, permitting aliases.

---

## 2. Reuse map

The implementation should reuse the following live machinery.

| Concern | Existing source | Reuse ruling |
|---|---|---|
| Exact selector identity | `telos-common/src/selector.rs::{Selector, SelectorKind, SelectorPattern, SelectorKindPattern}` | **Reuse unchanged.** |
| `value=` accessor pattern | `SelectorKindPattern::NamedAccessors` / `SelectorPattern::encode` | **Reuse unchanged.** |
| General behavior AST | `telos-ast/src/ast.rs::BehaviorMember` | **Make module `fn` converge here.** |
| Callable syntax abstraction | `checker/declaration_signature.rs::CallableSyntaxRef` | **Reuse for module function signatures.** |
| Callable ID formation | `callable_id_for_syntax` | **Reuse with synthetic module owner.** |
| Module behavior owner | `identity.rs::module_behavior_declaration` | **Keep. Add predicates.** |
| Canonical callable signature | `CallableSemanticSignature`, `signature_for_callable_syntax` | **Reuse. No second builder.** |
| Body analysis | `query_callable_body_with_formal_inputs` / `analyze_callable_body...` | **Reuse with module receiver context.** |
| Generic application | `apply_resolved_callable` | **Reuse.** |
| Static callable IR | `static_callable.rs::StaticCallableProgram` | **Reuse; index `Statement::Function`.** |
| Static native authority | `ConstNativeRegistry` | **Reuse exact `CallableId`.** |
| Exact invocation target | `ExecutableInvocationTarget::Behavioral` | **Prefer generalization over module-specific invocation IR.** |
| Detached executable MethodObjects | `Compiler::compile_detached_methods`, `VM::detached_method_objects` | **Extend to module functions.** |
| Detached artifact callable lane | `artifact/capture.rs` detached methods | **Reuse; do not serialize fake source holder classes.** |
| Module program materialization | `VM::materialize_program` | **Correct holder-allocation seam.** |
| Class-pair/metaclass wiring | `VM::create_single_class`, `VM::create_class` | **Refactor common pair creation; do not reuse source registration side effects.** |
| Ordinary Method dictionary | `ClassObject.methods` | **Use for holder routes.** |
| Inline caches | VM normal dispatch | **Use after removing module export gateway.** |
| Binding runtime reference | `modules::BindingRef` | **Use in projection MethodKind.** |
| Static constant runtime identity | `RuntimeStaticConstantRef` | **Use lazily.** |
| Linked module read | `LinkedReadSpec::{Module, Binding}` | **Reuse for L0 direct projections.** |
| Static dotted symbol lookup | `ModuleLinker::resolve_static_symbol` | **Adapt to route Getter/declaration authorization.** |
| Access authorization | semantic `AccessContext`; runtime `MemberVisibility` + `RuntimeAccessOrigin` | **Reuse after route selection.** |
| Reflection Method type | `MethodObject` | **Reuse with new implementation kind.** |
| GC | `heap/trace.rs` | **Extend holder/projection edges.** |
| Module source/interface fingerprints | `telos-modules/src/fingerprint.rs` | **Extend with selector routes.** |

### Guardrails

There must be no second:

- callable identity scheme;
- signature builder;
- generic solver;
- static evaluator;
- selector parser;
- selector-pattern representation;
- runtime dynamic message gateway for module exports;
- public function-export table that independently competes with module value exports;
- bytecode closure implementation for storage/declaration projections;
- synthetic source class declaration for `Module⟨m⟩`.

---

## 3. Where module functions legitimately differ from methods

Module functions should reuse ordinary method semantics except at explicit boundaries.

### 3.1 Owner

Ordinary class method:

```text
CallableId.owner = source DeclarationId
```

Module function:

```text
CallableId.owner = module_behavior_declaration(module)
```

### 3.2 Receiver context

Ordinary instance method:

```text
receiver visible as self
Self available
super available
```

Module function:

```text
receiver hidden from self/Self/super
receiver visible as module
```

### 3.3 Inheritance

`Module⟨m⟩` inherits general Module/Package behavior, but module-authored functions are not inherited from unrelated modules.

No semantic lookup walks from one module's behavior surface into another module's behavior surface merely because both subclass `Module`.

### 3.4 Source visibility

Top-level module `fn` does not accept ordinary declaration visibility modifiers. Export controls the public API.

Internally installed authored methods may use runtime `MemberVisibility::Module`; externally exposed exact routes may either use Public Method visibility or route authorization plus an appropriate runtime access policy. The route interface—not Method visibility alone—defines the external API.

### 3.5 Initialization

Class methods are installed as class declaration code executes today.

Module behavior must exist before module initializer execution. It is materialization metadata.

### 3.6 Static evaluation

A module receiver is canonical and fixed, so a module `const fn` is static-callable without the “instance receiver has no static value” problem that ordinary instance `const` methods have.

---

## 4. `fn` and `const fn`

### 4.1 Supported behavior forms

The implementation must make these canonical:

```telos
fn version -> String = "1.0"

fn parse(_ text: String) -> Result {
    ...
}

fn mode=(_ value: Mode) -> Unit {
    ...
}

fn [_ key: Symbol] -> Option<Value> {
    ...
}

fn [_ key: Symbol]=(_ value: Value) -> Unit {
    ...
}

fn +(_ offset: Offset) -> Offset {
    ...
}
```

Operators are ordinary Method selectors.

### 4.2 `const fn`

```telos
const fn circumference(_ radius: Float) -> Float =
    2.0 * pi * radius
```

is:

- a normal module Method at runtime;
- a `CallableSemanticSignature` with `StaticCallContract::DeclaredConst`;
- statically eligible only if its body lowers completely through the existing static-callable pipeline;
- artifact-exportable through the existing static callable body lane when public and required;
- evaluated with a fixed module activation owner/context rather than an explicit ordinary receiver parameter.

### 4.3 `native` and `intrinsic`

Preserve current parser policy unless the specification intentionally changes it:

- `native fn` can be declaration-only where supported;
- `const native fn` must use `ConstNativeRegistry::canonical()` exactly as class-side/native static callables do;
- `intrinsic fn` requires compiler-owned lowering and must fail closed if unsupported;
- `foreign fn` remains rejected for module functions unless separately designed.

### 4.4 No receiver inference

Do not seed ordinary receiver type premises into module generic inference.

Module behavior signatures are declared directly.

---

## 5. Phases

```mermaid
flowchart TD
    P0[P0 Baseline + spec amendments]
    P1[P1 Identity predicates + full behavior syntax + receiver context]
    P2[P2 Unified module behavior surface + callable body analysis]
    P3[P3 Exact-selector unqualified call resolution]
    P4[P4 Callable references + const fn + static callable artifacts]
    P5[P5 Selector-aware exports/imports/routes/linking/artifacts]
    P6[P6 Holder surface + dotted qualified member resolution semantic]
    P7[P7 Compiler: hidden receiver + exact/direct lowering + detached methods]
    P8[P8 Runtime: pre-init holder + projection MethodKind + ordinary dispatch]
    P9[P9 Reflection/introspection/materialization + legacy gateway removal]
    P10[P10 Universe migration + source-denied certification + cleanup]

    P0 --> P1 --> P2 --> P3 --> P4 --> P5 --> P6 --> P7 --> P8 --> P9 --> P10
```

---

### P0 — Baseline

#### Goal

Lock the exact source state, amend the normative design, and prevent implementation from baking stale v2 assumptions into more subsystems.

#### Baseline

Verified:

```text
branch: next
HEAD:   5e168e6ee9615ed0a79e3df2d29f4ce08f4a4c52
```

#### P0.1 Ratify these semantic amendments before code

Replace old rules with:

```text
module path syntax                         .
module member behavior                     .
module class/declaration export            Getter route
module-level :: qualification               not part of this program
collision authority                        exact Selector
mutable binding internal surface            Getter + Setter
export value                                exact Getter
export value=(_)                            exact Setter
export value=                               NamedAccessors pattern
export let mut value = ...                  natural Getter + Setter surface
selective imports                           exact selector capabilities
module function activation                  hidden module receiver
module holder lifetime                      pre-initialization materialization
projection runtime implementation           non-code MethodKind
callable-valued export forwarding           retired
```

#### P0.2 Baseline tests to run and record

Before modifying code, run the targeted existing gates that touch:

- `telos-ast/tests/module_functions.rs`;
- selector/family syntax tests;
- `telos-semantic` module-function signature tests;
- module interface/linker tests;
- `telos-core` module parity tests;
- `telos-core` dispatch and object-model invariant tests;
- static callable execution tests;
- artifact source-denied tests.

Record the baseline failures separately from implementation regressions.

#### P0.3 Stop gate

Do not continue if branch HEAD differs without rebasing this plan's named symbols. Re-audit affected functions first.

---

### P1 — Identity predicate and receiver context

P1 now also owns the AST/parser normalization because identity cannot remain correct while `FunctionSelectorForm` is only Getter/Method.

#### P1.1 Replace `FunctionSelectorForm`

**File:** `telos-ast/src/ast.rs`  
**Current anchors:**

```rust
pub enum FunctionSelectorForm {
    Getter,
    Method,
}

pub struct FunctionDef {
    pub method: MethodDef,
    pub selector_form: FunctionSelectorForm,
    pub fn_range: SourceRange,
    pub export_range: Option<SourceRange>,
}
```

Replace with:

```rust
/// A top-level module behavior declaration introduced by `fn`.
///
/// `behavior` uses the exact same structural member categories as class/impl
/// behavior. `fn_range` and `export_range` remain function-declaration syntax
/// metadata rather than behavior semantics.
#[derive(Debug, Clone)]
pub struct FunctionDef {
    pub behavior: BehaviorMember,
    pub fn_range: SourceRange,
    pub export_range: Option<SourceRange>,
}
```

Add accessors so downstream code does not repeatedly destructure it:

```rust
impl FunctionDef {
    pub fn behavior(&self) -> &BehaviorMember {
        &self.behavior
    }

    pub fn range(&self) -> SourceRange {
        self.behavior.range()
    }

    pub fn name_range(&self) -> SourceRange {
        self.behavior.name_range()
    }

    pub fn selector(&self) -> Option<Selector> {
        selector_for_behavior_member(&self.behavior)
    }
}
```

Do not retain a second selector builder. Add or expose one shared helper around the same rules already used by `checker/declaration_signature.rs::callable_id_for_syntax`.

If placing a semantic helper in AST would invert dependencies, implement the purely structural helper in `telos-ast`:

```rust
pub fn selector_for_behavior_member(member: &BehaviorMember) -> Option<Selector> {
    match member {
        BehaviorMember::Method(method) => {
            let slots = method
                .params
                .iter()
                .filter(|parameter| parameter.rest_mode == RestMode::None)
                .map(|parameter| {
                    parameter.label.as_deref().map_or(
                        SelectorSlot::Positional,
                        |label| if label == "_" {
                            SelectorSlot::Positional
                        } else {
                            SelectorSlot::Label(label.to_owned())
                        },
                    )
                })
                .collect::<Vec<_>>();
            Selector::method(&method.name, slots).ok()
        }
        BehaviorMember::Getter(getter) => Selector::getter(&getter.name).ok(),
        BehaviorMember::Setter(setter) => Selector::setter(&setter.name).ok(),
        BehaviorMember::Index(index) => {
            let slots = index
                .params
                .iter()
                .map(|parameter| {
                    parameter.label.as_deref().map_or(
                        SelectorSlot::Positional,
                        |label| if label == "_" {
                            SelectorSlot::Positional
                        } else {
                            SelectorSlot::Label(label.to_owned())
                        },
                    )
                })
                .collect::<Vec<_>>();
            match index.accessor {
                IndexAccessor::Get => Selector::subscript_get(slots).ok(),
                IndexAccessor::Set { .. } => Selector::subscript_set(slots).ok(),
            }
        }
    }
}

pub fn selector_for_function(function: &FunctionDef) -> Option<Selector> {
    selector_for_behavior_member(&function.behavior)
}
```

Then make `checker/declaration_signature.rs::callable_id_for_syntax` call the same structural selector helper where possible, or add a debug assertion ensuring both produce identical `Selector`s. The desired endpoint is one selector-construction authority, not two drifting copies.

#### P1.2 Refactor `parse_module_function`

**File:** `telos-ast/src/parser.rs`  
**Current anchor:** `Parser::parse_module_function` around the current 1732–1869 region.

Do not duplicate all class-member grammar. Factor a reusable behavior-head parser.

Recommended helper:

```rust
enum BehaviorDeclarationContext {
    ClassOrImpl,
    ModuleFunction,
}

fn parse_behavior_after_head(
    &mut self,
    context: BehaviorDeclarationContext,
    attributes: Vec<Attribute>,
    modifiers: ParsedModifiers,
    declaration_start: usize,
) -> ParserResult<BehaviorMember>;
```

The helper must recognize:

```text
name                         Getter
name(...)                    Method
name=(_)                     Setter
[...]                        SubscriptGet
[...]=(_)                    SubscriptSet
operator(...)                Method
```

The existing class/impl member parser already creates `GetterDef`, `SetterDef`, `IndexMethodDef`, and `MethodDef`; extract the shared body construction rather than synthesizing Setter/Index from a Method after parsing.

Then the module wrapper becomes approximately:

```rust
fn parse_module_function(
    &mut self,
    attributes: Vec<Attribute>,
    modifiers: ParsedModifiers,
) -> ParserResult<Statement> {
    let declaration_start = modifiers
        .export_range
        .or(modifiers.visibility_range)
        .or(modifiers.const_range)
        .or(modifiers.implementation_range)
        .or(modifiers.primitive_range)
        .map(|range| range.start)
        .unwrap_or_else(|| self.cur_start());

    self.validate_module_function_modifiers(&modifiers)?;

    let fn_start = self.cur_start();
    self.expect(&Token::Fn, &["\"fn\""])?;
    let fn_range = (fn_start..self.prev_end).into();

    let behavior = self.parse_behavior_after_head(
        BehaviorDeclarationContext::ModuleFunction,
        attributes,
        modifiers.clone(),
        declaration_start,
    )?;

    // All module callable forms require explicit return annotations under
    // current language policy. Setter lowering may normalize omission to Unit
    // only if the language spec explicitly changes that rule.
    if behavior.return_annotation().is_none() {
        return Err(SyntaxError {
            kind: SyntaxErrorKind::Message(
                "module functions require an explicit `-> Type` result annotation".into(),
            ),
            range: behavior.name_range().start..behavior.name_range().end,
        });
    }

    Ok(Statement::Function(FunctionDef {
        behavior,
        fn_range,
        export_range: modifiers.export_range,
    }))
}
```

If `ParsedModifiers` is not `Clone`, move/copy individual scalar fields or pass a borrowed descriptor. Do not change its ownership merely for this refactor.

#### P1.3 Update parser tests

**File:** `telos-ast/tests/module_functions.rs`

Replace `selector_form` assertions with exact selector assertions:

```rust
assert_eq!(
    selector_for_function(getter).unwrap(),
    Selector::getter("version").unwrap()
);

assert_eq!(
    selector_for_function(method).unwrap(),
    Selector::method("parse", [SelectorSlot::Positional]).unwrap()
);

assert_eq!(
    selector_for_function(setter).unwrap(),
    Selector::setter("mode").unwrap()
);
```

Add fixtures for:

- getter vs zero-argument method distinction;
- setter;
- labeled method;
- index get/set;
- operator method;
- `const` forms;
- `native`/`intrinsic` body rules;
- illegal `self`/`Self`/`super` remains semantic, not parser-specific.

#### P1.4 Canonical identity predicates

**File:** `telos-semantic/src/identity.rs`

Add:

```rust
pub const MODULE_BEHAVIOR_DECLARATION_NAME: &str = "<module-behavior>";

pub fn module_behavior_declaration(module: ModuleId) -> DeclarationId {
    DeclarationId::new(module, MODULE_BEHAVIOR_DECLARATION_NAME.into())
}

pub trait ModuleBehaviorIdentityExt {
    fn is_module_behavior(&self) -> bool;
}

impl ModuleBehaviorIdentityExt for DeclarationId {
    fn is_module_behavior(&self) -> bool {
        self.name.as_ref() == MODULE_BEHAVIOR_DECLARATION_NAME
    }
}

impl CallableId {
    pub fn is_module_function(&self) -> bool {
        self.side == DispatchSide::Instance
            && self
                .try_declaration_owner()
                .is_some_and(ModuleBehaviorIdentityExt::is_module_behavior)
    }
}
```

Prefer inherent methods on `DeclarationId` only if `DeclarationId` is owned by a crate where that implementation is legal. Because it is re-exported from `telos-modules`, a local extension helper/trait in `telos-semantic` may be necessary.

Move `artifact/projection.rs::is_module_behavior_callable` to use this canonical predicate.

#### P1.5 Add `ReceiverContext::Module`

**File:** `telos-semantic/src/checker/body.rs` and any shared receiver-context owner.

Replace any module-function use of a no-receiver context with:

```rust
pub enum ReceiverContext {
    None,
    Instance {
        owner: DeclarationId,
        receiver_type: TypeId,
    },
    Class {
        owner: DeclarationId,
        receiver_type: TypeId,
    },
    Module {
        module: ModuleId,
    },
}
```

Match the actual existing enum fields rather than copying the example shape mechanically. The required new semantic distinction is `Module { module }`.

Rules:

```text
ReceiverContext::Module
    self         -> diagnostic
    Self         -> diagnostic
    super        -> diagnostic
    module       -> current hidden module receiver
```

No implicit `Self` type term may be installed.

#### P1.6 Signature formation

**File:** `telos-semantic/src/checker/declaration_signature.rs`

Change:

```rust
CallableSyntaxRef::Method(&function.method)
```

to:

```rust
let syntax = CallableSyntaxRef::from(&function.behavior);

signature_for_callable_syntax(
    ctx,
    callable,
    &holder,
    &declaration_resolver,
    &formation_site,
    syntax,
)
```

Change `callable_id_for_function` to:

```rust
pub fn callable_id_for_function(
    module: ModuleId,
    function: &FunctionDef,
) -> Option<CallableId> {
    let owner = crate::identity::CallableOwnerId::Declaration(
        module_behavior_declaration(module)
    );
    crate::checker::declaration_signature::callable_id_for_syntax(
        &owner,
        CallableSyntaxRef::from(&function.behavior),
        DispatchSide::Instance,
    )
}
```

Avoid a dependency cycle by moving the pure ID helper to the appropriate lower-level module if needed. The architectural requirement is shared `CallableSyntaxRef` + shared `callable_id_for_syntax`.

#### P1 exit gate

- No production `FunctionSelectorForm`.
- Module setter/index/operator functions have canonical exact `Selector`s.
- `CallableId` remains synthetic-owner + exact selector.
- Module signatures come from the ordinary signature builder.
- Receiver context is explicitly Module, never `None`.
- Parser/AST tests pass.

---

### P2 — Body analysis through shared pipeline

P2 now builds the unified **internal module behavior surface** before wiring body analysis.

#### P2.1 Replace base-name collision collection

**File:** `telos-semantic/src/module_functions.rs`

Either rename to `module_behavior.rs` or convert its public API while keeping the file path temporarily to limit churn.

The current functions to retire are:

```text
other_module_bindings
conflicting_bases
DeclarationDuplicateName for same-base function/binding
```

Introduce:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ModuleBehaviorTarget {
    Callable(CallableId),

    DeclarationGetter {
        declaration: DeclarationId,
        symbol: telos_modules::SymbolId,
    },

    BindingGetter {
        symbol: telos_modules::SymbolId,
    },

    BindingSetter {
        symbol: telos_modules::SymbolId,
    },

    StaticConstantGetter {
        id: crate::static_constant::StaticConstantId,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleBehaviorRoute {
    pub selector: Selector,
    pub target: ModuleBehaviorTarget,
    pub source_range: SourceRange,
    pub name_range: SourceRange,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleBehaviorSurface {
    pub module: ModuleId,
    pub by_selector: BTreeMap<Selector, ModuleBehaviorRoute>,
    pub by_base: BTreeMap<SelectorBase, Box<[Selector]>>,
}
```

Submodules imported/exposed through topology may be added at a later link-aware stage rather than AST collection; do not make source collection resolve module paths.

#### P2.2 Collect natural declaration routes

Pseudo-code:

```rust
fn collect_module_behavior(
    module: ModuleId,
    program: &Program,
) -> ModuleBehaviorCollection {
    let mut routes = BTreeMap::<Selector, ModuleBehaviorRoute>::new();
    let mut diagnostics = Vec::new();

    for statement in &program.statements {
        match statement {
            Statement::Class(def) => {
                insert_route(
                    &module,
                    &mut routes,
                    &mut diagnostics,
                    Selector::getter(&def.name).unwrap(),
                    ModuleBehaviorTarget::DeclarationGetter {
                        declaration: DeclarationId::new(
                            module.clone(),
                            def.name.clone().into(),
                        ),
                        symbol: SymbolId {
                            module: module.clone(),
                            name: def.name.clone().into_boxed_str(),
                        },
                    },
                    def.name_range,
                    def.range,
                );
            }

            Statement::Data(def) if data_is_runtime_reified(def) => {
                // Same declaration-backed Getter model.
            }

            Statement::Let(binding) => {
                for name in simple_module_binding_names(&binding.pattern) {
                    let symbol = SymbolId {
                        module: module.clone(),
                        name: name.name.clone().into_boxed_str(),
                    };

                    let getter_target =
                        if binding.kind == BindingKind::Const {
                            ModuleBehaviorTarget::StaticConstantGetter {
                                id: StaticConstantId::new(
                                    module.clone(),
                                    name.name.clone(),
                                ),
                            }
                        } else {
                            ModuleBehaviorTarget::BindingGetter {
                                symbol: symbol.clone(),
                            }
                        };

                    insert_route(
                        ...,
                        Selector::getter(&name.name).unwrap(),
                        getter_target,
                        ...
                    );

                    if binding.kind == BindingKind::LetMut {
                        insert_route(
                            ...,
                            Selector::setter(&name.name).unwrap(),
                            ModuleBehaviorTarget::BindingSetter { symbol },
                            ...
                        );
                    }
                }
            }

            Statement::Function(function) => {
                let Some(callable) =
                    callable_id_for_function(module.clone(), function)
                else {
                    // existing AnalysisBlocked diagnostic
                    continue;
                };

                insert_route(
                    ...,
                    callable.selector.clone(),
                    ModuleBehaviorTarget::Callable(callable),
                    function.name_range(),
                    function.range(),
                );
            }

            _ => {}
        }
    }

    // Build by_base after collision pruning.
    ...
}
```

Do not synthesize setter routes for immutable `let` or `const`.

Do not make trait/type-alias declarations runtime Getter routes unless the language gives them runtime values. `class` and runtime `data` need declaration-backed value projection; purely static declarations stay type/static namespace facts.

#### P2.3 Exact-selector collision helper

Write one deterministic helper:

```rust
fn insert_route(
    module: &ModuleId,
    routes: &mut BTreeMap<Selector, ModuleBehaviorRoute>,
    diagnostics: &mut Vec<SemanticDiagnostic>,
    selector: Selector,
    target: ModuleBehaviorTarget,
    name_range: SourceRange,
    source_range: SourceRange,
) {
    let route = ModuleBehaviorRoute {
        selector: selector.clone(),
        target,
        source_range,
        name_range,
    };

    if let Some(previous) = routes.get(&selector) {
        diagnostics.push(
            SemanticDiagnostic::error_in(
                module.clone(),
                DiagnosticCode::DeclarationDuplicateSelector,
                format!(
                    "module behavior selector `{}` is declared more than once",
                    selector.encode()
                ),
                name_range,
            )
            .with_label(
                previous.name_range,
                "the first declaration of this exact selector is here",
            ),
        );
        return;
    }

    routes.insert(selector, route);
}
```

If duplicate semantics require removing both conflicting routes instead of keeping first, mirror the current module-function duplicate policy: mark duplicate selectors, then omit them from the final accepted surface. Do not use source-order winner semantics.

#### P2.4 Publish surface as semantic query product

Add a query/product keyed by `ModuleId`, or generalize `ModuleFunctionTable` query.

Preferred conceptual dependency names:

```rust
SemanticDependency::ModuleBehaviorCatalog(ModuleId)
SemanticDependency::ModuleBehaviorRoute(ModuleId, Selector)
```

The current `SemanticDependency` has `ModuleStaticBindingCatalog`, `PublicExport(ModuleId, String)`, etc. Add selector-aware variants rather than overloading name-only `PublicExport`.

Artifact wire updates must follow in P5/P10; before then, these can remain source/session-local if necessary.

#### P2.5 Body source lookup

**File:** `telos-semantic/src/session.rs`  
**Anchor:** `source_body_for_callable`.

Add the module behavior owner branch before ordinary class scanning:

```rust
if callable.is_module_function() {
    for statement in &unit.program.statements {
        let Statement::Function(function) = statement else {
            continue;
        };

        let selected = crate::module_functions::callable_id_for_function(
            unit.id.clone(),
            function,
        )?;

        if &selected != callable {
            continue;
        }

        let syntax = CallableSyntaxRef::from(&function.behavior);
        let body = match syntax {
            CallableSyntaxRef::Method(method) => body_content(&method.body)?,
            CallableSyntaxRef::Getter(getter) => body_content(&getter.body)?,
            CallableSyntaxRef::Setter(setter) => body_content(&setter.body)?,
            CallableSyntaxRef::Index(index) => body_content(&index.body)?,
        };

        return Some((body, function.range()));
    }
}
```

Do not call `callable.try_declaration_owner()?` before this branch in a way that rejects the synthetic owner. It is declaration-owned, but future refactors should use `is_module_function()` explicitly.

#### P2.6 Body query receiver mode

When building `CallableBodyQuery`/formal inputs for `callable.is_module_function()`:

- set receiver context to `ReceiverContext::Module { module: callable.module().clone() }`;
- set `current_class = None`;
- do not seed `Self`;
- set current callable normally;
- keep lexical top-level module binding seeds.

`Expr::SelfVar`, `Expr::SelfClass`, and `super` resolution must diagnose in this context.

`Expr::CurrentModule` / the existing `module` AST form must produce a `ValueSemanticFact` representing the exact current module:

```rust
ValueSemanticFact {
    knowledge: TypeKnowledge::established(
        module_or_package_type,
        EvidenceOrigin::DeclarationSemantics,
    ),
    denotation: Some(SemanticDenotation::ModuleDescriptor(
        current_module.clone(),
    )),
}
```

#### P2.7 Add exact module denotation

**File:** `telos-semantic/src/types/denotation.rs`

Add:

```rust
pub enum SemanticDenotation {
    ...
    ModuleDescriptor(ModuleId),
}
```

Update `clone_with_allocation_budget`:

```rust
Self::ModuleDescriptor(module) => Self::ModuleDescriptor(
    module.clone_with_allocation_budget(allocations)?
),
```

`ValueSemanticFact::merge` already naturally preserves it only when both branches carry equal denotation.

Audit exhaustive matches in:

- artifact semantic encoding/decoding;
- static-value or advisory projection;
- diagnostic/editor presentation;
- structural fingerprinting if denotation is hashed.

Do not silently drop it at artifact boundaries if a source-denied consumer needs exact module-qualified resolution.

#### P2.8 Shared callable pipeline

Keep the original v2 requirement: use the ordinary body checker and `apply_resolved_callable`.

Do not add a module-function-specific inference engine.

#### P2 exit gate

- `ModuleBehaviorSurface` exists and uses exact selectors.
- Same-base/disjoint-selector fixtures pass.
- Exact-selector collisions fail deterministically.
- Module function bodies are found by canonical `CallableId`.
- Body checker uses `ReceiverContext::Module`.
- `module` has exact ModuleId denotation.
- `self`, `Self`, `super` fail inside module functions.
- Existing class/impl callable analysis remains unchanged.

---

### P3 — Exact-selector call resolution

#### P3.1 Unqualified invocation ordering

Current unqualified call resolution must distinguish lexical binding calls from current-module Method routes.

Desired order for `foo(args)`:

```text
1. lexical body-local binding named foo
2. imported exact callable route bound under foo
3. current-module exact Method selector foo(shape)
4. module value binding named foo, then ordinary call on that value
5. implicit ordinary receiver rules, if applicable
6. unresolved
```

For bare Getter use `foo`:

```text
1. lexical local
2. imported exact Getter route
3. current-module exact Getter route
4. other existing name resolution
```

The current `ModuleFunctionTable` should not remain the resolver authority after `ModuleBehaviorSurface` exists.

#### P3.2 Build exact selector from call shape

Reuse the existing call-shape selector construction. Do not resolve by base name first.

Examples:

```text
foo()            -> Method #foo()
foo(x)           -> Method #foo(_)
foo(label: x)    -> Method #foo(label)
value            -> Getter #value
value = x        -> Setter #value=(_)
```

Rest-capable callable families should use the existing rest selector/dispatch resolution after exact fixed candidates are checked.

#### P3.3 Semantic result

If a route target is `Callable(callable)`:

- load its canonical signature;
- use `apply_resolved_callable`;
- publish the exact `CallableId` into expression analysis;
- record `ModuleBehaviorRoute(module, selector)`.

If a Getter route targets a binding/declaration/static constant:

- publish the corresponding value fact directly;
- do not fabricate a callable signature for semantic static reads;
- retain route provenance for lowering.

#### P3.4 Negative lookup invalidation

If `#foo(_)` is absent but the resolution result depends on absence, record:

```rust
SemanticDependency::ModuleBehaviorCatalog(current_module.clone())
```

Adding a new route must invalidate this query.

Successful exact route resolution records:

```rust
SemanticDependency::ModuleBehaviorRoute(
    module.clone(),
    selector.clone(),
)
```

Fingerprint the catalog from route shape/target identity, not bodies.

#### P3.5 Remove base-name collision assumption from local namespace logic

A module source name may correspond to several behavior selectors. Do not force one ordinary lexical binding for every behavior route.

For example:

```telos
class Factory {}
fn Factory(_ config: Config) -> Factory { ... }
```

The nominal declaration binding `Factory` and Method route `Factory(_)` coexist.

#### P3 exit gate

- Bare module calls choose exact selectors.
- Same-base Getter/Method/Setter families coexist.
- Negative lookup invalidates when a matching route is added.
- Body-only edits do not invalidate unrelated route resolution.
- No second application checker exists.

---

### P4 — Callable references and `const fn`

#### P4.1 Callable reference syntax

Existing `&` selector references already use `SelectorSpecSyntax`.

For module functions:

```telos
&sqrt(_)
&math.sqrt(_)
```

must select canonical route(s), then reify through existing callable reference/family machinery.

Ordinary imported route use remains non-allocating; `&` is the explicit reification boundary.

#### P4.2 Static callable body indexing

**File:** `telos-semantic/src/static_callable.rs`  
**Anchor:** `index_callable_bodies`.

Add:

```rust
Statement::Function(function) => {
    let member = function.behavior();
    behavior(&mut index, member);
}
```

The existing local helper:

```rust
fn behavior(index, member: &BehaviorMember)
```

already handles Method/Getter/Setter/Index, so this is intentionally small.

#### P4.3 Static activation owner

Do not add module receiver to `parameter_count`.

If the evaluator currently needs receiver reads for `self`, add a module-owner context to the callable frame:

```rust
enum StaticActivationOwner {
    Declaration(DeclarationId),
    Module(ModuleId),
    None,
}
```

or the closest equivalent in the existing evaluator frame structure.

`module` reads resolve from this owner.

No arbitrary runtime Module value is introduced into static evaluation.

#### P4.4 `const native`

Make `validate_const_native` in `checker/declaration.rs` callable from module-function validation:

```rust
pub(crate) fn validate_const_native(
    ctx: &mut CheckingContext<'_>,
    callable: &CallableId,
    range: SourceRange,
)
```

After module function signatures are registered:

```rust
if signature.static_call_contract == StaticCallContract::DeclaredConst
    && signature.implementation == ImplementationKind::Native
{
    validate_const_native(ctx, &signature.callable, range);
}
```

Module callable instance-side identity does **not** trigger `ConstNoStaticReceiver`; that diagnostic is specifically for arbitrary class instance receivers.

#### P4.5 Imported static callable artifact lane

The existing `StaticCallableProgramTable::with_parent` and artifact import/export lanes remain authoritative.

Remove the deliberate exclusion in `artifact/projection.rs::is_module_behavior_callable` only after P5 has selector-aware public interface authority. Before that, fail closed.

#### P4.6 Detached executable Method source

Extend the lowering detached-method source enum.

**File:** `telos-core/src/modules/semantic_lowering.rs`

Current `DetachedMethodSource` includes conformance witness and trait default. Add:

```rust
pub enum DetachedMethodSource {
    ...
    ModuleFunction {
        module: ModuleId,
        selector: Selector,
    },
}
```

The lowering projection emits one detached method spec for every executable Telos-bodied module function needed by the program/artifact.

Then extend `Compiler::compile_detached_methods`:

```rust
DetachedMethodSource::ModuleFunction { module, selector } => {
    if module != &self.vm.heap.module(self.module).id {
        return Err(CompilerError::Message(
            "module-function detached source belongs to another module".into()
        ));
    }

    let function = program
        .statements
        .iter()
        .find_map(|statement| match statement {
            Statement::Function(function)
                if selector_for_function(function).as_ref() == Some(selector) =>
            {
                Some(function)
            }
            _ => None,
        })
        .ok_or_else(|| CompilerError::Message(format!(
            "module function source `{}` is absent",
            selector.encode()
        )))?;

    function.behavior.clone()
}
```

Then compile through the existing:

```rust
self.compile_behavior_member(&member, &spec.callable)?
```

and register in `VM::detached_method_objects`.

This is the key executable reuse path.

#### P4 exit gate

- Module `const fn` is indexed by the same static IR.
- `const native fn` uses exact registry authority.
- `&moduleFunction` uses ordinary callable-reference machinery.
- Module function MethodObjects can be produced through the detached-method path.
- Artifact detached method capture recognizes their stable callable identities.

---

### P5 — Selector-aware exports, routes, linking, artifacts

This phase is the largest change from v2. Do **not** add `function_routes` beside the old name export map as a final architecture.

#### P5.1 Extend import/export AST items with selector specs

**File:** `telos-ast/src/ast.rs`

Current:

```rust
pub struct ImportItem {
    pub name: String,
    pub name_range: SourceRange,
    pub alias: Option<ImportAlias>,
    pub range: SourceRange,
}

pub struct ExportItem {
    pub local_or_remote_name: String,
    pub name_range: SourceRange,
    pub alias: Option<ExportAlias>,
    pub range: SourceRange,
}
```

Replace with:

```rust
#[derive(Clone, Debug, PartialEq)]
pub struct ImportItem {
    pub name: String,
    pub name_range: SourceRange,
    /// Exact selector or selector pattern rooted at `name`.
    pub selector: SelectorSpecSyntax,
    pub alias: Option<ImportAlias>,
    pub range: SourceRange,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportItem {
    pub local_or_remote_name: String,
    pub name_range: SourceRange,
    /// Exact selector or selector pattern rooted at `local_or_remote_name`.
    pub selector: SelectorSpecSyntax,
    pub alias: Option<ExportAlias>,
    pub range: SourceRange,
}
```

Bare `foo` is represented as exact Getter syntax, not `None`. This removes a semantic ambiguity from later phases.

Update structural hashing and compiler artifact cloning helpers.

#### P5.2 Factor selector-item parser

**File:** `telos-ast/src/parser.rs`

The live parser already has:

```rust
parse_callable_reference_selector(base, base_range)
parse_selector_spec_slots(...)
```

Factor the named selector suffix logic into a context-neutral helper:

```rust
fn parse_named_selector_spec(
    &mut self,
    base: String,
    base_range: SourceRange,
) -> ParserResult<SelectorSpecSyntax>
```

Use it from:

- callable reference parser;
- `parse_import_items`;
- `parse_export_items`;
- re-export item parser.

It must parse:

```text
name            exact Getter
name=(_)        exact Setter
name=           NamedAccessors pattern
name()          exact Method(0)
name(_)         exact Method(1 positional)
name(...)       Method pattern
name...         AnyNamed whole family
```

Then `parse_export_items` becomes structurally:

```rust
let name_start = self.cur_start();
let base = self.expect_identifier(&["exported selector base"])?;
let name_range = (name_start..self.prev_end).into();
let selector = self.parse_named_selector_spec(
    base.clone(),
    name_range,
)?;
let alias = self.parse_optional_export_alias()?;
...
ExportItem {
    local_or_remote_name: base,
    name_range,
    selector,
    alias,
    range,
}
```

No parser ambiguity exists with assignment because this function is in export/import item grammar, not expression grammar.

#### P5.3 Alias policy for patterns

Exact selector aliases are straightforward:

```telos
export sqrt(_) as root
```

maps public `root(_)` to canonical `sqrt(_)`.

For selector patterns, define one rule before implementation:

- alias replaces only the **named base**, preserving kind/prefix/suffix/gap.

Thus:

```telos
export parse(...) as decode
```

publishes the matched Method selectors under base `decode`.

Reject aliases on subscript families because there is no named base to replace.

Implement:

```rust
fn rebase_selector(
    selector: &Selector,
    public_base: &str,
) -> Result<Selector, SelectorError> { ... }

fn rebase_selector_pattern(
    pattern: &SelectorPattern,
    public_base: &str,
) -> Result<SelectorPattern, SelectorError> { ... }
```

#### P5.4 Replace `FunctionExportSurface`

**File:** `telos-modules/src/interface.rs`

Remove final reliance on:

```rust
FunctionExportSurface
UnlinkedModuleInterface::function_exports
```

Introduce module-layer route surfaces:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ModuleBindingAccess {
    Get,
    Set,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UnlinkedModuleRouteTarget {
    LocalBinding {
        name: Box<str>,
        semantics: ModuleBindingSemantics,
        access: ModuleBindingAccess,
    },

    LocalFunction {
        selector: Selector,
    },

    ReExport {
        path: ImportPath,
        remote: SelectorSpecSyntax,
    },

    CanonicalBinding {
        module: ModuleId,
        name: Box<str>,
        semantics: ModuleBindingSemantics,
        access: ModuleBindingAccess,
    },

    Module {
        path: ImportPath,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnlinkedModuleRoute {
    pub public_selector: Selector,
    pub target: UnlinkedModuleRouteTarget,
    pub range: SourceRange,
}
```

Because patterns can expand to multiple exact selectors, `UnlinkedModuleInterface` should store both the internal declaration surfaces and a set/map of **exact exported routes after source-local pattern expansion** wherever the internal route catalog is known. For re-exports whose remote exact set is link-dependent, store a selection request until linking.

A practical split is:

```rust
pub struct UnlinkedModuleInterface {
    ...
    pub exports: ModuleAuthorityMap<Selector, UnlinkedModuleRoute>,
    pub export_patterns: Vec<UnlinkedRoutePatternExport>,
    ...
}
```

The name `exports` can remain if changing all callers at once is costly, but its key becomes `Selector`, not `String`.

#### P5.5 Inline declaration export rules

Change `InterfaceBuilder::build`.

Natural surface:

```text
class/data runtime declaration -> Getter
let                         -> Getter
let mut                     -> Getter + Setter
const                       -> Getter
fn                          -> its exact authored selector
```

Therefore inline:

```telos
export let mut value = 42
```

inserts two exact exports.

Write helpers:

```rust
fn collect_inline_binding_routes(
    name: &str,
    semantics: ModuleBindingSemantics,
    range: SourceRange,
    exports: &mut BTreeMap<Selector, UnlinkedModuleRoute>,
) -> Result<(), InterfaceError>
```

Implementation:

```rust
let getter = Selector::getter(name)
    .map_err(|_| InterfaceError::InvalidExportSelector { ... })?;

insert_export_route(
    exports,
    UnlinkedModuleRoute {
        public_selector: getter.clone(),
        target: UnlinkedModuleRouteTarget::LocalBinding {
            name: name.into(),
            semantics,
            access: ModuleBindingAccess::Get,
        },
        range,
    },
)?;

if matches!(semantics, ModuleBindingSemantics::Runtime { mutable: true }) {
    let setter = Selector::setter(name).expect("validated binding name");
    insert_export_route(
        exports,
        UnlinkedModuleRoute {
            public_selector: setter,
            target: UnlinkedModuleRouteTarget::LocalBinding {
                name: name.into(),
                semantics,
                access: ModuleBindingAccess::Set,
            },
            range,
        },
    )?;
}
```

For `export class Foo`, semantics are `Declaration`, Getter only.

For `export const x`, semantics `StaticConstant`, Getter only.

For `export fn`, insert exactly the authored selector.

#### P5.6 Explicit export statements

`export value` selects exact Getter only even when the internal mutable binding also has a Setter.

`export value=` is a pattern. Expand it against the current module's source-local route catalog:

```rust
fn expand_local_export_selector(
    normalized: NormalizedSelectorSpec,
    catalog: &ModuleRouteCatalog,
) -> Result<Vec<Selector>, InterfaceError>
```

`NamedAccessors` matches existing Getter/Setter under that base. It does not assert both exist.

`export value=(_)` fails if exact Setter does not exist.

Do not silently widen an exact Getter to a family.

#### P5.7 Linker-owned route identity

**File:** `telos-modules/src/interface.rs`

Add:

```rust
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum LinkedModuleRouteTarget {
    Binding {
        symbol: SymbolId,
        semantics: ModuleBindingSemantics,
        access: ModuleBindingAccess,
    },

    Function {
        module: ModuleId,
        selector: Selector,
    },

    Module(ModuleId),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct LinkedModuleRoute {
    pub public_selector: Selector,
    pub target: LinkedModuleRouteTarget,
    pub range: SourceRange,
}

pub struct LinkedModuleInterface {
    pub module: ModuleId,
    pub kind: ModuleKind,
    pub routes: ModuleAuthorityMap<Selector, LinkedModuleRoute>,
    pub metadata: ModuleMetadata,
}
```

During migration, if existing APIs require `exports`, either:

1. add `routes` and derive old Getter-only `exports` temporarily; or
2. change `exports` in-place to selector-keyed routes and adapt all consumers in the same phase.

Do not keep two long-lived authorities.

#### P5.8 Implement `LinkContext::resolve_route`

**File:** `telos-modules/src/linker.rs`

Replace/parallelize current `resolve_export(module, name, ...)`.

Use cycle key:

```rust
(module.clone(), public_selector.clone())
```

not `(module, String)`.

Pseudo-code:

```rust
fn resolve_route(
    &mut self,
    module: &ModuleId,
    selector: &Selector,
    range: SourceRange,
    importer: &ModuleId,
) -> Result<LinkedModuleRoute, LinkError> {
    let key = (module.clone(), selector.clone());

    if let Some(route) = self.linked_routes.get(&key) {
        return Ok(route.clone());
    }

    if !self.resolving_routes.insert(key.clone()) {
        return Err(LinkError::ExportCycle {
            module: module.clone(),
            selector: selector.encode(),
            range,
        });
    }

    let interface = self
        .linker
        .interfaces
        .get(module)
        .ok_or_else(|| LinkError::MissingModule {
            module: module.clone(),
        })?;

    let surface = interface.routes.get(selector).ok_or_else(|| {
        LinkError::MissingRoute {
            module: module.clone(),
            importer: importer.clone(),
            selector: selector.clone(),
            range,
        }
    })?;

    let target = match &surface.target {
        UnlinkedModuleRouteTarget::LocalBinding {
            name,
            semantics,
            access,
        } => {
            let symbol = resolve_local_or_imported_symbol(...)?;
            LinkedModuleRouteTarget::Binding {
                symbol,
                semantics: *semantics,
                access: *access,
            }
        }

        UnlinkedModuleRouteTarget::LocalFunction { selector } => {
            LinkedModuleRouteTarget::Function {
                module: module.clone(),
                selector: selector.clone(),
            }
        }

        UnlinkedModuleRouteTarget::ReExport { path, remote } => {
            let provider = self.target(module, path, surface.range)?;
            let remote_exact = require_exact_or_expand_provider_pattern(
                &provider,
                remote,
                ...
            )?;
            let remote_route = self.resolve_route(
                &provider,
                &remote_exact,
                surface.range,
                module,
            )?;
            remote_route.target
        }

        ...
    };

    self.resolving_routes.remove(&key);

    let linked = LinkedModuleRoute {
        public_selector: selector.clone(),
        target,
        range: surface.range,
    };

    self.linked_routes.insert(key, linked.clone());
    Ok(linked)
}
```

For aliased/re-exported functions, `public_selector` may differ from target function selector. Preserve that intentionally.

#### P5.9 Selective import target

Current:

```rust
pub enum SymbolicImportTarget {
    Module(ModuleId),
    Binding(SymbolId),
}
```

Extend:

```rust
pub enum SymbolicImportTarget {
    Module(ModuleId),

    Binding {
        symbol: SymbolId,
        semantics: ModuleBindingSemantics,
        access: ModuleBindingAccess,
    },

    Function {
        provider: ModuleId,
        selector: Selector,
    },
}
```

`SymbolicImportBinding` also needs local selector identity when imported capability is not a plain Getter:

```rust
pub struct SymbolicImportBinding {
    pub id: SourceImportBindingId,
    pub local_name: Box<str>,
    pub local_selector: Selector,
    pub target: SymbolicImportTarget,
    ...
}
```

A Setter-only import is not a readable local value. Its local binding participates in assignment/selector resolution, not ordinary variable reads.

Do not force it into `CallableBindingOrigin::ModuleValue`.

#### P5.10 Executable linked reads

Only routes that require a runtime value read need `LinkedReadSpec` slots:

- Binding Getter/Setter uses canonical binding `BindingRef`;
- Module Getter uses module ObjRef;
- Function exact calls can use Method target identity/detached method map rather than a value read.

Do not allocate a linked read just to represent an imported function capability unless the compiler's resolved-call path specifically needs one.

#### P5.11 Static type symbol resolution

**File:** `telos-modules/src/linker.rs`  
**Anchor:** `ModuleLinker::resolve_static_symbol`.

For dotted module-qualified type reference:

```text
math.FloatKernel
```

resolve module alias `math`, then require:

```text
public exact Getter selector #FloatKernel
target = Binding { semantics: Declaration, ... }
```

Return the target canonical `SymbolId`.

Reject:

- authored Getter returning `Type`;
- runtime binding Getter;
- static constant Getter;
- Method selector.

This preserves nominal type identity without executing behavior.

#### P5.12 Fingerprints

**File:** `telos-modules/src/fingerprint.rs`

Hash routes deterministically:

```text
public selector structural identity
target category
canonical target module/name/selector
binding semantics/access
range only in source-input fingerprint variants that already include ranges
```

Do not hash runtime handles.

#### P5.13 Artifact/module-world encoding

The module artifact must serialize selector routes with stable module/symbol/selector identities.

If the existing compiler artifact schema cannot express them, bump schema and add:

```text
PortableModuleRouteV1
  public_selector
  target
  source provenance as required
```

Old name exports migrate as exact Getter routes.

Fail closed if an older function-export schema lacks exact selector information.

#### P5 exit gate

- `function_exports` no longer serves as an independent authority.
- Interface/linker can represent Getter/Setter/Method exact routes.
- `value=` pattern expands through existing `SelectorPattern`.
- selective import can be write-only;
- re-export aliases preserve public selector separate from canonical target;
- `resolve_static_symbol` uses declaration-backed Getter authorization;
- fingerprints/artifacts retain route identity.

---

### P6 — Holder surface and qualified member resolution (semantic)

#### P6.1 Register synthetic holder surface

Create a semantic `DeclarationSurface` for:

```rust
module_behavior_declaration(module.clone())
```

Do not register it as a nominal type declaration.

Populate callable routes from `ModuleBehaviorSurface` where target is `Callable`.

Projection routes need semantic dispatch/type facts, but they must not be fabricated as canonical `CallableSemanticSignature`s if they are not authored callables. Two acceptable implementations:

**Preferred:** teach module-qualified resolution to read `ModuleBehaviorSurface` directly for projection routes and `SurfaceDispatchResolver` only for authored callables.

**Alternative:** add derived dispatch-only projection signatures to `DeclarationSurface` while explicitly not inserting them into `CallableSignatureTable`.

Do not violate the repository invariant that canonical callable signatures are declaration-owned and dispatch surfaces are projections from canonical contracts.

#### P6.2 Exact module type/denotation

When a whole-module import is seeded into checker scope, attach:

```rust
SemanticDenotation::ModuleDescriptor(target_module_id)
```

while retaining ordinary `Module`/`Package` type knowledge.

Immutable aliases may preserve this denotation through ordinary `ValueSemanticFact::merge`/binding propagation.

#### P6.3 Replace `resolve_module_export_value`

**File:** `telos-semantic/src/checker/context.rs`

Current `resolve_module_export_value(module_alias, public_name)` is explicitly value-export-only and bypasses synthetic dispatch.

Replace with selector-aware:

```rust
pub(crate) fn resolve_module_route(
    &self,
    module_alias: &str,
    selector: &Selector,
) -> Option<ResolvedModuleRouteFact>
```

Sketch:

```rust
pub(crate) struct ResolvedModuleRouteFact {
    pub module: ModuleId,
    pub route: LinkedModuleRoute,
    pub value: Option<ValueSemanticFact>,
    pub callable: Option<CallableId>,
}

pub(crate) fn resolve_module_route(
    &self,
    module_alias: &str,
    selector: &Selector,
) -> Option<ResolvedModuleRouteFact> {
    self.record_semantic_dependency(
        SemanticDependency::LinkedName(
            self.current_module.clone(),
            module_alias.to_owned(),
        )
    );

    let module = self
        .resolver
        .resolve_module_alias(&self.current_module, module_alias)?;

    self.record_semantic_dependency(
        SemanticDependency::ModuleBehaviorRoute(
            module.clone(),
            selector.clone(),
        )
    );

    let route = self
        .resolver
        .resolve_module_route(&module, selector)?;

    match &route.target {
        LinkedModuleRouteTarget::Function {
            module: owner,
            selector: target_selector,
        } => {
            let callable = CallableId::new(
                module_behavior_declaration(owner.clone()),
                target_selector.clone(),
                DispatchSide::Instance,
            );
            Some(ResolvedModuleRouteFact {
                module,
                route,
                value: None,
                callable: Some(callable),
            })
        }

        LinkedModuleRouteTarget::Binding {
            symbol,
            semantics,
            access: ModuleBindingAccess::Get,
        } => {
            let value = self.module_value_fact_for_symbol(symbol, *semantics)?;
            Some(... value: Some(value), callable: None)
        }

        LinkedModuleRouteTarget::Binding {
            access: ModuleBindingAccess::Set,
            ..
        } => Some(... value: None, callable: None),

        LinkedModuleRouteTarget::Module(target) => {
            Some(... exact ModuleDescriptor(target.clone()) ...)
        }
    }
}
```

The resolver trait will need a route lookup method backed by linked interfaces and external module authority.

#### P6.4 Dotted Getter

`Expr::GetProperty` where receiver denotation is exact `ModuleDescriptor(module)`:

1. build Getter selector;
2. lookup exact public route;
3. publish route fact;
4. for Declaration Getter retain `TypeForm`/declaration provenance where appropriate;
5. for Module Getter publish exact module denotation;
6. otherwise binding/constant value fact.

Do not fall through to arbitrary object member dispatch if exact module route is absent and the source is a statically known module alias unless normal `Module` inherited methods are explicitly intended. For inherited `Module` behavior, resolve against synthetic holder superclass after checking exact module route.

#### P6.5 Dotted Method

`math.sqrt(x)`:

- exact module denotation;
- exact Method selector from argument shape;
- public route lookup;
- if Function target, apply canonical callable signature;
- if missing, ordinary inherited Module holder behavior can be considered according to normal dispatch rules;
- do **not** load a Getter `sqrt` and call the returned value.

#### P6.6 Dotted Setter

Assignment parser/checker already distinguishes property setter. For:

```telos
math.precision = 32
```

build Setter `#precision=(_)` and require exact route. Read capability does not imply write capability.

#### P6.7 Broad Module values

For:

```telos
let m: Module = chooseModule()
m.sqrt(x)
```

only the shared `Module` class surface is statically available.

Do not inspect every possible runtime module behavior surface.

A dynamic reflection API can perform arbitrary selector sends separately.

#### P6 exit gate

- `math.FloatKernel`, `math.pi`, `math.sqrt(x)`, and `math.value = x` resolve by exact selector.
- Type-position `math.FloatKernel` resolves canonical declaration identity.
- Broad Module values do not gain module-specific members.
- Callable-valued binding forwarding is no longer part of semantic qualified lookup.

---

### P7 — Compiler

P7 removes the current compiler “unsupported” paths and introduces correct hidden receiver activation.

#### P7.1 Replace `is_method: bool` in `compile_block`

**File:** `telos-core/src/compiler/lib/mod.rs`  
**Anchor:** `Compiler::compile_block`.

Add:

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ActivationReceiverMode {
    /// Slot 0 is the ordinary method receiver and source `self` is available.
    MethodSelf,

    /// Slot 0 is an activation receiver but source `self` is unavailable.
    HiddenReceiver,

    /// Slot 0 is the closure/block object; `return` is non-local.
    Block,
}
```

Change signature:

```rust
pub(crate) fn compile_block(
    &mut self,
    statements: Vec<Statement>,
    name_sym: Symbol,
    params: ClosureParameters,
    receiver_mode: ActivationReceiverMode,
    is_constructor: bool,
    constructor_name: Option<String>,
) -> Result<ObjRef, CompilerError>
```

Replace current state setup:

```rust
let parent_has_self =
    self.functions.last().is_some_and(|function| function.has_self);

let is_block = matches!(
    receiver_mode,
    ActivationReceiverMode::Block
);

let has_self = match receiver_mode {
    ActivationReceiverMode::MethodSelf => true,
    ActivationReceiverMode::HiddenReceiver => false,
    ActivationReceiverMode::Block => parent_has_self,
};

let mut func_state = FunctionState::new(
    is_constructor,
    is_block,
    has_self,
    constructor_name,
);
```

Slot 0:

```rust
match receiver_mode {
    ActivationReceiverMode::MethodSelf => {
        self.add_local(self_sym, false)
            .expect("method receiver is slot 0");
    }

    ActivationReceiverMode::HiddenReceiver => {
        let module_receiver =
            self.vm.interner.intern("<module-receiver>");
        self.add_local(module_receiver, false)
            .expect("hidden receiver is slot 0");
    }

    ActivationReceiverMode::Block => {
        self.add_local(dummy_sym, false)
            .expect("block receiver is slot 0");
    }
}
```

Map all existing call sites:

```text
ordinary method/constructor body      MethodSelf
ordinary block/closure                Block
module function                       HiddenReceiver
```

Do not infer mode from `is_constructor`.

#### P7.2 Compile `module` expression

The current compiler has `CompilerError::CurrentModuleUnsupported`.

When compiling inside a module function's `HiddenReceiver` activation, emit:

```rust
Bytecode::GetLocal(0)
```

for `module`.

At top-level/module lexical code where `module` already has `__module__` semantics, use the existing linked/global intrinsic path.

Track activation kind in `FunctionState`, e.g.:

```rust
pub(crate) enum FunctionActivationKind {
    Method,
    ModuleFunction,
    Block,
}
```

or retain `receiver_mode` directly.

Then:

```rust
if current.receiver_mode == ActivationReceiverMode::HiddenReceiver {
    self.emit(Bytecode::GetLocal(0), range);
} else {
    // existing lexical module lowering
}
```

#### P7.3 Compile module function as detached MethodObject

Do **not** emit `Bytecode::Method` into a fake class body.

Extend the detached lowering path described in P4.

`Statement::Function` in the module top-level compiler should become a no-runtime-op after its MethodObject has been compiled through `compile_detached_methods`:

```rust
Statement::Function(_function) => {
    // Executable body is compiled through the detached-method pass and
    // installed on Module⟨m⟩ during module behavior materialization.
}
```

Remove `CompilerError::ModuleFunctionUnsupported` once the detached path is fully wired.

#### P7.4 Compile behavior member with hidden receiver

`compile_behavior_member` currently compiles ordinary Method/Getter/Setter/Index bodies as methods, which uses normal self-bearing mode internally.

Add a parameter rather than duplicating the function:

```rust
pub(crate) fn compile_behavior_member_with_receiver(
    &mut self,
    member: &BehaviorMember,
    expected_callable: &CallableId,
    receiver_mode: ActivationReceiverMode,
) -> Result<CompiledBehaviorMember, CompilerError>
```

Keep existing wrapper:

```rust
pub(crate) fn compile_behavior_member(
    &mut self,
    member: &BehaviorMember,
    expected_callable: &CallableId,
) -> Result<CompiledBehaviorMember, CompilerError> {
    self.compile_behavior_member_with_receiver(
        member,
        expected_callable,
        ActivationReceiverMode::MethodSelf,
    )
}
```

Module detached compilation calls:

```rust
self.compile_behavior_member_with_receiver(
    &function.behavior,
    &spec.callable,
    ActivationReceiverMode::HiddenReceiver,
)?
```

Inside each Method/Getter/Setter/Index branch, pass the receiver mode down to `compile_block`.

Class/impl behavior remains unchanged.

#### P7.5 Exact L0 module projections

Add compiler lowering metadata for resolved module routes rather than re-resolving names.

A compact lowering product:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ModuleRouteLoweringSpec {
    BindingGet {
        target: telos_modules::SymbolId,
    },
    BindingSet {
        target: telos_modules::SymbolId,
    },
    StaticConstantGet {
        target: telos_semantic::static_constant::StaticConstantId,
    },
    ModuleGet {
        target: ModuleId,
    },
    Callable {
        target: CallableId,
    },
}
```

Attach it to call/get/set expression sites or store it in the existing expression/call lowering tables.

Compiler behavior:

```text
BindingGet        -> GetLinked(Binding)
BindingSet        -> canonical linked binding write operation
StaticConstantGet -> static constant reference/load
ModuleGet         -> GetLinked(Module)
Callable          -> exact resolved activation or ordinary Invoke if necessary
```

Do not derive target by decoding source spelling.

#### P7.6 Binding Setter opcode/path

If no existing `SetLinked` opcode exists, add the smallest explicit operation:

```rust
Bytecode::SetLinked(u16)
```

or reuse an existing canonical external binding write path if present.

`SetLinked` must:

- index `RuntimeLinkedRead::Binding`;
- reject Module/StaticConstant targets as internal lowering errors;
- store the setter value;
- preserve assignment-expression result semantics according to existing Setter rules.

Do not route an L0 setter through a synthetic Method just because dynamic dispatch uses one.

#### P7.7 Exact authored call activation

Prefer reusing an existing exact Method activation path.

If compiler has the canonical `CallableId` and `VM::detached_method_objects` can map it to MethodObject during source compilation, emit a lowering that invokes exact method with the module receiver.

Do not add a new opcode solely for aesthetics. If ordinary `Invoke` with a constant module receiver and inline cache is the only practical first implementation, accept it temporarily, but preserve exact target metadata so a later direct activation requires no semantic redesign.

#### P7 exit gate

- `ModuleFunctionUnsupported` removed.
- `CurrentModuleUnsupported` removed for module-function activation.
- Module functions compile as detached MethodObjects with HiddenReceiver.
- Projection L0 reads/writes do not use method dispatch.
- Existing methods/blocks retain return and self semantics.

---

### P8 — Runtime: holder class, installation, authority

#### P8.1 Add holder to `ModuleObject`

**File:** `telos-core/src/heap/module.rs`

Import `ClassId` and add:

```rust
/// Synthetic behavior class unique to this canonical module.
///
/// `None` is allowed only during kernel/module topology staging. Ordinary
/// executable module initialization must not begin until this is `Some`.
pub holder: Option<ClassId>,
```

Initialize `None` in `ModuleObject::new`.

Add:

```rust
pub fn holder(&self) -> Option<ClassId> {
    self.holder
}

pub fn set_holder(&mut self, holder: ClassId) {
    debug_assert!(self.holder.is_none() || self.holder == Some(holder));
    self.holder = Some(holder);
}
```

#### P8.2 Refactor class-pair allocation

**File:** `telos-core/src/vm/api.rs`

Extract from `VM::create_class`:

```rust
fn create_class_pair(
    &mut self,
    name: &str,
    superclass: Option<ClassId>,
) -> (ClassId, ClassId) {
    let metaclass_class = self.universe.classes.metaclass_class;
    let metaclass_superclass = match superclass {
        Some(sc) => self.heap.class(sc).class,
        None => self.universe.classes.class_class,
    };

    let metaclass_name = format!("{name}.class");
    let metaclass =
        self.create_single_class(&metaclass_name, Some(metaclass_superclass));
    self.heap.class_mut(metaclass).set_class(metaclass_class);

    let class = self.create_single_class(name, superclass);
    self.heap.class_mut(class).set_class(metaclass);

    if let Some(sc) = superclass
        && self.heap.class(sc).stratum
            == crate::heap::InstanceStratum::Value
    {
        self.heap.class_mut(class).stratum =
            crate::heap::InstanceStratum::Value;
    }

    (class, metaclass)
}
```

Then `create_class` calls this and retains its existing:

- field layout;
- `ClassKey` insertion;
- metaclass key insertion;
- nominal typing registration.

Add:

```rust
pub(crate) fn create_module_behavior_class(
    &mut self,
    module: ObjRef,
) -> ClassId {
    let (module_id, kind, display) = {
        let object = self.heap.module(module);
        (
            object.id.clone(),
            object.kind,
            object.name.clone(),
        )
    };

    let superclass = match kind {
        telos_modules::ModuleKind::Module => {
            self.universe.classes.module_class
        }
        telos_modules::ModuleKind::Package => {
            self.universe.classes.package_class
        }
    };

    let name = format!("<module:{}>", module_id);
    let (holder, _metaclass) =
        self.create_class_pair(&name, Some(superclass));

    // Deliberately do NOT:
    // - insert ClassKey(module, name)
    // - bind a nominal DeclarationId
    // - apply source field layouts
    // - create a module global

    self.heap.module_mut(module).set_holder(holder);
    holder
}
```

The debug name format can be chosen differently; it must not be source identity.

#### P8.3 Materialize holders before initializers

**File:** `telos-core/src/modules/materialize.rs`  
**Anchor:** `VM::materialize_program`.

After Phase 2 ownership/context setup, add:

```rust
// Phase 3: Allocate one synthetic behavior holder for every module/package.
for id in program.modules.keys() {
    let object = self
        .module_registry
        .get(id)
        .expect("module allocated")
        .object;

    if self.heap.module(object).holder.is_none() {
        self.create_module_behavior_class(object);
    }
}
```

Renumber later comments.

Do the same in `materialize_universe_artifact_topology` after module objects/package ownership are established and before any executable module initializer can run.

#### P8.4 Value::class

**File:** `telos-core/src/value/mod.rs`

Replace:

```rust
Object::Module(module) => match module.kind {
    ModuleKind::Module => vm.universe.classes.module_class,
    ModuleKind::Package => vm.universe.classes.package_class,
},
```

with:

```rust
Object::Module(module) => module.holder.unwrap_or_else(|| {
    debug_assert!(
        module.builtin,
        "ordinary executable module reached Value::class before holder materialization"
    );
    match module.kind {
        crate::heap::ModuleKind::Module =>
            vm.universe.classes.module_class,
        crate::heap::ModuleKind::Package =>
            vm.universe.classes.package_class,
    }
}),
```

If kernel bootstrap can also materialize holders early enough, remove the fallback and make absence an invariant violation.

#### P8.5 Projection MethodKind

**File:** `telos-core/src/method/object.rs`

Add imports for `BindingRef`, `RuntimeStaticConstantRef`.

```rust
#[derive(Debug, Clone, Copy)]
pub enum ModuleProjection {
    BindingGet(BindingRef),
    BindingSet(BindingRef),
    StaticConstantGet(RuntimeStaticConstantRef),
    ModuleGet(ObjRef),
}

#[derive(Debug, Clone, Copy)]
pub enum MethodKind {
    Closure(ObjRef),
    Primitive(PrimitiveFn),
    ModuleProjection(ModuleProjection),
}
```

Class declaration Getter uses `BindingGet` because the canonical class object lives in its module binding slot. Declaration provenance remains semantic/link metadata.

#### P8.6 Projection Method construction

Add a helper:

```rust
impl VM {
    fn alloc_module_projection_method(
        &mut self,
        holder: ClassId,
        selector: &Selector,
        projection: ModuleProjection,
        visibility: MemberVisibility,
        origin: RuntimeAccessOrigin,
    ) -> PhResult<ObjRef> {
        let encoded = selector.encode();
        let selector_sym = self.interner.intern(&encoded);
        let signature =
            crate::method::signature_from_structural_selector(
                selector_sym,
                selector,
            )?;

        let mut method = MethodObject::new(
            signature,
            MethodKind::ModuleProjection(projection),
            Some(holder),
        );
        method.visibility = visibility;
        method.access_owner = Some(holder);
        method.origin = origin;

        Ok(self.heap.alloc(Object::Method(Box::new(method))))
    }
}
```

Use the real existing Signature conversion helper if one exists. Do not hand-roll label/rest encoding if the repository already centralizes it.

#### P8.7 Projection activation

Centralize it in VM send machinery:

```rust
fn activate_module_projection(
    &mut self,
    projection: ModuleProjection,
    receiver_idx: usize,
    view: ArgumentView,
) -> PhResult<CallOutcome> {
    match projection {
        ModuleProjection::BindingGet(binding) => {
            let value = self
                .heap
                .module(binding.module)
                .get_by_slot(binding.slot as usize)
                .map(|value| self.surface_absence(value))
                .ok_or_else(|| RuntimeError::Internal(
                    format!(
                        "module projection binding slot {} is out of range",
                        binding.slot
                    )
                ))?;
            Ok(CallOutcome::Returned(value))
        }

        ModuleProjection::BindingSet(binding) => {
            let value = view
                .setter_value(self)
                .ok_or_else(|| RuntimeError::Internal(
                    "module binding setter activation has no setter value".into()
                ))?;

            self.heap
                .module_mut(binding.module)
                .set_global(binding.slot as usize, value)?;

            Ok(CallOutcome::Returned(Value::unit()))
        }

        ModuleProjection::StaticConstantGet(reference) => {
            let value = self.resolve_static_constant(reference)?;
            Ok(CallOutcome::Returned(value))
        }

        ModuleProjection::ModuleGet(module) => {
            Ok(CallOutcome::Returned(Value::obj(module)))
        }
    }
}
```

Adapt `set_global` exact signature (`usize` versus symbol/slot) to live API.

Then add `MethodKind::ModuleProjection` to every Method activation dispatch:

- legacy activation;
- shape-aware captured activation;
- reflective `invokeOn`;
- any direct MethodObject call path.

The helper must use `ArgumentView` for setter value extraction rather than assuming stack position.

#### P8.8 Install routes on holder

During materialization, after linked public/internal route data and detached methods are available, install:

**Authored callable route**

```rust
let method = vm
    .detached_method_objects
    .get(&callable)
    .copied()
    .ok_or_else(...)?;

vm.heap.method_mut(method).set_holder(holder);
vm.heap.method_mut(method).origin =
    RuntimeAccessOrigin::for_module(...);

vm.heap.class_mut(holder).add_method(selector_sym, method);
```

If `MethodObject::set_holder` cannot safely rebind a detached method that is shared elsewhere, add a one-time `bind_holder` invariant and assert holder is `None`.

**Projection route**

Construct `ModuleProjection`, allocate one MethodObject, and insert into holder's Method dictionary.

Install **internal routes** with module visibility.

For public aliases whose public selector differs from internal selector, install a public route Method under the public selector:

- projection aliases can reuse the same underlying projection descriptor;
- callable aliases need an alias dispatch descriptor that targets the canonical MethodObject without creating a new canonical `CallableId`.

For callable aliases, add:

```rust
ModuleProjection::MethodAlias {
    method: ObjRef,
}
```

only if MethodKind needs a dispatch-level alias. Alternatively install the same MethodObject under multiple selector keys if `MethodObject.signature.selector` is not assumed to equal dictionary key. **Audit this invariant before choosing.** Current method code exposes `signature.selector`, and many paths assume dictionary key/selector agreement, so the safe design is a lightweight alias Method kind:

```rust
ModuleProjection::CallableAlias {
    target: ObjRef,
}
```

whose activation delegates to the exact target MethodObject after access validation.

Do not clone the Telos closure.

#### P8.9 Visibility

Internal function:

```text
MemberVisibility::Module
origin.module = defining module
```

Public exact local function may use Public on its canonical Method if it is exported under its own selector.

For alias/re-export wrappers, route Method visibility is Public while canonical target's own visibility may remain Module if the wrapper is the authorization boundary. Preserve caller authority correctly when delegating.

This decision must be implemented consistently with `authorize_method_access_as`.

#### P8.10 GC

**File:** `telos-core/src/heap/trace.rs`

Module branch:

```rust
if let Some(holder) = module.holder {
    push(holder);
}
```

Method branch:

```rust
match method.kind {
    MethodKind::Closure(closure) => push(closure),
    MethodKind::Primitive(_) => {}
    MethodKind::ModuleProjection(projection) => {
        match projection {
            ModuleProjection::BindingGet(binding)
            | ModuleProjection::BindingSet(binding) => {
                push(binding.module);
            }
            ModuleProjection::StaticConstantGet(reference) => {
                push(reference.module);
            }
            ModuleProjection::ModuleGet(module) => {
                push(module);
            }
            ModuleProjection::CallableAlias { target } => {
                push(target);
            }
        }
    }
}
```

#### P8 exit gate

- Every executable ModuleObject has a stable synthetic holder before initializer execution.
- `m.class` returns `Module⟨m⟩`.
- Projection getters/setters execute without Closure frames.
- Authored module functions are ordinary Methods of that holder.
- dynamic holder dispatch works through ordinary Method lookup.
- GC retains holder/projection graph.

---

### P9 — Reflection, introspection, materialization

#### P9.1 Delete special module export send gateway

After P8 parity:

**File:** `telos-core/src/vm/send.rs`

Delete:

```text
try_module_export_send_with_environment
try_module_export_send_dynamic
```

Remove call in:

```rust
VM::send_dynamic
```

**File:** `telos-core/src/vm/dispatch.rs`

Remove the pre-cache call to:

```rust
try_module_export_send_with_environment(...)
```

The dispatch sequence becomes:

```text
receiver.class(self) -> Module⟨m⟩
inline cache
method lookup
Method activation
dNU on genuine miss
```

This is a key completion criterion.

#### P9.2 Retire callable-valued binding forwarding test

Current `vm/send.rs` test:

```text
module_export_distinguishes_getter_from_zero_argument_method
```

asserts old forwarding semantics.

Replace with:

1. Getter `#service` returns the binding.
2. Method `#service()` is absent unless explicitly declared.
3. `(module.service)()` still invokes the value explicitly.
4. If a module function `fn service()` exists, `module.service()` invokes that Method and can coexist with Getter `#service`.

#### P9.3 Runtime export table migration

`ModuleObject.exports: HashMap<Symbol, RuntimeExportRef>` should stop being dispatch authority.

Migrate reflection APIs to selector routes/holder methods.

If `Export` reflection objects still need name-oriented exported entries, derive them from linked public routes:

- exact Getter route can present as value/declaration export;
- Method/Setter routes can present selector-aware export descriptors;
- aliases show public selector plus target provenance.

Then remove `ModuleObject.exports` when no production consumer needs it.

Do not maintain it “just in case”.

#### P9.4 Static constant lazy reference

Change export/route materialization so it does **not** call:

```rust
ensure_static_constant_materialized(&spec)
```

merely to create authority.

Construct:

```rust
RuntimeStaticConstantRef {
    module: owner_obj,
    name: self.interner.intern(spec.id.name()),
}
```

Add a helper in `static_constant.rs` if desired:

```rust
pub(crate) fn static_constant_reference(
    &mut self,
    module: ObjRef,
    name: &str,
) -> RuntimeStaticConstantRef {
    RuntimeStaticConstantRef {
        module,
        name: self.interner.intern(name),
    }
}
```

Then broaden `resolve_static_constant`:

```rust
if let Some(value) = existing {
    return Ok(value);
}

let module_id = ...;
let spec = self.static_constant_spec(&module_id, &name)
    .ok_or_else(...)?;

self.ensure_static_constant_materialized(&spec)?;

if let Some(value) = ... {
    return Ok(value);
}

Err(...)
```

Do not restrict lazy retry only to descriptors that name variants. The route is allowed to be lazy for every supported static constant.

#### P9.5 Reflection

`module.class.methods` should naturally list holder MethodObjects.

Projection Methods should expose:

- selector;
- holder;
- public/module visibility;
- implementation provenance `module projection`;
- underlying declaration/binding/module identity where reflection policy permits.

Do not expose `ModuleProjection` as a source syntax fiction. Reflection may categorize it as generated/accessor/projection.

#### P9.6 `respondsTo` / `methodFor`

They must use normal Method lookup on `Module⟨m⟩`.

No module-specific string table.

#### P9.7 Source-denied materialization

Executable artifact installation must:

1. allocate ModuleObject topology;
2. allocate holder class pair;
3. reconstruct detached authored module MethodObjects from artifact prototypes;
4. bind them to holder;
5. reconstruct projection MethodObjects from stable linked route descriptors;
6. only then execute eager module initializers.

No source is consulted.

#### P9 exit gate

- special module send gateway is gone;
- reflection agrees with holder Method dictionary;
- static constants are lazy by route;
- source-denied artifact builds same behavior surface;
- old `RuntimeExportRef` authority is removed or reduced to explicitly temporary compatibility presentation only.

---

### P10 — Universe migration and certification

#### P10.1 Remove fail-closed module function interface errors

Delete obsolete:

```text
InterfaceError::ModuleFunctionUnsupported
CompilerError::ModuleFunctionUnsupported
CompilerError::CurrentModuleUnsupported
```

and their diagnostic mappings once all lowering paths are live.

#### P10.2 Universe source migration

Migrate canonical Universe helpers that currently exist as class wrappers or awkward exported callable bindings where module functions are the intended abstraction.

Do not migrate merely for syntax. Prefer module functions when:

- operation is naturally module-owned;
- no instance/class receiver semantics are required;
- public selector capability is clear.

#### P10.3 Artifact projection

Remove the deliberate:

```rust
is_module_behavior_callable(...)
```

artifact exclusion after module callable signatures, static programs, and detached Method prototypes are fully serialized.

Ensure stable callable owner uses the synthetic module behavior declaration consistently.

#### P10.4 Exact route artifact parity

Certification fixture:

1. compile provider package with:
   - class Getter;
   - mutable binding Getter/Setter;
   - static constant;
   - module function Getter/Method/Setter;
   - aliases and re-exports;
   - `const fn`;
2. write artifact;
3. delete/deny provider source;
4. compile and run consumer;
5. compare:
   - types;
   - exact route selection;
   - static evaluation result;
   - runtime output;
   - reflection selectors;
   - access failures;
   - allocation/performance counters where deterministic.

#### P10.5 Cold/incremental parity

Required edit scenarios:

```text
body-only function edit
selector label edit
Getter -> Method shape edit
add same-base Setter beside class Getter
add previously absent route
remove exported Setter only
change export alias
change mutable binding to immutable
change immutable binding to mutable
```

Important capability rule:

- changing `let value` to `let mut value` creates an internal Setter route;
- it does **not** automatically expand a prior explicit `export value`;
- inline `export let mut value` does export both because the declaration's natural surface changed.

#### P10.6 Cleanup

Remove:

- `FunctionSelectorForm`;
- base-name module-function collision code;
- `function_exports` lane;
- name-only function export special cases;
- special module send gateway;
- eager projection getter closure code, if any transitional code landed;
- old callable-valued export forwarding;
- obsolete unsupported diagnostics;
- duplicate route fingerprints or resolver paths.

#### P10 exit gate

The feature is closed only when:

```text
semantic internal module surface
        ↓
linked public selector surface
        ↓
compiler exact lowering
        ↓
runtime Module⟨m⟩ holder
        ↓
reflection
```

all agree on selector identity and canonical target provenance.

---

## 6. Performance gates

Performance is a design constraint, not a follow-up optimization project.

### 6.1 Required operational tiers

| Tier | Condition | Required behavior |
|---|---|---|
| **L0** | exact ModuleId + exact route known statically | direct linked/resolved operation, no general Method lookup |
| **L1** | runtime module object has exact holder | ordinary inline-cached Method lookup |
| **L2** | broad `Module` value only | only common `Module` behavior statically available |

### 6.2 Allocation requirements

The following must allocate **zero objects per operation** after setup:

```text
math.FloatKernel
math.runtimeBinding
math.runtimeBinding = x
math.childModule
from math import sqrt(_); sqrt(x)   // import itself and ordinary call wrapper
warm dynamic projection Getter
```

Exceptions:

- first materialization of a heap-backed static constant;
- ordinary authored function call frame mechanics;
- explicit callable reification `&...`;
- behavior intentionally allocating inside user code.

### 6.3 Projection dispatch requirements

Warm dynamic Getter:

```text
IC guard
→ MethodObject
→ ModuleProjection
→ direct slot/ref read
```

Must not:

- allocate a Message;
- allocate a Closure;
- push a Telos function frame;
- decode selector into a base string and hash `ModuleObject.exports`.

### 6.4 Same-module direct calls

A same-module exact bare function call should not pay a second semantic or string lookup.

If initial codegen still emits ordinary `Invoke`, measure it separately and preserve exact target metadata for subsequent direct activation.

### 6.5 Static constant materialization

Assert:

```text
route construction             0 materializations
unused exported const          0 materializations
first actual read              <= 1 canonical materialization
subsequent reads               0 additional materializations
re-export aliases              same canonical owner cache
```

### 6.6 Benchmarks/counters

Add focused benchmarks or test-only counters for:

- heap allocations/op;
- call frames/op;
- module projection Method lookups/op;
- inline-cache hit/miss;
- static constant materialization count;
- linked read count;
- cold holder materialization cost per module;
- reflection-only reification cost.

### 6.7 Holder overhead

One class + one metaclass per materialized module is acceptable and semantically justified.

Do not attempt lazy holder allocation through `Value::class`; it would complicate immutable class identity and require mutation from class queries.

Optimize route implementation values, not holder identity.

---

## 7. Decisions and risks

### D1 — Semantic holder representation

**Decision:** keep the surface-only synthetic `DeclarationId`:

```text
<module-behavior>
```

Do not create a nominal source declaration.

**Risk:** code that assumes every declaration owner has a source class/type shell.

**Mitigation:** centralize `is_module_behavior` and audit every `declaration_owner()` use reached by module callables.

---

### D2 — Runtime holder lifecycle

**Decision:** allocate `Module⟨m⟩` during module/program materialization, before initializers.

Use refactored class-pair creation, not `Bytecode::Class`.

Authored functions are compiled through the existing detached-method lane and installed on the holder.

**Why:** avoids cyclic initialization hazards, source namespace pollution, fake nominal declarations, and duplicated artifact class machinery.

**Risk:** compiler/materializer ordering may not currently make detached MethodObjects available at the exact same moment holders are allocated.

**Mitigation:** split holder allocation from method installation:
1. allocate holders with module topology;
2. compile/load detached methods;
3. install routes before initializer execution.
Do not move holder creation back into source bytecode.

---

### D3 — Projection implementation

**Decision:** add compact `MethodKind::ModuleProjection`.

Do not ship one bytecode closure per binding/class/constant/module Getter as an interim architecture.

**Risk:** `MethodKind` is matched in VM, GC, reflection, and artifact capture.

**Mitigation:** enumerate all matches. Projection MethodObjects are VM-local reconstructions from stable linked route descriptors; do not require portable closure bodies.

---

### D4 — Initialization/cycles

**Decision:** module behavior identity exists independently of initializer execution.

A cycle may still affect runtime values that initializers compute, but it must not affect whether a function or declaration route exists.

**Risk:** a projection Getter reads an uninitialized binding during a cycle.

**Mitigation:** preserve existing uninitialized-binding runtime semantics. This is a storage lifecycle issue, not method availability.

---

### D5 — Collision model

**Decision:** exact `Selector` collision only.

Same-base disjoint selectors are legal.

**Risk:** old name-based interface/linker code assumes one export per base.

**Mitigation:** P5 selector-keyed route migration is mandatory before declaring the feature complete.

---

### D6 — Callable-valued export forwarding

**Decision:** remove implicit forwarding.

```telos
module.binding(args)
```

means module Method selector lookup.

Use:

```telos
(module.binding)(args)
```

to invoke a returned callable value.

**Risk:** compatibility break in existing source/tests.

**Mitigation:** census repository uses before cutover; migrate explicitly and add diagnostic/help where practical.

---

### D7 — Direct-call opcode

**Decision:** do not add a new opcode unless existing exact invocation machinery cannot express module calls efficiently.

The semantic product must carry exact `CallableId` regardless.

**Risk:** initial compiled exact calls may still use normal cached dispatch.

**Mitigation:** benchmark; optimize codegen later without redesigning semantics.

---

### D8 — Export alias identity

**Decision:** public selector and canonical target identity are separate.

Alias never invents a new canonical source `CallableId`.

**Risk:** runtime Method dictionary generally assumes Method signature selector matches lookup key.

**Mitigation:** use a lightweight alias projection/wrapper descriptor if the public selector differs. Do not clone closures or falsify target Method signature.

---

### D9 — Mutable binding export defaults

**Decision:**

```telos
let mut value = 42
export value
```

exports Getter only.

```telos
export let mut value = 42
```

exports Getter + Setter.

```telos
export value=
```

exports all existing accessor routes under `value`.

**Risk:** users may assume inline and separate export forms are identical.

**Mitigation:** document this as “explicit selector export” versus “export declaration natural surface”; test diagnostics/documentation.

---

### D10 — Broad Module typing

**Decision:** module-specific selectors require exact ModuleId denotation.

**Risk:** users assigning a module to a broad `Module` variable lose member precision.

**Mitigation:** expected and sound; exact immutable aliases retain denotation where possible. Future existential/module-interface types can address abstract module APIs explicitly.

---

### D11 — Artifact representation

**Decision:** serialize stable route descriptors and detached callable executable products; reconstruct holder/projection MethodObjects on install.

Do not serialize VM-local `ClassId`, `ObjRef`, or projection closures.

**Risk:** module-world artifact schema changes.

**Mitigation:** versioned migration; old name exports decode as exact Getter routes.

---

## 8. Suggested slicing

Keep patches small enough to review semantic authority boundaries independently.

### Slice A — syntax and identity

Files:

```text
telos-ast/src/ast.rs
telos-ast/src/parser.rs
telos-ast/src/structural_hash.rs
telos-ast/tests/module_functions.rs
telos-semantic/src/identity.rs
telos-semantic/src/checker/declaration_signature.rs
```

Land:

- `FunctionDef.behavior`;
- shared selector construction;
- setter/index/operator module `fn`;
- identity predicates;
- signature formation through `CallableSyntaxRef`.

Gate: parser + signature tests only.

---

### Slice B — unified internal module behavior surface

Files:

```text
telos-semantic/src/module_functions.rs   // rename later if desired
telos-semantic/src/checker/analysis.rs
telos-semantic/src/session.rs
telos-semantic/src/types/denotation.rs
```

Land:

- `ModuleBehaviorSurface`;
- natural declaration contributions;
- exact-selector collisions;
- module behavior dependencies;
- exact ModuleDescriptor denotation;
- source body lookup.

Gate: semantic collection/collision/incremental tests.

---

### Slice C — receiver context and body analysis

Files:

```text
telos-semantic/src/checker/body.rs
telos-semantic/src/checker/context.rs
telos-semantic/src/checker/expression.rs
telos-semantic/src/session.rs
```

Land:

- `ReceiverContext::Module`;
- `module` semantic receiver;
- reject `self`/`Self`/`super`;
- current-module exact call resolution.

Gate: semantic module-function body tests.

---

### Slice D — const/static/detached callable reuse

Files:

```text
telos-semantic/src/static_callable.rs
telos-semantic/src/checker/declaration.rs
telos-semantic/src/artifact/projection.rs
telos-core/src/modules/semantic_lowering.rs
telos-core/src/compiler/lib/impl_decl.rs
```

Land:

- index module function bodies;
- static module activation owner;
- `const native` validation;
- `DetachedMethodSource::ModuleFunction`;
- detached compile path.

Gate: static-callable and detached method unit tests.

---

### Slice E — selector-aware import/export AST and module interface

Files:

```text
telos-ast/src/ast.rs
telos-ast/src/parser.rs
telos-ast/src/structural_hash.rs
telos-modules/src/interface.rs
telos-modules/src/error.rs
telos-modules/src/fingerprint.rs
```

Land:

- selector-bearing `ImportItem`/`ExportItem`;
- shared selector spec parser;
- natural inline declaration export surface;
- remove independent `FunctionExportSurface`.

Gate: parser + interface tests.

---

### Slice F — linker and import capabilities

Files:

```text
telos-modules/src/linker.rs
telos-modules/src/lib.rs
telos-modules/src/query.rs
telos-modules/src/external_authority.rs
telos-modules/src/compiler_artifact.rs
```

Land:

- `LinkedModuleRoute`;
- selector-keyed interface;
- `resolve_route`;
- selector-aware symbolic imports;
- alias/re-export target preservation;
- `resolve_static_symbol` declaration Getter rule.

Gate: linker/package authority tests.

---

### Slice G — semantic qualified module routes

Files:

```text
telos-semantic/src/checker/context.rs
telos-semantic/src/checker/expression.rs
telos-semantic/src/resolver.rs
telos-semantic/src/db/query.rs
telos-semantic/src/db/fingerprint.rs
```

Land:

- `resolve_module_route`;
- dotted Getter/Method/Setter resolution;
- exact module denotation propagation;
- route dependencies.

Gate: semantic integration and incremental tests.

---

### Slice H — compiler hidden receiver

Files:

```text
telos-core/src/compiler/lib/mod.rs
telos-core/src/compiler/lib/impl_decl.rs
telos-core/src/compiler/lib/expr.rs
telos-core/src/compiler/lib/error.rs
telos-core/src/diagnostics/compiler.rs
```

Land:

- `ActivationReceiverMode`;
- hidden module receiver;
- compile detached module function Methods;
- direct route lowering;
- remove unsupported compiler errors when complete.

Gate: compiler unit tests and module function executable fixtures.

---

### Slice I — runtime holder + projection MethodKind

Files:

```text
telos-core/src/heap/module.rs
telos-core/src/method/object.rs
telos-core/src/vm/api.rs
telos-core/src/modules/materialize.rs
telos-core/src/value/mod.rs
telos-core/src/vm/send.rs
telos-core/src/heap/trace.rs
```

Land:

- `ModuleObject.holder`;
- synthetic class-pair helper;
- pre-init holder allocation;
- `MethodKind::ModuleProjection`;
- route installation;
- GC edges.

Gate: object-model invariants + dynamic module send tests.

---

### Slice J — dispatch cutover/reflection/lazy constants

Files:

```text
telos-core/src/vm/send.rs
telos-core/src/vm/dispatch.rs
telos-core/src/modules/static_constant.rs
telos-core/src/modules/reflection_cache.rs
telos-core/src/primitive/reflection.rs
```

Land:

- delete `try_module_export_send_*`;
- ordinary IC dispatch;
- retire callable-binding forwarding;
- route-based reflection;
- lazy exported static constants.

Gate: module parity/reflection/perf counters.

---

### Slice K — artifacts and source-denied parity

Files:

```text
telos-compiler-artifact/*
telos-modules/src/compiler_artifact.rs
telos-semantic/src/artifact/*
telos-core/src/artifact/*
telos-core/src/modules/materialize.rs
```

Land:

- stable selector route records;
- detached module function prototypes;
- source-denied holder reconstruction;
- schema migration.

Gate: artifact roundtrip + source-denied package integration.

---

### Slice L — Universe migration and cleanup

Land:

- Universe source migration;
- remove fail-closed module-function interface diagnostics;
- delete `FunctionSelectorForm`;
- delete `function_exports`;
- delete old runtime export dispatch authority;
- remove dead compatibility paths;
- final docs/spec updates.

Gate:

```text
workspace tests
Universe artifact regeneration
cold/incremental parity
source-denied artifact parity
performance gates
```

---

# Appendix A — exact live source anchors at audited revision

These are the principal audited symbols at `5e168e6ee9615ed0a79e3df2d29f4ce08f4a4c52`.

| File | Symbol / current fact |
|---|---|
| `telos-common/src/selector.rs` | `SelectorKind` already has Getter/Setter/Method/SubscriptGet/SubscriptSet |
| `telos-common/src/selector.rs` | `SelectorKindPattern::NamedAccessors` already encodes `name=` |
| `telos-ast/src/ast.rs` | `BehaviorMember::{Method, Getter, Setter, Index}` |
| `telos-ast/src/ast.rs` | `FunctionSelectorForm::{Getter, Method}` — retire |
| `telos-ast/src/ast.rs` | `FunctionDef { method, selector_form, fn_range, export_range }` — replace |
| `telos-ast/src/parser.rs` | `parse_module_function` — Getter/Method only |
| `telos-ast/src/parser.rs` | `parse_callable_reference_selector` — reusable exact/pattern suffix grammar |
| `telos-ast/src/parser.rs` | `parse_export_items` — currently identifier + alias only |
| `telos-semantic/src/module_functions.rs` | `ModuleFunctionTable` exact selector map + stale base collision |
| `telos-semantic/src/identity.rs` | `module_behavior_declaration` |
| `telos-semantic/src/checker/declaration_signature.rs` | `CallableSyntaxRef` already supports all behavior kinds |
| `telos-semantic/src/checker/declaration_signature.rs` | `callable_id_for_syntax` already builds exact selectors |
| `telos-semantic/src/checker/declaration_signature.rs` | `semantic_signature_for_module_function` currently passes Method syntax |
| `telos-semantic/src/static_callable.rs` | `index_callable_bodies` omits `Statement::Function` |
| `telos-semantic/src/types/denotation.rs` | no exact ModuleId denotation |
| `telos-semantic/src/checker/context.rs` | `resolve_module_export_value` is old value-only route |
| `telos-semantic/src/checker/analysis.rs` | name-oriented `PublicExport`, static binding dependencies |
| `telos-modules/src/interface.rs` | `function_exports` separate from `exports` |
| `telos-modules/src/interface.rs` | `LinkedModuleInterface.exports` name-keyed |
| `telos-modules/src/linker.rs` | `SymbolicImportTarget::{Module, Binding}` |
| `telos-modules/src/linker.rs` | `resolve_export(module, name, ...)` |
| `telos-modules/src/linker.rs` | `resolve_static_symbol` already handles dotted declaration paths |
| `telos-core/src/compiler/lib/mod.rs` | `compile_block(... is_method: bool ...)` |
| `telos-core/src/compiler/lib/mod.rs` | `Statement::Function` returns `ModuleFunctionUnsupported` |
| `telos-core/src/compiler/lib/impl_decl.rs` | `compile_detached_methods` already exists |
| `telos-core/src/compiler/lib/impl_decl.rs` | `compile_behavior_member` is reusable |
| `telos-core/src/heap/module.rs` | no holder field; base-name `exports: HashMap<Symbol, RuntimeExportRef>` |
| `telos-core/src/value/mod.rs` | Module class is shared primordial Module/Package |
| `telos-core/src/vm/api.rs` | `create_class` includes unwanted nominal/source registration side effects |
| `telos-core/src/method/object.rs` | `MethodKind::{Closure, Primitive}` only |
| `telos-core/src/modules/materialize.rs` | all module objects allocated before initializers — correct holder seam |
| `telos-core/src/modules/static_constant.rs` | `RuntimeStaticConstantRef` canonical identity exists |
| `telos-core/src/vm/send.rs` | `try_module_export_send_with_environment` forwards non-getters to target `call(...)` |
| `telos-core/src/vm/send.rs` | `send_dynamic` invokes module export gateway before ordinary dispatch |
| `telos-core/src/vm/dispatch.rs` | module export gateway runs before cached Method |
| `telos-core/src/heap/trace.rs` | Module tracer must add holder; Method tracer must add projection edges |
| `telos-core/src/artifact/capture.rs` | detached-method artifact lane already exists |

---

# Appendix B — required semantic examples

## B.1 Same-base coexistence

```telos
export class FloatKernel {}

export fn FloatKernel=(_ config: KernelConfig) -> Unit {
    ...
}
```

Valid:

```text
#FloatKernel
#FloatKernel=(_)
```

## B.2 Exact collision

```telos
export class FloatKernel {}

export fn FloatKernel -> Type = ...
```

Error:

```text
declaration.duplicate-selector: FloatKernel
```

## B.3 Mutable read-only export

```telos
let mut value = 42
export value
```

Public:

```text
#value
```

Private/internal only:

```text
#value=(_)
```

## B.4 Natural inline export

```telos
export let mut value = 42
```

Public:

```text
#value
#value=(_)
```

## B.5 Explicit accessor family

```telos
let mut value = 42
export value=
```

Public selectors are all existing named accessors under `value`.

## B.6 Write-only import

```telos
from settings import value=(_)

value = 64

// error: Getter #value is not imported
System.print(value)
```

## B.7 Class value and type identity

```telos
import math

let k: math.FloatKernel = math.FloatKernel()
```

Type occurrence:

```text
static module path
→ public declaration Getter route
→ canonical DeclarationId
```

Value occurrence:

```text
module Getter route
→ canonical Class object
```

## B.8 Broad Module loses exact behavior

```telos
let exact = math
exact.sqrt(4.0)     // exact ModuleDescriptor preserved: valid

let dynamic: Module = chooseModule()
dynamic.sqrt(4.0)   // invalid unless Module itself declares sqrt
```

---

# Appendix C — completion checklist

- [ ] `FunctionSelectorForm` removed.
- [ ] module `fn` setter/index/operator parsing works.
- [ ] exact-selector collision rule implemented.
- [ ] no same-base blanket collision.
- [ ] `ModuleBehaviorSurface` published.
- [ ] `ReceiverContext::Module` implemented.
- [ ] exact ModuleId denotation implemented and artifact-safe.
- [ ] module function bodies use ordinary callable checker.
- [ ] static callable body indexing includes `Statement::Function`.
- [ ] module functions compile through detached Method path.
- [ ] import/export AST uses canonical `SelectorSpecSyntax`.
- [ ] `value=` uses existing `NamedAccessors`.
- [ ] linked public module routes are selector-keyed.
- [ ] alias route keeps public selector separate from canonical target.
- [ ] `resolve_static_symbol` requires declaration-backed Getter.
- [ ] selective import can represent Getter/Setter/Method capabilities.
- [ ] no eager Family/BoundMethod import allocation.
- [ ] compiler has `HiddenReceiver` mode.
- [ ] `module` lowers to hidden receiver inside module function.
- [ ] per-module holder allocated before initializer.
- [ ] synthetic holder creation does not register nominal source class.
- [ ] `ModuleObject.holder` traced by GC.
- [ ] `Value::class` returns holder.
- [ ] projection routes use non-code Method implementation.
- [ ] static exact projections bypass Method dispatch.
- [ ] dynamic module sends use ordinary IC/Method dispatch.
- [ ] special `try_module_export_send_*` deleted.
- [ ] implicit callable-valued export forwarding deleted.
- [ ] exported static constants are reference-lazy.
- [ ] reflection consumes holder/route surface.
- [ ] source-denied artifact reconstructs holder/routes/functions.
- [ ] Universe uses same final architecture.
- [ ] cold/incremental parity passes.
- [ ] allocation/performance gates pass.

---

# Final implementation rule

The implementation should be rejected in review if it makes module functions work by adding another special runtime gateway.

The final architecture must satisfy this invariant:

> **A module is a canonical runtime object with one canonical synthetic behavior class. Module declarations contribute exact behavioral routes without losing declaration/storage identity; authored module functions are ordinary Methods of that holder; imports and exports traffic in selector capabilities; statically exact routes lower directly; dynamically selected behavior uses the existing Method lookup and inline-cache machinery.**
