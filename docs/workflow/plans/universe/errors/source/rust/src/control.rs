//! VM transfer state. H is a stable traced root handle supplied by the VM.
//! Never instantiate it with an unregistered, movable heap pointer.
use crate::{MAX_DISPLACED, MAX_FRAMES, Witness};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    Source {
        module: Arc<str>,
        file: Option<Arc<str>>,
        start: usize,
        end: usize,
        line: Option<usize>,
        column: Option<usize>,
    },
    Native(Arc<str>),
    Unavailable,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameKind {
    Call(Arc<str>),
    Fiber,
    Await,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// Execution identity, including the fiber generation. Recursive activations
    /// with the same source span have different tokens.
    pub token: u64,
    pub kind: FrameKind,
    pub at: Origin,
}
#[derive(Debug)]
pub struct Payload<H> {
    pub handle: H,
    pub evidence: Witness,
}
#[derive(Debug)]
struct Occurrence<H> {
    payload: Payload<H>,
    origin: Origin,
    caller: Option<Origin>,
    help: Option<Arc<str>>,
}
#[derive(Debug)]
pub struct Raised<H> {
    occurrence: Arc<Occurrence<H>>,
    trace: Arc<[Frame]>,
    trace_cut: bool,
    trace_disabled: Option<Arc<str>>,
    displaced: Option<Arc<Raised<H>>>,
    displaced_cut: bool,
}
impl<H> Clone for Raised<H> {
    fn clone(&self) -> Self {
        Self {
            occurrence: self.occurrence.clone(),
            trace: self.trace.clone(),
            trace_cut: self.trace_cut,
            trace_disabled: self.trace_disabled.clone(),
            displaced: self.displaced.clone(),
            displaced_cut: self.displaced_cut,
        }
    }
}
impl<H> Raised<H> {
    /// Only the terminal native implementation reaches this point, after
    /// mediation and the checked Dynamic boundary. No guest sends here.
    pub fn new(
        payload: Payload<H>,
        origin: Origin,
        extraction_caller: Option<Origin>,
        safe_suggestion: Option<Arc<str>>,
        capture_disabled: Option<Arc<str>>,
    ) -> Self {
        Self {
            occurrence: Arc::new(Occurrence {
                payload,
                origin,
                caller: extraction_caller,
                help: safe_suggestion,
            }),
            trace: Arc::from([]),
            trace_cut: false,
            trace_disabled: capture_disabled,
            displaced: None,
            displaced_cut: false,
        }
    }
    pub fn payload(&self) -> &Payload<H> {
        &self.occurrence.payload
    }
    pub fn origin(&self) -> &Origin {
        &self.occurrence.origin
    }
    pub fn primary_location(&self) -> &Origin {
        self.occurrence.caller.as_ref().unwrap_or(self.origin())
    }
    pub fn help(&self) -> Option<&str> {
        self.occurrence.help.as_deref()
    }
    pub fn frames(&self) -> &[Frame] {
        &self.trace
    }
    pub fn trace_cut(&self) -> bool {
        self.trace_cut
    }
    pub fn unavailable(&self) -> Option<&str> {
        self.trace_disabled.as_deref()
    }
    pub fn displaced(&self) -> Option<&Self> {
        self.displaced.as_deref()
    }
    pub fn displaced_cut(&self) -> bool {
        self.displaced_cut
    }
    pub fn same_occurrence(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.occurrence, &other.occurrence)
    }
    pub fn rethrow<T>(&self) -> Exit<T, H> {
        Exit::Raise(self.clone())
    }

    /// Call before losing a protected range or clearing a parked fiber.
    /// The iterator must contain the newly crossed segment, inside out.
    pub fn crossing(mut self, frames: impl IntoIterator<Item = Frame>) -> Self {
        if self.trace_cut || self.trace_disabled.is_some() {
            return self;
        }
        let mut next = self.trace.to_vec();
        for frame in frames {
            if next.iter().any(|f| f.token == frame.token) {
                continue;
            }
            if next.len() == MAX_FRAMES {
                self.trace_cut = true;
                break;
            }
            next.push(frame);
        }
        if next.len() != self.trace.len() {
            self.trace = next.into();
        }
        self
    }

    /// Append the pending history after the winner's own history. Share
    /// payloads and frame arrays. Never mutate a view already seen by a handler.
    pub fn displacing(self, prior: Self) -> Self {
        if self.same_occurrence(&prior) {
            return self;
        }
        let mut chain = Vec::with_capacity(MAX_DISPLACED + 1);
        let mut cut = false;
        for first in [&self, &prior] {
            let mut cursor = Some(first);
            while let Some(current) = cursor {
                if !chain.iter().any(|v: &Self| v.same_occurrence(current)) {
                    if chain.len() > MAX_DISPLACED {
                        cut = true;
                        break;
                    }
                    chain.push(current.clone());
                }
                cut |= current.displaced_cut;
                cursor = current.displaced();
            }
            if cut {
                break;
            }
        }
        let mut tail = None;
        for mut view in chain.into_iter().rev() {
            view.displaced_cut = tail.is_none() && cut;
            view.displaced = tail;
            tail = Some(Arc::new(view));
        }
        tail.as_deref().expect("winner is always retained").clone()
    }

    /// Called by the active, suspended and published owners' root visitors.
    pub fn trace_roots(&self, mut visit: impl FnMut(&Payload<H>)) {
        let mut cursor = Some(self);
        while let Some(r) = cursor {
            visit(r.payload());
            cursor = r.displaced();
        }
    }
}

