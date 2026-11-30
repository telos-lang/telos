# P3 — Module Functions

- **Phase:** 2c — module functions and module behavior classes
- **Status:** Planned / implementation not started
- **Baseline audited:** `main` at `34271d9db016436b3c311e56dee6b4d0f2866292`
- **Primary normative owner:** `docs/spec/lang/callables/functions.md`
- **Accepted decisions:** TDR-0099, as amended by TDR-0102
- **Implementation draft:** `docs/implementation-spec/type-system-and-callables/module-functions.md`

---

# 1. Objective

Implement first-class source-level module functions:

```telos
fn clamp(_ value: Int, min: Int, max: Int) -> Int {
    ...
}

fn normalize(_ text: String) -> String {
    ...
}

// Internal helpers remain unexported unless an export selector includes them.

native fn platformName -> String
```

without introducing a separate holderless callable category.

A module function is semantically:

```text
a receiverless callable activation
whose canonical callable identity is
an instance Method of a compiler-generated per-module behavior class
```

The runtime module value is the sole instance receiving those Methods for dispatch purposes, but the function activation has no language-level `self` or `super`.

The architecture must provide all of the following simultaneously:

- exact-selector overload families;
- direct calls for statically resolved local/imported functions;
- ordinary method dispatch for qualified `module.function(...)`;
- callable references through existing `Family`;
- normal `Method` reflection;
- lexical module ownership and selector-aware external export authority;
- native/intrinsic implementation provenance;
- portable `.telosc` representation;
- REPL redefinition semantics;
- no runtime `Family` allocation for ordinary function calls or imports;
- no `doesNotUnderstand` hop for actual module functions.

---

# 2. Final semantic model

The implementation must converge on:

```text
Module source m
    │
    ├── runtime value ──────────────► module object m
    │                                  │
    │                                  └── class = ModuleBehavior(m)
    │
    └── semantic behavior holder ───► ModuleBehavior(m)
                                       │
                                       ├── clamp(_:min:max:)
                                       ├── clamp(_:)
                                       └── normalize(_:)
```

For an ordinary module:

```text
ModuleBehavior(m) is Module
```

For a package module:

```text
ModuleBehavior(m) is Package
```

because `Package is Module` already represents package objects and the current runtime distinguishes `ModuleKind::Module` from `ModuleKind::Package`.

The pretty presentation may render the holder as:

```text
Module⟨numerics.special⟩
```

or an equivalent package-oriented display form, but **presentation text is not semantic identity**.

---

# 3. Release-blocking invariants

P3 is not complete unless these hold.

## `P3-ID-ONE-CALLABLE`

For one module function there is exactly one canonical `CallableId`.

The identity remains:

```rust
CallableId {
    owner,
    selector,
    side,
}
```

Do **not** add:

```text
generic signature
parameter types
return type
export status
const
implementation kind
native provenance
source range
```

to callable identity.

---

## `P3-MODULE-HOLDER`

Every module has one stable compiler-generated behavior holder derived from canonical `ModuleId`.

Its identity must not be generated from a display string such as:

```text
"Module⟨foo.bar⟩"
```

Use one central identity constructor.

---

## `P3-NO-RECEIVER`

A module function has no language-level receiver:

```text
self       unavailable
super      unavailable
implicit receiver unavailable
```

The runtime may internally retain the module value as a hidden activation receiver to reuse the Method ABI. This is an implementation detail and must not leak into semantic behavior.

---

## `P3-DIRECT-CALL`

A statically resolved local or selectively imported function call performs no runtime selector lookup.

```telos
clamp(x, min: 0, max: 10)
```

must not require:

```text
Family creation
global callable load
module export lookup
doesNotUnderstand
method lookup
inline-cache probe
```

for a closed non-REPL module.

---

## `P3-QUALIFIED-SEND`

A qualified call:

```telos
math.clamp(x, min: 0, max: 10)
```

is an ordinary method send to the module object's actual behavior class.

It must use ordinary Method lookup and the linked export boundary. An external call is
authorized only for the exact exported selector; lexical calls from the defining module may
reach unexported functions. A failed export check is an access failure, not a miss and not a
reason to enter module value fallback.

---

## `P3-FAMILY-NOT-BINDING`

Function families are semantic/linker entities.

An import such as:

```telos
from .math import clamp
```

must not create a runtime global whose value is a `Family`.

A `Family` value is materialized only by an explicit callable-reference expression such as:

```telos
&clamp(_)
&clamp...
&math.clamp(_)
```

---

## `P3-NATIVE-PROVENANCE`

`native` means native implementation provenance.

This:

```telos
fn erf(_ x: Float) -> Float {
    SpecialKernel.erf(x)
}
```

remains a Telos function even if the compiler turns the body into a direct call, tail call, or inlines it completely.

It does not become `native`.

---

## `P3-PORTABLE-IDENTITY`

No `.telosc` P3 structure may serialize:

```text
ObjRef
ClassId
MethodIndex
ModuleSlot
Symbol
raw CallableId arena identity
other process-local handles
```

as durable semantic identity.

Portable function targets use stable module/callable references.

---

# 4. Current implementation baseline

The current repository already provides many of the pieces P3 should reuse.

| Layer | Existing state | Required P3 change |
|---|---|---|
| Lexer | `Token::Fn` exists | make it a live declaration keyword |
| AST | `Statement` has no function variant | add `Statement::Function` |
| Method AST | `MethodDef` already carries selector signature, generics, implementation kind, visibility, body | reuse callable syntax machinery without admitting visibility on module `fn` |
| Modifiers | `ParsedModifiers` carries visibility and `ImplementationKind` | reject visibility on functions; add/preserve `const` |
| Callable identity | `CallableId = owner + Selector + DispatchSide` | retain unchanged |
| Stable callable identity | `StableCallableRef` already exists | use for artifacts/direct targets |
| Interface layer | declarations/imports/exports are value/declaration/module oriented | add selector-aware exact callable export routes |
| Resolver | `synthesize_unqualified_call` checks locals then implicit receiver | insert exact module-function stage |
| Module object | no behavior-class field | add synthetic behavior class |
| `Value::class` | module/package values return global `Module`/`Package` class | return per-module behavior class |
| Module sends | export table is probed before method lookup | reverse ordering |
| Executable semantic pool | typed side tables already exist | add module-function target pool |
| Portable bytecode | last inspected opcode tag is 129, `TypeTestClasses` | allocate next free tag at landing |
| Numerics | function API simulated with bound Families | migrate selected aliases to `fn` |

