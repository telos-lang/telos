//! The bytecode virtual machine: dispatch loop, call stack, and heap ownership.
//!
//! The [`VM`] owns exactly one [`Heap`] ([ADR-0009](../../../docs/adr/0009-handle-arena-heap.md)):
//! every class, instance, method, module, closure and string lives there and is
//! reached through a `Copy` [`ObjRef`] handle rather than an `Rc<RefCell<T>>`.
//! Values on the operand stack are `Copy` [`Value`]s
//! ([ADR-0010](../../../docs/adr/0010-tagged-value-enum.md)); call frames
//! ([`CallFrame`]) are `Copy` too, so the interpreter carries no borrow-panic
//! surface. Method lookup keys on signature symbols (`object-model.md` §3).

pub mod adt;
mod api;
pub mod associated;
pub(crate) mod attribute;
pub(crate) use attribute::RuntimeRepresentationId;
mod bootstrap;
pub mod console_intrinsic;
pub mod control;
pub mod data;
mod dispatch;
pub(crate) mod dispatch_world;
mod exactness;
pub mod execution_control;
pub mod expectation_observer;
pub(crate) mod fatal;
mod gc;
pub mod interception;
#[cfg(test)]
pub(crate) mod intrinsic_test_probe;
mod launch_context;
pub(crate) mod message;
mod output;
mod pattern_ops;
pub mod proxy;
pub(crate) mod rest_window;
pub(crate) mod retained_bilateral;
#[cfg(feature = "runtime-counters")]
pub mod runtime_counters;
pub(crate) mod runtime_intrinsic;
pub(crate) mod selector;
pub(crate) mod send;
mod storage_cell;
pub(crate) use send::FamilyInvocationKind;
pub mod walk;

use crate::heap::Object;
pub use launch_context::{EnvPolicy, ProgramLaunchContext};
pub use output::{BufferedOutput, HostEventSink, OutputHandle, RuntimeIo, RuntimeOutput, StderrOutput, StdoutOutput};

use crate::error::{PhResult, RuntimeError};
use crate::frame::{CallFrame, FrameToken};
use crate::heap::{ClassId, FiberStatus, Heap, ObjRef};
use crate::interner::{Interner, Symbol};
use crate::universe::Universe;
use crate::value::Value;
use indexmap::IndexMap;
use std::sync::{Arc, Weak};
use std::time::Instant;
use std::{collections::BTreeMap, collections::HashMap, collections::VecDeque};
use telos_common::range::SourceRange;
use telos_semantic::identity::CallableId;

/// Maximum depth of the `.telos` call-frame stack before
/// [`RuntimeError::DepthExceeded`].
///
/// Set well above Python's default of 1000 and Ruby's comparable ceiling, because
/// Telos's message-send idiom is frame-hungry — a `for` body already costs several
/// `.telos` frames per element, so a limit tuned for a C-style language would reject
/// ordinary code.
///
/// Raising this is *safe* in a way it is not for most interpreters: frames live in a
/// heap `Vec`, not on the Rust stack, so a higher ceiling cannot turn a clean error
/// into a segfault. CPython's `sys.setrecursionlimit` is a footgun precisely because
/// its frames still consume C stack; Telos's cannot. That is why this ceiling is
/// the generous one and [`MAX_NATIVE_REENTRY`] is not
/// ([PDR-0007](../../docs/decisions/0007-bounded-call-depth-and-native-reentrancy.md) §1).
pub const MAX_CALL_DEPTH: usize = 10_000;

/// Maximum nesting of re-entrant native `run_until` calls before
/// [`RuntimeError::DepthExceeded`].
///
/// Far below [`MAX_CALL_DEPTH`] because each native re-entry consumes a real
/// **Rust** stack frame. Overflowing that aborts the process — an abort
/// `catch_unwind` cannot intercept — so this ceiling is the one that must stay
/// conservative, and it is deliberately not user-adjustable (PDR-0007 §3).
///
/// **Measured, not guessed.** PDR-0007 originally proposed 200. On a standard 2 MiB
/// thread stack (what Rust gives test and spawned threads, as opposed to the main
/// thread's 8 MiB) that still aborts: 128 aborts, 64 and 32 survive. 32 is taken to
/// leave margin for deeper interpreter frames and for embedders with smaller stacks.
/// A ceiling that only holds on the main thread does not protect the resource it
/// exists to protect.
///
/// Reached through `send_dynamic`, `block_call`, and any primitive that drives the
/// dispatch loop to get a synchronous value back. Note a `doesNotUnderstand` chain
/// is *not* on this path — it pushes ordinary `.telos` frames and trips
/// [`MAX_CALL_DEPTH`] instead.
pub const MAX_NATIVE_REENTRY: usize = 32;

/// Maximum nesting of actual Rust native primitive activations.
pub const MAX_NATIVE_ACTIVATION_DEPTH: usize = 32;

/// Native installation path retained for API compatibility while descriptors
/// are the sole runtime primitive authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeInstallMode {
    /// Historical dual mode; now aliases descriptor-only installation.
    Dual,
    /// Install only distributed primitive descriptors.
    DescriptorOnly,
}

/// Lexical authority carried while a native method body is executing.
///
/// Native code has no bytecode frame of its own, so using only the caller's
/// frame would make a primitive method's private/protected sends appear to
/// originate from its caller. The context is pushed for the duration of the
/// native body and popped before any forwarded frame resumes.
#[derive(Debug, Clone)]
pub(crate) struct NativeMethodContext {
    /// Exact executable MethodObject whose native body is active.
    pub(crate) method: ObjRef,
    /// Lexical authority of the native method body itself.
    pub(crate) access_owner: Option<ClassId>,
    pub(crate) origin: crate::method::RuntimeAccessOrigin,
    /// Authority of the code that entered this native gateway.
    ///
    /// Gateway operations that forward to an explicit receiver use this
    /// instead of spending the primitive's own lexical authority.
    pub(crate) caller_access: Option<ClassId>,
    pub(crate) caller_origin: crate::method::RuntimeAccessOrigin,
    pub(crate) diagnostic: crate::error::NativeFrameIdentity,
    /// Generic substitutions selected for this exact call edge.
    pub(crate) type_environment: crate::typing::RuntimeTypeEnvironmentId,
    /// Exact native result site plus the initiating lexical environment.
    pub(crate) tuple_at_result: Option<(
        std::sync::Arc<crate::primitive::tuple::TupleAtCheckedResultRecipes>,
        crate::typing::RuntimeTypeEnvironmentId,
    )>,
    /// Conformance evidence selected for this exact call edge.
    pub(crate) conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    /// Unique identity of this live Rust native activation. VM frame indices
    /// may be truncated and reused while the native callback remains live.
    pub(crate) activation_id: u64,
}

/// Identity of a class: the module that declares it, plus its name.
///
/// Class *bindings* have always been module-scoped (`VM::define_global`
/// writes into the module object's own globals), but class *identity* was
/// keyed by bare name VM-wide, so two modules declaring the same class name
/// silently collapsed into one class
/// ([PDR-0001](../../../docs/decisions/0001-classes-are-closed.md)
/// ruling 1). This key restores the symmetry: since file = module
/// (ADR-0045), "same module" and "same file" are the same check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClassKey {
    /// The declaring module's [`ModuleObject`](crate::heap::ModuleObject) handle.
    pub module: ObjRef,
    /// The class's name, interned.
    pub name: Symbol,
}