/// Termination has no guest witness. No adapter may wrap it in a MessageError.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Stop {
    Fatal,
    Cancelled,
    HardBudget,
    ProcessExit(i32),
}
#[derive(Debug)]
pub enum Exit<T, H> {
    Return(T),
    Raise(Raised<H>),
    NonLocal { destination: u64, value: H },
    Decline { probe: u64 },
    Host(Stop),
}
impl<T, H> Exit<T, H> {
    pub fn then<U>(self, next: impl FnOnce(T) -> Exit<U, H>) -> Exit<U, H> {
        match self {
            Exit::Return(v) => next(v),
            Exit::Raise(r) => Exit::Raise(r),
            Exit::Host(s) => Exit::Host(s),
            Exit::Decline { probe } => Exit::Decline { probe },
            Exit::NonLocal { destination, value } => Exit::NonLocal { destination, value },
        }
    }
    /// The protected extent has already ended. A failure from the callback
    /// can only be caught by an outer handler. 'matches' executes a proved
    /// runtime type test against the top payload alone.
    pub fn on(self, matches: impl FnOnce(&Payload<H>) -> bool, recover: impl FnOnce(Raised<H>) -> Self) -> Self {
        if let Self::Raise(occurrence) = self {
            if matches(occurrence.payload()) {
                recover(occurrence)
            } else {
                Self::Raise(occurrence)
            }
        } else {
            self
        }
    }
    pub fn attempt_raised(self) -> Exit<Result<T, Raised<H>>, H> {
        match self {
            Self::Raise(r) => Exit::Return(Err(r)),
            other => other.then(|v| Exit::Return(Ok(v))),
        }
    }
    pub fn attempt(self) -> Exit<Result<T, Payload<H>>, H>
    where
        H: Clone,
    {
        self.attempt_raised().then(|value| {
            Exit::Return(value.map_err(|r| Payload {
                handle: r.payload().handle.clone(),
                evidence: r.payload().evidence,
            }))
        })
    }

    /// Suspension is represented by retaining this pending activation in
    /// the fiber. It does not produce an Exit and cannot trigger cleanup.
    pub fn begin_cleanup(self) -> Result<Pending<T, H>, Stop> {
        match self {
            Self::Host(s) => Err(s),
            saved => Ok(Pending(saved)),
        }
    }
    pub fn ensure<U>(self, cleanup: impl FnOnce() -> Exit<U, H>) -> Self {
        match self.begin_cleanup() {
            Err(s) => Self::Host(s),
            Ok(saved) => saved.resume(cleanup()),
        }
    }
}

/// A suspended cleanup owns a single-use continuation. Its root visitor
/// includes pending returns and nonlocal payloads, including during reentry.
#[must_use]
pub struct Pending<T, H>(Exit<T, H>);
impl<T, H> Pending<T, H> {
    pub fn trace_roots(&self, return_value: impl FnOnce(&T), mut handle: impl FnMut(&H)) {
        match &self.0 {
            Exit::Return(v) => return_value(v),
            Exit::Raise(r) => r.trace_roots(|p| handle(&p.handle)),
            Exit::NonLocal { value, .. } => handle(value),
            _ => (),
        }
    }
    pub fn resume<U>(self, cleanup: Exit<U, H>) -> Exit<T, H> {
        match cleanup {
            Exit::Raise(winner) => Exit::Raise(match self.0 {
                Exit::Raise(old) => winner.displacing(old),
                _ => winner,
            }),
            other => other.then(|_| self.0),
        }
    }
}
