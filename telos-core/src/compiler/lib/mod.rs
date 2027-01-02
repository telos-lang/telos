//! The AST-to-bytecode compiler.
//!
//! Lowers a parsed [`Program`] into a [`ClosureObject`] whose [`Chunk`](crate::chunk::Chunk) the VM
//! executes. String, method and superclass constants are materialized onto the
//! [`Heap`](crate::heap::Heap) as the compiler emits them — the compiler already
//! holds `&mut VM` and therefore the heap — and are referenced from the constant
//! pool by `Copy` [`Value::obj`](crate::value::Value::obj) handles
//! ([ADR-0009](../../../docs/adr/accepted/0009-handle-arena-heap.md),
//! [ADR-0010](../../../docs/adr/accepted/0010-tagged-value-enum.md)).

mod associated;
mod attribute_value;
mod class_decl;
pub(crate) use class_decl::runtime_callable_selector;
mod data_decl;
mod enum_decl;
mod error;
mod expr;
mod impl_decl;
mod jumps;
mod loops;
mod match_expr;
mod patterns;
pub mod product_opt;
pub use product_opt::ProductOptimizationMode;
mod scope;
mod state;

pub use error::CompilerError;
pub(crate) use error::{checked_product_count, checked_send_arity};

/// Whether a compilation unit is a whole file or a single REPL cell.
///
/// Orthogonal to [`CompileMode`](crate::compiler::attributes::CompileMode), which
/// governs contract weaving and is global; this is per-unit. A `Repl` unit keeps
/// its final expression's value instead of popping it (U-REPL §D3) and relaxes
/// prior-unit binding checks (§D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UnitKind {
    /// A whole source file. Every statement's value is discarded.
    #[default]
    File,
    /// One REPL cell.
    Repl,
}

use super::boundedness;
use crate::bytecode::Bytecode;
use crate::callable::Callable;
use crate::error::PhResult;
use crate::heap::ClosureObject;
use crate::heap::{ObjRef, Object};
use crate::interner::Symbol;
use crate::modules::{BindingRef, CompileBindings};
use crate::value::Value;
use crate::vm::{ClassKey, VM};
use state::FunctionState;
use state::LoopContext;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use telos_ast::ast::{BindingKind, ClosureParameters, Expr, MethodCallExpr, Pattern, Program, Statement};
use telos_common::range::{EmptySourceRange, SourceRange};
use telos_modules::DeclarationId;
use telos_semantic::identity::{CallableId, ImplId, ImplLocalId, VariantId};

// Unspellable lexical locals owned by one eager try send. The ordinary
// upvalue machinery keeps them live across suspension and garbage collection.
const TRY_RETURNED: &str = "<try-returned>";
const TRY_VALUE: &str = "<try-value>";

/// Projects an executable member body into the compiler's statement-based
/// closure input. Expression bodies remain explicit in the AST and become a
/// value-returning body only at this lowering boundary.
pub(super) fn member_body_statements(body: telos_ast::ast::MemberBody) -> Option<Vec<Statement>> {
    match body {
        telos_ast::ast::MemberBody::Declaration => None,
        telos_ast::ast::MemberBody::Block(statements) => Some(statements),
        telos_ast::ast::MemberBody::Expression(expr) => {
            let range = expr.range();
            Some(vec![Statement::Return(telos_ast::ast::ReturnStatement { value: Some(expr), range })])
        }
    }
}

/// Certified predicates of one typed route arm, emitted as `RouteArmSlot`
/// instructions once their classes exist at runtime.
#[derive(Clone, Debug)]
pub(crate) struct PendingRoutePredicates {
    /// Constant index (in the unit's top-level chunk) of the arm method.
    pub(crate) method_constant: u16,
    /// Discriminating slots with their admitted class declarations.
    pub(crate) slots: Box<[(u16, Box<[DeclarationId]>)]>,
    /// Declaration range used for emitted instructions.
    pub(crate) range: SourceRange,
}

/// Lowering plan for a primary-header `is Parent(...)` superclass delegation
/// targeting a parent with a unique primary constructor (`ConstructorOrigin::PrimaryHeader`).
#[derive(Clone, Debug)]
pub(crate) struct SuperDelegationPlan {
    pub(crate) parent_init_selector: String,
    /// Canonical parent parameter slots (`0..arity`), each holding either an
    /// expression to evaluate (`Some((source_order, expr))`) or `None` when
    /// omitted / `_`-selected (emits `Bytecode::Nil` so Parent evaluates its
    /// own default once under Parent authority).
    pub(crate) slots: Vec<Option<(usize, Expr)>>,
}