/// Layout description for a compiled class (ADR-0011/ADR-0017).
#[derive(Debug, Clone)]
pub struct ClassLayout {
    pub name: Symbol,
    pub field_slots: IndexMap<Symbol, u16>,
    pub field_count: u16,
    /// Physical slots reserved by applications on this class. Inherited
    /// reservations keep their offsets in the declaring class's layout.
    pub hidden_attribute_slots: std::collections::BTreeMap<(telos_semantic::attribute_analysis::AttributeApplicationId, Box<str>), u16>,
    pub static_field_slots: IndexMap<Symbol, u16>,
    pub static_field_count: u16,
    /// Names of this class's own immutable fields, split by dispatch side for
    /// compiler write validation.
    pub immutable_instance_fields: std::collections::HashSet<Symbol>,
    pub immutable_static_fields: std::collections::HashSet<Symbol>,
    /// Physical immutable slots, flattened through the superclass layout.
    /// Runtime allocation uses these to seed private uninitialized sentinels.
    pub immutable_instance_slots: std::collections::HashSet<u16>,
    pub immutable_static_slots: std::collections::HashSet<u16>,
    /// Dispatch identities still requiring an implementation in this class.
    /// The boolean is `true` for class-side members and `false` for instance
    /// members.
    pub abstract_members: std::collections::HashSet<(bool, Symbol)>,
    /// Whether this class declaration permits source subclasses.
    pub is_base: bool,
    /// Whether the source class carries declaration-only Telos members.
    /// Such a class is an abstract contract and cannot be allocated directly.
    pub is_abstract: bool,
    /// Source range of the `class` declaration that produced this layout.
    ///
    /// Stored by U-CLASSNS, consumed by
    /// [`U-CLASSCLOSE`](../../../docs/forge/units/U-CLASSCLOSE/implementation-spec.md):
    /// PDR-0001 ruling 2's `X is already defined` diagnostic carries **both**
    /// spans, and the *first* declaration's location is otherwise unrecoverable —
    /// no sibling map records it. Dead until unit B lands; that is intentional,
    /// so the struct rewrite happens once.
    pub declared_at: SourceRange,
}

/// Direct runtime roots for Universe and entry modules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeRoots {
    /// Bootstrapped Universe root module handle.
    pub universe: ObjRef,
    /// Program entry module handle, if known.
    pub entry: Option<ObjRef>,
}

/// Key for `VM::dynamic_selector_cache` (`P09`), avoiding selector string
/// encode->decode round-trips on repeated dynamic `InvokePack` calls.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct DynamicSelectorKey {
    pub(crate) base: Symbol,
    pub(crate) kind: crate::bytecode::PackSendKind,
    pub(crate) positionals: u16,
    pub(crate) labels: crate::method::SmallLabelSlice,
}

/// A terminal scheduler-owned Fiber failure that has no completion observer.
///
/// The record owns both handles needed for later diagnostic reporting. Keeping
/// the captured error beside the Fiber avoids relying on a terminal Fiber's
/// other reachability after the scheduler has consumed it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct UnhandledSchedulerFailure {
    /// Monotonic identity used to delimit a root-await scheduler drive window.
    pub(crate) seq: u64,
    /// Failed scheduler-owned Fiber.
    pub(crate) fiber: ObjRef,
    /// Surface Error captured at the Fiber floor.
    pub(crate) error: Value,
}

/// Late-bound VM-owned identities required by language semantics. These are
/// populated only after the universe sources have materialized their canonical
/// singleton/class values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticRoots {
    /// Canonical `Ellipsis.instance` value.
    pub ellipsis: Value,
    /// Runtime class object for `Ordering`.
    pub ordering_class: ClassId,
}

/// Bootstrap census separating complete Universe discovery from runtime work.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UniverseBootstrapMeasurement {
    /// Number of parsed canonical Universe units retained for discovery.
    pub discovered_units: usize,
    /// Number of units reachable from the Universe root through canonical imports.
    pub root_reachable_units: usize,
    /// Number of units whose source bodies bootstrap executed.
    pub executed_units: usize,
}

/// One bilateral operator dispatch's retained immutable behavior world.
///
/// Bilateral preference, direct/reflected candidate lookup, and fallback are
/// one language dispatch operation spread across several bytecodes. The lease
/// is fiber-owned because a candidate may yield; the running fiber mirrors it
/// in `VM` exactly like its frames/control stack. Child frames do not inherit
/// the lease as send authority: only the owning frame token and source range
/// may reuse it.
#[derive(Clone, Debug)]
pub(crate) struct BilateralDispatchWorldLease {
    pub(crate) owner: FrameToken,
    pub(crate) source_range: SourceRange,
    world: Arc<dispatch_world::DispatchWorld>,
}

impl BilateralDispatchWorldLease {
    pub(crate) fn new(owner: FrameToken, source_range: SourceRange, world: Arc<dispatch_world::DispatchWorld>) -> Self {
        Self { owner, source_range, world }
    }

    pub(crate) fn world_arc(&self) -> &Arc<dispatch_world::DispatchWorld> {
        &self.world
    }

    pub(crate) fn trace_handles(&self, push: &mut impl FnMut(ObjRef)) {
        self.world.trace_handles(push);
    }
}