---

# 5. Dependency boundaries

P3 may be developed independently of most P1/P2 implementation work, but three boundaries must be respected.

### P1

P3 must not reopen the classifier/kind architecture. Generic function signatures should use whatever canonical semantic signature/type infrastructure P1 exposes at merge time.

### P2

P3 parses, stores, serializes where necessary, and reflects:

```telos
const fn
const native fn
```

but P3 does **not** implement static execution of those functions.

P2 owns:

```text
static evaluator
const-call eligibility execution
const native static implementation registry
SE-CONST-AGREEMENT enforcement
```

P3 merely preserves the declaration contract so P2 has canonical callable identities to attach static behavior to.

### Normative callable contract

The permanent callable specification defines the implementation-kind, body-legality, identity, reflection, and native-provenance contract for module functions. P3 must implement that contract as written in [`functions.md`](../../../spec/lang/callables/functions.md) and preserve the declaration forms summarized below.

---

# 6. T1 — Contract and diagnostic closure

## Goal

Freeze the P3 language and implementation contract before introducing AST/runtime representations.

## Required work

Verify the permanent callable and declaration specifications cover these forms:

```text
Telos fn          -> body required
native fn         -> no body
intrinsic fn      -> no body
const fn          -> Telos body + static-call contract
const native fn   -> native runtime implementation + later static implementation
```

Module functions initially permit:

```text
Telos
Native
Intrinsic
```

and reject:

```text
Foreign
```

unless a later normative change explicitly defines `foreign fn`.

Do not infer legality from the existence of:

```rust
ImplementationKind::Foreign
```

in the shared enum.

Likewise, do not accidentally expose `primitive fn` merely because method parsing already understands primitive declarations.

## Diagnostics to canonicalize

Prefer existing codes where equivalent. Otherwise establish:

```text
declaration.fn-not-top-level
declaration.function-body-required
declaration.implementation-body-forbidden
declaration.function-implementation-not-supported
declaration.duplicate-selector
declaration.duplicate-name
call.no-implicit-receiver
call.ambiguous-implicit-receiver
```

The ambiguity diagnostic should offer both relevant fixes:

```telos
self.foo(...)
module.foo(...)
```

## Exit gate

No unresolved normative question may remain about:

```text
where fn is legal
body legality
supported implementation kinds
const/provenance orthogonality
selector identity
resolution order
reference construction
reflection
```

---

# 7. T2 — AST, parser, structural identity, and source indexing

## Goal

Represent module functions without creating a second callable-signature language inside the AST.

## 7.1 AST representation

Add:

```rust
Statement::Function(FunctionDef)
```

The lowest-risk representation is to reuse `MethodDef`'s mature signature/body structure while making function-specific state explicit:

```rust
pub struct FunctionDef {
    pub method: MethodDef,
    pub selector_form: FunctionSelectorForm,
    pub is_const: bool,
    pub const_range: Option<SourceRange>,
    pub fn_range: SourceRange,
}
```

`FunctionSelectorForm` distinguishes getter syntax (`fn pi`) from method syntax
(`fn pi()`). `MethodDef` alone cannot recover that distinction from an empty parameter
list. Parser construction, structural hashing, and later selector identity use this
explicit form; source ranges remain provenance. Add a test that distinguishes both forms.

with construction invariants:

```text
method.is_static      == false
method.is_constructor == false
method.is_primitive   == false
```

This avoids duplicating:

```text
selector parsing
generic parameters
ParameterDef
where clauses
return annotations
attributes
implementation kind
MemberBody
name/name_range
```

If implementation experience shows that embedding `MethodDef` causes pervasive semantic confusion, extract a common callable-declaration record and let `MethodDef`/`FunctionDef` wrap it. Do not copy all fields independently.

## 7.2 Modifiers

Extend `ParsedModifiers` with function-usable const information:

```rust
pub is_const: bool,
pub const_range: Option<SourceRange>,
```

Parse canonical function modifier order:

```text
[const] [native|intrinsic] fn
```

Reject unsupported combinations deterministically. Reject `private`, `protected`, `module`,
`package`, and `internal` before module `fn` with the canonical invalid-modifier
diagnostic. Do not silently normalize them into Method visibility.

Do not merge:

```text
const
implementation kind
```

into one bitfield or pseudo-kind; they are orthogonal declaration properties. Module
functions do not have a source visibility property.

## 7.3 Top-level parsing

At module statement level recognize:

```telos
fn f...
const fn f...
native fn f...
const native fn f...
intrinsic fn f...
```

Existing behavior-body rejection of `fn` should remain.

Add explicit nested-block rejection:

```text
declaration.fn-not-top-level
```

rather than falling through to a generic syntax failure where possible.

## 7.4 `module` expression

Implement the reserved expression:

```telos
module
```

as:

```rust
Expr::CurrentModule
```

or the equivalent canonical AST form.

It represents the current lexical module value.

The `module` expression is distinct from visibility modifiers used by other declaration categories.

## 7.5 Structural hashing

Update every exhaustive `Statement` and declaration structural-hash visitor in:

```text
telos-ast/src/structural_hash.rs
```

Function semantic structure must include:

```text
selector/signature
generic binders
where constraints
return annotation
implementation kind
const bit
body semantic structure
attributes where semantically relevant
```

and continue excluding source ranges/provenance from semantic hashes where existing hashing rules require that.

## 7.6 Source traversal

Audit every exhaustive AST traversal for:

```text
Statement::Class
Statement::Impl
Statement::Let
...
```

and add `Statement::Function` where function bodies matter.

High-risk consumers include:

```text
semantic source indexing
anonymous-product discovery
static/body scans
dependency scans
documentation extraction
formatting/debug printers
incremental fingerprints
```

## T2 tests

At minimum:

```text
parse_top_level_function
parse_generic_module_function
parse_getter_form_function
reject_private_module_function
reject_protected_module_function
reject_module_visibility_module_function
reject_package_visibility_module_function
reject_internal_module_function
parse_const_function
parse_native_function_without_body
parse_const_native_function
reject_nested_function
reject_function_in_class
reject_function_in_impl
reject_telos_function_without_body
reject_native_function_body
reject_intrinsic_function_body
reject_foreign_function
```

