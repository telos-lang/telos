//! User-defined object instances.
//!
//! An [`InstanceObject`] is a heap [`Object`](crate::heap::Object): a [`ClassId`]
//! plus a per-instance field table. Its class link is a handle
//! ([ADR-0009](../../../docs/adr/accepted/0009-handle-arena-heap.md)); its fields hold
//! `Copy` [`Value`]s.

use crate::heap::{ClassId, Heap};
use crate::value::Value;

/// An instance of a user-defined class: its class handle and its fields.
#[derive(Debug, Clone)]
pub struct InstanceObject {
    /// Handle to the class this object is an instance of.
    pub class: ClassId,
    /// Instance fields, stored as a fixed-size slot vector (ADR-0011).
    pub slots: Box<[Value]>,
    /// VM-only capability state for generated proxy instances. Ordinary
    /// instances leave this empty.
    pub(crate) proxy_state: Option<std::sync::Arc<crate::vm::proxy::ProxyInstanceRuntimeState>>,
}

impl InstanceObject {
    /// Creates an instance of `class` with `field_count` slots, initialized to `Value::nil()` (ADR-0011).
    pub fn new(class: ClassId, field_count: u16) -> Self {
        Self {
            class,
            slots: vec![Value::nil(); field_count as usize].into_boxed_slice(),
            proxy_state: None,
        }
    }

    /// Renders this instance's debug form, `"<ClassName instance>"`, resolving
    /// the class name through `heap`.
    pub fn to_debug(&self, heap: &Heap) -> String {
        format!("<{} instance>", heap.class(self.class).name)
    }
}