/// The bytecode virtual machine: owns the [`Heap`], the operand stack, and the
/// call stack, and drives dispatch.
///
/// See the module docs for the ownership model
/// ([ADR-0009](../../../docs/adr/0009-handle-arena-heap.md)).
pub struct VM {
    /// The single object heap; all class/instance/method/module/closure/string
    /// storage lives here, keyed by [`ObjRef`].
    pub heap: Heap,
    /// The active call stack, innermost frame last. [`CallFrame`] is `Copy`.
    ///
    /// This is the **live mirror** of the currently-[`Object::Fiber`]-running
    /// fiber's own `frames` buffer ([`crate::heap::FiberObject`],
    /// [ADR-0030](../../../docs/adr/0030-fibers-and-futures-cooperative-concurrency.md)
    /// §3, D-FIB-4): while [`Self::current`] runs, its state lives here; a
    /// fiber switch stores this back into the parking fiber and loads the
    /// resuming fiber's state in, an O(1) pointer-free copy (a `Vec` swap).
    pub(crate) frames: Vec<CallFrame>,
    /// The operand stack of `Copy` [`Value`]s — the live mirror of
    /// [`Self::current`]'s stack, mirroring [`Self::frames`] (see its doc).
    pub(crate) stack: Vec<Value>,
    /// Active VM-owned control continuations and pending transfers — live mirror
    /// of `Self::current`'s control stack.
    pub control_stack: control::ControlStack,
    /// The currently-running [`crate::heap::Object::Fiber`]
    /// ([ADR-0030](../../../docs/adr/0030-fibers-and-futures-cooperative-concurrency.md)
    /// §2–§3). [`Self::frames`]/[`Self::stack`]/[`Self::open_upvalues`] are its
    /// live state; a parked (non-current) fiber holds its own state in its
    /// [`crate::heap::FiberObject`] fields instead. Initialized in [`VM::new_kernel`]
    /// to a fresh **root** fiber ([`crate::heap::FiberObject::root`]) that
    /// wraps the whole program — every VM has always run "inside a fiber",
    /// this just makes it addressable. `Object::Fiber` is not reached through
    /// any new `Value` arm (D2); this handle is the VM's own bookkeeping.
    pub(crate) current: ObjRef,
    /// Handle of the root fiber created at bootstrap.
    pub(crate) root_fiber: ObjRef,
    /// Set by a fiber-switch primitive (`fiber_call`/`fiber_try`/
    /// `fiber_yield`) just before it returns, to tell
    /// [`Self::call_method`]'s `Primitive` arm that [`Self::frames`]/
    /// [`Self::stack`] were already repointed to a **different** fiber and
    /// the ordinary post-call stack reconciliation (the `frames.len()`
    /// heuristic) must be skipped — the **typed switch signal**
    /// ([ADR-0030](../../../docs/adr/0030-fibers-and-futures-cooperative-concurrency.md)
    /// §5, D5), replacing that heuristic rather than reusing it. Cleared by
    /// the arm that consumes it. See D-FIB-5: this flag is the "VM flag"
    /// alternative to threading a typed return through every `PrimitiveFn`
    /// (which would touch all ~70 existing primitives) — explicitly sanctioned
    /// by the implementation spec as the pragmatic choice.
    pub(crate) switch_pending: bool,
    /// Nesting depth of **re-entrant native `run_until`** calls currently on
    /// the real Rust call stack (`block_call`, [`Self::send_dynamic`],
    /// [`Self::invoke_method_object`] — every native primitive that
    /// recursively drives the dispatch loop to get a synchronous [`Value`]
    /// back). A fiber switch is legal **only** at depth 0 (ADR-0030 §4's
    /// restricted Option A): a nested re-entrant call's `base_frames` is
    /// computed against the *currently* running fiber's frame count, and a
    /// switch swaps that vector out from under it, so any depth `>0` switch
    /// would corrupt the enclosing re-entrant call's own drain condition.
    /// `Fiber#yield`'s restricted-yield guard and `Fiber#call`/`#try`'s
    /// resume gate both check this against 0.
    pub(crate) native_reentry_depth: usize,
    /// Nesting depth of active Rust native primitive bodies. This is separate
    /// from `native_reentry_depth`, which protects recursive interpreter entry
    /// and fiber switching.
    pub(crate) native_activation_depth: usize,
    /// Native activation depth at which a bilateral operator candidate is
    /// running. Set only by the candidate invocation boundary for the one
    /// native call it makes; a [`crate::error::PhError::NativeDecline`]
    /// escaping a native body at exactly this depth is a private probe
    /// decline, and at any other depth an ordinary `Unsupported::Member`.
    pub(crate) native_candidate_boundary: Option<usize>,
    /// Terminal-state authority for fatal faults ([`fatal`]).
    pub(crate) lifecycle: fatal::VmLifecycle,
    /// Probe armed by `ArmBilateralCandidate` for the next source frame push.
    pub(crate) pending_candidate_probe: Option<control::PendingCandidateProbe>,
    /// Immutable behavior world retained by the current fiber's active
    /// bilateral operator dispatch, if any. Parked fibers store this alongside
    /// their frames/control stack.
    pub(crate) bilateral_dispatch_world: Option<BilateralDispatchWorldLease>,
    /// Active lazy hidden-slot initializations keyed by `(receiver_object, slot)`.
    pub(crate) initializing_hidden_slots: std::collections::HashSet<attribute::HiddenSlotInitializationKey>,
    /// Nesting depth of a compiler-emitted internal helper send currently
    /// being authorized. This is nonzero for the single dispatch operation
    /// only; called code never inherits it as ambient authority.
    pub compiler_internal_dispatch_depth: usize,
    /// Stackable lexical contexts for active native primitive bodies.
    pub(crate) native_method_contexts: Vec<NativeMethodContext>,
    /// The native activation that started each active nested bytecode drive.
    /// A `None` owner denotes a host-initiated drive without a native caller.
    pub(crate) native_reentry_owners: Vec<Option<u64>>,
    pub(crate) next_native_activation_id: u64,
    // Ceilings for both counters live at module scope — see `MAX_CALL_DEPTH` and
    // `MAX_NATIVE_REENTRY` below.
    /// Registered runtime modules keyed by semantic identity.
    pub module_registry: crate::modules::ModuleRegistry,
    /// Runtime typing registry for loaded metadata pools and descriptors.
    pub typing_registry: crate::typing::RuntimeTypingRegistry,
    /// Metadata pool awaiting post-initialization binding to non-Universe classes.
    pub(crate) pending_metadata_pool: Option<(crate::typing::MetadataPoolId, Arc<telos_type_meta::SemanticMetadataBundle>)>,
    /// Project identity context retained while non-Universe metadata bindings are pending.
    pub(crate) pending_metadata_project_universe: Option<Arc<telos_modules::ProjectUniverse>>,
    /// Typed-route lowering of each non-Universe module, retained while
    /// metadata bindings are pending so a route arm reached during its own
    /// module's initializer can bind its callable metadata on demand.
    pub(crate) pending_route_arm_lowering: std::collections::BTreeMap<telos_modules::ModuleId, Arc<crate::modules::semantic_lowering::ModuleLoweringSemantics>>,
    /// Interned generic substitutions used to instantiate runtime type recipes.
    pub runtime_type_environments: crate::typing::RuntimeTypeEnvironmentRegistry,
    /// Interned executable conformance environments selected by semantics.
    pub runtime_conformance_environments: crate::typing::RuntimeConformanceEnvironmentRegistry,
    /// Interned existential conformance evidence bundles.
    pub runtime_existential_evidence: crate::typing::conformance_environment::RuntimeExistentialEvidenceRegistry,
    /// Installed physical storage representations (`@Rep` using `StorageRepresentation<T>`).
    pub(crate) storage_representations: attribute::RepresentationRuntimeRegistry,
    /// Executable semantic methods that are intentionally absent from target
    /// class dictionaries: conformance witnesses, trait defaults, and proven
    /// conditional inherent members. Keyed by canonical callable identity and
    /// rooted by the VM for the lifetime of the executable program.
    pub(crate) detached_method_objects: HashMap<CallableId, ObjRef>,
    /// Fast lookup from `(defining_module, class_name)` to a `Display::format(_)`
    /// conformance witness callable identity rooted in `detached_method_objects`.
    pub(crate) display_witness_callables: HashMap<(Option<telos_modules::ModuleId>, String), CallableId>,
    /// Fast lookup from `(defining_module, class_name)` to a `Debug::debugFormat(_)`
    /// conformance witness callable identity rooted in `detached_method_objects`.
    pub(crate) debug_witness_callables: HashMap<(Option<telos_modules::ModuleId>, String), CallableId>,
    /// VM-owned overlay arena used for instantiated runtime type products.
    pub runtime_typing_context: crate::typing::TypingContextData,
    /// Direct runtime roots for Universe and entry modules.
    pub runtime_roots: Option<RuntimeRoots>,
    /// Source/bootstrap census captured during VM construction.
    pub(crate) universe_bootstrap_measurement: UniverseBootstrapMeasurement,
    /// Opt-in timing of construction phases used by corpus-test instrumentation.
    #[cfg(any(test, feature = "test-timings"))]
    pub(crate) bootstrap_timing: crate::instrumentation::VmBootstrapTiming,
    /// Set of modules with privileged Universe status.
    pub privileged_modules: std::collections::HashSet<ObjRef>,
    /// Canonical source-derived semantic values, absent below full Universe
    /// bootstrap.
    pub semantic_roots: Option<SemanticRoots>,
    /// Exact host intrinsic receipt lease for this loaded Universe, if admitted.
    pub(crate) artifact_intrinsic_authority: Option<telos_semantic::runtime_intrinsic::VerifiedArtifactIntrinsicAuthority>,
    /// Opt-in host runtime observer for TelosDoc `@expect.*` verification.
    pub expectation_observer: Option<expectation_observer::ExpectationObserver>,

