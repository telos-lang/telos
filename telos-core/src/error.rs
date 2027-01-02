use crate::compiler::lib::CompilerError;
use crate::modules::ProgramCompileError;
use crate::value::Value;
use std::fmt::Display;
use std::io;
use std::sync::Arc;
use telos_ast::error::SyntaxError;
use telos_common::selector::{Selector, SelectorPattern};
// use std::io::Error as IoError;
use thiserror::Error;

pub type PhResult<T> = Result<T, PhError>;

/// Outcome of a VM operation that can execute guest code.
pub type VmDriveResult<T> = Result<T, VmDriveError>;

/// Failure while constructing a fully bootstrapped VM.
///
/// The infallible constructors retain their historical panic-on-invalid-core
/// behavior, while embedding and test callers can preserve bootstrap failures
/// as structured results.
#[derive(Error, Debug, Clone)]
pub enum VmBootstrapError {
    #[error("canonical Universe compiler product failed: {0}")]
    CanonicalUniverse(String),

    #[error("canonical Universe runtime bootstrap failed: {0}")]
    Runtime(PhError),

    #[error("canonical Universe guest execution failed: {0}")]
    Execution(VmDriveError),

    #[error("canonical Universe invariant failed: {0}")]
    Invariant(String),
}

#[derive(Error, Debug, Clone)]
pub enum PhError {
    #[error(transparent)]
    Runtime(#[from] RuntimeError),

    /// A native primitive origin carried with an escaping error.
    #[error("{source}")]
    NativeOrigin {
        source: Box<PhError>,
        class: crate::interner::Symbol,
        selector: crate::interner::Symbol,
    },

    /// A native operator candidate refused its operands.
    ///
    /// This is a value-free private decline: it carries no Telos value and is
    /// never observable to guest code. The native invocation boundary
    /// normalizes it into the owning bilateral probe's decline or, outside a
    /// probe, into an ordinary `Unsupported::Member` raise.
    #[error("native operator candidate declined its operands")]
    NativeDecline,

    #[error(transparent)]
    Io(#[from] IoError),

    #[error(transparent)]
    Parse(#[from] SyntaxError),

    #[error(transparent)]
    Compile(#[from] CompilerError),

    #[error(transparent)]
    ModuleInitialization(#[from] Box<ModuleInitializationError>),

    #[error(transparent)]
    ProgramCompile(#[from] Box<ProgramCompileError>),

    #[error("{0}")]
    StringError(String),

    #[error("{0}")]
    StrError(&'static str),
}

/// Symbol-only identity for a native frame. Symbols are VM-stable and do not
/// retain heap objects while an error crosses native or fiber boundaries.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct NativeFrameIdentity {
    pub class: crate::interner::Symbol,
    pub selector: crate::interner::Symbol,
}

/// Kind of an unrecoverable VM fault.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum FatalFaultKind {
    /// The `unreachable()` bottom intrinsic was executed.
    Unreachable,
}

/// One bounded trace entry of a [`FatalVmFault`].
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct FatalTraceEntry {
    /// Name of the executing callable, resolved from VM metadata.
    pub callable: String,
    /// Source span of the call site that entered this activation, when known.
    pub call_site: Option<telos_common::range::SourceRange>,
}

/// VM-owned description of an unrecoverable fault.
///
/// Built from VM metadata only: it holds no Telos value and constructing it
/// never executes guest code.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct FatalVmFault {
    /// What went wrong.
    pub kind: FatalFaultKind,
    /// Source span of the faulting instruction, when known.
    pub source: Option<telos_common::range::SourceRange>,
    /// Executing member (selector text) where one is available.
    pub member: Option<String>,
    /// Innermost-first activation trace, bounded by [`FatalVmFault::MAX_TRACE`].
    pub trace: Vec<FatalTraceEntry>,
}

impl FatalVmFault {
    /// Maximum number of trace entries retained.
    pub const MAX_TRACE: usize = 16;
}

impl Display for FatalVmFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.kind {
            FatalFaultKind::Unreachable => write!(f, "fatal: unreachable code was executed")?,
        }
        if let Some(member) = &self.member {
            write!(f, " in `{member}`")?;
        }
        Ok(())
    }
}

/// Host-enforced cooperative resource or cancellation termination of a VM drive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmResourceTermination {
    /// The host cancellation token was signaled.
    Cancelled,
    /// The cooperative dispatch step budget was exhausted.
    StepBudgetExceeded { limit: u64, used: u64 },
    /// The aggregate live-heap byte budget above baseline was exceeded.
    AllocationBudgetExceeded { limit: u64, used: u64 },
    /// The wall-clock deadline elapsed.
    DeadlineExceeded,
}

impl Display for VmResourceTermination {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cancelled => write!(f, "execution cancelled by host"),
            Self::StepBudgetExceeded { limit, used } => {
                write!(f, "execution step budget exceeded ({used} > {limit} steps)")
            }
            Self::AllocationBudgetExceeded { limit, used } => {
                write!(f, "execution allocation budget exceeded ({used} > {limit} bytes)")
            }
            Self::DeadlineExceeded => write!(f, "execution deadline exceeded"),
        }
    }
}