## Exit gate

AST/parser tests pass without semantic implementation.

No syntax path silently converts `fn` into:

```text
let closure
class method
implicit Family
```

---

# 8. T3 — Canonical module behavior identity and semantic function model

## Goal

Give every function its final canonical callable identity before resolving any calls.

---

## 8.1 Synthetic holder identity

Do not use the pretty holder name as identity.

Introduce one central constructor in semantic identity code, conceptually:

```rust
impl DeclarationId {
    pub fn module_behavior(module: ModuleId) -> Self { ... }
}
```

The existing identity representation can use a compiler-reserved, source-unspellable declaration component such as:

```text
<module-behavior>
```

internally, provided that:

1. construction occurs only through the canonical helper;
2. it cannot collide with a source declaration;
3. display formatting is separate;
4. stable-identity conversion preserves it exactly;
5. no code derives it from the module path's pretty spelling.

Avoid expanding `CallableOwnerId` or `StableCallableOwnerRef` with a new synthetic-owner variant unless a concrete limitation requires it. The existing declaration-owned callable model is sufficient and keeps artifact compatibility work smaller.

Thus:

```rust
let holder = DeclarationId::module_behavior(module_id);
let callable = CallableId::new(
    holder,
    selector,
    DispatchSide::Instance,
);
```

---

## 8.2 Function declaration record

Create a semantic module-function record along the lines of:

```rust
pub struct ModuleFunctionDecl {
    pub callable: CallableId,
    pub signature: CallableSignature,
    pub implementation: ImplementationKind,
    pub is_const: bool,
    pub source_range: SourceRange,
}
```

Use the canonical signature table rather than introducing an independent function-signature representation.

Implementation kind and `const` are metadata attached to the callable.

They do not alter `CallableId`.

---

## 8.3 Module function table

Publish a closed per-module semantic product:

```rust
pub struct ModuleFunctionTable {
    by_selector: BTreeMap<Selector, ModuleFunctionDecl>,
    by_base: BTreeMap<Box<str>, FunctionFamily>,
}
```

The exact internal containers may follow existing semantic database conventions.

Required properties:

```text
selector lookup       O(log n) or better during analysis
base-family lookup    deterministic
stable iteration      independent of HashMap seed
duplicates            diagnosed during collection
```

A family is a collection of callable identities, not a runtime `Family` object.

The semantic snapshot owns the module-keyed table. Its rows carry callable identity
and declaration metadata; the canonical signature table remains the signature authority.
Duplicate selectors and conflicting base names emit diagnostics without selecting a
candidate. Unrelated valid families remain available, and incremental invalidation
tracks the module product.

---

## 8.4 Name collisions

Multiple functions with one base are valid when selectors differ:

```telos
fn parse(_ text: String) -> Value
fn parse(_ text: String, mode: Mode) -> Value
```

One exact selector may occur only once.

A function family and another module binding with the same base conflict:

```telos
fn parse(_ text: String) -> Value
let parse = ...
```

Likewise with:

```text
class
data
trait
type declaration
const
imported value name
other binding namespace members
```

according to the normative namespace rules.

Do not register each overloaded function as an independent ordinary namespace binding. Register one family at the base-name namespace level and exact selectors underneath it.

---

## 8.5 Function body checking

Check a Telos-bodied function through the existing callable-body machinery, but establish a function activation context:

```text
current callable        = callable
lexical module          = defining module
dynamic self            = none
lexical super           = none
module authority        = defining module
package/project auth    = ordinary lexical authority
return target           = current function
```

An internal runtime module receiver must not make semantic `self` available.

Reject:

```telos
fn f() {
    self.x
}
```

and:

```telos
fn f() {
    super.x()
}
```

before lowering.

Closures nested inside a function inherit the lexical module/access environment normally.

---

## 8.6 Unqualified call resolution

Modify:

```text
telos-semantic/src/checker/expression.rs
synthesize_unqualified_call
```

to implement the normative sequence exactly:

```text
1. lexical local value binding by name
2. exact-selector function in lexical module/imported function family
3. module let/const value binding by name
4. implicit receiver send
5. failure
```

The lookup at stage 2 is by exact structural selector, not merely base name.

Given:

```telos
fn render(_ x: Text)
fn render(_ x: Text, styled: Bool)
```

the source call shape determines which selector is requested before type matching.

Do not use parameter types as an overload dimension.

---

## 8.7 Implicit receiver ambiguity

When stage 2 resolves a function and the current enclosing class statically has the same selector through declaration/inheritance:

```text
call.ambiguous-implicit-receiver
```

must be emitted.

Do not silently prefer either side.

Suggested fix-its remain:

```telos
self.name(...)
module.name(...)
```

The check is exact-selector based, not merely same base name.

---

## 8.8 Semantic lowering attachment

Publish the resolved direct-call fact into `ModuleLoweringSemantics`.

Conceptually:

```rust
pub module_function_calls:
    BTreeMap<LoweringSite, ModuleFunctionCallLoweringSpec>
```

where:

```rust
pub struct ModuleFunctionCallLoweringSpec {
    pub callable: CallableId,
    pub module: ModuleId,
    pub call_environment: Option<...>,
}
```

Do not make the compiler repeat name resolution.

Semantic checking chooses the callable; code generation consumes that choice.

## T3 tests

Cover:

```text
function_callable_identity
implementation_kind_not_identity
const_not_identity
generic_signature_not_identity
duplicate_exact_selector
overloaded_selectors_coexist
function_binding_base_collision
local_value_shadows_function
function_precedes_module_value_application_as_specified
function_precedes_implicit_receiver
implicit_receiver_ambiguity
impl_uses_lexical_module_functions
self_rejected_in_function
super_rejected_in_function
function_return_type_checked
generic_function_signature_checked
```

## Exit gate

Given any accepted function declaration, semantic analysis can identify one exact stable `CallableId`, and every direct call site carries that identity into lowering.

---

# 9. T4 — Module interfaces, linking, imports, exports, and callable routes

## Goal

Make selector-aware function exports first-class compile/link metadata without turning them
into ordinary runtime values. A base-name import may present the exported subset as a
compile-time family, but the interface authority is the resolved exact route set.

This is the most important correction to the original implementation draft.

---

## 9.1 Unlinked interface representation