    /// Named classes by identity [`ClassKey`], each a [`ClassId`] handle.
    pub classes: HashMap<ClassKey, ClassId>,
    /// Validated executable classes allocated before their initializer bytecode
    /// runs so portable semantic recipes can resolve exact nominal identity.
    /// Entries are one-shot: only the defining artifact `Class`/Enum/Data
    /// operation may consume them, with an exact superclass check.
    pub(crate) artifact_preallocated_classes: HashMap<ClassKey, ClassId>,
    /// Kernel class names reserved to the Universe package (PDR-0001 ruling
    /// 3, U-CLASSCLOSE §4): exactly the names `VM::bind_primordial_universe`'s
    /// `add_class!` macro binds — the Rust-installed primitives (`Object`,
    /// `List`, `Number`, `Error`, …), **not** every class `core.telos` itself
    /// goes on to declare in `.telos` (`ArgumentError`, `PreconditionError`,
    /// and friends are ordinary core-library classes, module-scoped like
    /// any other — subclassing or shadowing them from a non-core module is
    /// not the trap this ruling guards against, since they carry no
    /// literal-bound [`ClassId`] the way the primitives do).
    ///
    /// Populated by `add_class!` itself as each primitive installs, so this
    /// can never drift from what bootstrap actually binds — no hand-copied
    /// list, and no need to touch this comment when a primitive is added or
    /// removed.
    pub kernel_class_names: std::collections::HashSet<Symbol>,
    /// Canonical slots backing prelude names in their owning Universe modules.
    pub prelude_bindings: HashMap<Symbol, crate::modules::BindingRef>,
    /// Canonical source-visible variant aliases retained as semantic targets.
    pub prelude_variant_bindings: HashMap<Symbol, telos_semantic::identity::VariantId>,
    /// The symbol interner backing selectors, names and string identity.
    pub interner: Interner,
    /// Canonical reflection object cache.
    pub reflection_cache: crate::modules::ReflectionCache,
    /// VM start time, used for `System` timing primitives.
    pub start_time: Instant,
    /// Rust-only timezone database snapshot and named-zone cache. This adapter
    /// stores no guest handles and is classified as non-root by GC.
    pub(crate) timezone_adapter: crate::timezone::TimeZoneAdapter,
    /// Fixture/embedding-local destination for Telos-visible stdout/stderr.
    pub(crate) io: RuntimeIo,
    /// Host-provided string variables readable through `System.hostVariable(_)`.
    /// Embedders such as Archon set these before running; guest code can only read.
    pub(crate) host_variables: std::collections::BTreeMap<String, String>,
    /// Immutable per-run program argv supplied by the embedding host.
    pub(crate) launch_context: ProgramLaunchContext,
    /// Optional embedder sink for `System.hostEmit(_, _)`; absent means no channel.
    pub(crate) host_event_sink: Option<Box<dyn HostEventSink>>,
    /// The kernel: handles to the bootstrapped core classes.
    pub universe: Universe,
    /// Monotonically-assigned generation counter for frame tokens.
    pub(crate) next_frame_generation: u64,
    /// Monotonic counter handing out [`crate::heap::FiberObject::seq`] display ids
    /// to newly spawned fibers (traceback implementation spec §6). The root
    /// fiber's `seq` is hardcoded to `1` in
    /// [`crate::heap::FiberObject::root`], so this counter starts at `2` — the
    /// first `Fiber(...)`/`System.schedule` spawn gets the next id, and every
    /// rendered surface (traceback fiber chains, the fiber-switch log, the JSON
    /// trace stream) uses `seq` rather than the recyclable `ObjRef` handle.
    pub(crate) next_fiber_seq: u32,
    /// One source location, shared by repeated spawns from a hot call site.
    pub(crate) fiber_spawn_line: crate::primitive::fiber::SpawnLine,
    /// Global version counter for inline-cache invalidation.
    ///
    /// Incremented whenever a method is added or replaced on any class.
    /// Each monomorphic inline cache records the `world_version` at the time
    /// its entry was populated; if `world_version` changes, the cache entry
    /// is discarded and the method lookup is re-run (ADR-FUTURE: inline cache).
    pub(crate) world_version: u64,
    /// Immutable behavior snapshot published with `world_version`.
    ///
    /// Local exact/rest method bindings and typed-route arm membership live
    /// here. The current fixed-universe paper scope keeps superclass links in
    /// the heap; behavior lookup reads class-local rows from this snapshot.
    pub(crate) dispatch_world: Arc<dispatch_world::DispatchWorld>,
    /// Historical worlds that were current when a publication occurred while
    /// another Arc lease still existed. Weak references do not retain the world
    /// contents after the last send/fiber lease drops; GC upgrades live entries
    /// only long enough to trace their retained method/route handles.
    pub(crate) retired_dispatch_worlds: Vec<Weak<dispatch_world::DispatchWorld>>,
    /// Weak publication dependencies owned by live pattern Family values.
    pub(crate) family_publication_leases: Vec<Weak<crate::heap::PatternFamilyPublicationLease>>,
    /// Live **open** upvalue cells keyed by absolute value-stack index.
    ///
    /// Realizes the Lua-style shared-cell rule
    /// ([ADR-0013](../../../docs/adr/0013-block-closure-upvalues.md)): every
    /// closure capturing the same live local shares one cell here, so mutation
    /// is shared while the slot is on the stack. On frame/scope exit the cell is
    /// promoted to [`Upvalue::Closed`] and removed from this map.
    pub(crate) open_upvalues: BTreeMap<usize, ObjRef>,
    /// FIFO of scheduled-but-not-yet-run fibers ([`crate::primitive::system::system_schedule`]).
    ///
    /// Populated by `System.schedule(_)`; drained by the root-drive pump
    /// ([`VM::run`]) and by any `.telos`-level pump loop (`System.runScheduled`,
    /// `core.telos`) via the internal scheduler dequeue primitive. A
    /// fiber in this queue has never been resumed
    /// (`FiberObject::started == false`) — draining it resumes it as a fresh
    /// entry call, exactly like `Fiber#call`'s first-resume path
    /// (`primitive/fiber.rs` `fiber_resume`).
    pub(crate) ready_queue: VecDeque<ObjRef>,
    /// Active scheduler driver fibers awaiting completion of a scheduled step.
    pub(crate) scheduler_drivers: Vec<ObjRef>,
    /// Terminal scheduler-owned failures that have no completion observer.
    pub(crate) unhandled_scheduler_failures: VecDeque<UnhandledSchedulerFailure>,
    /// Sequence assigned to the next unhandled scheduler failure.
    pub(crate) next_scheduler_failure_seq: u64,
    /// Handles a native primitive holds in a Rust local across a **re-entrant
    /// call**, kept reachable for the collector ([ADR-0050](../../../docs/adr/accepted/0050-non-moving-mark-sweep-collector.md) §7).
    ///
    /// The `wrenPushRoot`/`luaL_ref` escape hatch. [`VM::stack`] and
    /// [`VM::frames`] are the complete root truth only for values the
    /// *interpreter* holds; a value living solely in a Rust local of a native
    /// primitive is reachable from nothing. That is safe while the primitive
    /// merely allocates (Invariant L: `Heap::alloc` latches, never collects),
    /// but **not** while it re-enters the interpreter — the back-edge safepoint
    /// inside that re-entrant call collects, and a value held only in Rust is
    /// swept out from under its holder.
    ///
    /// Push before the re-entrant call, pop after it returns, on every path.
    /// See [`VM::push_temp_root`].
    pub(crate) temp_roots: Vec<ObjRef>,
    /// Registered class layouts for slot mapping.
    pub field_layouts: HashMap<ClassKey, ClassLayout>,
    /// Compile-time superclass edges: a class (by [`ClassKey`]) mapped
    /// to the [`ClassKey`] of its `extends` superclass.
    ///
    /// Populated by the compiler as each `class B is A { … }` is lowered
    /// (the superclass is required to be defined earlier in the same pass, so
    /// the edge is always known here). Only user classes appear; the implicit
    /// `Object` root is absent (chain-walks terminate there).
    pub class_parents: HashMap<ClassKey, ClassKey>,
    /// Classes (by [`ClassKey`]) declared `@sealed` (U-ANNOT-LAYOUT §3.4,
    /// `annotations-data.md` §"`@sealed`"), mapped to the compiling
    /// [`ModuleObject`](crate::heap::ModuleObject) handle (`ObjRef`) whose
    /// `Compiler::compile` call declared them — the "compile-unit-scoped"
    /// tracking table `@sealed`'s per-unit closed-world check needs (its own
    /// section: "the compiler finishes processing the compilation unit...
    /// no further subclass may be declared").
    ///
    /// A module `ObjRef` is a natural, already-unique-per-compile-unit
    /// identifier — a fresh compiler is constructed for
    /// every top-level `.telos` file compile (including every `import`-loaded
    /// module, so two classes sharing a module handle were declared in the
    /// same unit, and two sharing a
    /// name but different module handles were not. Checked at *subclass*
    /// compile time (`compiler::lib::class_decl::Compiler::compile_class`),
    /// immediately after the subclass's superclass is resolved — the
    /// existing single-pass top-down discipline (a superclass must already
    /// be defined earlier in its own unit, U-INH) guarantees a sealed
    /// class's entry here is always populated before any of its same-unit
    /// subclasses compile, so an immediate check is equivalent to (and
    /// simpler than) deferring to a dedicated end-of-unit pass.
    pub sealed_classes: HashMap<ClassKey, ObjRef>,
    /// Live mirror of [`Self::current`]'s
    /// [`FiberObject::checking`](crate::heap::FiberObject::checking) — the
    /// identity set of receivers currently under `@invariant`
    /// re-entrancy-guard checking (U-ANNOT-CONTRACTS,
    /// [ADR-0052](../../../docs/adr/0052-invariant-reentrancy-scope-and-layout-confined-decorator-state.md)
    /// Fix 1). Mutated only by the native `__invariantEnter`/
    /// `__invariantExit` primitives on `Object`; swapped with the parking/
    /// resuming fiber's own `checking` set alongside `frames`/`stack`/
    /// `open_upvalues` on every fiber switch (`primitive/fiber.rs`
    /// `store_live_into`/`load_live_from`).
    pub(crate) checking: std::collections::HashSet<ObjRef>,
    /// The active contract [`CompileMode`](crate::compiler::attributes::CompileMode)
    /// (U-ANNOT-CONTRACTS plan §3.6), selected by the `telos` CLI's
    /// `--release`/`--unchecked` flags (default `Debug`) and read by
    /// `Compiler::compile_class` (`compiler::lib`) when it builds each
    /// class's [`crate::compiler::attributes::ExpandCtx`].
    pub compile_mode: crate::compiler::attributes::CompileMode,
    /// Mirrors the CLI's `--strip-contract-metadata` flag: forces reflectable
    /// contract metadata (`MethodObject::contracts`, plan §3.5) to be stripped
    /// even in `Release` mode, where it is retained by default. Has no effect
    /// in `Unchecked` mode, where metadata is already stripped by default
    /// (plan §3.6's table) — never coupled to [`Self::compile_mode`] beyond
    /// this one opt-in-to-stripping override.
    pub strip_contract_metadata: bool,
    /// Whether the active compilation/execution unit is a whole file or a single REPL cell.
    pub unit_kind: crate::compiler::lib::UnitKind,
    /// Show core library frames in tracebacks.
    pub trace_core: bool,
    /// Maximum number of frames per guest occurrence. Zero keeps the origin only.
    pub diagnostic_frame_limit: usize,
    /// Whether tracebacks should render as JSON.
    pub trace_format_json: bool,
    /// Whether to trace fiber switch events.
    pub trace_fibers: bool,
    /// Generation-tagged resource table.
    pub resources: crate::resource::ResourceTable,
    /// Whether unclosed resources at VM teardown produce an exit failure.
    pub strict_resources: bool,
    /// Phase-1 reactor managing timers, worker pool, and external completions.
    pub reactor: crate::reactor::Reactor,
    /// Maximum octets in a single source-requested `Bytes(...)` allocation.
    /// Separate from numeric budgets; embedders may lower or raise this limit.
    pub max_byte_buffer_len: usize,
    /// Numeric budget/resource policy.
    pub numeric_policy: crate::value::NumericPolicy,
    /// Runtime ADT registry for enums and variants.
    pub adt_registry: crate::adt::RuntimeAdtRegistry,
    /// Runtime data registry for data descriptors.
    pub data_registry: crate::data::RuntimeDataRegistry,
    /// Generated proxy types, keyed by every input that shapes their stubs
    /// (INT-STUB-PER-ROUTE). Target identity is never part of the key.
    pub(crate) proxy_types: HashMap<proxy::ProxyTypeKey, ClassId>,
    /// Interception identities, the active continuation stack, escaped-
    /// continuation dependencies and the optional schema-3 trace.
    pub(crate) interception_state: interception::InterceptionRuntimeState,
    /// Product shape registry for Tuple and Record shapes (LANG005.C1.P3).
    pub product_shapes: crate::product::ProductShapeRegistry,
    /// Anonymous product descriptor registry (LANG005.C1.P3).
    pub anonymous_product_descriptors: crate::product::RuntimeAnonymousProductDescriptorRegistry,
    /// GC-weak cache of materialized `MetadataTupleObject` elements keyed by `(sequence.uid, abs_index)`.
    pub(crate) metadata_element_cache: HashMap<(u64, u32), Value>,
    /// Weak keys include the heap generation. A collected object releases
    /// its entry but its display number is never assigned again.
    pub(crate) observation_ids: HashMap<ObjRef, i64>,
    last_observation_id: i64,
    /// Bounded cache mapping dynamic pack call shapes to interned selector symbols (`P09`).
    pub(crate) dynamic_selector_cache: HashMap<DynamicSelectorKey, Symbol>,
    /// Active virtual rest-parameter windows keyed by `CallFrame::generation` (`P08`).
    pub(crate) rest_windows: Vec<rest_window::ActiveRestWindow>,
    /// Product optimization mode seam (LANG005.C1.P2).
    pub product_optimization_mode: crate::compiler::lib::product_opt::ProductOptimizationMode,
    /// Optional cooperative execution budget / cancellation control installed by an embedder.
    pub(crate) execution_control: Option<execution_control::ExecutionControl>,
    /// Bounded free-list for recycling fiber stacks/frames to avoid
    /// allocations (U-GC step 5, `fiber-pool` feature). Measured net
    /// negative in whole-process A/B benchmarking (perf-log, 2026-07-14);
    /// gated off by default, kept for future re-measurement.
    #[cfg(feature = "fiber-pool")]
    pub(crate) fiber_pool: Vec<(Vec<Value>, Vec<CallFrame>)>,
    /// Deterministic VM-local runtime attribution counters (`RTO-001`).
    #[cfg(feature = "runtime-counters")]
    pub runtime_counters: runtime_counters::RuntimeCounters,
}

