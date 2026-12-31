//! Method to semantic signature side table.
//! Keeps runtime `MethodObject`s compact while allowing reflection to inspect static typing metadata.

use crate::heap::ObjRef;
use crate::typing::handle::{MetadataPoolId, RuntimeTypeRef};
use std::collections::HashMap;
use telos_type_meta::declaration::CallableRecordId;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RuntimeCallableRef {
    pub pool: MetadataPoolId,
    pub record: CallableRecordId,
}

/// VM-owned mapping from live MethodObject `ObjRef` to stable callable metadata.
#[derive(Clone, Debug, Default)]
pub struct MethodSemanticIndex {
    by_method: HashMap<ObjRef, RuntimeCallableRef>,
    /// Generated stub return-type overrides (for example transforming proxy
    /// stubs whose exposed result contract `FR<R>` differs from the source
    /// callable record's return type).
    result_overrides: HashMap<ObjRef, RuntimeTypeRef>,
}

impl MethodSemanticIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, method: ObjRef, callable: RuntimeCallableRef) {
        self.by_method.insert(method, callable);
    }

    /// Associates `method` with exact callable metadata without replacing an
    /// existing identity. Repeating the same association is idempotent.
    pub fn insert_if_consistent(&mut self, method: ObjRef, callable: RuntimeCallableRef) -> Result<(), RuntimeCallableRef> {
        match self.by_method.get(&method).copied() {
            Some(existing) if existing != callable => Err(existing),
            Some(_) => Ok(()),
            None => {
                self.by_method.insert(method, callable);
                Ok(())
            }
        }
    }

    pub fn insert_result_override(&mut self, method: ObjRef, result: RuntimeTypeRef) {
        self.result_overrides.insert(method, result);
    }

    pub fn result_override(&self, method: ObjRef) -> Option<RuntimeTypeRef> {
        self.result_overrides.get(&method).copied()
    }

    pub fn get(&self, method: ObjRef) -> Option<RuntimeCallableRef> {
        self.by_method.get(&method).copied()
    }

    pub fn remove(&mut self, method: ObjRef) {
        self.by_method.remove(&method);
        self.result_overrides.remove(&method);
    }

    pub fn clear(&mut self) {
        self.by_method.clear();
        self.result_overrides.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slotmap::Key;

    #[test]
    fn exact_method_metadata_registration_is_idempotent_and_conflict_safe() {
        let method = ObjRef::null();
        let first = RuntimeCallableRef {
            pool: MetadataPoolId(1),
            record: CallableRecordId(7),
        };
        let conflicting = RuntimeCallableRef {
            pool: MetadataPoolId(1),
            record: CallableRecordId(8),
        };
        let mut index = MethodSemanticIndex::new();

        assert_eq!(index.insert_if_consistent(method, first), Ok(()));
        assert_eq!(index.insert_if_consistent(method, first), Ok(()));
        assert_eq!(index.insert_if_consistent(method, conflicting), Err(first));
        assert_eq!(index.get(method), Some(first));
    }
}

use telos_native_meta::{ImplementationProvenance, NativeIntrinsicId, NativeModuleFunctionKey, NativeSourceSpec, PrimitiveAbi, PrimitiveKey};

/// VM-owned runtime implementation provenance metadata.
#[derive(Clone, Copy, Debug)]
pub struct RuntimeImplementationRef {
    pub kind: ImplementationProvenance,
    pub key: Option<PrimitiveKey>,
    /// Exact canonical module-function identity for native module methods.
    pub module_function: Option<NativeModuleFunctionKey>,
    pub trait_default: Option<telos_native_meta::NativeTraitDefaultKey>,
    pub intrinsic: Option<NativeIntrinsicId>,
    pub abi: Option<PrimitiveAbi>,
    pub source: Option<NativeSourceSpec>,
}

/// VM-owned mapping from live MethodObject `ObjRef` to implementation provenance.
#[derive(Clone, Debug, Default)]
pub struct MethodImplementationIndex {
    by_method: HashMap<ObjRef, RuntimeImplementationRef>,
}

impl MethodImplementationIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, method: ObjRef, impl_ref: RuntimeImplementationRef) {
        self.by_method.insert(method, impl_ref);
    }

    pub fn get(&self, method: ObjRef) -> Option<RuntimeImplementationRef> {
        self.by_method.get(&method).copied()
    }

    pub fn remove(&mut self, method: ObjRef) {
        self.by_method.remove(&method);
    }

    pub fn clear(&mut self) {
        self.by_method.clear();
    }
}