pub(crate) struct Compiler<'vm> {
    pub(crate) vm: &'vm mut VM,
    module: ObjRef,
    /// The stack of function-compilation states, innermost body last. A block
    /// literal pushes a new state, compiles into it, and pops it; upvalue
    /// resolution indexes into this stack rather than following raw pointers.
    pub(crate) functions: Vec<FunctionState>,
    /// Every module-level `let`/`const` binding declared so far, keyed by
    /// name, recording its mutability.
    ///
    /// Module-level bindings become globals rather than stack locals
    /// ([`Bytecode::DefineGlobal`]), so [`Self::functions`] never sees them and
    /// cannot record their mutability. This map lets the assignment path
    /// reject a store to a `const` global at compile time, and lets
    /// [`Self::declare_global`] reject a same-scope redeclaration of either
    /// kind (`binding.redeclared`) — a `const` may never be released by a
    /// later `let` of the same name
    /// ([ADR-0064](../../../docs/adr/accepted/0064-let-const-bindings-and-field-mutability.md),
    /// rulings L-3/L-5). There is deliberately no `remove`: a name, once
    /// declared, keeps its declared kind for the rest of compilation.
    ///
    /// **Class names register here too, as of U-CLASSCLOSE (PDR-0002
    /// ruling 8) — but only by insertion, never through [`Self::declare_global`]
    /// itself.** `Statement::Class` still emits its own `DefineGlobal`
    /// directly (`class_decl.rs`) and keeps its own diagnostic
    /// (`class.already_defined`, not `binding.redeclared` — a class can be
    /// neither assigned nor nested, so `BindingRedeclared`'s guidance would
    /// misinstruct twice). Routing a class through `declare_global` was
    /// previously unnecessary because reopening was legal and this map's
    /// only consumer was the redeclaration check; now that classes are
    /// closed (PDR-0001), an `import … as Name` and a `class Name` in
    /// the same unit must collide, so `class_decl.rs` inserts directly into
    /// this map once its own `class.already_defined` check has passed —
    /// which is also what lets `declare_global` (unmodified) catch the
    /// reverse ordering, `class Name` then `import … as Name`, as an
    /// ordinary `binding.redeclared`. U-BINDINGS §12C's stub-completion
    /// carve-out stands: a same-module class (re)declaration bypasses this
    /// map's *redeclaration check* entirely (`class_decl.rs` never calls
    /// `declare_global`), it only ever gains an entry.
    global_bindings: std::collections::HashMap<Symbol, bool>,
    /// All top-level names declared anywhere in this compilation unit.
    /// Pre-scanned so implicit-self fallback cannot steal a forward global
    /// reference; kept separate from `global_bindings` redeclaration state.
    known_globals: std::collections::HashSet<Symbol>,
    /// `import … as Name` bindings declared so far in this compilation
    /// unit, keyed by the bound name, carrying the `import` statement's own
    /// span (U-CLASSCLOSE §8). Consulted by `class_decl.rs`'s redefinition
    /// check so `import "m" as Point` then `class Point` reports
    /// `class.already_defined` — pointing at the import — rather than
    /// silently succeeding (the reverse ordering needs no such map: it is
    /// caught by [`Self::declare_global`] via `global_bindings` once the
    /// class has registered there).
    ///
    /// Scoped to this compilation unit only, like [`Self::global_bindings`]
    /// itself — an import from an *earlier* REPL cell colliding with a class
    /// in a later one is not checked here (U-CLASSCLOSE's own scope is one
    /// compile unit; cross-cell import/class collision is not one of its
    /// required fixtures).
    import_bindings: std::collections::HashMap<Symbol, SourceRange>,
    /// Optional closed-link namespace supplied by a program compiler.
    linked_bindings: Option<CompileBindings>,
    /// Immutable source facts by lexical scope. Kept separate from binding
    /// resolution: it can never change generated bytecode or runtime state.
    const_fact_scopes: Vec<HashMap<String, boundedness::SourceFacts>>,
    /// The class identity [`ClassKey`] currently being compiled, if any (ADR-0011, U-CLASSNS).
    current_class: Option<ClassKey>,
    /// Scoped static constants (T6 / P1-INV-05, P1-INV-28).
    pub(crate) static_const_scopes: Vec<std::collections::HashSet<Symbol>>,
    /// Global-level static constants.
    pub(crate) global_static_constants: std::collections::HashSet<Symbol>,
    /// Top-level `const` names of this unit, inventoried before member
    /// lowering so impl members compiled ahead of the declaring statement
    /// still read them as static constants.
    pub(crate) predeclared_static_constants: std::collections::HashSet<Symbol>,
    /// Whether the current method/scope context is static (metaclass-side) (ADR-0017).
    is_static_context: bool,
    /// The stack of enclosing `for`-loop contexts, innermost last (ADR-0035 §3,
    /// U-ITER specification §4). A `for` body pushes a [`LoopContext`] while it
    /// compiles; `break`/`continue` resolve to the top frame, and a
    /// `break`/`continue` with this stack empty is a compile error (C-ITER-7).
    loop_contexts: Vec<LoopContext>,
    /// Rest parameter names for the immediately following `compile_block*` call.
    pending_rest_param_names: Vec<String>,
    /// Non-zero while compiling a sacred call's **deopt-fallback** copy of its
    /// arms (`inliner.rs`), which suppresses inlining inside that copy.
    ///
    /// Every sacred call emits its arms twice: inlined for the `GuardBool` fast
    /// path, and again as block literals for the fallback that runs when the
    /// receiver is not a `Bool`. Without this flag the fallback copy inlines its
    /// own nested conditionals — each of which emits *its* arms twice — so code
    /// size doubles per nesting level: **2^depth from depth-linear source**. A
    /// 14-deep conditional (`String.codePointAt`) cost ~200 ms to compile alone
    /// and put a fixed 175 ms on every process start
    /// ([perf-log F13](../../../docs/forge/perf-log/findings.md)).
    ///
    /// Suppressing the inliner here is behavior-preserving: the fallback is the
    /// cold path, reached only via a full message send to a non-`Bool` receiver,
    /// and a non-inlined conditional is the same program — the inliner is a
    /// guarded optimization over the `bool_if_true`/`bool_and`/… primitives, not
    /// a semantic. It costs the deopt path its inner fast paths, which is a poor
    /// trade only if that path is hot; it is a message send into a user-defined
    /// `ifTrue`, so it is not.
    deopt_fallback_depth: usize,
    /// Whether the member currently being compiled is a constructor initializer.
    ///
    /// Gates `const`-field writes (ADR-0064 §3, L-3) — a write to a `const`
    /// field is legal only while this is `true`. Set/cleared around all
    /// initializer compilation in `class_decl.rs`; no
    /// flow analysis is performed, so a `const` field write anywhere else in
    /// a constructor's own nested blocks still counts (no attempt is made to
    /// track "inside a block passed to something else").
    in_constructor: bool,
    /// Monotonic counter minting unique names for compiler-synthesized
    /// destructuring scratch locals (`$destructure…`, ruling L-9).
    ///
    /// A nested pattern (`let ((a, b), c) = …`) claims more than one scratch
    /// local within the *same* lexical scope — the `Pattern::Tuple`/
    /// `Pattern::List` arm in `patterns.rs` re-enters itself while the outer
    /// scratch is still live — so a fixed name per statement would collide
    /// under [`Self::add_local`]'s same-scope redeclaration check. Each call
    /// to a scratch-naming helper draws the next value and never reuses one.
    scratch_counter: u32,
    /// Index into [`ModuleObject::sources`](crate::heap::ModuleObject) of the
    /// text being compiled, stamped into every [`Chunk`](crate::chunk::Chunk)
    /// this compiler finalizes so diagnostics resolve a span against the source
    /// it came from (U-REPL §D2).
    source_id: u32,
    /// Whether this compilation unit is a whole file or a single REPL cell.
    pub(crate) unit_kind: UnitKind,
    /// Opt-in expectation instrumentation flag (false in ordinary compilation).
    pub(crate) observe_expectations: bool,
    /// Active expression ranges mapped to dense runtime observation site IDs.
    pub(crate) observation_sites_by_range: BTreeMap<SourceRange, u32>,
    /// Optional semantic lowering projected from formal analysis.
    pub(crate) lowering: Option<std::sync::Arc<crate::modules::semantic_lowering::ModuleLoweringSemantics>>,
    /// Accepted inherent impl fragments indexed by their canonical target.
    /// This is compiler-transient staging data: semantic lowering remains the
    /// authorization source, while AST definitions provide the bodies to
    /// compile when the target behavior object is emitted.
    pub(crate) inherent_impl_specs: BTreeMap<DeclarationId, Vec<crate::modules::semantic_lowering::InherentImplLoweringSpec>>,
    pub(crate) inherent_impl_specs_by_variant: BTreeMap<VariantId, Vec<crate::modules::semantic_lowering::InherentImplLoweringSpec>>,
    pub(crate) inherent_impl_defs: BTreeMap<ImplId, telos_ast::ast::ImplDef>,
    pub(crate) conditional_method_objects: std::collections::HashMap<CallableId, ObjRef>,
    /// Typed route arm predicates awaiting emission until every same-unit
    /// class they name has been defined.
    pub(crate) pending_route_predicates: Vec<PendingRoutePredicates>,
    /// Same-unit runtime class declarations and whether each is defined yet.
    pub(crate) unit_route_classes: std::collections::HashMap<String, bool>,
    /// Optimization mode governing representation-aware product scalar replacement (PDR-0035 / LANG005.C1.P2).
    pub(crate) product_optimization_mode: product_opt::ProductOptimizationMode,
    /// Whether the expression currently being compiled is the receiver of a class-side invocation.
    pub(crate) is_class_side_receiver: bool,
    /// Rule B Phase 1 child header defaults keyed by synthesized primary-header
    /// initializer span, consumed when that initializer body compiles.
    pub(crate) pending_primary_header_defaults: HashMap<SourceRange, Vec<(String, Expr)>>,
    /// Active Rule B Phase 1 parameter defaults to emit at the top of the
    /// initializer currently being compiled.
    pub(crate) pending_initializer_defaults: Vec<(String, Expr)>,
    /// Canonical superclass delegation plans for primary-header subclasses,
    /// keyed by `del.range` of the synthesized `super."init call"(...)` call.
    pub(crate) pending_super_delegations: HashMap<SourceRange, SuperDelegationPlan>,
}

impl<'vm> Compiler<'vm> {
    /// Allocates an executable method owned by the source module currently
    /// being compiled. Runtime access authorization needs the declaration's
    /// exact module/package/project provenance; the VM derives that compact
    /// origin from the module object here rather than making each producer
    /// reconstruct it independently.
    pub(crate) fn alloc_source_method(&mut self, method: crate::method::MethodObject) -> ObjRef {
        let mut method = method;
        method.origin = self.vm.access_origin_for_module(self.module);
        self.vm.heap.alloc(Object::Method(Box::new(method)))
    }

    #[allow(dead_code)]
    /// Creates a compiler seeded from a linked module namespace with default product optimization mode (Enabled).
    pub(crate) fn new_with_bindings(vm: &'vm mut VM, module: ObjRef, source_id: u32, unit_kind: UnitKind, linked_bindings: Option<CompileBindings>) -> Self {
        Self::new_with_bindings_and_mode(vm, module, source_id, unit_kind, linked_bindings, product_opt::ProductOptimizationMode::Enabled)
    }

    /// Creates a compiler with an explicit product optimization mode (seam for differential verification).
    pub(crate) fn new_with_bindings_and_mode(
        vm: &'vm mut VM,
        module: ObjRef,
        source_id: u32,
        unit_kind: UnitKind,
        linked_bindings: Option<CompileBindings>,
        product_optimization_mode: product_opt::ProductOptimizationMode,
    ) -> Self {
        let lowering = vm.heap.module(module).lowering.clone();
        Compiler {
            vm,
            module,
            functions: vec![FunctionState::new(state::ActivationReceiverMode::ModuleInit, false, false, false, None)],
            global_bindings: std::collections::HashMap::new(),
            known_globals: std::collections::HashSet::new(),
            import_bindings: std::collections::HashMap::new(),
            linked_bindings,
            const_fact_scopes: vec![HashMap::new()],
            current_class: None,
            is_static_context: false,
            loop_contexts: Vec::new(),
            pending_rest_param_names: Vec::new(),
            deopt_fallback_depth: 0,
            in_constructor: false,
            scratch_counter: 0,
            source_id,
            unit_kind,
            lowering,
            inherent_impl_specs: BTreeMap::new(),
            inherent_impl_specs_by_variant: BTreeMap::new(),
            inherent_impl_defs: BTreeMap::new(),
            conditional_method_objects: std::collections::HashMap::new(),
            pending_route_predicates: Vec::new(),
            unit_route_classes: std::collections::HashMap::new(),
            product_optimization_mode,
            is_class_side_receiver: false,
            pending_primary_header_defaults: HashMap::new(),
            pending_initializer_defaults: Vec::new(),
            pending_super_delegations: HashMap::new(),
            static_const_scopes: vec![std::collections::HashSet::new()],
            global_static_constants: std::collections::HashSet::new(),
            predeclared_static_constants: std::collections::HashSet::new(),
            observe_expectations: false,
            observation_sites_by_range: BTreeMap::new(),
        }
    }

    /// Enables opt-in runtime expectation observation for the given expression ranges.
    pub(crate) fn enable_observation_sites(&mut self, sites: BTreeMap<SourceRange, u32>) {
        self.observe_expectations = true;
        self.observation_sites_by_range = sites;
    }

    /// Reports whether `name` was declared as a static compile-time constant
    /// (T6 / P1-INV-05, P1-INV-28).
    pub(crate) fn is_static_constant(&self, name: Symbol) -> bool {
        self.static_const_scopes.iter().any(|scope| scope.contains(&name))
            || self.is_module_static_constant(name)
            || self.linked_bindings.as_ref().is_some_and(|b| {
                let name_str = self.vm.resolve_symbol(name);
                b.entries
                    .get(name_str)
                    .is_some_and(|info| matches!(info.kind, crate::modules::linkage::TopLevelBindingKind::StaticConstant))
            })
    }

    /// Reports whether `name` is a top-level `const` of this unit, whether or
    /// not its declaring statement has been compiled yet.
    pub(crate) fn is_module_static_constant(&self, name: Symbol) -> bool {
        self.global_static_constants.contains(&name) || self.predeclared_static_constants.contains(&name)
    }