/// Exit status requested by guest code via `System.exit(_)` (`0..=255`).
///
/// Valid process exit is a controlled termination outcome, not a [`VmDriveError`]
/// failure. Process-owning hosts (`telos run`, `archon run`) map this value to
/// their OS exit status; embedded VMs observe it without terminating the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VmExitStatus(u8);

impl VmExitStatus {
    /// Successful exit status (`0`).
    pub const SUCCESS: Self = Self(0);

    /// Wraps a validated `0..=255` exit status.
    pub const fn new(code: u8) -> Self {
        Self(code)
    }

    /// Returns the numeric exit status (`0..=255`).
    pub const fn code(self) -> u8 {
        self.0
    }
}

impl Display for VmExitStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "exit({})", self.0)
    }
}

impl From<VmExitStatus> for std::process::ExitCode {
    fn from(status: VmExitStatus) -> Self {
        Self::from(status.0)
    }
}

/// Non-error outcome of executing guest code at a process-aware boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmExecutionOutcome<T> {
    /// Guest execution ran to normal completion with a value.
    Completed(T),
    /// Guest execution terminated cleanly via `System.exit(code)`.
    Exit(VmExitStatus),
}

impl<T> VmExecutionOutcome<T> {
    /// Returns the requested exit status when execution ended via `System.exit`.
    pub fn exit_status(&self) -> Option<VmExitStatus> {
        match self {
            Self::Completed(_) => None,
            Self::Exit(status) => Some(*status),
        }
    }

    /// Returns `true` when execution completed normally without calling `System.exit`.
    pub fn is_completed(&self) -> bool {
        matches!(self, Self::Completed(_))
    }
}

/// Result of driving guest execution at a process-aware host boundary:
/// normal completion, requested process exit, or a drive failure.
pub type VmExecutionResult<T> = Result<VmExecutionOutcome<T>, VmDriveError>;

/// Host-facing outcome of driving the VM: a catchable guest failure, a
/// host-enforced resource/cancellation termination, or a fatal fault.
/// There is deliberately no conversion back to [`PhError`] that would
/// turn a fatal fault or resource termination into an ordinary guest error.
#[derive(Debug, Clone)]
pub enum VmDriveError {
    /// An ordinary guest failure.
    Guest(PhError),
    /// Cooperative cancellation or resource exhaustion while driving the VM.
    Resource(VmResourceTermination),
    /// An unrecoverable fault; the VM is terminal.
    Fatal(FatalVmFault),
}

impl VmDriveError {
    /// Whether this outcome is a fatal VM fault.
    pub fn is_fatal(&self) -> bool {
        matches!(self, Self::Fatal(_))
    }

    /// Whether this outcome is a host-enforced resource/cancellation termination.
    pub fn is_resource(&self) -> bool {
        matches!(self, Self::Resource(_))
    }

    pub(crate) fn is_native_decline(&self) -> bool {
        matches!(self, Self::Guest(error) if error.is_native_decline())
    }

    /// Lifts an ordinary guest failure into the drive error plane.
    pub fn classify(error: PhError) -> Self {
        Self::Guest(error)
    }
}

impl From<PhError> for VmDriveError {
    fn from(error: PhError) -> Self {
        Self::classify(error)
    }
}

impl From<ProgramCompileError> for VmDriveError {
    fn from(error: ProgramCompileError) -> Self {
        Self::Guest(error.into())
    }
}

impl From<CompilerError> for VmDriveError {
    fn from(error: CompilerError) -> Self {
        Self::Guest(error.into())
    }
}

impl From<&'static str> for VmDriveError {
    fn from(error: &'static str) -> Self {
        Self::Guest(error.into())
    }
}

impl From<RuntimeError> for VmDriveError {
    fn from(error: RuntimeError) -> Self {
        Self::Guest(PhError::Runtime(error))
    }
}

impl From<VmResourceTermination> for VmDriveError {
    fn from(termination: VmResourceTermination) -> Self {
        Self::Resource(termination)
    }
}

impl std::error::Error for VmDriveError {}

impl Display for VmDriveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Guest(error) => write!(f, "{error}"),
            Self::Resource(termination) => write!(f, "{termination}"),
            Self::Fatal(fault) => write!(f, "{fault}"),
        }
    }
}

impl PhError {
    /// Returns whether this is an unnormalized native operator decline.
    pub fn is_native_decline(&self) -> bool {
        matches!(self, Self::NativeDecline)
    }