impl VM {
    /// Returns the compiled detached method object for a callable, if present.
    pub fn detached_method(&self, callable: &CallableId) -> Option<ObjRef> {
        self.detached_method_objects.get(callable).copied()
    }
    /// Unwraps an existential carrier value to its underlying semantic value.
    pub fn unwrap_existential(&self, mut value: Value) -> Value {
        while let Some(carrier_ref) = value.as_existential() {
            match self.heap.get(carrier_ref) {
                crate::heap::Object::Existential(carrier) => {
                    value = carrier.underlying;
                }
                _ => break,
            }
        }
        value
    }

    /// Borrows the existential carrier object for a value, if it is an existential.
    pub fn existential_carrier(&self, value: Value) -> Option<&crate::heap::ExistentialCarrierObject> {
        let carrier_ref = value.as_existential()?;
        match self.heap.get(carrier_ref) {
            crate::heap::Object::Existential(carrier) => Some(carrier),
            _ => None,
        }
    }

    /// Returns the underlying semantic value (unwrapping any existential carrier).
    pub fn semantic_value(&self, value: Value) -> Value {
        self.unwrap_existential(value)
    }

    /// Atomically reserves an unowned runnable fiber for the scheduler.
    /// `FiberObject::status` is the admission source of truth; the queue is
    /// only the FIFO storage for already-reserved work.
    pub(crate) fn enqueue_unowned_fiber(&mut self, fiber: ObjRef) -> PhResult<()> {
        let status = self.heap.fiber(fiber).status;
        match status {
            FiberStatus::New => {
                // The scheduler always supplies zero entry arguments. Reject
                // an incompatible entry before reserving it: discovering this
                // only at dequeue would raise in the driver and strand healthy
                // siblings (and leave this Fiber permanently Queued).
                if !self.heap.fiber(fiber).started {
                    let entry = self.heap.fiber(fiber).entry.expect("unstarted fiber has an entry");
                    let (closure, _) = crate::primitive::block::resolve_callable(self, &Value::obj(entry))?;
                    let shape = &self.heap.closure(closure).callable.parameter_shape;
                    if !shape.accepts(&crate::parameters::ArgumentShape::positional(0)) {
                        return Err(RuntimeError::Arity {
                            signature: "scheduler",
                            expected: shape.fixed_positionals,
                            found: 0,
                        }
                        .into());
                    }
                }
                self.heap.fiber_mut(fiber).status = FiberStatus::Queued;
                self.ready_queue.push_back(fiber);
                Ok(())
            }
            FiberStatus::Yielded => Err(RuntimeError::NotAllowed("cannot schedule a yielded fiber".to_string()).into()),
            FiberStatus::Queued => Err(RuntimeError::NotAllowed("fiber is already queued".to_string()).into()),
            FiberStatus::Parked(_) => Err(RuntimeError::NotAllowed("fiber is parked on a Future".to_string()).into()),
            FiberStatus::Running => Err(RuntimeError::NotAllowed("fiber is already running".to_string()).into()),
            FiberStatus::BlockedOnChild => Err(RuntimeError::NotAllowed("fiber is blocked on a child".to_string()).into()),
            FiberStatus::Done | FiberStatus::Failed => Err(RuntimeError::NotAllowed("cannot schedule a finished fiber".to_string()).into()),
        }
    }

    /// Pops the next valid scheduler-owned fiber in FIFO order. Stale queue
    /// entries are defensive noise: they are skipped without scanning the
    /// queue or affecting unrelated ready work.
    pub(crate) fn pop_next_queued(&mut self) -> Option<ObjRef> {
        while let Some(fiber) = self.ready_queue.pop_front() {
            if self.heap.fiber(fiber).status == FiberStatus::Queued {
                return Some(fiber);
            }
        }
        None
    }