    /// Returns lowering semantics if attached.
    pub(crate) fn lowering(&self) -> Option<&crate::modules::semantic_lowering::ModuleLoweringSemantics> {
        self.lowering.as_deref()
    }

    /// Reports whether the invocation at the given range and interpolation site targets a class-side callable.
    pub(crate) fn is_class_side_invocation(&self, range: SourceRange, interpolation_site: Option<telos_ast::ast::InterpolationSiteId>) -> bool {
        let Some(lowering) = self.lowering() else {
            return false;
        };
        let site = interpolation_site.map_or_else(
            || crate::modules::semantic_lowering::CallEnvironmentSite::source_range(range),
            crate::modules::semantic_lowering::CallEnvironmentSite::interpolation,
        );
        lowering.class_side_type_form_calls.contains(&site)
            || lowering.trait_requirement_invocations.iter().any(|(site, spec)| {
                site.range == range
                    && (interpolation_site.is_none() || site.interpolation_site == interpolation_site)
                    && spec.requirement.side == telos_semantic::identity::DispatchSide::Class
            })
            || lowering.existential_requirement_invocations.iter().any(|(site, spec)| {
                site.range == range
                    && (interpolation_site.is_none() || site.interpolation_site == interpolation_site)
                    && spec.requirement.side == telos_semantic::identity::DispatchSide::Class
            })
            || lowering.trait_invocations.iter().any(|(site, spec)| {
                site.range == range
                    && (interpolation_site.is_none() || site.interpolation_site == interpolation_site)
                    && spec.selection.requirement.side == telos_semantic::identity::DispatchSide::Class
            })
            || lowering.conditional_invocations.iter().any(|(site, spec)| {
                site.range == range
                    && (interpolation_site.is_none() || site.interpolation_site == interpolation_site)
                    && spec.side == telos_semantic::identity::DispatchSide::Class
            })
            || lowering.associated.iter().any(|(site, spec)| {
                site.range == range
                    && (interpolation_site.is_none() || site.interpolation_site == interpolation_site)
                    && matches!(spec, crate::modules::semantic_lowering::AssociatedLoweringSpec::InvokeResolvedAssociated {
                    target: crate::modules::semantic_lowering::ExecutableInvocationTarget::Behavioral { callable, .. },
                    ..
                } if callable.side == telos_semantic::identity::DispatchSide::Class)
            })
    }

    /// Bootstrap-owned Universe modules may spell implementation
    /// selectors and native declarations. Compare handles so a user module
    /// named `core` cannot acquire this authority.
    /// Whether `name` in the module being compiled is a canonical typing builtin classifier.
    fn is_typing_builtin_facade(&self, name: &str) -> bool {
        let module = self.vm.heap.module(self.module).id.clone();
        let declaration = telos_modules::DeclarationId::new(module, name.into());
        telos_semantic::typing_builtins::TypingBuiltins::shared().is_some_and(|builtins| builtins.classify(&declaration).is_some())
    }

    pub(crate) fn compiling_privileged_universe(&self) -> bool {
        self.vm.is_privileged_universe_module(self.module)
    }

    /// Whether compilation is currently inside a sacred call's deopt-fallback
    /// copy, where the inliner is suppressed (see
    /// [`Self::deopt_fallback_depth`]).
    pub(crate) fn in_deopt_fallback(&self) -> bool {
        self.deopt_fallback_depth > 0
    }

    /// The [`ClassKey`] for `name` in the module currently being compiled.
    pub(crate) fn class_key(&self, name: Symbol) -> ClassKey {
        ClassKey { module: self.module, name }
    }

    /// Maps a VM-local binding to its canonical linker target.
    pub(crate) fn linked_read_target(&self, binding: BindingRef) -> Option<telos_modules::LinkedReadSpec> {
        let owner = self.vm.heap.module(binding.module);
        let name = owner
            .name_to_slot
            .iter()
            .find_map(|(name, slot)| (*slot == usize::from(binding.slot)).then_some(*name))?;
        Some(telos_modules::LinkedReadSpec::Binding(telos_modules::SymbolId {
            module: owner.id.clone(),
            name: self.vm.resolve_symbol(name).to_owned().into_boxed_str(),
        }))
    }

    /// Resolves a canonical runtime read through the immutable finalized
    /// namespace, if this compiler was seeded from an executable link.
    pub(crate) fn finalized_linked_read(&self, target: &telos_modules::LinkedReadSpec) -> Option<telos_modules::ImportBindingId> {
        self.linked_bindings
            .as_ref()
            .filter(|bindings| bindings.is_finalized())
            .and_then(|bindings| bindings.runtime_binding(target))
    }

    /// Emits a read for a bare class/global name using its canonical linked
    /// prelude slot when one was materialized for this compilation unit.
    pub(crate) fn emit_global_reference(&mut self, name: Symbol, range: SourceRange) -> Result<(), CompilerError> {
        if self.resolves_local_global(name) {
            let name_idx = self.add_constant(crate::value::Value::symbol(name), range)?;
            self.emit(Bytecode::GetGlobal(name_idx), range);
        } else if let Some(binding) = self.linked_binding(name) {
            self.emit(Bytecode::GetLinked(binding.0 as u16), range);
        } else if let Some(binding) = self.vm.canonical_universe_binding(name) {
            if self.linked_bindings.as_ref().is_some_and(CompileBindings::is_finalized) {
                let target = self
                    .linked_read_target(binding)
                    .ok_or_else(|| CompilerError::Message(format!("finalized runtime read target for `{}` is missing", self.vm.resolve_symbol(name))))?;
                let slot = self
                    .finalized_linked_read(&target)
                    .ok_or_else(|| CompilerError::Message(format!("finalized executable link has no runtime read for `{}`", self.vm.resolve_symbol(name))))?;
                self.emit(Bytecode::GetLinked(slot.0 as u16), range);
            } else {
                let index = self.vm.heap.module(self.module).linked_reads.len();
                self.vm
                    .heap
                    .module_mut(self.module)
                    .linked_reads
                    .push(crate::modules::RuntimeLinkedRead::Binding(binding));
                self.emit(Bytecode::GetLinked(u16::try_from(index).unwrap_or(u16::MAX)), range);
            }
        } else {
            let name_idx = self.add_constant(crate::value::Value::symbol(name), range)?;
            self.emit(Bytecode::GetGlobal(name_idx), range);
        }
        Ok(())
    }

    /// The source text of the unit currently being compiled.
    ///
    /// Resolved through [`ModuleObject::sources`](crate::heap::ModuleObject::sources)
    /// at [`Self::source_id`] — the same text [`compile_closure_as`](crate::VM::compile_closure_as)
    /// stamped there before constructing this compiler — so a diagnostic
    /// raised mid-compile can resolve a byte offset to a `line:col` pair
    /// (`diagnostics::line_col`, U-CLASSCLOSE §3 option A) without threading
    /// a second copy of the source string through every call site.
    pub(crate) fn source_text(&self) -> std::sync::Arc<String> {
        self.vm.heap.module(self.module).sources[self.source_id as usize].clone()
    }

    /// Resolve a superclass name to the [`ClassKey`] that actually owns it.
    ///
    /// Mirrors the runtime global-resolution order (`vm/dispatch.rs`,
    /// `Bytecode::GetGlobal`): the compiling module first, then the core
    /// module. Qualified references are resolved by the VM-free linker and
    /// must be materialized into a runtime class map before bytecode lowering.
    ///
    /// **Not** for the class being declared — see
    /// `docs/forge/units/U-CLASSNS/implementation-spec.md` §4.1.
    pub(crate) fn resolve_superclass_key(&self, name: Symbol) -> Option<ClassKey> {
        let own_key = self.class_key(name);
        if self.vm.field_layouts.contains_key(&own_key) || self.vm.classes.contains_key(&own_key) {
            return Some(own_key);
        }
        // Resolve selected imports by their finalized binding, including aliases.
        // A declaration in another module must never be looked up by leaf name.
        if let Some(index) = self.linked_binding(name) {
            if let Some(crate::modules::RuntimeLinkedRead::Binding(binding)) = self.vm.heap.module(self.module).linked_reads.get(index.0 as usize) {
                let owner = self.vm.heap.module(binding.module);
                let target_name = owner
                    .name_to_slot
                    .iter()
                    .find_map(|(symbol, slot)| (*slot == usize::from(binding.slot)).then_some(*symbol))?;
                let key = ClassKey {
                    module: binding.module,
                    name: target_name,
                };
                return (self.vm.field_layouts.contains_key(&key) || self.vm.classes.contains_key(&key)).then_some(key);
            }
        }
        if let Some(binding) = self
            .vm
            .canonical_universe_binding(name)
            .or_else(|| self.vm.prelude_bindings.get(&name).copied())
        {
            let prelude_key = ClassKey { module: binding.module, name };
            if self.vm.field_layouts.contains_key(&prelude_key) || self.vm.classes.contains_key(&prelude_key) {
                return Some(prelude_key);
            }
        }
        None
    }

    /// Resolves the runtime class key for a source superclass reference when
    /// it is local/bare. Qualified references remain linker identities until
    /// runtime declaration materialization; treating their leaf as local would
    /// silently bind the wrong class.
    pub(crate) fn resolve_superclass_ref(&self, reference: &telos_ast::ast::StaticSymbolRef) -> Option<ClassKey> {
        reference
            .is_bare()
            .then(|| self.vm.interner.find(&reference.root))
            .flatten()
            .and_then(|name| self.resolve_superclass_key(name))
    }