    /// Whether this failure represents a catchable guest condition that may
    /// enter guest `try`/`on`/`catch`/`ensure` handlers or fiber failure slots.
    ///
    /// Internal VM bugs, private operator declines, and host/compiler/loader
    /// failures are never converted into synthetic guest `Error` objects.
    pub fn is_catchable_guest_failure(&self) -> bool {
        match self.underlying() {
            Self::Runtime(RuntimeError::Internal(_))
            | Self::NativeDecline
            | Self::Io(_)
            | Self::Parse(_)
            | Self::Compile(_)
            | Self::ModuleInitialization(_)
            | Self::ProgramCompile(_) => false,
            Self::Runtime(_) | Self::StringError(_) | Self::StrError(_) => true,
            Self::NativeOrigin { .. } => unreachable!("underlying() unwraps NativeOrigin"),
        }
    }

    /// The original failure under transport-only native provenance.
    pub(crate) fn underlying(&self) -> &Self {
        let mut current = self;
        while let Self::NativeOrigin { source, .. } = current {
            current = source;
        }
        current
    }

    pub(crate) fn occurrence(&self) -> Option<&Arc<DiagnosticOccurrence>> {
        match self.underlying() {
            Self::Runtime(RuntimeError::Raise { traceback, .. }) => traceback.as_ref(),
            _ => None,
        }
    }

    pub(crate) fn trace_raise(&self, push: &mut impl FnMut(crate::heap::ObjRef)) {
        if let Some(occurrence) = self.occurrence() {
            occurrence.trace_roots(push);
        } else if let Some(obj) = self.raised_value().and_then(|value| value.gc_obj_ref()) {
            push(obj);
        }
    }

    /// A saved transfer can be the sole owner of a guest value during cleanup.
    pub(crate) fn raised_value(&self) -> Option<crate::value::Value> {
        match self.underlying() {
            Self::Runtime(RuntimeError::Raise { error, .. }) => Some(*error),
            _ => None,
        }
    }

    /// Associates the first native producer with an escaping error.
    pub fn with_native_origin(self, identity: NativeFrameIdentity) -> Self {
        if self.native_origin().is_some() {
            self
        } else {
            Self::NativeOrigin {
                source: Box::new(self),
                class: identity.class,
                selector: identity.selector,
            }
        }
    }

    /// Returns the native producer retained by this error, if any.
    pub fn native_origin(&self) -> Option<NativeFrameIdentity> {
        match self {
            Self::NativeOrigin { source, class, selector } => Some(NativeFrameIdentity {
                class: *class,
                selector: *selector,
            })
            .or_else(|| source.native_origin()),
            _ => None,
        }
    }

    /// Removes one native transport wrapper, returning its producer identity.
    pub fn into_underlying(self) -> (Self, Option<NativeFrameIdentity>) {
        match self {
            Self::NativeOrigin { source, class, selector } => (*source, Some(NativeFrameIdentity { class, selector })),
            other => (other, None),
        }
    }
}

// Preserve implicit ? conversion while keeping the common PhError value compact.
impl From<ProgramCompileError> for PhError {
    fn from(error: ProgramCompileError) -> Self {
        Self::ProgramCompile(Box::new(error))
    }
}

impl From<ModuleInitializationError> for PhError {
    fn from(err: ModuleInitializationError) -> Self {
        PhError::ModuleInitialization(Box::new(err))
    }
}

/// Structured failure reported when a module DAG initialization fails.
#[derive(Debug, Clone)]
pub struct ModuleInitializationError {
    pub id: telos_modules::ModuleId,
    pub display_name: String,
    pub source: Option<String>,
    pub failure: crate::modules::ModuleFailureRef,
    pub chain: Vec<telos_modules::ModuleId>,
}

impl std::error::Error for ModuleInitializationError {}

impl Display for ModuleInitializationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "ModuleInitializationError:")?;
        writeln!(f, "  failed to initialize `{}`", self.display_name)?;

        match self.failure.as_ref() {
            crate::modules::ModuleFailure::Initializer { cause } => {
                writeln!(f, "\nCaused by error in module `{}`:", self.id)?;
                writeln!(f, "  {}", cause)?;
            }
            crate::modules::ModuleFailure::Dependency { dependency, cause } => {
                writeln!(f, "\nCaused by initialization of dependency `{}`:", dependency)?;
                render_dependency_failure(f, cause.as_ref())?;
            }
        }

        if self.chain.len() > 1 {
            writeln!(f, "\nDependency chain:")?;
            let chain_str = self.chain.iter().map(|m| m.to_string()).collect::<Vec<_>>().join(" → ");
            write!(f, "  {}", chain_str)?;
        }
        Ok(())
    }
}