    /// Returns the sequence boundary for a root Future-await scheduler drive.
    pub(crate) fn scheduler_failure_cursor(&self) -> u64 {
        self.next_scheduler_failure_seq
    }

    /// Retains an unowned scheduler failure until a safe reporting boundary.
    pub(crate) fn record_unhandled_scheduler_failure(&mut self, fiber: ObjRef, error: Value) {
        let seq = self.next_scheduler_failure_seq;
        self.next_scheduler_failure_seq = self.next_scheduler_failure_seq.wrapping_add(1);
        self.unhandled_scheduler_failures.push_back(UnhandledSchedulerFailure { seq, fiber, error });
    }

    /// Renders a captured surface Error without re-entering the dispatch loop.
    fn render_unhandled_scheduler_error(&mut self, error: Value) -> String {
        crate::primitive::error::error_message(self, &error, &[])
            .map(|message| message.to_string(self))
            .unwrap_or_else(|_| error.to_string(self))
    }

    /// Writes one or more detached scheduler failures through the VM output
    /// sink. This is called only at a safe scheduler/root boundary.
    fn write_unhandled_scheduler_failures(&mut self, failures: &[UnhandledSchedulerFailure]) -> PhResult<()> {
        if failures.is_empty() {
            return Ok(());
        }

        let mut output = String::new();
        for failure in failures {
            output.push_str("Unhandled scheduled Fiber failure:\n");
            output.push_str(&self.render_unhandled_scheduler_error(failure.error));
            output.push('\n');
        }
        self.write_stderr(output.as_bytes())?;
        self.flush_stderr()
    }

    /// Consumes and reports all currently pending detached scheduler failures.
    pub(crate) fn report_unhandled_scheduler_failures(&mut self) -> PhResult<usize> {
        let failures = self.unhandled_scheduler_failures.drain(..).collect::<Vec<_>>();
        let count = failures.len();
        self.write_unhandled_scheduler_failures(&failures)?;
        Ok(count)
    }

    /// Consumes failures produced since `cursor` for a root-await diagnostic.
    /// Older pending failures are still reported, but are not attributed to the
    /// current await drive window.
    pub(crate) fn take_unhandled_scheduler_failures_since(&mut self, cursor: u64) -> PhResult<Option<String>> {
        let failures = self.unhandled_scheduler_failures.drain(..).collect::<Vec<_>>();
        let (older, current): (Vec<_>, Vec<_>) = failures.into_iter().partition(|failure| failure.seq < cursor);
        self.write_unhandled_scheduler_failures(&older)?;
        if current.is_empty() {
            return Ok(None);
        }

        let count = current.len();
        let mut summary = if count == 1 {
            "1 scheduled computation failed while this await was driving the scheduler:\n".to_owned()
        } else {
            format!("{count} scheduled computations failed while this await was driving the scheduler:\n")
        };
        for (index, failure) in current.iter().enumerate() {
            if index > 0 {
                summary.push('\n');
            }
            summary.push_str(&self.render_unhandled_scheduler_error(failure.error));
        }
        Ok(Some(summary))
    }

    /// Atomically consumes an exact Future park ticket and admits the parked
    /// fiber to the scheduler. Mismatched, duplicate, and terminal wakes are
    /// harmless stale waiter cleanup and therefore return `false`.
    pub(crate) fn wake_parked_fiber(&mut self, fiber: ObjRef, generation: i64) -> bool {
        if self.heap.fiber(fiber).status != FiberStatus::Parked(generation) {
            return false;
        }
        self.heap.fiber_mut(fiber).status = FiberStatus::Queued;
        self.ready_queue.push_back(fiber);
        true
    }

    /// Resumes a queued fiber as executor-driven work.
    /// Does NOT create or alter the fiber's `consumer`.
    pub(crate) fn resume_queued_fiber(&mut self, callee_ref: ObjRef) -> PhResult<()> {
        let callee = self.heap.fiber(callee_ref);
        if !callee.started {
            let entry = callee.entry.expect("non-root fiber always has an entry");
            let call = crate::primitive::fiber::FiberEntry::prepare(self, entry, &[], "scheduler")?;
            self.frames.clear();
            self.stack.clear();
            self.open_upvalues.clear();
            self.clear_control_stack_revoking_cells();
            self.checking.clear();
            call.install(self)?;
        } else {
            let slot = crate::primitive::fiber::load_live_from(self, callee_ref);
            self.stack.truncate(slot);
            self.stack.push(Value::nil());
        }

        let callee = self.heap.fiber_mut(callee_ref);
        callee.started = true;
        callee.status = FiberStatus::Running;
        callee.floor_depth = self.native_reentry_depth;
        crate::vm_counter!(self, frame.fiber_switches);
        self.current = callee_ref;
        self.switch_pending = true;
        Ok(())
    }

    /// The host pump has proved quiescence. Resume inside the original
    /// await so its handler can detach the registration and raise through
    /// the manual call/try chain. This is never a successful wake.
    pub(crate) fn restore_quiescent_wait(&mut self, leaf: ObjRef) {
        debug_assert!(matches!(self.heap.fiber(leaf).status, FiberStatus::Parked(_)));
        let slot = self.heap.fiber(leaf).resume_slot;
        self.heap.fiber_mut(leaf).status = FiberStatus::Running;
        crate::primitive::fiber::load_live_from(self, leaf);
        self.stack.truncate(slot);
        self.stack.push(self.none_value());
        self.current = leaf;
        crate::vm_counter!(self, frame.fiber_switches);
    }

    /// Finds a parked leaf fiber that blocks the root fiber via an active coroutine consumer chain.
    pub(crate) fn find_root_blocking_parked_leaf(&self) -> Option<ObjRef> {
        let root_ref = self.root_fiber;
        if self.heap.fiber(root_ref).status != FiberStatus::BlockedOnChild {
            return None;
        }

        // Find child whose consumer is root
        let mut cur = root_ref;
        loop {
            let mut next_child = None;
            for (ref_id, obj) in self.heap.iter_objects() {
                if let Object::Fiber(fiber) = obj {
                    if let Some(consumer) = fiber.consumer {
                        if consumer.fiber == cur {
                            next_child = Some(ref_id);
                            break;
                        }
                    }
                }
            }
            let child = next_child?;
            match self.heap.fiber(child).status {
                FiberStatus::Parked(_) => return Some(child),
                FiberStatus::BlockedOnChild => {
                    cur = child;
                }
                _ => return None,
            }
        }
    }

    /// Returns canonical Universe root package.
    ///
    /// # Errors
    ///
    /// Returns a bootstrap invariant failure when called before the canonical
    /// Universe package has been materialized.
    pub fn universe_root_module(&self) -> Result<ObjRef, crate::error::VmBootstrapError> {
        let id = telos_modules::ModuleId::universe_root();
        self.module_registry
            .get(&id)
            .map(|record| record.object)
            .ok_or_else(|| crate::error::VmBootstrapError::Invariant("canonical Universe root is not materialized".into()))
    }