    /// Runs `f` with the inliner suppressed, for compiling a sacred call's
    /// deopt-fallback copy of its arms. Nests correctly: the counter is
    /// restored on the way out, so an outer fallback stays suppressed.
    pub(crate) fn with_deopt_fallback<T>(&mut self, f: impl FnOnce(&mut Self) -> Result<T, CompilerError>) -> Result<T, CompilerError> {
        self.deopt_fallback_depth += 1;
        let result = f(self);
        self.deopt_fallback_depth -= 1;
        result
    }

    /// Compiles a block or method body into a heap-allocated closure.
    ///
    /// Slot 0 holds the receiver (`self` for a method, the block object
    /// otherwise). A body whose last statement is an expression or explicit
    /// return returns its value. A tail [`Statement::Let`] binds its
    /// initializer, then returns `Unit`; the initializer is never the block's
    /// result. A **value-less** body — an empty body, or one ending in a
    /// [`Statement::Class`] or any other statement that leaves nothing
    /// behind — yields `None`: a [`Bytecode::Nil`] placeholder is pushed before
    /// the fallback [`Bytecode::Return`] so that falling off the end surfaces
    /// absence (U6-plan.md §4) rather than the receiver sitting in slot 0. This
    /// mirrors [`compile_inline_block_body`] so the inlined fast path and the
    /// non-inlined fallback agree.
    ///
    /// [`compile_inline_block_body`]: crate::compiler::inliner
    ///
    /// # Errors
    ///
    /// Propagates any error compiling the body's statements.
    pub(crate) fn compile_block(
        &mut self,
        statements: Vec<Statement>,
        name_sym: Symbol,
        params: ClosureParameters,
        is_method: bool,
        is_constructor: bool,
        constructor_name: Option<String>,
    ) -> Result<ObjRef, CompilerError> {
        let receiver_mode = if is_method {
            state::ActivationReceiverMode::MethodSelf
        } else {
            state::ActivationReceiverMode::Block
        };
        self.compile_block_with_receiver_mode(statements, name_sym, params, receiver_mode, is_constructor, constructor_name)
    }