Extend `telos-modules` interfaces with a selector-aware function export surface, conceptually:

```rust
pub struct FunctionExportSurface {
    pub authored_spec: SelectorSpec,
    pub routes: Box<[LinkedModuleFunctionRef]>,
}

pub struct LinkedModuleFunctionRef {
    pub module: ModuleId,
    pub callable: StableCallableRef,
    pub selector: Selector,
}
```

The unlinked interface retains the authored exact selector or selector pattern. The linker
resolves it against the provider's closed module behavior set. The linked interface retains
the deterministic exact routes, not only the base name or pattern text.

The namespace collision pass still knows a function family occupies its base name.

---

## 9.2 Linked identity

Export state is module-interface metadata, not a `CallableId` component. Existing alias
semantics apply if the module export grammar supports an alias for a selector
specification; this plan does not invent alias syntax.

---

## 9.3 Export target

Extend linked exports with a selector-aware function-route target or integrate those routes
into the canonical module export product:

```rust
LinkedExportTarget::FunctionRoutes(...)
```

Do not encode a function export only as:

```rust
LinkedExportTarget::Binding(SymbolId)
```

because there is no ordinary global value slot backing the callable route.

---

## 9.4 Selective imports

For:

```telos
from .math import clamp
```

record a semantic imported-family binding whose members are filtered to the exact routes
exported by `.math` under `clamp`. The provider's complete local function table is not an
import authority.

It must give the checker the exact selector set and callable identities.

At runtime the call only needs the owning module object and exact selected Method.

Do not allocate:

```text
global slot containing Family
```

for the import.

The linker may create/deduplicate a module-object linked read/runtime dependency on the defining module so direct call lowering can reach the target module value.

---

## 9.5 Re-exports

Re-export chains must preserve canonical defining identity.

Example:

```text
a defines f
b re-exports f
c imports f from b
```

The final callable must still be identified by:

```text
holder = ModuleBehavior(a)
selector = f(...)
```

not by synthetic forwarding identities in `b` or `c`.

No wrapper Method should be synthesized merely to implement re-export.

---

## 9.6 Runtime export reflection

The runtime export table may need to report selector-aware function routes for reflection.

If the existing reflection surface requires every linked export to have a `RuntimeExportRef`, add a metadata-only form such as:

```rust
RuntimeExportRef::FunctionRoutes(RuntimeFunctionRoutesRef)
```

but this variant must **not** cause:

```telos
module.f
```

to implicitly materialize a `Family`.

It exists for export/reflection metadata and does not itself grant invocation authority.

Callable-reference syntax remains the explicit operation that creates a `Family`.

---

## 9.7 Qualified typing

When the checker sees:

```telos
math.clamp(...)
```

and `math` is a statically known module, consult its linked function interface.

The result type must be the actual selected function signature.

It must no longer degrade to:

```text
Dynamic
```

merely because runtime module sends historically used the export table.

Runtime execution is still ordinary `Send`.

## T4 tests

Cover:

```text
selective_function_import
function_import_is_not_runtime_binding
function_import_exact_selector_selection
export_exact_selector_only
export_method_selector_pattern
export_whole_named_base_pattern
export_constrained_selector_pattern
export_missing_exact_selector_diagnostic
exported_route_set_round_trips_through_artifact
import_export_alias_preserves_callable_identity
function_reexport_preserves_defining_holder
qualified_function_call_static_type
import_cannot_reach_unexported_sibling_selector
external_qualified_send_cannot_reach_unexported_function
same_module_qualified_send_can_reach_internal_function
callable_reference_is_filtered_by_export_surface
reflection_does_not_bypass_module_export
reexport_preserves_exact_callable_identity
function_family_collision_with_value
explicit_function_reference_materializes_family
bare_function_import_does_not_materialize_family
```

## Exit gate

Imports/exports resolve function API entirely from interface/link metadata, and no normal function call requires a `Family` runtime value.

---

# 10. T5 — Runtime module behavior classes and qualified dispatch

## Goal

Make module functions actual runtime Methods of actual per-module classes.

---

## 10.1 Module object representation

Extend:

```text
telos-core/src/heap/module.rs
ModuleObject
```

with a behavior-class handle:

```rust
pub behavior_class: ClassId,
```

or the repository's canonical equivalent.

It must be initialized before the module becomes guest-visible.

Audit GC tracing if the chosen class handle requires tracing.

---

## 10.2 Preserve Module versus Package classification

The holder's direct superclass follows the canonical module kind:

```rust
ModuleKind::Module  -> Module class
ModuleKind::Package -> Package class
```

This applies to every `ModuleKind::Package` module, including nested package roots. It
does not depend on project-root status, filename, child modules, or `PackageInfo`. Since
`Package` is a subclass of `Module`, both kinds of module holder remain subclasses of
`Module`, and a package value remains a `Package`.

Use one canonical helper equivalent to:

```rust
fn module_behavior_superclass(vm: &VM, kind: ModuleKind) -> ClassId {
    match kind {
        ModuleKind::Module => vm.universe.classes.module_class,
        ModuleKind::Package => vm.universe.classes.package_class,
    }
}
```

All module creation/materialization paths use this helper. Do not duplicate kind
classification or infer the superclass from paths or source layout. The helper selects
only the superclass; each canonical `ModuleId` still owns one synthetic holder identity
under the module-behavior declaration role. Source kind is part of the compiled module
interface/materialization contract. A kind change invalidates and rebuilds the holder and
dependent caches; it is not a runtime superclass mutation.

The module kind participates in the compiled module interface, artifact validation, and
fingerprinting needed to rebuild the correct holder. The package holder inherits the
existing package methods through `Package`, including `package`, `parentPackage`,
`rootPackage`, `packageInfo`, `children`, and `isRoot`; module functions are declared
directly on the synthetic holder. Runtime package identity and topology continue to come
from trusted `ModuleObject` metadata, not calls to overridable selectors such as `package`
or `name`.

The ordinary metaclass rule is parallel to the instance-class rule:

```text
ModuleBehavior(ordinary).class inherits from Module.class
ModuleBehavior(package).class inherits from Package.class
Package.class inherits from Module.class
```

Superclass relationships are inheritance relationships; they do not make the synthetic
metaclass identical to a primordial metaclass.

---

## 10.3 `Value::class`

Change the `Object::Module` branch of:

```text
telos-core/src/value/mod.rs
Value::class
```

from global class selection based on `ModuleKind` to:

```text
module.behavior_class
```

The synthetic class's direct superclass is selected by `ModuleKind` as specified in
§10.2. Thus `m.class` is the synthetic holder for every module; `m is Module` is always
true; and `m is Package` is true exactly for package-kind modules. Neither synthetic
holder class is identical to the primordial `Module` or `Package` class.

At compile/materialization time, resolve the existing canonical `ModuleKind` once and
pass it through the superclass helper. Do not recalculate kind from filenames or package
topology at each allocation site.

This means:

```text
m.class === Module
```

is no longer generally true, as required by TDR-0099.

---

## 10.4 Materialization phases

Make module behavior materialization explicit and ordered.

Recommended order:

```text
Phase A
allocate/register module shell

Phase B
allocate ModuleBehavior(m) and its metaclass
select the direct superclass from ModuleKind through the canonical helper

Phase C
attach behavior_class to ModuleObject

Phase D
materialize/compile module functions

Phase E
install Methods on ModuleBehavior(m)

Phase F
seal ordinary module behavior class

Phase G
publish linked reads/exports and execute normal module initialization
```

This prevents guest code from observing a module before its behavior class exists.

Primordial `Module`, `Package`, and their metaclasses must exist before allocating
synthetic module holders. Route all module creation paths through the same helper,
including `create_module_with_id`, Universe module-context allocation, builtin module
materialization, and linked/compiled module materialization. Use staged allocation for
cycles if required, but do not expose a partially initialized module to guest code.

---

## 10.5 Closedness

For normal compiled modules:

```text
ModuleBehavior(m) = closed
```

after function installation.

Do not expose mutation APIs that allow ordinary code to add/replace functions later.

For REPL modules:

```text
ModuleBehavior(repl) = open
```

and function redefinition participates in the existing override/world epoch.

Earlier cells must observe a later redefinition through guarded sends rather than a permanently bound stale direct Method.

---

## 10.6 Function Method materialization

Telos-bodied functions should reuse ordinary Method/closure machinery.

The runtime Method must retain:

```text
holder = synthetic module behavior class
selector = exact function selector
lexical module owner
source provenance
implementation provenance
```

The function may internally use the module object as a hidden Method receiver, but its compiled body must not expose receiver operations.

---

## 10.7 Dispatch ordering correction

Today the ordinary send path invokes:

```text
try_module_export_send_with_environment(...)
```

before cached/class behavior lookup.

Reverse that architecture.

Target order:

```text
1. ordinary inline-cache / behavior lookup
2. if the selected Method is a module function, require lexical module authority
   or an exact exported route for an external caller
3. apply ordinary Method access authorization where the selected behavior has it
4. activate the selected Method if authorized
5. if behavior lookup genuinely misses and receiver is Module:
       try non-function module export fallback
6. ordinary doesNotUnderstand fallback
```

An unexported selected module function is an access error, not a miss. It must not continue
to module export fallback; preserve `DSP-ACCESS-NOT-MISS`.

This is essential.

A function send must not:

```text
decode selector string
derive base name
probe module.exports
load global binding
then discover behavior
```

before actual class dispatch.

---

## 10.8 Export fallback

Retain export fallback for module namespace values such as:

```text
module.SomeClass
module.someExportedValue
module.childModule
```

where the language defines those member-like accesses through module namespace exposure.

But a real module function is answered by behavior first.

If `RuntimeExportRef::FunctionRoutes` is added for reflection, the export-send fallback must not implicitly convert it into a getter value.

---

## T5 tests

Cover:

```text
module_value_has_synthetic_class
package_value_has_package_subclass_behavior_class
ordinary_module_holder_direct_superclass_is_module
root_package_holder_direct_superclass_is_package
nested_package_holder_direct_superclass_is_package
module_is_module
package_is_package_and_module
ordinary_module_is_not_package
module_function_installed_as_method
qualified_call_hits_method
qualified_call_checks_exact_export_route_before_external_activation
module_nonfunction_export_fallback_still_works
external_qualified_send_cannot_reach_unexported_function
same_module_qualified_send_can_reach_internal_function
package_inherited_getter_resolves
package_module_function_resolves
package_module_function_rejects_self_and_super
qualified_package_function_call_uses_method_send
closed_module_behavior_rejects_runtime_mutation
repl_function_redefinition_visible
repl_openness_independent_of_module_kind
reflection_sees_module_function_method
reflection_reports_canonical_synthetic_holder
external_method_reflection_respects_module_exports
source_free_artifact_preserves_module_holder_ancestry
module_kind_change_invalidates_holder_and_dependent_caches
```

Add a targeted instrumentation test if practical proving qualified function sends do not execute the export-table path.

Direct-superclass tests must inspect the optional superclass result and compare it with
`Some(Module)` or `Some(Package)` for the corresponding primordial class. Do not compare
an optional superclass result directly with a class object.

## Exit gate

Qualified function calls use the same normal Method dispatch machinery as other objects and retain static result typing from T4.

---

# 11. T6 — Direct `CallFunction`, executable target pool, and portable artifacts

## Goal

Make statically resolved calls cheaper than qualified sends without embedding unstable runtime handles in bytecode.

---

## 11.1 Do not encode raw method indices

Reject the naïve durable design:

```rust
CallFunction {
    module: ModuleSlot,
    method: MethodIndex,
    argc,
}
```

as the semantic/artifact identity.

Those are runtime/materialization details.

The portable authority is:

```text
StableModuleRef
StableCallableRef
```

---

## 11.2 Executable semantic target

Add a runtime/executable target pool entry, conceptually:

```rust
pub struct ExecutableModuleFunctionTarget {
    pub module: ModuleId,
    pub callable: CallableId,

    // after materialization / cache:
    pub module_object: ...,
    pub method: ...,
}
```

Follow existing `ExecutableSemanticPool` side-table patterns.

Deduplicate by canonical function identity.

A direct call site carries only a compact pool index.

---

## 11.3 Portable target

Add an artifact representation conceptually equivalent to:

```rust
pub struct PortableModuleFunctionTargetV1 {
    pub module: StableModuleRef,
    pub callable: StableCallableRef,
}
```

The explicit module field may be retained even if derivable from the callable because it makes receiver resolution and validation straightforward.