    /// Reads a binding from an exact canonical Universe module path.
    pub fn universe_global(&self, path: &[&str], name: &str) -> Option<Value> {
        let components = path
            .iter()
            .map(|component| telos_modules::ModuleComponent::from_identifier(component).ok())
            .collect::<Option<Vec<_>>>()?;
        let id = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(components));
        let module = self.module_registry.get(&id)?.object;
        self.heap.module(module).get(self.interner.find(name)?)
    }

    /// Resolves a canonical Universe declaration name to its live module slot.
    pub fn canonical_universe_binding(&self, name: Symbol) -> Option<crate::modules::BindingRef> {
        let key = telos_native_meta::UniverseKey::from_name(self.resolve_symbol(name))?;
        let module_id = Self::canonical_universe_module_id(key).ok()?;
        let module = self.module_registry.get(&module_id)?.object;
        let slot = self.heap.module(module).slot_of(name)?;
        Some(crate::modules::BindingRef {
            module,
            slot: u16::try_from(slot).ok()?,
        })
    }

    /// Returns the exact semantic variant target for a canonical alias.
    pub(crate) fn canonical_variant_alias(&self, name: Symbol) -> Option<&telos_semantic::identity::VariantId> {
        self.prelude_variant_bindings.get(&name)
    }

    /// Returns the exact runtime module identity that owns a Universe key.
    pub(crate) fn canonical_universe_module_id(key: telos_native_meta::UniverseKey) -> Result<telos_modules::ModuleId, crate::error::VmBootstrapError> {
        let path = telos_modules::ModulePath::from_components(
            key.source_path()
                .iter()
                .map(|component| {
                    telos_modules::ModuleComponent::from_identifier(component)
                        .map_err(|error| crate::error::VmBootstrapError::Invariant(format!("invalid canonical Universe component `{component}`: {error}")))
                })
                .collect::<Result<Vec<_>, _>>()?,
        );
        Ok(telos_modules::ModuleId::universe(path))
    }

    /// Returns the Universe root module handle if initialized.
    #[inline]
    pub fn universe_module(&self) -> Option<ObjRef> {
        self.runtime_roots.map(|r| r.universe)
    }

    /// Returns the entry module handle if recorded.
    #[inline]
    pub fn entry_module(&self) -> Option<ObjRef> {
        self.runtime_roots.and_then(|r| r.entry)
    }

    /// Returns source discovery and bootstrap execution counts from VM startup.
    pub fn universe_bootstrap_measurement(&self) -> UniverseBootstrapMeasurement {
        self.universe_bootstrap_measurement
    }

    /// Returns measured bootstrap phases when test timing instrumentation is enabled.
    #[cfg(any(test, feature = "test-timings"))]
    pub fn bootstrap_timing(&self) -> crate::instrumentation::VmBootstrapTiming {
        self.bootstrap_timing
    }

    /// Returns source-derived semantic roots when full Universe bootstrap has
    /// completed.
    pub(crate) fn require_semantic_roots(&self) -> Result<&SemanticRoots, crate::error::RuntimeError> {
        self.semantic_roots
            .as_ref()
            .ok_or_else(|| crate::error::RuntimeError::Internal("operation requires source-authored Universe bootstrap".into()))
    }

    /// Derives the canonical runtime access origin for a given module handle.
    pub fn access_origin_for_module(&self, module_ref: ObjRef) -> crate::method::RuntimeAccessOrigin {
        let module = self.heap.module(module_ref);
        crate::method::RuntimeAccessOrigin {
            module: Some(module_ref),
            package: module.package.or(Some(module_ref)),
            project: Some(module.id.project),
        }
    }

    /// Resolve the exact module viewer of retained lexical authority. An
    /// origin with an invalid module handle must never degrade to a different
    /// viewer; module-less native/host origins have no module viewer.
    pub(crate) fn membership_viewer_for_origin(
        &self,
        origin: crate::method::RuntimeAccessOrigin,
    ) -> Result<Option<telos_modules::ModuleId>, crate::error::RuntimeError> {
        let Some(handle) = origin.module else {
            return Ok(None);
        };
        let Some(crate::heap::Object::Module(module)) = self.heap.try_get(handle) else {
            return Err(crate::error::RuntimeError::NotAllowed("retained membership viewer is unavailable".into()));
        };
        if self.access_origin_for_module(handle) != origin || self.module_registry.get(&module.id).map(|record| record.object) != Some(handle) {
            return Err(crate::error::RuntimeError::NotAllowed(
                "retained membership viewer does not match lexical authority".into(),
            ));
        }
        Ok(Some(module.id.clone()))
    }

    /// Checks if a module has privileged Universe status.
    #[inline]
    pub fn is_privileged_universe_module(&self, module: ObjRef) -> bool {
        self.universe_module() == Some(module) || self.privileged_modules.contains(&module)
    }

    /// Finds a module handle by its logical name symbol.
    pub fn find_module_by_symbol(&self, sym: Symbol) -> Option<ObjRef> {
        for (_, record) in self.module_registry.iter() {
            if self.heap.module(record.object).symbol() == sym {
                return Some(record.object);
            }
        }
        None
    }

    /// Resolves the canonical `Future` class object from the Universe prelude bindings.
    pub fn resolve_future_class(&self) -> Option<Value> {
        let class_name = self.interner.find("Future")?;
        let binding = self.prelude_bindings.get(&class_name).copied()?;
        self.heap.module(binding.module).get_by_slot(binding.slot as usize)
    }

    /// Constructs a fresh pending `Future<T>` instance through its primary `call()` factory.
    pub fn create_pending_future(&mut self) -> crate::error::VmDriveResult<Value> {
        let class_val = self
            .resolve_future_class()
            .ok_or_else(|| RuntimeError::Internal("Future class is not defined in prelude bindings".to_string()))?;
        let call_sym = self.interner.intern("call()");
        self.send_dynamic(class_val, call_sym, &[])
    }

    /// Materializes a plain-data worker outcome and settles the given `Future` target.
    pub fn settle_future(&mut self, target: ObjRef, outcome: &crate::reactor::WorkerOutcome) -> crate::error::VmDriveResult<Value> {
        match outcome {
            crate::reactor::WorkerOutcome::Success(res) => {
                let val = match res {
                    crate::reactor::WorkerResult::Unit => self.unit_value(),
                    crate::reactor::WorkerResult::Int(n) => Value::int(*n),
                    crate::reactor::WorkerResult::Bool(b) => Value::bool(*b),
                    crate::reactor::WorkerResult::Bytes(bytes) => {
                        let id = self.heap.alloc_bytes(crate::heap::BytesObject::from_vec(bytes.clone()));
                        Value::obj(id)
                    }
                    crate::reactor::WorkerResult::String(s) => self.alloc_string_value(s.clone()),
                };
                let settle_value_sym = self.interner.intern("settleValue(_)");
                self.send_dynamic(Value::obj(target), settle_value_sym, &[val])
            }
            crate::reactor::WorkerOutcome::Error(msg) => {
                let class = self.universe.classes.error_class;
                let field_count = self.heap.class(class).field_count;
                let mut inst = crate::heap::InstanceObject::new(class, field_count);
                inst.slots[0] = self.alloc_string_value(msg.clone());
                let error = Value::obj(self.heap.alloc(crate::heap::Object::Instance(inst)));
                let settle_error_sym = self.interner.intern("settleError(_)");
                self.send_dynamic(Value::obj(target), settle_error_sym, &[error])
            }
        }
    }

    /// Display numbers do not reveal arena keys and grant no access to a
    /// target. No entry is allocated until a live object is observed.
    pub(crate) fn observation_id(&mut self, target: ObjRef) -> PhResult<i64> {
        if self.heap.try_get(target).is_none() {
            return Ok(0);
        }
        if let Some(&id) = self.observation_ids.get(&target) {
            return Ok(id);
        }
        let id = self
            .last_observation_id
            .checked_add(1)
            .ok_or_else(|| RuntimeError::Internal("object observation identity space exhausted".to_string()))?;
        self.last_observation_id = id;
        self.observation_ids.insert(target, id);
        Ok(id)
    }

    /// Drains due reactor completions and settles their target futures on the VM thread.
    pub fn drain_and_deliver_reactor_completions(&mut self) -> crate::error::VmDriveResult<usize> {
        self.deliver_events(64)
    }

    pub(crate) fn deliver_events(&mut self, limit: usize) -> crate::error::VmDriveResult<usize> {
        let events = self.reactor.try_drain_completions(limit).map_err(crate::error::PhError::from)?;
        let count = events.len();
        if count == 0 {
            return Ok(0);
        }
        // The registry has relinquished the entire batch. A callback on the
        // first future can collect the heap before the last one is dispatched.
        let mark = self.temp_roots.len();
        self.temp_roots.extend(events.iter().map(|event| event.target));
        // At host exit the guest frame stack can already be empty. Settlement
        // is a nested send even there and must never start a second root pump.
        self.enter_native_reentry();
        self.reactor.begin_delivery(events);
        let result = loop {
            let Some(event) = self.reactor.next_delivery() else { break Ok(count) };
            if let Err(error) = self.settle_future(event.target, &event.outcome) {
                break Err(error);
            }
        };
        self.reactor.finish_delivery();
        self.leave_native_reentry();
        self.temp_roots.truncate(mark);
        result
    }

    /// Service one event, allowing a target-driven caller to recheck its own
    /// result before it consumes another event or dequeues a runnable.
    pub(crate) fn service_events(&mut self, wait: bool) -> crate::error::VmDriveResult<bool> {
        if self.deliver_events(1)? != 0 || !self.ready_queue.is_empty() {
            return Ok(true);
        }
        if wait && self.reactor.has_pending_progress() {
            self.reactor.try_idle_wait().map_err(crate::error::PhError::from)?;
            if self.deliver_events(1)? != 0 {
                return Ok(true);
            }
        }
        Ok(wait && self.reactor.has_pending_progress())
    }

    /// Compatibility pump for implicit host completion and manual call
    /// chains. A capped or interrupted poll cannot prove quiescence.
    pub(crate) fn wait_for_queued_work(&mut self) -> crate::error::VmDriveResult<Option<ObjRef>> {
        loop {
            self.drain_and_deliver_reactor_completions()?;
            if let Some(next) = self.pop_next_queued() {
                return Ok(Some(next));
            }
            if !self.reactor.has_pending_progress() {
                return Ok(None);
            }
            self.reactor.try_idle_wait().map_err(crate::error::PhError::from)?;
        }
    }

    /// Perform one bounded idle wait and deliver due events.
    pub fn reactor_idle_wait(&mut self) -> crate::error::VmDriveResult<()> {
        self.reactor.try_idle_wait().map_err(crate::error::PhError::from)?;
        self.drain_and_deliver_reactor_completions()?;
        Ok(())
    }

    /// Replaces this VM's stdout sink and returns the previous one.
    ///
    /// Embedders use this to capture or route the output of a VM that was
    /// materialized from an artifact, which always starts on standard output.
    pub fn set_output(&mut self, output: Box<dyn RuntimeOutput>) -> Box<dyn RuntimeOutput> {
        std::mem::replace(&mut self.io.stdout, output)
    }

    /// Replaces this VM's stderr sink and returns the previous one.
    pub fn set_stderr(&mut self, stderr: Box<dyn RuntimeOutput>) -> Box<dyn RuntimeOutput> {
        std::mem::replace(&mut self.io.stderr, stderr)
    }

    /// Replaces this VM's paired stdout/stderr sinks and returns the previous pair.
    pub fn set_io(&mut self, io: RuntimeIo) -> RuntimeIo {
        std::mem::replace(&mut self.io, io)
    }

    /// Replaces the host-provided variables guest code can read with
    /// `System.hostVariable(_)`.
    pub fn set_host_variables(&mut self, variables: std::collections::BTreeMap<String, String>) {
        self.host_variables = variables;
    }

    /// Replaces the immutable program launch context for this VM execution.
    pub fn set_launch_context(&mut self, context: ProgramLaunchContext) {
        self.launch_context = context;
    }

    /// Returns the host-native program arguments configured on this VM.
    pub(crate) fn program_args(&self) -> &[std::ffi::OsString] {
        self.launch_context.args()
    }

    pub(crate) fn env_var(&self, name: &str) -> Option<&std::ffi::OsStr> {
        self.launch_context.env_var(name)
    }

    /// Installs the sink that receives `System.hostEmit(_, _)` events. Without one,
    /// `hostEmit` reports `false` and guests fall back to ordinary output.
    pub fn set_host_event_sink(&mut self, sink: Box<dyn HostEventSink>) {
        self.host_event_sink = Some(sink);
    }

    /// Writes Telos-visible stdout through this VM's sink.
    pub(crate) fn write_output(&mut self, bytes: &[u8]) -> crate::error::PhResult<()> {
        self.io.stdout.write(bytes).map_err(crate::error::PhError::from)
    }

    /// Flushes this VM's stdout sink.
    pub(crate) fn flush_output(&mut self) -> crate::error::PhResult<()> {
        self.io.stdout.flush().map_err(crate::error::PhError::from)
    }

    /// Writes Telos-visible stderr through this VM's sink.
    pub(crate) fn write_stderr(&mut self, bytes: &[u8]) -> crate::error::PhResult<()> {
        self.io.stderr.write(bytes).map_err(crate::error::PhError::from)
    }

    /// Flushes this VM's stderr sink.
    pub(crate) fn flush_stderr(&mut self) -> crate::error::PhResult<()> {
        self.io.stderr.flush().map_err(crate::error::PhError::from)
    }
}

