//! Heap-allocated VM backing objects for `DebugFormatter` and its structured
//! builders (`DebugStruct`, `DebugTuple`, `DebugList`, `DebugMap`, `DebugSet`).

use crate::heap::ObjRef;
use crate::value::pretty::{DebugToken, PrettyDoc, PrettyEntry};
use crate::vm::console_intrinsic::ExecutablePrettyConfig;
use std::cell::RefCell;
use std::rc::Rc;

/// Shared mutable formatting state owned by one [`DebugFormatterObject`].
#[derive(Debug)]
pub struct DebugFormatterState {
    pub config: ExecutablePrettyConfig,
    pub depth: usize,
    pub is_pretty: bool,
    pub ancestors: Vec<ObjRef>,
    pub output: Option<PrettyDoc>,
}

/// Backing object for `universe.text.format::DebugFormatter`.
#[derive(Clone, Debug)]
pub struct DebugFormatterObject {
    pub state: Rc<RefCell<DebugFormatterState>>,
}

impl DebugFormatterObject {
    pub fn new(config: ExecutablePrettyConfig, depth: usize, is_pretty: bool, ancestors: Vec<ObjRef>) -> Self {
        Self {
            state: Rc::new(RefCell::new(DebugFormatterState {
                config,
                depth,
                is_pretty,
                ancestors,
                output: None,
            })),
        }
    }
}

/// Discriminant for the five native `DebugFormatter` builder classes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DebugBuilderKind {
    Struct,
    Tuple,
    List,
    Map,
    Set,
}

/// Backing object for `DebugStruct`, `DebugTuple`, `DebugList`, `DebugMap`, and `DebugSet`.
#[derive(Debug)]
pub struct DebugBuilderObject {
    pub kind: DebugBuilderKind,
    /// GC-traced handle to the owning [`DebugFormatterObject`].
    pub formatter: ObjRef,
    pub open: &'static str,
    pub close: &'static str,
    pub prefix: Option<(String, DebugToken)>,
    pub items: Vec<PrettyEntry>,
    pub non_exhaustive: bool,
    pub finished: bool,
}