fn render_dependency_failure(f: &mut std::fmt::Formatter<'_>, failure: &crate::modules::ModuleFailure) -> std::fmt::Result {
    match failure {
        crate::modules::ModuleFailure::Initializer { cause } => {
            writeln!(f, "  {}", cause)
        }
        crate::modules::ModuleFailure::Dependency { dependency, cause } => {
            writeln!(f, "  dependency `{}` failed:", dependency)?;
            render_dependency_failure(f, cause)
        }
    }
}

fn format_num_arguments(args: usize) -> String {
    if args == 1 {
        String::from("1 argument")
    } else {
        format!("{} arguments", args)
    }
}

#[derive(Debug, Clone)]
pub struct SelectorPatternMismatchContext {
    /// Captured structural selector predicate.
    pub pattern: SelectorPattern,

    /// Concrete selector derived from the attempted invocation.
    pub selector: Selector,

    /// Invoked Family object.
    pub family: Value,

    /// Receiver retained by the Family.
    pub receiver: Value,
}

/// Diagnostic payload for a bilateral operator whose direct and reflected
/// protocol candidates both declined or were absent.
#[derive(Debug, Clone)]
pub struct UnsupportedOperationContext {
    /// Written operator spelling.
    pub operator: String,
    /// Runtime class of the left operand.
    pub lhs: String,
    /// Runtime class of the right operand.
    pub rhs: String,
    /// Direct selector considered.
    pub direct: String,
    /// Reflected selector considered.
    pub reflected: String,
}

impl Display for UnsupportedOperationContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "unsupported operands for `{}`: {} and {} (tried `{}` then `{}`)",
            self.operator, self.lhs, self.rhs, self.direct, self.reflected
        )
    }
}

impl Display for SelectorPatternMismatchContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "selector pattern mismatch: attempted selector `{}` does not match family pattern `{}`",
            self.selector, self.pattern,
        )
    }
}

impl From<&'static str> for PhError {
    fn from(err: &'static str) -> Self {
        PhError::StrError(err)
    }
}

impl<T> From<IoError> for PhResult<T> {
    fn from(err: IoError) -> Self {
        Err(PhError::Io(err))
    }
}

impl From<io::Error> for PhError {
    fn from(err: io::Error) -> Self {
        if err.kind() == io::ErrorKind::BrokenPipe {
            PhError::Io(IoError::BrokenPipe(err.to_string()))
        } else {
            PhError::Io(IoError::Message(err.to_string()))
        }
    }
}

#[derive(Error, Debug, Clone)]
pub enum IoError {
    #[error("{0}")]
    Message(String),
    #[error("{0}")]
    BrokenPipe(String),
}

impl IoError {
    pub fn is_broken_pipe(&self) -> bool {
        matches!(self, Self::BrokenPipe(_))
    }
}

/// A traceback frame record captured at the raise/throw site, GC-immune by using Symbol.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum FrameRecord {
    Normal {
        module: crate::interner::Symbol,
        method: crate::interner::Symbol,
        line: u32,
        source_id: u32,
        span: telos_common::range::SourceRange,
    },
    AwaitBoundary {
        observer: u32,
        module: Option<crate::interner::Symbol>,
        line: u32,
        span: telos_common::range::SourceRange,
    },
    FiberBoundary {
        seq: u32,
        spawn_file: Option<crate::interner::Symbol>,
        spawn_line: u32,
    },
    Native {
        class: crate::interner::Symbol,
        selector: crate::interner::Symbol,
    },
}

/// Stable producer identity. Only the original guest value is a GC edge.
/// The allocation, never a payload key or a frame address, identifies a raise.
#[derive(Debug)]
pub(crate) struct RaiseSite {
    pub error: Value,
    pub rendered: String,
    pub help: Option<String>,
    pub origin: Option<FrameRecord>,
    /// Optional label for a checked Result or Option extraction. Like the
    /// origin, this contains only source coordinates and interned symbols.
    pub extraction_caller: Option<Box<FrameRecord>>,
    pub fiber: u32,
}

/// Captured once before a destructive unwind. Handoffs share the producer.
/// Appending a boundary forks a private view if another observer owns one.
#[derive(Debug, Clone)]
pub struct DiagnosticOccurrence {
    pub(crate) site: Arc<RaiseSite>,
    pub(crate) frames: Arc<Vec<FrameRecord>>,
    pub(crate) displaced: Option<crate::heap::ObjRef>,
    pub(crate) displaced_cut: bool,
    pub(crate) truncated: bool,
    pub(crate) limit: usize,
}

impl DiagnosticOccurrence {
    pub(crate) const MAX_FRAMES: usize = 64;
    const MAX_DISPLACED: usize = 8;