impl Default for VM {
    /// Delegates to [`VM::new`] — a `VM` has exactly one valid initial state
    /// (the bootstrapped kernel tower), so `Default` and `new` coincide.
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod scheduler_tests {
    use super::VM;
    use crate::heap::{FiberObject, FiberStatus, Object};
    use crate::vm::BufferedOutput;

    #[test]
    fn parked_wake_requires_the_exact_generation_and_is_once_only() {
        let mut vm = VM::new_kernel();
        let entry = vm.heap.alloc_string("test-entry".to_string());
        let fiber = vm.heap.alloc(Object::Fiber(Box::new(FiberObject::new_entry(entry))));
        vm.heap.fiber_mut(fiber).status = FiberStatus::Parked(7);

        assert!(!vm.wake_parked_fiber(fiber, 6));
        assert_eq!(vm.heap.fiber(fiber).status, FiberStatus::Parked(7));
        assert!(vm.wake_parked_fiber(fiber, 7));
        assert_eq!(vm.heap.fiber(fiber).status, FiberStatus::Queued);
        assert!(!vm.wake_parked_fiber(fiber, 7));
        assert_eq!(vm.pop_next_queued(), Some(fiber));
    }

    #[test]
    fn unhandled_scheduler_failure_survives_gc_until_reported() {
        let stdout = BufferedOutput::new();
        let stdout_handle = stdout.handle();
        let stderr = BufferedOutput::new();
        let stderr_handle = stderr.handle();
        let mut vm = VM::new_with_io(Box::new(stdout), Box::new(stderr));
        let entry = vm.heap.alloc_string("failure-entry".to_string());
        let fiber = vm.heap.alloc(Object::Fiber(Box::new(FiberObject::new_entry(entry))));
        let error = vm.alloc_string_value("gc-safe failure".to_string());

        vm.record_unhandled_scheduler_failure(fiber, error);
        vm.force_gc();

        assert!(
            matches!(vm.heap.get(fiber), Object::Fiber(_)),
            "failure Fiber must remain rooted before reporting"
        );
        assert_eq!(vm.report_unhandled_scheduler_failures().expect("report should flush"), 1);
        assert!(stdout_handle.bytes().is_empty(), "unhandled scheduler failure must not write to stdout");
        assert_eq!(
            String::from_utf8(stderr_handle.bytes()).expect("runtime stderr should be UTF-8"),
            "Unhandled scheduled Fiber failure:\ngc-safe failure\n"
        );
        assert_eq!(vm.report_unhandled_scheduler_failures().expect("second report should flush"), 0);
    }

    #[test]
    fn runtime_io_captures_stdout_and_stderr_independently() {
        let stdout = BufferedOutput::new();
        let stdout_handle = stdout.handle();
        let stderr = BufferedOutput::new();
        let stderr_handle = stderr.handle();
        let mut vm = VM::new_kernel_with_io(Box::new(stdout), Box::new(stderr));

        vm.write_output(b"out").expect("stdout write");
        vm.write_stderr(b"err").expect("stderr write");
        vm.flush_output().expect("stdout flush");
        vm.flush_stderr().expect("stderr flush");

        assert_eq!(stdout_handle.bytes(), b"out");
        assert_eq!(stderr_handle.bytes(), b"err");
    }

    #[test]
    fn buffered_output_reports_deterministic_terminal_metadata() {
        use crate::vm::RuntimeOutput;

        let tty = BufferedOutput::with_terminal(true, Some(40));
        assert!(tty.is_tty());
        assert_eq!(tty.terminal_width(), Some(40));

        let non_tty = BufferedOutput::with_terminal(false, None);
        assert!(!non_tty.is_tty());
        assert_eq!(non_tty.terminal_width(), None);

        let default = BufferedOutput::new();
        assert!(!default.is_tty());
        assert_eq!(default.terminal_width(), None);
    }
}