On load:

```text
stable module ref
    -> loaded module object

stable callable ref
    -> exact installed Method

validated pair
    -> executable module-function target
```

No source text is needed.

---

## 11.4 Bytecode

Introduce:

```text
CallFunction
```

with the smallest operand shape compatible with the existing 8-byte `Bytecode` layout.

Conceptually:

```rust
CallFunction {
    target: u16,
    arity: u16,
}
```

The exact representation should follow the repository's current instruction conventions.

At the inspected baseline, portable opcode 129 is already `TypeTestClasses`.

Therefore use:

```text
next free opcode at landing time
```

which would currently be 130 if no intervening opcode lands.

Do not reserve 130 in prose as a permanent architectural fact.

---

## 11.5 Bytecode size invariant

P3 introduces the next opcode and should close the existing structural requirement with a compile-time assertion:

```rust
const _: () = {
    assert!(std::mem::size_of::<Bytecode>() == 8);
};
```

or the repository-equivalent compile-time guard.

Do not increase `Bytecode` size for P3.

---

## 11.6 Hidden receiver activation

The module object is an implementation-level receiver required to reuse the Method runtime ABI.

`CallFunction` consumes only the explicit arguments described by its bytecode stack
contract. Its validated target supplies the module value as the hidden Method receiver;
activation accepts that receiver out of band and constructs the frame without stack
insertion. The producer must not add a hidden receiver to the operand stack.

Required performance property:

```text
no per-call heap allocation
no selector lookup
no method-table lookup
no export lookup
no Family creation
no argument-vector copy solely to construct the activation frame
```

---

## 11.7 VM activation

`CallFunction` should reuse the exact selected Method activation seam underlying ordinary cache-hit calls.

It still must enforce:

```text
lexical/module-export authority
call-environment specialization
generic runtime environment where required
native activation policy
normal stack/frame invariants
source-range diagnostics
```

Direct binding does not bypass export authorization: local lexical calls may target internal
functions, while imported direct targets must already be certified as exported routes.

---

## 11.8 Function-body bytecode validation

Artifact validation should reject a prototype declared as a module-function implementation if it contains receiver-only operations such as:

```text
GetSelf
SuperSend
SuperSendPack
other explicit lexical-super instructions
```

where such instructions would contradict `FN-NO-RECEIVER`.

The semantic checker remains the primary defense; artifact validation establishes source-free safety.

---

## 11.9 Portable instruction integration

Update all relevant P3 artifact seams together:

```text
telos-compiler-artifact/src/executable/instruction.rs
telos-compiler-artifact/src/executable/semantic.rs
telos-core/src/artifact/instruction.rs
telos-core/src/artifact/validate.rs
telos-core/src/bytecode.rs
VM interpreter
disassembler/debug naming
bytecode specification
artifact fixtures
```

Add an `OperandDomain` for the module-function target if the portable instruction framework requires one.

---

## 11.10 Schema policy

Do not blindly copy an old proposed version number.

At landing time inspect the current:

```text
MODULE_WORLD schema
EXECUTABLE schema
portable bytecode ABI
```

and assign the next free versions required by the encoded shape changes.

Any schema/ABI change and committed Universe artifact regeneration must land atomically.

---

## T6 tests

Cover:

```text
local_function_emits_call_function
imported_function_emits_call_function
qualified_function_emits_send_not_call_function
repl_function_does_not_emit_closed_direct_call
call_function_round_trip
call_function_artifact_validation
call_function_rejects_bad_target_index
call_function_rejects_callable_module_mismatch
call_function_rejects_receiver_bytecode_in_function_prototype
call_function_loaded_artifact_executes_without_source
bytecode_size_remains_8
direct_function_call_no_family_allocation
direct_function_call_no_selector_lookup
```

## Exit gate

Source compilation and source-free artifact loading produce equivalent direct function execution.

---

# 12. T7 — Native/intrinsic association and reflection

## Goal

Make implementation provenance part of function metadata while preserving callable identity.

---

## 12.1 Native lookup

For:

```telos
native fn f(...)
```

associate the native implementation with the exact canonical callable identity:

```text
ModuleBehavior(m)
+
exact Selector
+
instance dispatch side
```

Conceptually:

```text
CallableId -> native implementation
```

not:

```text
"f" -> native implementation
```

and not merely:

```text
module path + base name
```

This ensures overload labels remain unambiguous.

---

## 12.2 Universe restriction

Reject `native fn` and `intrinsic fn` outside the canonical Universe project.

Do not broaden the native-extension ABI in P3.

Numerics is not an exception.

---

## 12.3 Intrinsic functions

Do not map:

```text
ImplementationKind::Intrinsic
```

onto the native registry.

If there is no current canonical executable intrinsic owning a module-level `intrinsic fn`, support the syntax/semantic provenance but reject executable declarations with:

```text
declaration.function-implementation-not-supported
```

until an owning intrinsic specification provides behavior.

This is preferable to implementing fake intrinsic semantics.

---

## 12.4 `const`

Record:

```text
is_const
```

in semantic/reflection metadata.

Do not implement the P2 static evaluator here.

For `const native fn`, P3 establishes the runtime native callable identity that P2 will later pair with a registered static implementation.

---

## 12.5 Reflection

A module function must reflect as an ordinary `Method`.

Required observations:

```text
holder              -> ModuleBehavior(m)
selector            -> exact Selector
generic signature   -> source generic signature
const               -> declaration const status
implementation      -> Telos / Native / Intrinsic
export reachability -> linked module-interface metadata, when an API exposes it
```

Reflection must not synthesize an ordinary Method visibility for module functions. External
reflection can expose only exported exact routes as invocable capabilities; trusted internal
reflection may inspect the complete behavior set.

`Method.bind(module)` must work without special module-function logic.

Implementation provenance is reflection metadata, not identity.

---

## 12.6 Optimization provenance

If this Telos function:

```telos
fn erf(_ x: Float) -> Float {
    SpecialKernel.erf(x)
}
```

is reduced by optimization to an exact direct activation or is fully inlined, its reflection/debug provenance remains:

```text
Telos
```

Do not derive implementation kind from final bytecode shape.

## T7 tests

Cover:

```text
native_module_function_exact_identity
native_overloads_resolve_by_selector
native_function_outside_universe_rejected
foreign_module_function_rejected
native_body_rejected
telos_body_required
implementation_kind_not_overload_dimension
reflection_reports_telos
reflection_reports_native
reflection_reports_const
forwarder_remains_telos_after_lowering
intrinsic_not_routed_through_native_registry
```

## Exit gate

Native/module function integration uses the same canonical callable identity from T3 and introduces no alternate name-keyed identity system.

---

# 13. T8 — Numerics migration, integration corpus, and performance closure

## Goal

Prove P3 on real package code and remove the primary workaround that motivated the feature.

---

## 13.1 `numerics.special`

Replace the function-like exported aliases in:

```text
packages/numerics/src/special/.telos
```

such as:

```telos
let erf = &SpecialKernel.erf(_)
let erfc = &SpecialKernel.erfc(_)
let logErfc = &SpecialKernel.logErfc(_)
let logFactorial = &SpecialKernel.logFactorial(_)
let logChoose = &SpecialKernel.logChoose(_, _)
```

with ordinary Telos functions:

```telos
fn erf(_ x: Float) -> Float {
    SpecialKernel.erf(x)
}

fn erfc(_ x: Float) -> Float {
    SpecialKernel.erfc(x)
}

fn logErfc(_ x: Float) -> Float {
    SpecialKernel.logErfc(x)
}

fn logFactorial(_ n: Int) -> Float {
    SpecialKernel.logFactorial(n)
}

fn logChoose(_ n: Int, _ k: Int) -> Float {
    SpecialKernel.logChoose(n, k)
}
```

Do not turn these into package-local `native fn`s.

Do not delete `SpecialKernel` as part of P3.

That is later source cleanup.

---

## 13.2 Broader alias audit

Search for:

```text
let name = &Receiver.method(...)
```

but migrate only cases whose intended public abstraction is a module function.

Keep ordinary callable values where they are genuinely:

```text
callbacks
stored strategies
dynamically chosen receivers
mutable/reassigned callable state
captured callable capabilities
```

No global mechanical rewrite.

---

## 13.3 Integration corpus

Construct a compact P3 corpus covering:

```telos
// same-module direct
fn addOne(_ n: Int) -> Int { n + 1 }
addOne(1)

// overload family
fn render(_ x: Text) -> Text { ... }
fn render(_ x: Text, styled: Bool) -> Text { ... }

// selective import
from .math import clamp
clamp(value, min: 0, max: 10)

// qualified send
math.clamp(value, min: 0, max: 10)

// explicit reference
let callback = &clamp(_, min: _, max: _)

// lexical ambiguity
fn size(_ x: Int) -> Int { ... }
class Box {
    size(_ x: Int) -> Int { ... }
    test() { size(1) } // diagnostic
}

// package behavior
module/package function on package root

// generic function
fn identity<T>(_ value: T) -> T { value }

// internal helper; remains private to the defining module unless explicitly exported
fn helper(...)

// native Universe function
native fn ...

// REPL replacement
fn f() -> Int { 1 }
// new cell
fn f() -> Int { 2 }
```

---

# 14. Performance requirements

P3 changes the dispatch hot path. Performance closure is mandatory.

## Direct function call

Closed local/imported function call target:

```text
O(1) target access
O(1) exact Method activation
0 selector lookup
0 inline-cache probe
0 export lookup
0 Family allocation
0 heap allocation attributable to function dispatch
```

Generic environment materialization is allowed only when required by the existing generic calling ABI.

---

## Qualified function call

A warm:

```telos
module.f(...)
```

should cost approximately an ordinary warm Method send.

It must not pay the old unconditional:

```text
module export probe
selector decode
base-name intern/lookup
```

before the behavior cache.

---

## Bytecode

Keep:

```rust
size_of::<Bytecode>() == 8
```

as a compile-time invariant.

Do not widen the enum for direct function target metadata.

---

## Regression gate

Run existing send/call microbenchmarks.

A reasonable release gate is:

```text
no statistically credible >2% regression
```

to ordinary hot method-send/bare-send benchmarks attributable to P3 dispatch restructuring.

Also compare:

```text
old bound-Family numerics alias call
vs
new module function call
```

The new direct path should materially reduce dispatch work.

---

# 15. Focused verification strategy

Avoid full long-running suites during each task.

Use narrow crate tests while developing.

Typical progression:

```bash
cargo test -p telos-ast module_function
cargo test -p telos-modules function
cargo test -p telos-semantic module_function
cargo test -p telos-core module_function
cargo test -p telos-compiler-artifact call_function
```

Then run the focused package/integration cases for:

```text
imports
module dispatch
artifact round trip
numerics.special
REPL
reflection
```

Only after T8 closure run the required broader regression suite once.

---

# 16. Recommended landing sequence

Do not implement P3 as one giant patch.

## P3.1 — AST/parser foundation

Land:

```text
Statement::Function
FunctionDef
function modifiers
module expression
structural hashing
parser diagnostics
```

No runtime semantics required yet.

**Gate:** parser/AST focused tests.

---

## P3.2 — Semantic declaration and resolution

Land:

```text
module behavior semantic identity
ModuleFunctionTable
canonical CallableId
function body checking
exact-selector resolution
ambiguity diagnostics
lowering attachments
```

**Gate:** semantic tests; no runtime dependence.

---

## P3.3 — Interface/linker function families

Land:

```text
function-family interface rows
exports
selective imports
re-exports
canonical family ownership
qualified static typing
```

No runtime `Family` globals.

**Gate:** linker + semantic import/export tests.

---

## P3.4 — Runtime module behavior classes

Land:

```text
ModuleObject.behavior_class
synthetic Module/Package subclass allocation
method installation
Value::class change
class sealing
dispatch ordering fix
REPL open behavior
```

**Gate:** qualified calls and existing module export behavior both pass.

This patch is particularly sensitive because it changes `Value::class` for every module object.

---

## P3.5 — Direct-call executable path

Land:

```text
ExecutableModuleFunctionTarget
CallFunction
compiler emission
VM exact activation
portable target
artifact codec
validator
next-free schema/opcode
Bytecode size assertion
```

**Gate:** source/artifact parity and no-allocation direct-call tests.

---

## P3.6 — Native/reflection completion

Land:

```text
canonical native association
implementation provenance
const metadata
reflection
Universe-only enforcement
intrinsic rejection/implementation policy
```

**Gate:** native/reflection focused tests.