    pub(crate) fn compile_block_with_receiver_mode(
        &mut self,
        statements: Vec<Statement>,
        name_sym: Symbol,
        params: ClosureParameters,
        receiver_mode: state::ActivationReceiverMode,
        is_constructor: bool,
        constructor_name: Option<String>,
    ) -> Result<ObjRef, CompilerError> {
        let needs_intrinsic_context = receiver_mode.is_block()
            && self.lowering().is_some_and(|lowering| {
                statements.iter().any(|statement| {
                    let outer = statement.range();
                    lowering
                        .bottom_intrinsics
                        .keys()
                        .any(|inner| outer.start <= inner.start && inner.end <= outer.end)
                })
            });
        // Intern parameter and receiver names before pushing the function state.
        let mut param_names = params.fixed.iter().map(|param| param.name.clone()).collect::<Vec<_>>();
        if let Some(rest) = &params.positional_rest {
            param_names.push(rest.name.clone());
        }
        let mut param_symbols = Vec::with_capacity(param_names.len());
        for param_name in &param_names {
            param_symbols.push(self.vm.interner.intern(param_name));
        }
        let self_sym = self.vm.interner.intern("self");
        let module_recv_sym = self.vm.interner.intern("<module-receiver>");
        let dummy_sym = self.vm.interner.intern("<block-receiver>");

        // Push a fresh function-compilation state for this body.
        let enclosing_has_source_self = self.functions.last().is_some_and(|function| function.has_source_self);
        let has_source_self = match receiver_mode {
            state::ActivationReceiverMode::MethodSelf => true,
            state::ActivationReceiverMode::HiddenModule | state::ActivationReceiverMode::ModuleInit => false,
            state::ActivationReceiverMode::Block | state::ActivationReceiverMode::TryClause => enclosing_has_source_self,
        };
        let captures_source_self = receiver_mode.is_block() && enclosing_has_source_self;
        let mut func_state = FunctionState::new(receiver_mode, is_constructor, has_source_self, captures_source_self, constructor_name);

        // Pre-compute product optimization plan for this body
        let planner = product_opt::ProductPlanner::new(self.lowering(), self.product_optimization_mode);
        func_state.product_plan = planner.plan_statements(&statements);

        let pending_rest = std::mem::take(&mut self.pending_rest_param_names);
        let elided_rest_names = if pending_rest.is_empty() {
            std::collections::HashSet::new()
        } else {
            product_opt::collect_elided_rest_params(&statements, &pending_rest)
        };

        self.functions.push(func_state);
        self.begin_scope();

        match receiver_mode {
            state::ActivationReceiverMode::MethodSelf => {
                // Slot 0 holds the receiver `self`. Never reachable through
                // `Expr::Var`/`Expr::Assignment` (`self` is `Expr::SelfVar`, a
                // distinct AST node — see `ast.rs`), so `is_mutable` is purely
                // documentary here; the constructor's own `SetLocal(0)` below
                // writes this slot directly, bypassing the immutability check
                // entirely (L-6).
                self.add_local(self_sym, false)
                    .expect("receiver slot is the first local in a fresh function state");
            }
            state::ActivationReceiverMode::HiddenModule => {
                // Slot 0 holds the canonical `ModuleObject` receiver (`module`),
                // not a source `self` binding (TDR-0107).
                self.add_local(module_recv_sym, false)
                    .expect("module-receiver slot is the first local in a fresh function state");
            }
            state::ActivationReceiverMode::Block | state::ActivationReceiverMode::TryClause | state::ActivationReceiverMode::ModuleInit => {
                // Slot 0 holds the block object itself (blocks reach `self` via an
                // upvalue, functions.md §2), so we reserve it with a dummy local.
                self.add_local(dummy_sym, false)
                    .expect("block-receiver slot is the first local in a fresh function state");
            }
        }

        for (param_name, param_sym) in param_names.iter().zip(param_symbols.iter().copied()) {
            // L-6: every implicit binding (parameters, block parameters) is
            // immutable. To vary a parameter, declare a local from it.
            self.add_local(param_sym, false)?;
            if elided_rest_names.contains(param_name) {
                let slot = (self.functions.last().expect("active function").locals.len() - 1) as u16;
                self.functions.last_mut().expect("active function").elided_rest_slots.insert(param_sym, slot);
            }
        }

        // Rule B Phase 1: evaluate omitted / `_`-selected child primary-header
        // parameter defaults in declaration order BEFORE Phase 2 (`super`),
        // storing each resolved default into its parameter local slot.
        let pending_defaults = std::mem::take(&mut self.pending_initializer_defaults);
        for (param_name, default_expr) in pending_defaults {
            let default_range = default_expr.range();
            let param_sym = self.vm.interner.intern(&param_name);
            if let Some(slot) = self.resolve_local(param_sym) {
                let slot = slot as u16;
                self.emit(Bytecode::GetLocal(slot), default_range);
                self.emit(Bytecode::Nil, default_range);
                self.emit(Bytecode::Same, default_range);
                let skip = self.emit_forward_jump(Bytecode::JumpIfFalse, default_range);
                self.compile_expr(default_expr)?;
                self.emit(Bytecode::SetLocal(slot), default_range);
                self.emit(Bytecode::Pop, default_range);
                self.patch_forward_jump(skip);
            }
        }

        let len = statements.len();
        let mut last_is_return = false;
        // Track whether the last statement leaves a value on the operand stack.
        // `Expr` and `Return` do. A tail `Let` gets an explicit Unit below;
        // its initializer must not become the block result. This mirrors
        // `compile_inline_block_body` so the fast (inlined) and fallback paths
        // agree on the fall-off-end result.
        let mut leaves_value = false;
        let mut tail_binding = false;
        for (i, statement) in statements.into_iter().enumerate() {
            let is_last = i == len - 1;
            let tail_let = is_last && matches!(&statement, Statement::Let(_));
            if is_last {
                if let Statement::Return(_) = statement {
                    last_is_return = true;
                }
                tail_binding = tail_let;
                leaves_value = matches!(&statement, Statement::Expr { .. } | Statement::Return(_));
            }
            self.compile_statement_with_pop_control(statement, !is_last)?;
            if tail_let && !is_constructor {
                let unit_idx = self.add_constant(Value::unit(), EmptySourceRange)?;
                self.emit(Bytecode::Constant(unit_idx), EmptySourceRange);
            }
        }

        self.end_scope(EmptySourceRange);

        if !last_is_return {
            if self.functions.last().unwrap().is_constructor {
                self.emit(Bytecode::GetLocal(0), EmptySourceRange);
            } else if !leaves_value && !tail_binding {
                let unit_idx = self.add_constant(Value::unit(), EmptySourceRange)?;
                self.emit(Bytecode::Constant(unit_idx), EmptySourceRange);
            }
            self.emit(Bytecode::Return, EmptySourceRange);
        }
        self.flush_deferred_runtime_intrinsic_fallbacks()?;

        let mut func = self.functions.pop().unwrap();
        let max_slots = func.max_slots;
        func.chunk.fuse_superinstructions()?;
        // A captured site belongs to its outer semantic body. Keep the
        // template nested so admission can independently replay the capture.
        if func.is_block {
            let owner = func
                .chunk
                .tuple_projection_owner
                .clone()
                .or_else(|| func.chunk.send_sites.values().find_map(|s| s.tuple_at().map(|at| at.owner)));
            if let Some(owner) = owner {
                func.chunk.tuple_lexical_block = true;
                let parent = self
                    .functions
                    .last_mut()
                    .ok_or_else(|| CompilerError::Message("Tuple block lacks parent".into()))?;
                if parent.chunk.tuple_projection_owner.get_or_insert_with(|| owner.clone()) != &owner {
                    return Err(CompilerError::Message("Tuple block owner disagrees with enclosing callable".into()));
                }
            }
        }
        // Fusion must preserve every attached checked send. Full source-free
        // operand proof runs on the final portable CFG during admission.
        for (&ip, site) in &func.chunk.send_sites {
            if site.tuple_at().is_some_and(|at| at.mandatory)
                && !matches!(func.chunk.code.get(ip), Some(Bytecode::Invoke(1, _) | Bytecode::InvokeSpecialized(1, _, _)))
            {
                return Err(CompilerError::MissingMandatoryTupleAtSite(func.chunk.spans[ip]));
            }
        }
        func.chunk
            .prepare_invoke_sites(&mut self.vm.interner)
            .map_err(|e| CompilerError::Message(e.to_string()))?;
        func.chunk.materialize_runtime_intrinsics().map_err(|e| CompilerError::Message(e.to_string()))?;
        let parameter_shape = crate::parameters::ParameterShape::closure(params.fixed.len(), params.positional_rest.is_some());
        // opt.proof.guaranteed-representation-proofs (slice b): checked-entry zero-guards require portable entry-slot domain
        // evidence; pass `&[]` until that certificate exists.
        func.chunk
            .materialize_runtime_intrinsic_entry_guards(parameter_shape.callable_entry_slots(), &[]);
        func.chunk.source_id = self.source_id;
        let callable = Rc::new(Callable {
            chunk: func.chunk,
            max_slots,
            num_upvalues: func.upvalues.len(),
            upvalues: func.upvalues,
            arity: params.fixed.len(),
            parameter_shape,
            name_sym,
            local_names: func.local_names,
        });

        let closure = self.vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
            callable,
            module: self.module,
            upvalues: Vec::new(),
            lexical_class: None,
            super_anchor: None,
            foreign_receiver_guard: None,
            needs_intrinsic_context,
            intrinsic_context: None,
            bilateral_capture: None,
        })));
        Ok(closure)
    }

    /// Compiles the body of a compiler-generated direct-field accessor.
    ///
    /// Delegation has no source-language body and therefore must not be
    /// represented by a fabricated AST declaration.  This small codegen-only
    /// path creates the same ordinary closure shape as a user getter/setter,
    /// emitting only the existing `GetField`/`SetField` instructions.
    pub(crate) fn compile_generated_field_accessor(&mut self, name_sym: Symbol, slot: u16, setter: bool, range: SourceRange) -> Result<ObjRef, CompilerError> {
        let self_sym = self.vm.interner.intern("self");
        let value_sym = self.vm.interner.intern("_value");
        let func_state = FunctionState::new(state::ActivationReceiverMode::MethodSelf, false, true, false, None);

        self.functions.push(func_state);
        self.begin_scope();
        self.add_local(self_sym, false).expect("receiver slot is first");
        if setter {
            self.add_local(value_sym, false)?;
        }

        self.emit_self(range);
        if setter {
            self.emit(Bytecode::GetLocal(1), range);
            self.emit(Bytecode::SetField(slot), range);
        } else {
            self.emit(Bytecode::GetField(slot), range);
        }

        self.end_scope(EmptySourceRange);
        self.emit(Bytecode::Return, EmptySourceRange);
        self.flush_deferred_runtime_intrinsic_fallbacks()?;

        let mut func = self.functions.pop().unwrap();
        let max_slots = func.max_slots;
        func.chunk.fuse_superinstructions()?;
        func.chunk
            .prepare_invoke_sites(&mut self.vm.interner)
            .map_err(|e| CompilerError::Message(e.to_string()))?;
        func.chunk.materialize_runtime_intrinsics().map_err(|e| CompilerError::Message(e.to_string()))?;
        let parameter_shape = crate::parameters::ParameterShape::closure(usize::from(setter), false);
        // opt.proof.guaranteed-representation-proofs (slice b): checked-entry zero-guards require portable entry-slot domain
        // evidence; pass `&[]` until that certificate exists.
        func.chunk
            .materialize_runtime_intrinsic_entry_guards(parameter_shape.callable_entry_slots(), &[]);
        func.chunk.source_id = self.source_id;
        let callable = Rc::new(Callable {
            chunk: func.chunk,
            max_slots,
            num_upvalues: func.upvalues.len(),
            upvalues: func.upvalues,
            arity: usize::from(setter),
            parameter_shape,
            name_sym,
            local_names: func.local_names,
        });

        Ok(self.vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
            callable,
            module: self.module,
            upvalues: Vec::new(),
            lexical_class: None,
            super_anchor: None,
            foreign_receiver_guard: None,
            needs_intrinsic_context: false,
            intrinsic_context: None,
            bilateral_capture: None,
        }))))
    }

    pub(crate) fn compile(mut self, program: Program) -> PhResult<ObjRef> {
        self.index_inherent_impls(&program)?;
        self.predeclare_known_globals(&program);

        // Pre-compute product optimization plan for top-level module body
        let planner = product_opt::ProductPlanner::new(self.lowering(), self.product_optimization_mode);
        let plan = planner.plan_program(&program);
        self.functions.last_mut().unwrap().product_plan = plan;
        self.compile_detached_methods(&program)?;

        let len = program.statements.len();
        let mut last_is_return = false;
        let mut leaves_value = false;
        for statement in &program.statements {
            if let Some(name) = runtime_class_statement_name(statement) {
                self.unit_route_classes.insert(name.to_owned(), false);
            }
        }
        for (i, statement) in program.statements.into_iter().enumerate() {
            let is_last = i == len - 1;
            // Check if last statement is a return
            if is_last {
                if let Statement::Return(_) = statement {
                    last_is_return = true;
                }
                leaves_value = matches!(statement, Statement::Expr { .. });
            }
            let defined = runtime_class_statement_name(&statement).map(str::to_owned);
            if is_last && last_is_return {
                self.flush_route_predicates(true)?;
            }
            self.compile_statement_with_pop_control(statement, !is_last)?;
            if let Some(name) = defined {
                self.unit_route_classes.insert(name, true);
            }
            self.flush_route_predicates(false)?;
        }
        self.flush_route_predicates(true)?;

        if !last_is_return {
            if !leaves_value {
                self.emit(Bytecode::Nil, EmptySourceRange);
            }
            self.emit(Bytecode::Return, EmptySourceRange);
        }
        self.flush_deferred_runtime_intrinsic_fallbacks()?;

        let name_sym = self.vm.heap.module(self.module).name_sym;
        let mut func = self.functions.pop().unwrap();
        func.chunk.fuse_superinstructions()?;
        func.chunk
            .prepare_invoke_sites(&mut self.vm.interner)
            .map_err(|e| CompilerError::Message(e.to_string()))?;
        func.chunk.materialize_runtime_intrinsics().map_err(|e| CompilerError::Message(e.to_string()))?;
        // Module initializers have no receiver/argument entry window.
        func.chunk.materialize_runtime_intrinsic_entry_guards(0, &[]);
        func.chunk.source_id = self.source_id;
        let callable = Rc::new(Callable {
            chunk: func.chunk,
            max_slots: func.max_slots,
            num_upvalues: 0,
            upvalues: Vec::new(),
            arity: 0,
            parameter_shape: crate::parameters::ParameterShape::closure(0, false),
            name_sym,
            local_names: func.local_names,
        });

        let closure = self.vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
            callable,
            module: self.module,
            upvalues: Vec::new(),
            lexical_class: None,
            super_anchor: None,
            foreign_receiver_guard: None,
            needs_intrinsic_context: false,
            intrinsic_context: None,
            bilateral_capture: None,
        })));

        let module_obj = self.vm.heap.module_mut(self.module);
        module_obj.merge_global_bindings(&self.global_bindings);

        Ok(closure)
    }

    /// Emits pending typed route arm predicates whose same-unit classes are
    /// all defined (`force` emits every remaining entry).
    ///
    /// Stack effect of each emission is balanced: push the arm method and its
    /// predicate classes, then `RouteArmSlot` consumes them.
    pub(crate) fn flush_route_predicates(&mut self, force: bool) -> Result<(), CompilerError> {
        if self.pending_route_predicates.is_empty() {
            return Ok(());
        }
        let current_module = self.vm.heap.module(self.module).id.clone();
        let pending = std::mem::take(&mut self.pending_route_predicates);
        for entry in pending {
            let ready = force
                || entry
                    .slots
                    .iter()
                    .flat_map(|(_, classes)| classes.iter())
                    .all(|class| class.module != current_module || self.unit_route_classes.get(class.name.as_ref()).copied().unwrap_or(true));
            if !ready {
                self.pending_route_predicates.push(entry);
                continue;
            }
            for (slot, classes) in entry.slots.iter() {
                self.emit(Bytecode::Constant(entry.method_constant), entry.range);
                for class in classes.iter() {
                    self.emit_route_predicate_class(class, entry.range)?;
                }
                let count = u16::try_from(classes.len()).map_err(|_| CompilerError::Message("typed route predicate has too many classes".into()))?;
                self.emit(Bytecode::RouteArmSlot { slot: *slot, count }, entry.range);
            }
        }
        Ok(())
    }

    /// Stages accepted inherent impl definitions before ordinary statement
    /// emission. The semantic lowering product is the only authorization
    /// source; the AST map only locates the member bodies named by that
    /// product's stable `ImplId` and source-member indices.
    fn index_inherent_impls(&mut self, program: &Program) -> Result<(), CompilerError> {
        let module_id = self.vm.heap.module(self.module).id.clone();
        let has_impl = program.statements.iter().any(|statement| matches!(statement, Statement::Impl(_)));
        if !has_impl {
            return Ok(());
        }

        let lowering_specs = self
            .lowering()
            .ok_or_else(|| {
                let range = program
                    .statements
                    .iter()
                    .find_map(|statement| match statement {
                        Statement::Impl(impl_def) => Some(impl_def.range),
                        _ => None,
                    })
                    .unwrap_or(EmptySourceRange);
                CompilerError::MissingImplLoweringSemantics(range)
            })?
            .inherent_impls
            .iter()
            .filter(|spec| spec.id.module == module_id)
            .cloned()
            .collect::<Vec<_>>();

        for spec in lowering_specs {
            match &spec.target {
                crate::modules::semantic_lowering::InherentImplLoweringTarget::Declaration(decl) => {
                    self.inherent_impl_specs.entry(decl.clone()).or_default().push(spec);
                }
                crate::modules::semantic_lowering::InherentImplLoweringTarget::ExactEnumCase(variant) => {
                    self.inherent_impl_specs_by_variant.entry(variant.clone()).or_default().push(spec);
                }
            }
        }

        // The semantic layer currently derives ImplLocalId from the source
        // statement index. Mirror that deterministic identity assignment
        // exactly so lowering provenance and AST lookup cannot drift.
        for (statement_index, statement) in program.statements.iter().enumerate() {
            if let Statement::Impl(impl_def) = statement {
                let id = ImplId::new(module_id.clone(), ImplLocalId(statement_index as u32));
                self.inherent_impl_defs.insert(id, impl_def.clone());
            }
        }

        Ok(())
    }

    /// Predeclare known globals in the compilation unit before member lowering.
    ///
    /// Inventories direct top-level declarations (class names, pattern bindings,
    /// and linked import bindings) before member lowering.
    fn predeclare_known_globals(&mut self, program: &Program) {
        fn collect_class_global_names(class: &telos_ast::ast::ClassDef, out: &mut Vec<String>) {
            out.push(class.name.clone());
        }

        fn collect_pattern(pattern: &telos_ast::ast::Pattern, out: &mut Vec<String>) {
            match pattern {
                telos_ast::ast::Pattern::Name { name, .. } => out.push(name.clone()),
                telos_ast::ast::Pattern::TypeTest { inner, .. } => collect_pattern(inner, out),
                telos_ast::ast::Pattern::Tuple {
                    positionals,
                    positional_rest,
                    labeled,
                    labeled_rest,
                    complete_rest,
                    ..
                } => {
                    for pattern in positionals {
                        collect_pattern(pattern, out);
                    }
                    if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern, .. }) = positional_rest {
                        collect_pattern(pattern, out);
                    }
                    for entry in labeled {
                        collect_pattern(&entry.pattern, out);
                    }
                    if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern, .. }) = labeled_rest {
                        collect_pattern(pattern, out);
                    }
                    if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern, .. }) = complete_rest {
                        collect_pattern(pattern, out);
                    }
                }
                telos_ast::ast::Pattern::List { elements, rest, .. } => {
                    for element in elements {
                        collect_pattern(element, out);
                    }
                    if let Some(telos_ast::ast::SequencePatternRest::Capture { pattern, .. }) = rest {
                        collect_pattern(pattern, out);
                    }
                }
                telos_ast::ast::Pattern::QualifiedProduct { shape, .. } => collect_pattern(shape, out),
                telos_ast::ast::Pattern::Variant(variant_pat) => match &variant_pat.mode {
                    telos_ast::ast::VariantPatternMode::ExactCall { arguments } => {
                        for arg in arguments {
                            collect_pattern(&arg.pattern, out);
                        }
                    }
                    telos_ast::ast::VariantPatternMode::CallablePattern { prefix, suffix, .. } => {
                        for arg in prefix.iter().chain(suffix.iter()) {
                            collect_pattern(&arg.pattern, out);
                        }
                    }
                    _ => {}
                },
                telos_ast::ast::Pattern::Or { alternatives, .. } => {
                    for p in alternatives {
                        collect_pattern(p, out);
                    }
                }
                telos_ast::ast::Pattern::Wildcard { .. }
                | telos_ast::ast::Pattern::Char { .. }
                | telos_ast::ast::Pattern::Bool { .. }
                | telos_ast::ast::Pattern::Int { .. }
                | telos_ast::ast::Pattern::String { .. }
                | telos_ast::ast::Pattern::Symbol { .. }
                | telos_ast::ast::Pattern::Selector { .. }
                | telos_ast::ast::Pattern::Range { .. } => {}
                telos_ast::ast::Pattern::Record { entries, .. } => {
                    for entry in entries {
                        collect_pattern(&entry.pattern, out);
                    }
                }
                telos_ast::ast::Pattern::Map { entries, .. } => {
                    for entry in entries {
                        collect_pattern(&entry.pattern, out);
                    }
                }
            }
        }

        let mut names = Vec::new();
        for statement in &program.statements {
            match statement {
                Statement::Class(class) => collect_class_global_names(class, &mut names),
                Statement::Let(binding) => {
                    if binding.kind == BindingKind::Const
                        && let telos_ast::ast::Pattern::Name { name, .. } = &binding.pattern
                    {
                        let symbol = self.vm.interner.intern(name);
                        self.predeclared_static_constants.insert(symbol);
                    }
                    collect_pattern(&binding.pattern, &mut names);
                }
                _ => {}
            }
        }
        for name in names {
            let symbol = self.vm.interner.intern(&name);
            self.known_globals.insert(symbol);
        }
        if let Some(bindings) = &self.linked_bindings {
            for name in bindings.imports.keys() {
                let symbol = self.vm.interner.intern(name);
                self.known_globals.insert(symbol);
                self.import_bindings.entry(symbol).or_default();
            }
        }
    }

    /// Each generated handler returns normally to the eager send, so an
    /// enclosing ensure still runs. Only a successful send can forward the
    /// saved return. An escaping error therefore supersedes it automatically.
    fn compile_try_send(&mut self, expr: Expr, range: SourceRange) -> Result<(), CompilerError> {
        self.begin_scope();
        let flag = self.reserve_try_local(TRY_RETURNED, range)?;
        let value = self.reserve_try_local(TRY_VALUE, range)?;
        self.emit(Bytecode::False, range);
        self.emit(Bytecode::SetLocal(flag), range);
        self.emit(Bytecode::Pop, range);
        self.compile_expr(expr)?;
        self.emit(Bytecode::GetLocal(flag), range);
        let normal = self.emit_forward_jump(Bytecode::JumpIfFalse, range);
        self.emit(Bytecode::Pop, range);
        if self.functions.last().unwrap().is_constructor {
            self.emit(Bytecode::GetLocal(0), range);
        } else {
            self.emit(Bytecode::GetLocal(value), range);
        }
        self.emit_source_return(range)?;
        self.patch_forward_jump(normal);
        self.end_scope_releasing_locals(range);
        Ok(())
    }

    fn reserve_try_local(&mut self, name: &str, range: SourceRange) -> Result<u16, CompilerError> {
        let slot =
            u16::try_from(self.functions.last().unwrap().num_locals).map_err(|_| CompilerError::Message("too many local slots in try statement".into()))?;
        let symbol = self.vm.interner.intern(name);
        self.add_local(symbol, true)?;
        self.emit(Bytecode::ReserveScratchLocal(slot), range);
        Ok(slot)
    }

    fn try_return_slot(&mut self, name: &str) -> Result<u16, CompilerError> {
        let symbol = self.vm.interner.intern(name);
        let index = self
            .resolve_upvalue(symbol)
            .ok_or_else(|| CompilerError::Message("try clause has no enclosing return site".into()))?;
        u16::try_from(index).map_err(|_| CompilerError::Message("too many upvalues in try clause".into()))
    }

    /// Forward explicit returns through synthetic clauses only. Ordinary
    /// closure literals always end the chain, even when created in a handler.
    fn emit_source_return(&mut self, range: SourceRange) -> Result<(), CompilerError> {
        if self.functions.last().unwrap().receiver_mode == state::ActivationReceiverMode::TryClause {
            let value = self.try_return_slot(TRY_VALUE)?;
            let flag = self.try_return_slot(TRY_RETURNED)?;
            self.emit(Bytecode::SetUpvalue(value), range);
            self.emit(Bytecode::True, range);
            self.emit(Bytecode::SetUpvalue(flag), range);
            self.emit(Bytecode::Pop, range);
        }
        self.emit(Bytecode::Return, range);
        Ok(())
    }

    #[allow(deprecated)]
    pub(crate) fn compile_statement_with_pop_control(&mut self, statement: Statement, emit_pop: bool) -> Result<(), CompilerError> {
        // The checker never analyzes statements control flow cannot reach, so
        // they carry no lowering facts. Keep only what the surrounding stack
        // discipline expects: dead code is never executed.
        if self
            .lowering()
            .is_some_and(|lowering| lowering.unreachable_statements.contains(&statement.range()))
        {
            let range = statement.range();
            match statement {
                Statement::Return(_) => {
                    self.emit(Bytecode::Nil, range);
                    self.emit(Bytecode::Return, range);
                }
                Statement::Expr { .. } if !emit_pop => self.emit(Bytecode::Nil, range),
                _ => {}
            }
            return Ok(());
        }
        match statement {
            Statement::Expr { expr, range } => {
                // A bare-statement expression whose value is about to be
                // popped is an "unused" position (U-CORE-2): pass that
                // through so a one-armed sacred conditional can skip its
                // immediate `Some` wrap — see `compile_expr_want`.
                // When an active expectation observes this expression, demand
                // the full value before `Pop`.
                let observed = self.observe_expectations && self.observation_sites_by_range.contains_key(&expr.range());
                if matches!(&expr, Expr::MethodCall(call) if matches!(&call.object, Expr::Block(body) if body.is_try_clause)) {
                    self.compile_try_send(expr, range)?;
                } else {
                    self.compile_expr_want(expr, !emit_pop || observed)?;
                }
                if emit_pop {
                    // println!("[Compiler] Emitting Pop");
                    self.emit(Bytecode::Pop, range);
                }
            }
            Statement::Let(binding) => {
                let range = binding.range;
                if binding.kind == BindingKind::Const {
                    if let Pattern::Name { name, .. } = &binding.pattern {
                        if binding.value.is_none() {
                            return Err(CompilerError::ConstWithoutInitializer(name.clone()));
                        }
                        let name_sym = self.vm.interner.intern(name);
                        let as_global = self.functions.last().unwrap().scope_depth == 0;
                        if as_global {
                            if self.global_bindings.contains_key(&name_sym) || self.global_static_constants.contains(&name_sym) {
                                return Err(CompilerError::BindingRedeclared(name.clone()));
                            }
                            self.global_static_constants.insert(name_sym);
                        } else {
                            let is_local_redeclared = self
                                .functions
                                .last()
                                .unwrap()
                                .locals
                                .iter()
                                .take(self.functions.last().unwrap().num_locals)
                                .any(|l| l.name == name_sym)
                                || self.static_const_scopes.last().is_some_and(|s| s.contains(&name_sym));
                            if is_local_redeclared {
                                return Err(CompilerError::BindingRedeclared(name.clone()));
                            }
                            if let Some(scope) = self.static_const_scopes.last_mut() {
                                scope.insert(name_sym);
                            }
                        }
                        return Ok(());
                    }
                    if binding.value.is_none() {
                        return Err(CompilerError::DestructuringWithoutInitializer(binding.pattern.range()));
                    }
                    if self.functions.last().unwrap().scope_depth == 0 {
                        return Err(CompilerError::StaticConstUnmaterialized("<destructured const>".into()));
                    }
                    // Local destructured `const` bindings are already proven irrefutable and
                    // immutable by semantic checking; lower them through the same immutable
                    // pattern-binding path as `let` so their leaves occupy local slots.
                }
                let facts = binding.value.as_ref().map(|expr| self.const_facts_for(expr));
                // `let` is runtime immutable and requires an initializer.
                // `let mut` is runtime mutable and may be left uninitialized.
                // A destructuring pattern (`Pattern::Tuple`/`Pattern::List`)
                // always requires an initializer regardless of binding kind —
                // there is nothing to unpack from an absent value.
                let mutable = binding.kind.is_mutable();
                let as_global = self.functions.last().unwrap().scope_depth == 0;

                // Check if product optimizer decided to virtualize this binding.
                // Never virtualize when an active expectation observes the initializer expression.
                let is_observed_init = self.observe_expectations
                    && binding
                        .value
                        .as_ref()
                        .is_some_and(|expr| self.observation_sites_by_range.contains_key(&expr.range()));
                let virtual_candidate = if !as_global && !mutable && !is_observed_init {
                    if let Pattern::Name { name, .. } = &binding.pattern {
                        self.functions
                            .last()
                            .and_then(|f| f.product_plan.binding_decisions_by_range.get(&binding.range).cloned())
                            .and_then(|(binding_id, decision)| {
                                if let product_opt::ProductOptimizationDecision::Virtualize(shape) = decision {
                                    crate::perf_counter!(telos_observability::PerfCounter::CompilerProductVirtualized, 1);
                                    Some((binding_id, name.clone(), shape))
                                } else {
                                    crate::perf_counter!(telos_observability::PerfCounter::CompilerProductMaterialized, 1);
                                    None
                                }
                            })
                    } else {
                        None
                    }
                } else {
                    None
                };

                if let (Some((binding_id, name, shape)), Some(init_expr)) = (virtual_candidate, &binding.value) {
                    let name_sym = self.vm.interner.intern(&name);
                    let head_slot = self.reserve_virtual_binding_slots(name_sym, shape.leaf_count, range)?;
                    self.compile_virtual_constructor_into_slots(init_expr, &shape, head_slot, range)?;
                    let active = product_opt::ActiveVirtualProduct {
                        binding: Some(binding_id),
                        head_slot,
                        leaf_count: shape.leaf_count,
                        shape,
                        materialization_spec: None,
                    };
                    self.functions.last_mut().unwrap().active_virtual_products.insert(head_slot, active);
                    if let Some(facts) = facts {
                        self.const_fact_scopes.last_mut().unwrap().insert(name, facts);
                    }
                    return Ok(());
                }

                match binding.value {
                    Some(expr) => self.compile_expr(expr)?,
                    None => {
                        let Pattern::Name { name, .. } = &binding.pattern else {
                            return Err(CompilerError::DestructuringWithoutInitializer(binding.pattern.range()));
                        };
                        if binding.kind.requires_initializer() {
                            return Err(CompilerError::ConstWithoutInitializer(name.clone()));
                        }
                        // Uninitialized `let mut` binding slot initialization (T5)
                        self.emit(Bytecode::UninitializedBinding, range);
                    }
                }

                // The initializer's single evaluated value is sitting on top
                // of the operand stack; bind it — positionally, through the
                // sub-patterns' `at(_)` reads, for a destructuring pattern —
                // as a local or a module global depending on where this
                // binding appears (ADR-0064's local-vs-global rule, threaded
                // through every leaf of the pattern). Also rejects a
                // same-scope redeclaration of either kind (L-3/L-5).
                let as_global = self.functions.last().unwrap().scope_depth == 0;
                self.compile_pattern_bind_top_of_stack(&binding.pattern, mutable, as_global)?;
                if !as_global {
                    // Local binding copies the initializer into its frame
                    // slot but leaves the evaluated value on the operand
                    // stack. A binding statement has no value of its own;
                    // discard that copy even for a tail `let` (which emits
                    // Unit immediately after this statement).
                    self.emit(Bytecode::Pop, range);
                }
                if !mutable {
                    if let (Pattern::Name { name, .. }, Some(facts)) = (&binding.pattern, facts) {
                        self.const_fact_scopes.last_mut().unwrap().insert(name.clone(), facts);
                    }
                }
            }
            Statement::Export(_export_decl) => {
                // Local exports in v1 Part 1 are static declarations for interface building; no runtime opcode emitted
            }
            Statement::Function(_function) => {
                // Module functions are compiled into detached methods; no runtime opcode emitted in the module initializer.
            }
            Statement::TypeAlias(_type_alias) | Statement::TypeDefinition(_type_alias) => {
                // Transparent type aliases (Spec 04) are compile-time declarations; no runtime opcode emitted
            }
            Statement::Return(return_stmt) => {
                let range = return_stmt.range;
                if return_stmt.value.is_some()
                    && self
                        .functions
                        .iter()
                        .rev()
                        .find(|state| state.receiver_mode != state::ActivationReceiverMode::TryClause)
                        .is_some_and(|state| state.is_constructor)
                {
                    return Err(CompilerError::ReturnValueFromInitializer);
                }
                if self.functions.last().unwrap().is_constructor {
                    self.emit(Bytecode::GetLocal(0), range);
                } else {
                    if let Some(expr) = return_stmt.value {
                        self.compile_expr(expr)?;
                    } else {
                        let unit = self.add_constant(Value::unit(), range)?;
                        self.emit(Bytecode::Constant(unit), range);
                    }
                }
                self.emit_source_return(range)?;
            }
            Statement::Class(class_def) => {
                self.compile_class(class_def)?;
            }
            Statement::Data(data_def) => {
                if data_def.domain_facade {
                    // TypeOnly declarations have no runtime inhabitants and are not compiled to runtime bytecode
                } else if data_def.implementation == telos_common::modifier::ImplementationKind::Intrinsic
                    && self.lowering().is_some_and(|l| {
                        let module = self.vm.heap.module(self.module).id.clone();
                        let declaration = telos_modules::DeclarationId::new(module, data_def.name.clone().into_boxed_str());
                        l.intrinsic_runtime_facades.iter().any(|f| f.declaration == declaration)
                    })
                {
                    self.compile_intrinsic_runtime_data(&data_def)?;
                } else if data_def.implementation == telos_common::modifier::ImplementationKind::Intrinsic
                    && self.compiling_privileged_universe()
                    && !data_def.is_sum()
                    && self.is_typing_builtin_facade(&data_def.name)
                    && !self.lowering().is_some_and(|l| {
                        let module = self.vm.heap.module(self.module).id.clone();
                        l.data_decls.iter().any(|d| d.owner.module == module && d.owner.name.as_ref() == data_def.name)
                    })
                {
                    // Builtin classifier facades (`Type`, `TypeForm`, `Any`, ...) are identified by canonical
                    // declaration identity (AD-3). They classify static entities and have no runtime inhabitants,
                    // so no runtime class is emitted. A user module's `intrinsic data` never reaches this arm
                    // and still fails in `compile_data`.
                } else if data_def.is_sum() {
                    self.compile_enum(&data_def)?;
                } else {
                    self.compile_data(&data_def)?;
                }
            }
            // Traits are compile-time contract declarations in C3. Their
            // members are not runtime class members and default lowering is
            // introduced by later trait-surface tasks.
            Statement::Trait(trait_def) => {
                let module_owner = telos_modules::DeclarationId::new(self.vm.heap.module(self.module).id.clone(), trait_def.name.clone().into_boxed_str());
                self.checked_attribute_plan(&module_owner, trait_def.range, false)?;
                for attr in &trait_def.attributes {
                    if class_decl::COMPILER_ONLY_ATTRS.contains(&attr.name.as_str()) {
                        continue;
                    }
                    let mod_idx = self.add_constant(Value::obj(self.module), attr.range)?;
                    self.emit(Bytecode::Constant(mod_idx), attr.range);
                    self.emit_storage_member_attribute_attach(&trait_def.name, attr)?;
                }
            }
            // An inherent impl is a declarative source fragment. Its accepted
            // members are installed while compiling the canonical target;
            // visiting the fragment itself must never mutate runtime state.
            Statement::Impl(_) | Statement::Protocol(_) => {}
            Statement::For(for_stmt) => {
                // A `for` is a statement consumed for effect (U-ITER spec
                // §1.2): it leaves no value, so `emit_pop` is irrelevant.
                self.compile_for(for_stmt)?;
            }
            Statement::Break { range } => {
                self.compile_break(range)?;
            }
            Statement::Continue { range } => {
                self.compile_continue(range)?;
            }
            Statement::Semicolon { .. } => {}
            Statement::Throw { expr, range } => {
                // The semantic call site carries the same selection, witness and
                // invocation authority as an explicit send.
                let call = telos_semantic::core_surface::throw_expression(expr, range);
                self.compile_expr_want(call, !emit_pop)?;
                if emit_pop {
                    self.emit(Bytecode::Pop, range);
                }
            }
        }
        Ok(())
    }

    fn const_fact_env(&self) -> HashMap<String, boundedness::SourceFacts> {
        let mut env = HashMap::new();
        for scope in &self.const_fact_scopes {
            env.extend(scope.iter().map(|(name, facts)| (name.clone(), *facts)));
        }
        env
    }

    fn const_facts_for(&self, expr: &Expr) -> boundedness::SourceFacts {
        boundedness::infer_source_facts(expr, &self.const_fact_env())
    }

    pub(crate) fn check_bounded_method_call(&self, call: &MethodCallExpr) -> Result<(), CompilerError> {
        boundedness::check_method_call(call, &self.const_fact_env())
    }

    pub(crate) fn check_bounded_property(&self, property: &str, receiver: &Expr, range: SourceRange) -> Result<(), CompilerError> {
        boundedness::check_property(property, receiver, range, &self.const_fact_env())
    }

    /// Applies E.3's conservative full-exhaustion rule to positional `*`.
    pub(crate) fn check_bounded_expansion(&self, source: &Expr, range: SourceRange) -> Result<(), CompilerError> {
        boundedness::require_exhaustible(source, range, &self.const_fact_env())
    }
}

