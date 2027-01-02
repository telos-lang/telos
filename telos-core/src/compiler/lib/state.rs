use crate::callable::UpvalueDescriptor;
use crate::chunk::Chunk;
use crate::interner::Symbol;
use telos_common::range::SourceRange;

/// A lexically-scoped local variable inside a single function/block body.
pub(super) struct Local {
    /// The interned name the local was declared with.
    pub(super) name: Symbol,
    /// The nesting depth of the scope that declared it.
    pub(super) depth: usize,
    /// Whether a nested block captured this local as an upvalue, which forces
    /// the enclosing frame to close (heap-promote) it on scope exit
    /// ([ADR-0013](../../../docs/adr/accepted/0013-block-closure-upvalues.md)).
    pub(super) is_captured: bool,
    /// Whether the binding may be reassigned.
    ///
    /// `let` locals are immutable (`false`); `var` locals, method parameters
    /// and the receiver slot are mutable (`true`). The assignment path rejects
    /// a store to an immutable local
    /// ([ADR-0014](../../../docs/adr/accepted/0014-let-var-bindings.md)).
    pub(super) is_mutable: bool,
}

/// Activation receiver convention for a compiled function/closure body.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ActivationReceiverMode {
    /// Top-level module initializer chunk.
    ModuleInit,
    /// Class/trait/conformance method, getter, setter, subscript, or constructor with source `self` in slot 0.
    MethodSelf,
    /// Module function, getter, setter, or subscript with hidden canonical `ModuleObject` in slot 0 and no source `self`.
    HiddenModule,
    /// Lexical block closure with `<block-receiver>` in slot 0.
    Block,
    /// A synthetic protected body, handler or cleanup with a lexical return.
    TryClause,
}

impl ActivationReceiverMode {
    pub(super) fn is_block(self) -> bool {
        matches!(self, Self::Block | Self::TryClause)
    }
}

/// The mutable per-function compilation state for one closure body.
///
/// Every method, getter, setter, block literal and the top-level module gets
/// its own `FunctionState`. The [`super::Compiler`] keeps them on a **stack**
/// ([`super::Compiler::functions`]) so upvalue resolution can walk from the innermost
/// block outward through its enclosing functions using plain indices — with no
/// aliasing `&mut` references and no raw parent pointers
/// ([ADR-0013](../../../docs/adr/accepted/0013-block-closure-upvalues.md)).
pub(crate) struct FunctionState {
    /// The bytecode chunk being emitted for this body.
    pub(crate) chunk: Chunk,
    /// The live local variables, innermost last.
    pub(super) locals: Vec<Local>,
    /// The current lexical scope nesting depth.
    pub(super) scope_depth: usize,
    /// The number of live locals (mirrors `locals.len()`).
    pub(super) num_locals: usize,
    /// The peak number of locals seen, used as the callable's slot count.
    pub(super) max_slots: usize,
    /// The upvalue capture descriptors resolved for this body.
    pub(super) upvalues: Vec<UpvalueDescriptor>,
    /// Receiver convention for slot 0 and return semantics.
    pub(super) receiver_mode: ActivationReceiverMode,
    /// Whether this body compiles a constructor initializer (ADR-0063).
    pub(super) is_constructor: bool,
    /// Source constructor name whose body this initializer executes, if any.
    ///
    /// This lets `super.<constructor-name>(...)` lower to the generated hidden
    /// instance-side initializer without changing ordinary `super` sends made
    /// from constructor bodies.
    pub(super) constructor_name: Option<String>,
    /// Whether this body compiles a **closure/block literal** (rather than a
    /// method, module function, or constructor body).
    ///
    /// Governs upvalue `self` capture, lexical tuple-projection ownership, and
    /// block-specific slot/optimization rules. Per `EXEC-RETURN-LOCAL` and
    /// `CLO-RETURN-LOCAL`, `return` inside a block still emits local
    /// [`crate::bytecode::Bytecode::Return`].
    pub(super) is_block: bool,
    /// Whether this lexical body can access a class/trait `self` receiver.
    /// True for `MethodSelf` and blocks enclosed by a `has_source_self` body;
    /// false for `HiddenModule` (and blocks inside `HiddenModule`) and `ModuleInit`.
    pub(super) has_source_self: bool,
    /// Whether this block body inherits source `self` capture from an enclosing method.
    #[allow(dead_code)]
    pub(super) captures_source_self: bool,
    /// All local variable names declared inside this function.
    pub(super) local_names: Vec<Symbol>,
    /// Active virtual products currently living across frame slots in this function body.
    pub(super) active_virtual_products: std::collections::BTreeMap<u16, super::product_opt::ActiveVirtualProduct>,
    /// The compiled product optimization plan for this function body.
    /// Scrutinee locals and semantic owner of materialized match arms in this activation.
    pub(super) case_witness_scopes: Vec<CaseWitnessScope>,
    pub(super) product_plan: super::product_opt::ProductFunctionPlan,
    /// Rest parameter locals whose only uses are `size`, `positionalSize`,
    /// `labeledSize`, `[IntLiteral]`, or `[SymbolLiteral]`, eligible for
    /// `ActiveRestWindow` elision (`161..=165`).
    pub(super) elided_rest_slots: std::collections::HashMap<Symbol, u16>,
    /// Deferred cold fallback stubs for guarded `TryRuntimeIntrinsic` sites,
    /// flushed after the terminal `Return` before callable finalization (`opt.bytecode.scratch-free-hot-lowering`).
    pub(super) deferred_runtime_intrinsic_fallbacks: Vec<DeferredRuntimeIntrinsicFallback>,
}