---

## P3.7 — Migration and performance closure

Land:

```text
numerics.special migration
selected additional aliases
documentation examples
performance measurements
integration corpus
generated artifact regeneration if required
implementation-state update
```

**Gate:** all P3 release criteria.

---

# 17. Files expected to change

Exact locations may evolve, but P3 should expect changes in at least these areas.

### AST/parser

```text
telos-ast/src/ast.rs
telos-ast/src/parser.rs
telos-ast/src/structural_hash.rs
```

### Common declaration/modifier infrastructure

```text
telos-common/src/modifier.rs
```

only if const modifier representation belongs there.

### Modules/linker

```text
telos-modules/src/interface.rs
telos-modules/src/linker.rs
telos-modules/src/fingerprint.rs
telos-modules/src/...
```

### Semantic

```text
telos-semantic/src/identity.rs
telos-semantic/src/signature.rs
telos-semantic/src/checker/...
telos-semantic/src/checker/expression.rs
telos-semantic/src/source_index/...
telos-semantic/src/db/fingerprint.rs
telos-semantic/src/metadata/stable_identity.rs
```

Prefer a dedicated semantic module such as:

```text
telos-semantic/src/module_functions.rs
```

rather than spreading the family table across unrelated checker modules.

### Core lowering/runtime

```text
telos-core/src/modules/semantic_lowering.rs
telos-core/src/modules/materialize.rs
telos-core/src/heap/module.rs
telos-core/src/value/mod.rs
telos-core/src/vm/send.rs
telos-core/src/vm/dispatch.rs
telos-core/src/chunk.rs
telos-core/src/bytecode.rs
```

### Compiler artifact

```text
telos-compiler-artifact/src/executable/instruction.rs
telos-compiler-artifact/src/executable/semantic.rs
telos-core/src/artifact/instruction.rs
telos-core/src/artifact/validate.rs
```

### Universe/reflection/native registry

Relevant Method/reflection/native implementation registry sources as determined during T7.

### Migration

```text
packages/numerics/src/special/.telos
```

plus tests/examples genuinely exposing bound-Family aliases as pseudo-functions.

---

# 18. Explicit non-goals

P3 does **not**:

- introduce type-based function overloading;
- permit nested functions;
- introduce a holderless `FunctionDecl` runtime object;
- make bare function names implicitly produce callable references;
- make imports materialize runtime Families;
- define general callable aliases;
- introduce third-party native extension ABI;
- make package-local numerics functions `native`;
- implement P2 static evaluation;
- delete `SpecialKernel`;
- change the core `CallableId` dimensions;
- serialize runtime Method/Class handles;
- make every module namespace export a real Method;
- remove module export fallback for non-function values;
- introduce a new forwarding/alias implementation kind.

---

# 19. Completion matrix

| Capability | Required final state |
|---|---|
| `fn` syntax | implemented |
| top-level-only rule | enforced |
| overloads | exact selector only |
| function identity | canonical holder + selector + instance side |
| holder identity | stable ModuleId-derived synthetic declaration |
| normal module holder | subclass of `Module` |
| package holder | subclass of `Package` |
| `self` | unavailable |
| `super` | unavailable |
| module lexical environment | available |
| local function call | direct |
| imported function call | direct |
| qualified module call | ordinary send |
| REPL call | guarded dynamic send |
| function reference | explicit `Family` |
| imported family | semantic/link metadata, not runtime Family |
| function export | selector-aware linked exact routes |
| reflection | ordinary `Method` |
| native provenance | exact `CallableId` association |
| intrinsic provenance | separate from native |
| `const` status | preserved/reflected |
| static execution | deferred to P2 |
| portable artifact | stable callable/module refs |
| bytecode width | remains 8 bytes |
| numerics workaround | migrated to Telos `fn` |
| hot direct call allocation | zero |
| module namespace fallback on a function hit | zero |

---

# 20. Definition of done

P3 can be marked `VERIFIED` only when all of the following are demonstrated.

1. A source module can declare ordinary, generic, native, and syntactically const module functions; declaration visibility modifiers are rejected.
2. Exact selectors form overload families without type-based overload resolution.
3. Each function has one canonical `CallableId`.
4. Module function holders have stable semantic identities independent of display names.
5. Module and package runtime values use per-module behavior subclasses while preserving `Module`/`Package` ancestry.
6. Function bodies cannot access `self`, `super`, or implicit receiver behavior.
7. Same-module and selectively imported calls use the direct function-call path.
8. Qualified calls use ordinary Method dispatch.
9. External qualified function dispatch honors exact exported routes, and failed authorization cannot fall through to a miss or fallback path.
10. Imported/exported function families do not become implicit runtime `Family` values.
11. Explicit `&function(...)` still produces the normal first-class `Family`.
12. Re-exports preserve defining callable identity.
13. Native implementation lookup uses exact canonical callable identity.
14. Telos forwarding functions remain Telos provenance after optimization.
15. Reflection reports the synthetic holder and implementation/const metadata correctly.
16. `.telosc` contains only stable function identities and validates source-free.
17. `CallFunction` preserves the 8-byte `Bytecode` invariant and allocates nothing on the ordinary hot path.
18. REPL redefinition remains observable and does not incorrectly use permanently bound closed-module targets.
19. `numerics.special` exposes its intended free-function API through actual `fn` declarations.
20. Existing non-function module exports and package behavior continue to work.
21. Focused performance measurements show no material ordinary-dispatch regression.
22. `implementation-state.md` records P3 as verified only after the above evidence exists.

---

# 21. Critical implementation guidance

The implementation should resist three tempting shortcuts.

### Do not implement functions as closure globals

That loses exact selector families, Method reflection, lexical module ownership, qualified ordinary dispatch, and canonical callable identity.

### Do not implement imports as Family globals

That recreates the performance and semantic workaround P3 exists to eliminate.

The family is compile/link metadata until the developer explicitly writes `&`.

### Do not make `CallFunction` the semantic identity

`CallFunction` is merely an optimized executable edge to a canonical Method.

The authoritative model remains:

```text
module function
    -> canonical Method identity
    -> installed on ModuleBehavior(m)

local/imported call
    -> statically proven direct edge to that Method

qualified call
    -> ordinary send that reaches that same Method

reflection
    -> observes that same Method
```

That convergence is the architectural success criterion for P3.