    /// A rethrown cleanup failure may already have a history. Preserve
    /// that prefix, then append the pending body history without loops.
    /// Copy only changed links. Frames and payload identities stay shared.
    pub(crate) fn displace(winner: &mut Arc<Self>, pending: &Arc<Self>, heap: &mut crate::heap::Heap) {
        use crate::heap::Object;
        if Arc::ptr_eq(&winner.site, &pending.site) {
            return;
        }
        if winner.displaced.is_none() && !winner.displaced_cut && pending.displaced.is_none() {
            Arc::make_mut(winner).displaced = Some(heap.alloc(Object::Raised(pending.clone())));
            return;
        }

        let mut path: Vec<(Option<crate::heap::ObjRef>, Arc<Self>)> = Vec::with_capacity(Self::MAX_DISPLACED + 1);
        let mut cut = false;
        'history: for head in [&*winner, pending] {
            let mut cursor = (None, head.clone());
            loop {
                if !path.iter().any(|(_, view)| Arc::ptr_eq(&view.site, &cursor.1.site)) {
                    if path.len() == Self::MAX_DISPLACED + 1 {
                        cut = true;
                        break 'history;
                    }
                    path.push(cursor.clone());
                }
                if cursor.1.displaced_cut {
                    cut = true;
                    break 'history;
                }
                let Some(id) = cursor.1.displaced else { break };
                let Object::Raised(next) = heap.get(id) else {
                    unreachable!("displacement must reference an occurrence")
                };
                cursor = (Some(id), next.clone());
            }
        }

        let mut tail = None;
        for (handle, mut view) in path.into_iter().skip(1).rev() {
            let terminal_cut = tail.is_none() && cut;
            if view.displaced == tail && view.displaced_cut == terminal_cut && handle.is_some() {
                tail = handle;
            } else {
                let changed = Arc::make_mut(&mut view);
                changed.displaced = tail;
                changed.displaced_cut = terminal_cut;
                tail = Some(heap.alloc(Object::Raised(view)));
            }
        }
        let current = Arc::make_mut(winner);
        current.displaced = tail;
        current.displaced_cut = tail.is_none() && cut;
    }

    pub(crate) fn append(&mut self, frame: FrameRecord) {
        if self.frames.len() < self.limit {
            Arc::make_mut(&mut self.frames).push(frame);
        } else {
            self.truncated = true;
        }
    }

    pub(crate) fn trace_roots(&self, push: &mut impl FnMut(crate::heap::ObjRef)) {
        if let Some(obj) = self.site.error.gc_obj_ref() {
            push(obj);
        }
        if let Some(previous) = self.displaced {
            push(previous);
        }
    }

    pub(crate) fn rethrow(self: Arc<Self>) -> RuntimeError {
        RuntimeError::Raise {
            error: self.site.error,
            rendered: self.site.rendered.clone(),
            help: self.site.help.clone(),
            traceback: Some(self),
        }
    }
}

impl std::ops::Deref for DiagnosticOccurrence {
    type Target = [FrameRecord];

    fn deref(&self) -> &Self::Target {
        &self.frames
    }
}

