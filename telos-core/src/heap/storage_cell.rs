//! VM-owned payload for the source-level `StorageCell<P>` capability.

use crate::frame::FrameToken;
use crate::heap::{ClassId, ObjRef};
use crate::product::ProductLayoutId;
use crate::typing::RuntimeTypeRef;
use crate::value::Value;
use telos_semantic::attribute_analysis::AttributeStorageId;
use telos_semantic::identity::DataComponentId;

/// Physical address selected by the compiler and retained by a native cell.
#[derive(Clone, Debug)]
pub(crate) enum StorageLocator {
    InstanceField {
        owner: ObjRef,
        slot: u16,
    },
    StaticField {
        class: ClassId,
        slot: u16,
    },
    DataComponent {
        owner: ObjRef,
        component: DataComponentId,
        layout: ProductLayoutId,
        physical_slot: u32,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CellAccess {
    LoadOnly,
    LoadStore,
}

/// The unforgeable VM payload behind one `StorageCell<P>` value.
///
/// `FrameToken` is the current generation-bearing activation authority. The
/// representation control phases that revoke it on every abrupt exit are a
/// later integration seam; this payload does not claim that cleanup contract.
#[derive(Clone, Debug)]
pub(crate) struct NativeStorageCell {
    pub(crate) activation: FrameToken,
    pub(crate) storage: AttributeStorageId,
    pub(crate) representation: Value,
    pub(crate) locator: StorageLocator,
    pub(crate) exact_physical: RuntimeTypeRef,
    pub(crate) access: CellAccess,
    pub(crate) revoked: bool,
}

/// Heap object backing source-visible `StorageCell<P>`.
#[derive(Clone, Debug)]
pub struct StorageCellObject {
    pub(crate) class: ClassId,
    pub(crate) payload: NativeStorageCell,
}

impl StorageCellObject {
    pub(crate) fn trace_handles(&self, push: &mut impl FnMut(ObjRef)) {
        push(self.class);
        match &self.payload.locator {
            StorageLocator::InstanceField { owner, .. } | StorageLocator::DataComponent { owner, .. } => push(*owner),
            StorageLocator::StaticField { class, .. } => push(*class),
        }
        if let Some(representation) = self.payload.representation.gc_obj_ref() {
            push(representation);
        }
    }
}