/// Name of the runtime class a top-level statement defines, if any.
fn runtime_class_statement_name(statement: &Statement) -> Option<&str> {
    match statement {
        Statement::Class(class) => Some(class.name.as_str()),
        Statement::Data(data) => Some(data.name.as_str()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {

    // #[test]
    // fn test_primitive_class() {
    //     // Number
    //     let result = run_test("return 123.class;").unwrap();
    //     match result {
    //         Value::Class(c) => assert_eq!(&*c.borrow().name().borrow().as_str(), "Number"),
    //         _ => panic!("Expected Value::Class for 123.class"),
    //     }
    //     // String
    //     let result = run_test("return \"abc\".class;").unwrap();
    //     match result {
    //         Value::Class(c) => assert_eq!(&*c.borrow().name().borrow().as_str(), "String"),
    //         _ => panic!("Expected Value::Class for string.class"),
    //     }
    //     // Boolean
    //     let result = run_test("return true.class;").unwrap();
    //     match result {
    //         Value::Class(c) => assert_eq!(&*c.borrow().name().borrow().as_str(), "Bool"),
    //         _ => panic!("Expected Value::Class for true.class"),
    //     }
    //     // Nil
    //     let result = run_test("return nil.class;").unwrap();
    //     match result {
    //         Value::Class(c) => assert_eq!(&*c.borrow().name().borrow().as_str(), "Nil"),
    //         _ => panic!("Expected Value::Class for nil.class"),
    //     }
    // }

    // #[test]
    // fn test_primitive_superclass() {
    //     // Number superclass
    //     let result = run_test("return 123.class.superclass;").unwrap();
    //     match result {
    //         Value::Class(c) => assert_eq!(&*c.borrow().name().borrow().as_str(), "Object"),
    //         _ => panic!("Expected Value::Class for 123.class.superclass"),
    //     }
    //     // String superclass
    //     let result = run_test("return \"abc\".class.superclass;").unwrap();
    //     match result {
    //         Value::Class(c) => assert_eq!(&*c.borrow().name().borrow().as_str(), "Object"),
    //         _ => panic!("Expected Value::Class for \"abc\".class.superclass"),
    //     }
    // }

    // #[test]
    // fn test_primitive_name() {
    //     // Number name
    //     let result = run_test("return 123.name;").unwrap();
    //     println!("{:?}", result);

    //     match result {
    //         Value::String(ref s) => assert_eq!(&*s.borrow().as_str(), "Number"),
    //         _ => panic!("Expected Value::String for 123.name"),
    //     }
    //     // String name
    //     let result = run_test("\"abc\".name;").unwrap();
    //     match result {
    //         Value::String(ref s) => assert_eq!(&*s.borrow().as_str(), "String"),
    //         _ => panic!("Expected Value::String for string.name"),
    //     }
    // }

    // #[test]
    // fn test_class_identity() {
    //     // .class.class should be Class
    //     let result = run_test("return 123.class.class;").unwrap();
    //     println!("{:?}", result);

    //     match result {
    //         Value::Class(c) => assert_eq!(&*c.borrow().name().borrow().as_str(), "Class"),
    //         _ => panic!("Expected Value::Class for 123.class.class"),
    //     }
    //     // .class.superclass should be Object
    //     let result = run_test("return 123.class.superclass;").unwrap();
    //     match result {
    //         Value::Class(c) => assert_eq!(&*c.borrow().name().borrow().as_str(), "Object"),
    //         _ => panic!("Expected Value::Class for 123.class.superclass"),
    //     }
    // }
    // use super::*;

    // fn run_test(source: &str) -> Result<Value, PhError> {
    //     let mut vm = VM::new();
    //     let closure = compile(&mut vm, source)?;
    //     let module = vm.create_module_from_stdin();
    //     vm.run_module(module, closure)
    // }

    // #[test]
    // fn test_compile_number() {
    //     let result = run_test("123;").unwrap();
    //     assert_eq!(result, Value::Number(123.0));
    // }

    // #[test]
    // fn test_compile_string() {
    //     let result = run_test("\"hello\";").unwrap();
    //     assert_eq!(result, Value::string_from("hello".to_string()));
    // }

    // #[test]
    // fn test_compile_boolean() {
    //     let result = run_test("return true;").unwrap();
    //     assert_eq!(result, Value::Bool(true));
    //     let result = run_test("return false;").unwrap();
    //     assert_eq!(result, Value::Bool(false));
    // }

    // #[test]
    // fn test_compile_nil() {
    //     let result = run_test("return nil;").unwrap();
    //     assert_eq!(result, Value::Nil);
    // }

    // #[test]
    // fn test_compile_binary_expr() {
    //     let result = run_test("return 1 + 2;").unwrap();
    //     assert_eq!(result, Value::Number(3.0));
    // }

    // #[test]
    // fn test_compile_binary_mult() {
    //     let result = run_test("return 4 * 3;").unwrap();
    //     assert_eq!(result, Value::Number(12.0));
    // }

    // #[test]
    // fn test_compile_unary_expr() {
    //     let result = run_test("-10;").unwrap();
    //     assert_eq!(result, Value::Number(-10.0));
    // }

    // #[test]
    // fn test_compile_global_let() {
    //     let result = run_test("let a = 10; return a;").unwrap();
    //     assert_eq!(result, Value::Number(10.0));
    // }

    // #[test]
    // fn test_compile_global_assignment() {
    //     let result = run_test("let a = 10; a += 20; return a;").unwrap();
    //     assert_eq!(result, Value::Number(30.0));
    // }

    // #[test]
    // fn test_complex_global_assignment() {
    //     let source = "
    //         let a = 5;
    //         let b = 10;
    //         a += b; // a should be 15
    //         return a;           // return 15
    //     ";
    //     let result = run_test(source).unwrap();
    //     assert_eq!(result, Value::Number(15.0));
    // }

    // #[test]
    // fn test_compile_precedence() {
    //     let result = run_test("return 1 + 2 * 3;").unwrap();
    //     assert_eq!(result, Value::Number(7.0));
    // }

    // #[test]
    // fn test_compile_return() {
    //     let result = run_test("return 15; 20;").unwrap();
    //     assert_eq!(result, Value::Number(15.0));

    //     let result = run_test("return;").unwrap();
    //     assert_eq!(result, Value::Nil);
    // }

    // #[test]
    // fn test_compile_method_expr() {
    //     let result = run_test("return 123.class.name.class;").unwrap();
    //     println!("{:?}", result);
    // }

    // #[test]
    // fn test_compile_class_add_call() {
    //     let result = run_test("return 123.class + true.class;").unwrap();
    //     println!("{:?}", result);
    // }
}