#[derive(Error, Debug, Clone)]
pub enum RuntimeError {
    #[error("Method {signature} expected {}, got {found}", format_num_arguments(*expected))]
    Arity { signature: &'static str, expected: usize, found: usize },

    /// A Family invocation produced a concrete selector outside its captured
    /// structural selector pattern. Validation occurs before receiver lookup;
    /// this is distinct from a later `doesNotUnderstand` dispatch miss.
    #[error("{0}")]
    SelectorPatternMismatch(Box<SelectorPatternMismatchContext>),

    #[error("{0}")]
    UnsupportedOperation(Box<UnsupportedOperationContext>),

    #[error("<=>(_) returned {}, expected Ordering", found)]
    InvalidCompareReturn { found: String },

    #[error("strict zip lanes ended at different lengths")]
    StrictZipLengthMismatch,

    #[error("pattern did not match")]
    PatternMismatch,

    #[error("Expected {expected}, got {found}")]
    Type { expected: &'static str, found: &'static str },

    #[error("resource handle table capacity exceeded")]
    ResourceLimit,

    /// An explicit List reservation exceeded the shared storage budget.
    #[error("List capacity request of {requested} elements exceeds the shared limit of {max_elements} elements")]
    ListCapacityLimit { requested: String, max_elements: usize },

    /// The allocator could not reserve an in-policy List capacity request.
    #[error("unable to reserve List capacity for {requested} elements")]
    ListAllocationFailure { requested: String },

    #[error("Byte buffer limit exceeded: requested {requested} octets, limit {limit}")]
    ByteBufferLimit { requested: usize, limit: usize },

    #[error("Byte buffer allocation failed for {requested} octets")]
    ByteBufferAllocation { requested: usize },

    /// A recursion ceiling was exceeded
    /// ([PDR-0007](../../docs/decisions/0007-bounded-call-depth-and-native-reentrancy.md)).
    ///
    /// One variant covers both of the VM's counters — `.telos` call-frame depth and
    /// native re-entrancy depth — because they are the same failure to the user and
    /// differ only in which resource ran out. `what` names the counter and `limit`
    /// its ceiling, so the message identifies a limit the reader can actually act on.
    ///
    /// Before this existed, unbounded `.telos` recursion did not fail at all: frames
    /// live in a heap `Vec`, so it grew until the OS killed the process — measured at
    /// over five minutes with no diagnostic. This is an ordinary raise, so
    /// [ADR-0008](../../docs/adr/accepted/0008-layered-exceptions-and-result.md)'s
    /// terminating unwind applies and `ensure` blocks still run.
    #[error("{what} limit exceeded ({limit}); the computation recurses too deeply")]
    DepthExceeded {
        /// Human-readable name of the counter that tripped.
        what: &'static str,
        /// The ceiling that was hit.
        limit: usize,
    },

    /// The compact Value metadata cannot represent another Option wrapper.
    /// This is a physical representation overflow, not an ordinary semantic
    /// nesting limit.
    #[error("Option nesting limit exceeded ({limit}); use flatMap(_) or model the states explicitly")]
    OptionNestingLimit { limit: u32 },

    /// The surface-`Error` unwind payload — the `Raise(error)` half of
    /// [ADR-0008](../../docs/adr/accepted/0008-layered-exceptions-and-result.md)'s
    /// single unwind primitive (the sibling of U10's `Return`/
    /// [`Bytecode::ReturnNonLocal`](crate::bytecode::Bytecode::ReturnNonLocal)).
    ///
    /// `error` is a surface `Error` subclass instance (catchable, `is(Error)`,
    /// U-CORE-6); `rendered` is a snapshot of its `message` at raise time, used
    /// only for the uncaught-render path (`{rendered}` below) — never itself
    /// read by a future `on`/`ensure`/fiber consumer, which reads `error`
    /// instead. Replaces the retired `MessageNotUnderstood` variant: a genuine
    /// `doesNotUnderstand(_)` miss now raises a surface
    /// [`MessageNotUnderstood`](crate::universe::CoreClasses::message_not_understood_class)
    /// through this payload
    /// ([`object_does_not_understand`](crate::primitive::object::object_does_not_understand)),
    /// rather than a bespoke native variant.
    #[error("{rendered}")]
    Raise {
        /// The raised surface `Error` (or subclass) instance — the value a
        /// future `on(_)`/`ensure`/fiber-result-slot consumer intercepts.
        error: Value,
        /// A display snapshot of `error`'s `message` at raise time, used only
        /// to render the uncaught-error trace; never itself catchable.
        rendered: String,
        /// Traceback frames captured at the catch/unwind boundary.
        traceback: Option<Arc<DiagnosticOccurrence>>,
        /// Optional suggestion or help message.
        help: Option<String>,
    },

    #[error("Can't set superclass of a class")]
    InvalidSetSuper,

    #[error("cannot mutate frozen namespace '{0}'")]
    FrozenNamespace(String),

    #[error("undefined variable '{name}'")]
    UndefinedVariable { name: String },

    #[error("binding '{name}' is read before it is initialized")]
    UninitializedBinding { name: String },

    #[error("immutable field `{name}` is read before it is initialized")]
    UninitializedField { name: String },

    #[error("Can't convert {found} to {expected}")]
    TypeConversion { expected: &'static str, found: &'static str },

    #[error("Superclass `{0}` is not valid")]
    InvalidSuperClass(String),

    #[error("{0}")]
    NotAllowed(String),

    /// A transplanted bytecode Method attempted to access fields through an
    /// incompatible receiver layout.
    #[error("method `{selector}` requires layout `{required}` but receiver has `{found}`")]
    IncompatibleMethodLayout {
        /// Selector of the transplanted method.
        selector: String,
        /// Layout required by the method holder.
        required: String,
        /// Layout observed on the receiver.
        found: String,
    },

    #[error("Invalid argument: {0}")]
    ArgumentError(String),

    #[error("class `{class}` already has rest method `{first_selector}` for family `{base_family}`; cannot install `{second_selector}`")]
    DuplicateRestMethodFamily {
        class: String,
        base_family: String,
        first_selector: String,
        second_selector: String,
    },

    #[error("computed argument label must be Symbol, got {found}")]
    ComputedLabelNotSymbol { found: &'static str },

    #[error("duplicate argument label `{label}`")]
    DuplicateArgumentLabel { label: String },

    #[error("duplicate {product} `{label}`")]
    DuplicateProductLabel { product: &'static str, label: String },

    #[error("Record field key must be Symbol, String, Int, or Bool; got {found}")]
    RecordFieldKeyType { found: String },

    #[error("Record.labelAt requires a Symbol key; got `{key}`")]
    RecordLabelNotSymbol { key: String },

    #[error("Record field key `{key}` cannot enter a Symbol-only labeled lane")]
    NonSymbolRecordKeyInExpansion { key: String },

    #[error("* expansion requires Tuple, Unit, or an iterable value; got {found}")]
    NonIterableStarOperand { found: &'static str },

    #[error("** expansion requires Tuple, Unit, Record, or Map; got {found}")]
    InvalidStarStarOperand { found: &'static str },

    #[error("Map key in ** expansion must be Symbol; got {found}")]
    NonSymbolMapKeyInExpansion { found: &'static str },

    #[error("*** expansion requires Tuple or Unit; got {found}")]
    InvalidStarStarStarOperand { found: &'static str },

    #[error("dynamic send has {found} arguments; limit is {limit}")]
    SendArityExceedsLimit { found: usize, limit: usize },

    #[error("Division by zero")]
    DivideByZero,

    #[error("Non-finite number: {0}")]
    NonFiniteNumber(String),

    #[error("Numeric limit exceeded: {0}")]
    NumericLimit(String),

    #[error("Invalid shift count: {0}")]
    InvalidShift(String),

    #[error("Invalid bit index: {0}")]
    InvalidBitIndex(String),

    #[error("Undefined numeric operation: {0}")]
    UndefinedNumericOperation(String),

    #[error("Numeric conversion error: expected {expected}, found {found} (operation: {operation})")]
    NumericConversion {
        expected: &'static str,
        found: &'static str,
        operation: &'static str,
    },

    #[error("Numeric overflow in {operation} targeting {target_type}")]
    NumericOverflow { operation: &'static str, target_type: &'static str },

    #[error("invalid {target_type} text at byte {byte_offset}")]
    NumericText { target_type: &'static str, byte_offset: usize },

    #[error("cannot instantiate abstract class {class}")]
    AbstractClass { class: &'static str },

    #[error("hash must return Int, got {actual_type}")]
    InvalidHash { actual_type: &'static str },

    #[error("cannot instantiate from '{value}': it is a {found}, not a class")]
    InstantiateNonClass { value: String, found: &'static str },

    #[error("cannot access fields on '{value}': it is a {found}, not an instance or class")]
    AccessFieldsNonInstance { value: String, found: &'static str },

    #[error("internal error (this is a Telos bug, please report): {0}")]
    Internal(String),

    /// A non-local `return` inside a block tried to unwind to its home method
    /// activation, but that activation is no longer live — the block escaped its
    /// defining method and was invoked after that method had already returned.
    ///
    /// This is Telos's `BlockCannotReturn` (Smalltalk lineage): the
    /// [`Bytecode::ReturnNonLocal`](crate::bytecode::Bytecode::ReturnNonLocal)
    /// handler compares the executing block frame's
    /// [`home_frame_token`](crate::frame::CallFrame::home_frame_token) against
    /// the live frame stack, and raises this variant when no frame matches the
    /// token's `(frame_index, generation)` — turning a would-be use-after-free
    /// into a clean runtime error (blocks.md §5, object-model.md §4,
    /// [ADR-0013](../../docs/adr/accepted/0013-block-closure-upvalues.md)). Detail beyond
    /// the fixed message is intentionally omitted, matching the plain-`thiserror`
    /// shape of every neighboring variant (no span, no miette).
    #[error("non-local return from a block whose home method frame is no longer alive (DeadFrameError)")]
    DeadFrameError,

    /// A `Map`/`Set` key's `hash`/`==` tried to structurally mutate (insert or
    /// remove an entry of) the very collection `crate::primitive::map`'s/
    /// `crate::primitive::set`'s module-private `locate` is currently
    /// disambiguating a candidate for.
    ///
    /// Raised **at the mutation call site** inside the user's `hash`/`==`
    /// method — not back in `locate`'s caller — so the traceback blames the
    /// culprit line, not the collection operation that innocently triggered
    /// it (`docs/deferred/error-handling-followups.md` §1, RULED
    /// 2026-07-20). Overwriting an *existing* key's value in place is not
    /// structural and remains legal from within `hash`/`==`; only slot
    /// creation/removal is guarded.
    ///
    /// Maps to `kind: #concurrentMutation` once PDR-0010's `kind` field lands
    /// (`docs/spec/traceback/implementation-spec.md` §8.1).
    #[error("cannot mutate this {collection} inside 'hash'/'==' of its own key (concurrent mutation)")]
    ConcurrentMutation {
        /// The collection's display name — `"Map"` or `"Set"`.
        collection: &'static str,
    },

    #[error("cannot mutate immutable ADT case payload")]
    ImmutableCasePayload,

    #[error("cannot mutate frozen {collection}")]
    FrozenMutation { collection: &'static str },

    #[error("invalid variant payload slot {slot} (payload length is {len})")]
    InvalidVariantPayloadSlot { slot: usize, len: usize },

    #[error("cannot directly instantiate an enum root class; construction must occur through a variant")]
    DirectEnumRootInstantiation,

    #[error("unknown runtime variant id {0:?}")]
    UnknownVariantId(crate::adt::RuntimeVariantId),

    #[error("no candidate in associated family matches call shape")]
    AssociatedFamilyNoMatchingCandidate,

    #[error("value is not an associated family capability")]
    NotAnAssociatedFamily,

    #[error("{0}")]
    Message(String),
}

/// Failure returned by [`crate::heap::MapObject`]'s structural-mutation
/// methods (`insert_new`/`remove_at`).
///
/// Realizes the G0 reentrancy lock
/// (`docs/deferred/error-handling-followups.md` §1, RULED 2026-07-20): a
/// key's `hash`/`==` may not structurally mutate the collection currently
/// disambiguating it via `crate::primitive::map`'s/`crate::primitive::set`'s
/// module-private `locate`. Lives in `error` rather than `heap::map`
/// so both the heap layer and the `primitive::map`/`primitive::set` layer can
/// name it without a cross-module visibility widening.
#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapMutationError {
    /// The collection is locked — a reentrant `hash`/`==` send is in
    /// progress (see [`crate::heap::MapObject::enter_reentrant_send`]).
    /// Callers convert this into a catchable [`RuntimeError::ConcurrentMutation`].
    #[error("collection is locked by a reentrant hash/== send")]
    Locked,
    /// `slot` does not refer to a live entry. Defense-in-depth only: every
    /// caller derives `slot` from a fresh `MapObject::bucket` scan performed
    /// under the same lock discipline, so this should be unreachable in
    /// practice — it converts a hypothetical future logic bug into a
    /// diagnosable error instead of a panic.
    #[error("slot does not refer to a live entry")]
    OutOfRange,
}

#[macro_export]
macro_rules! ensure_arity {
    ($signature: expr, $args:expr, $expected:expr) => {
        if $args.len() != $expected {
            return Err(RuntimeError::Arity {
                signature: $signature,
                expected: $expected,
                found: $args.len(),
            }
            .into());
        }
    };
}

#[macro_export]
macro_rules! expect_value {
    ($value:expr, Int) => {{
        if let Some(n) = ($value).as_int() {
            n
        } else {
            return Err(RuntimeError::Type {
                expected: "Int",
                found: ($value).type_name(),
            }
            .into());
        }
    }};
    ($value:expr, Float) => {{
        if let Some(n) = ($value).as_float() {
            n
        } else {
            return Err(RuntimeError::Type {
                expected: "Float",
                found: ($value).type_name(),
            }
            .into());
        }
    }};
    ($value:expr, Bool) => {{
        if let Some(b) = ($value).as_bool() {
            b
        } else {
            return Err(RuntimeError::Type {
                expected: "Bool",
                found: ($value).type_name(),
            }
            .into());
        }
    }};
    ($value:expr, Symbol) => {{
        if let Some(s) = ($value).symbol_value() {
            s
        } else {
            return Err(RuntimeError::Type {
                expected: "Symbol",
                found: ($value).type_name(),
            }
            .into());
        }
    }};
    ($value:expr, Nil) => {{
        if ($value).is_nil() {
            ()
        } else {
            return Err(RuntimeError::Type {
                expected: "Nil",
                found: ($value).type_name(),
            }
            .into());
        }
    }};
}

// #[macro_export]
// macro_rules! ensure_instance_of {
//     ($vm:expr, $val:expr, $class_id:expr) => {{
//         let inst = expect!($val, Instance);
//         if inst.borrow().class().borrow().symbol != $class_id {
//             return Err(RuntimeError::Type {
//                 expected: $vm.symbol_to_string($class_id).borrow().as_str(),
//                 found: inst.borrow().class().borrow().name.as_str(),
//             }
//             .into());
//         }
//         inst
//     }};
// }

impl RuntimeError {
    pub(crate) fn selector_pattern_mismatch(pattern: SelectorPattern, selector: Selector, family: Value, receiver: Value) -> Self {
        Self::SelectorPatternMismatch(Box::new(SelectorPatternMismatchContext {
            pattern,
            selector,
            family,
            receiver,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn runtime_error_transport_stays_below_large_result_threshold() {
        let runtime = size_of::<RuntimeError>();
        let ph = size_of::<PhError>();

        assert!(runtime <= 120, "RuntimeError grew to {runtime} bytes; rich cold variants must be boxed");
        assert!(ph <= 120, "PhError grew to {ph} bytes; inspect the largest inline variant");
    }
}