/// Deferred cold fallback emitted after a callable's terminal `Return` when a
/// guarded [`crate::bytecode::Bytecode::TryRuntimeIntrinsic`] misses at runtime
/// (`opt.bytecode.scratch-free-hot-lowering`, `opt.call.selected-call-intrinsic-lowering`).
pub(super) struct DeferredRuntimeIntrinsicFallback {
    pub(super) try_ip: usize,
    pub(super) continuation_ip: usize,
    pub(super) source_range: SourceRange,
    pub(super) active_local_depth: u16,
    pub(super) kind: DeferredRuntimeIntrinsicFallbackKind,
}

/// Kind of generic fallback emitted inside a deferred cold block.
pub(super) enum DeferredRuntimeIntrinsicFallbackKind {
    SelectedCall {
        arity: u8,
        selector: u16,
        site: crate::modules::semantic_lowering::CallEnvironmentSite,
    },
    Bilateral {
        direct: u16,
        reflected: u16,
        operator_idx: u16,
        direct_executable: bool,
        reflected_executable: bool,
        compare: bool,
    },
}

/// Exact active match arm whose opened case local may authorize checked
/// producer, initialization, and consumer anchors in the current function.
pub(super) struct CaseWitnessScope {
    pub(super) match_range: SourceRange,
    pub(super) match_expression: telos_semantic::identity::ExpressionId,
    pub(super) callable: telos_semantic::identity::CallableId,
    pub(super) arm_index: u32,
    pub(super) case_local: u16,
}

/// A single enclosing loop's control-flow context (ADR-0035 §3,
/// iteration.md §3, U-ITER specification §4).
///
/// One frame is pushed onto the compiler's loop-context stack while a `for`
/// body is compiled and popped afterwards; `break`/`continue` in the body
/// resolve to the **innermost** (top) frame. The frame records the chunk
/// indices of the forward [`crate::bytecode::Bytecode::Jump`] placeholders each `break`/
/// `continue` emits, so they can be backpatched to the loop's exit / cursor-
/// step labels once those are known. An empty stack at a `break`/`continue` is
/// the out-of-loop compile error (C-ITER-7).
pub(super) struct LoopContext {
    /// The compiler function-nesting depth (`functions.len()`) at which this
    /// loop was entered.
    ///
    /// `break`/`continue` only bind to this loop when emitted **in the same
    /// function** (its inlined body). A control keyword reached inside a
    /// *deeper* function — e.g. the sacred inliner's deopt-fallback
    /// materialization of an `if` block into a closure, or a real block literal
    /// — cannot statically jump into this chunk, so it is compiled to a
    /// runtime trap (U-ITER-FIX item 1(a): [`super::Compiler::emit_deopt_block_control_trap`])
    /// instead of corrupting this loop's patch list. This is what keeps
    /// `for (x in xs) { if (…) { break } }` sound: the guarded fast path
    /// splices the `break` inline (same function → real jump), while the
    /// never-taken fallback closure's copy becomes a loud runtime error —
    /// never silently swallowed — should it somehow execute.
    pub(super) func_depth: usize,
    /// Frame-local count established before this loop. Locals introduced by
    /// an inlined loop body are removed before each back-edge/exit so repeated
    /// iterations reuse the same activation slots.
    pub(super) base_num_locals: usize,
    /// Chunk indices of `break` jumps, backpatched to the loop-exit label.
    pub(super) break_jumps: Vec<usize>,
    /// Chunk indices of `continue` jumps, backpatched to the cursor-step label.
    pub(super) continue_jumps: Vec<usize>,
}

impl FunctionState {
    /// Creates an empty function-compilation state with an explicit [`ActivationReceiverMode`].
    pub(super) fn new(
        receiver_mode: ActivationReceiverMode,
        is_constructor: bool,
        has_source_self: bool,
        captures_source_self: bool,
        constructor_name: Option<String>,
    ) -> Self {
        let is_block = receiver_mode.is_block();
        FunctionState {
            chunk: Chunk::default(),
            locals: Vec::new(),
            scope_depth: 0,
            num_locals: 0,
            max_slots: 0,
            upvalues: Vec::new(),
            receiver_mode,
            is_constructor,
            constructor_name,
            is_block,
            has_source_self,
            captures_source_self,
            local_names: Vec::new(),
            active_virtual_products: std::collections::BTreeMap::new(),
            case_witness_scopes: Vec::new(),
            product_plan: super::product_opt::ProductFunctionPlan::default(),
            elided_rest_slots: std::collections::HashMap::new(),
            deferred_runtime_intrinsic_fallbacks: Vec::new(),
        }
    }
}
