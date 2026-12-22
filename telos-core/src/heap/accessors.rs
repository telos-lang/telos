use crate::heap::ArgumentPackBuilderObject;
use crate::heap::ArrayLiteralBuilderObject;
use crate::heap::ArrayObject;
use crate::heap::BlockObject;
use crate::heap::BytesObject;
use crate::heap::ClassObject;
use crate::heap::ClosureObject;
use crate::heap::InstanceObject;
use crate::heap::ListObject;
use crate::heap::MapObject;
use crate::heap::ModuleObject;
use crate::heap::RangeObject;
use crate::heap::RecordLiteralBuilderObject;
use crate::heap::RecordObject;
use crate::heap::SliceObject;
use crate::heap::StringObject;
use crate::heap::TupleObject;
use crate::heap::Upvalue;
use crate::method::MethodObject;

use super::object::{BoundMethodFamilyObject, BoundMethodObject, FamilyObject, MethodFamilyObject, SelectorPatternObject, UnboundFamilyObject};
use super::{ClassId, FiberObject, Heap, ObjRef, Object};

impl Heap {
    pub fn record_literal_builder(&self, id: ObjRef) -> &RecordLiteralBuilderObject {
        match self.get(id) {
            Object::RecordLiteralBuilder(builder) => builder,
            _ => panic!("ObjRef {id:?} is not a RecordLiteralBuilderObject"),
        }
    }

    pub fn record_literal_builder_mut(&mut self, id: ObjRef) -> &mut RecordLiteralBuilderObject {
        match self.get_mut(id) {
            Object::RecordLiteralBuilder(builder) => builder,
            _ => panic!("ObjRef {id:?} is not a RecordLiteralBuilderObject"),
        }
    }

    pub fn as_record_literal_builder(&self, id: ObjRef) -> Option<&RecordLiteralBuilderObject> {
        match self.objects.get(id) {
            Some(Object::RecordLiteralBuilder(builder)) => Some(builder),
            _ => None,
        }
    }

    pub fn pack_builder(&self, id: ObjRef) -> &ArgumentPackBuilderObject {
        match self.get(id) {
            Object::PackBuilder(builder) => builder,
            _ => panic!("ObjRef {id:?} is not an ArgumentPackBuilderObject"),
        }
    }
    pub fn pack_builder_mut(&mut self, id: ObjRef) -> &mut ArgumentPackBuilderObject {
        match self.get_mut(id) {
            Object::PackBuilder(builder) => builder,
            _ => panic!("ObjRef {id:?} is not an ArgumentPackBuilderObject"),
        }
    }
    pub fn as_pack_builder(&self, id: ObjRef) -> Option<&ArgumentPackBuilderObject> {
        match self.objects.get(id) {
            Some(Object::PackBuilder(builder)) => Some(builder),
            _ => None,
        }
    }
    /// Borrows the [`ClassObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Class`].
    pub fn class(&self, id: ClassId) -> &ClassObject {
        match self.get(id) {
            Object::Class(class) => class,
            _ => panic!("ObjRef {id:?} is not a ClassObject"),
        }
    }

    /// Mutably borrows the [`ClassObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Class`].
    pub fn class_mut(&mut self, id: ClassId) -> &mut ClassObject {
        match self.get_mut(id) {
            Object::Class(class) => class,
            _ => panic!("ObjRef {id:?} is not a ClassObject"),
        }
    }

    /// Returns the [`ClassObject`] behind `id`, or `None` if `id` is not a class.
    pub fn as_class(&self, id: ObjRef) -> Option<&ClassObject> {
        match self.objects.get(id) {
            Some(Object::Class(class)) => Some(class),
            _ => None,
        }
    }

    /// Borrows the [`InstanceObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Instance`].
    pub fn instance(&self, id: ObjRef) -> &InstanceObject {
        match self.get(id) {
            Object::Instance(instance) => instance,
            _ => panic!("ObjRef {id:?} is not an InstanceObject"),
        }
    }

    /// Mutably borrows the [`InstanceObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Instance`].
    pub fn instance_mut(&mut self, id: ObjRef) -> &mut InstanceObject {
        match self.get_mut(id) {
            Object::Instance(instance) => instance,
            _ => panic!("ObjRef {id:?} is not an InstanceObject"),
        }
    }

    /// Returns the [`InstanceObject`] behind `id`, or `None` if it is not one.
    pub fn as_instance(&self, id: ObjRef) -> Option<&InstanceObject> {
        match self.objects.get(id) {
            Some(Object::Instance(instance)) => Some(instance),
            _ => None,
        }
    }

    /// Borrows the [`MethodObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Method`].
    pub fn method(&self, id: ObjRef) -> &MethodObject {
        #[cfg(test)]
        crate::vm::intrinsic_test_probe::record(|counts| counts.method_object += 1);
        match self.get(id) {
            Object::Method(method) => method,
            _ => panic!("ObjRef {id:?} is not a MethodObject"),
        }
    }

    /// Mutably borrows the [`MethodObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Method`].
    pub fn method_mut(&mut self, id: ObjRef) -> &mut MethodObject {
        match self.get_mut(id) {
            Object::Method(method) => method,
            _ => panic!("ObjRef {id:?} is not a MethodObject"),
        }
    }

    /// Borrows the [`ModuleObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Module`].
    pub fn module(&self, id: ObjRef) -> &ModuleObject {
        match self.get(id) {
            Object::Module(module) => module,
            _ => panic!("ObjRef {id:?} is not a ModuleObject"),
        }
    }

    /// Mutably borrows the [`ModuleObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Module`].
    pub fn module_mut(&mut self, id: ObjRef) -> &mut ModuleObject {
        match self.get_mut(id) {
            Object::Module(module) => module,
            _ => panic!("ObjRef {id:?} is not a ModuleObject"),
        }
    }

    /// Borrows the [`ClosureObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Closure`].
    pub fn closure(&self, id: ObjRef) -> &ClosureObject {
        match self.get(id) {
            Object::Closure(closure) => closure,
            _ => panic!("ObjRef {id:?} is not a ClosureObject"),
        }
    }

    /// Mutably borrows the [`ClosureObject`] behind `id`.
    pub fn closure_mut(&mut self, id: ObjRef) -> &mut ClosureObject {
        match self.get_mut(id) {
            Object::Closure(closure) => closure,
            _ => panic!("ObjRef {id:?} is not a ClosureObject"),
        }
    }

    /// Borrows the [`StringObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Str`].
    pub fn string(&self, id: ObjRef) -> &StringObject {
        match self.get(id) {
            Object::Str(string) => string,
            _ => panic!("ObjRef {id:?} is not a StringObject"),
        }
    }

    /// Returns the [`StringObject`] behind `id`, or `None` if it is not one.
    pub fn as_string(&self, id: ObjRef) -> Option<&StringObject> {
        match self.objects.get(id) {
            Some(Object::Str(string)) => Some(string),
            _ => None,
        }
    }

    /// Borrows the [`ListObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::List`].
    pub fn list(&self, id: ObjRef) -> &ListObject {
        match self.get(id) {
            Object::List(list) => list,
            _ => panic!("ObjRef {id:?} is not a ListObject"),
        }
    }

    /// Mutably borrows the [`ListObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::List`].
    pub fn list_mut(&mut self, id: ObjRef) -> &mut ListObject {
        match self.get_mut(id) {
            Object::List(list) => list,
            _ => panic!("ObjRef {id:?} is not a ListObject"),
        }
    }

    /// Returns the [`ListObject`] behind `id`, or `None` if it is not one.
    pub fn as_list(&self, id: ObjRef) -> Option<&ListObject> {
        match self.objects.get(id) {
            Some(Object::List(list)) => Some(list),
            _ => None,
        }
    }

    /// Borrows the [`ArrayObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Array`].
    pub fn array(&self, id: ObjRef) -> &ArrayObject {
        match self.get(id) {
            Object::Array(array) => array,
            _ => panic!("ObjRef {id:?} is not an ArrayObject"),
        }
    }

    /// Mutably borrows the [`ArrayObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Array`].
    pub fn array_mut(&mut self, id: ObjRef) -> &mut ArrayObject {
        match self.get_mut(id) {
            Object::Array(array) => array,
            _ => panic!("ObjRef {id:?} is not an ArrayObject"),
        }
    }

    /// Returns the [`ArrayObject`] behind `id`, or `None` if it is not one.
    pub fn as_array(&self, id: ObjRef) -> Option<&ArrayObject> {
        match self.objects.get(id) {
            Some(Object::Array(array)) => Some(array),
            _ => None,
        }
    }

    /// Borrows the [`BufferObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Buffer`].
    pub fn buffer(&self, id: ObjRef) -> &super::BufferObject {
        match self.get(id) {
            Object::Buffer(buffer) => buffer,
            _ => panic!("ObjRef {id:?} is not a BufferObject"),
        }
    }

    /// Mutably borrows the [`BufferObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Buffer`].
    pub fn buffer_mut(&mut self, id: ObjRef) -> &mut super::BufferObject {
        match self.get_mut(id) {
            Object::Buffer(buffer) => buffer,
            _ => panic!("ObjRef {id:?} is not a BufferObject"),
        }
    }

    /// Returns bounded storage when `id` has the expected object kind.
    pub fn as_buffer(&self, id: ObjRef) -> Option<&super::BufferObject> {
        match self.objects.get(id) {
            Some(Object::Buffer(buffer)) => Some(buffer),
            _ => None,
        }
    }

    /// Returns the internal bounded builder payload only for its nominal kind.
    pub(crate) fn as_bounded_storage(&self, id: ObjRef) -> Option<&super::BufferObject> {
        match self.objects.get(id) {
            Some(Object::BoundedStorage(storage)) => Some(storage),
            _ => None,
        }
    }

    /// Borrows the validated private bounded builder for a mechanical edit.
    pub(crate) fn bounded_storage_mut(&mut self, id: ObjRef) -> &mut super::BufferObject {
        match self.get_mut(id) {
            Object::BoundedStorage(storage) => storage,
            _ => panic!("ObjRef {id:?} is not BoundedStorage"),
        }
    }

    /// Returns the immutable payload only for the FrozenStorage nominal kind.
    pub(crate) fn as_frozen_storage(&self, id: ObjRef) -> Option<&super::VectorObject> {
        match self.objects.get(id) {
            Some(Object::FrozenStorage(storage)) => Some(storage),
            _ => None,
        }
    }

    /// Borrows immutable Vector storage. Panics only for an invalid internal handle.
    pub fn vector(&self, id: ObjRef) -> &super::VectorObject {
        match self.get(id) {
            Object::Vector(vector) => vector,
            _ => panic!("ObjRef {id:?} is not a VectorObject"),
        }
    }

    /// Returns immutable Vector storage when the handle has the expected kind.
    pub fn as_vector(&self, id: ObjRef) -> Option<&super::VectorObject> {
        match self.objects.get(id) {
            Some(Object::Vector(vector)) => Some(vector),
            _ => None,
        }
    }

    /// Borrows the normalized Slice view behind `id`.
    pub fn slice(&self, id: ObjRef) -> &SliceObject {
        match self.get(id) {
            Object::Slice(slice) => slice,
            _ => panic!("ObjRef {id:?} is not a SliceObject"),
        }
    }

    /// Returns a Slice view when `id` has the expected object kind.
    pub fn as_slice(&self, id: ObjRef) -> Option<&SliceObject> {
        match self.objects.get(id) {
            Some(Object::Slice(slice)) => Some(slice),
            _ => None,
        }
    }

    pub fn array_literal_builder(&self, id: ObjRef) -> &ArrayLiteralBuilderObject {
        match self.get(id) {
            Object::ArrayLiteralBuilder(builder) => builder,
            _ => panic!("ObjRef {id:?} is not an ArrayLiteralBuilderObject"),
        }
    }

    pub fn array_literal_builder_mut(&mut self, id: ObjRef) -> &mut ArrayLiteralBuilderObject {
        match self.get_mut(id) {
            Object::ArrayLiteralBuilder(builder) => builder,
            _ => panic!("ObjRef {id:?} is not an ArrayLiteralBuilderObject"),
        }
    }

    pub fn as_array_literal_builder(&self, id: ObjRef) -> Option<&ArrayLiteralBuilderObject> {
        match self.objects.get(id) {
            Some(Object::ArrayLiteralBuilder(builder)) => Some(builder),
            _ => None,
        }
    }

    /// Borrows the [`BytesObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Bytes`].
    pub fn bytes(&self, id: ObjRef) -> &BytesObject {
        match self.get(id) {
            Object::Bytes(bytes) => bytes,
            _ => panic!("ObjRef {id:?} is not a BytesObject"),
        }
    }

    /// Mutably borrows the [`BytesObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Bytes`].
    pub fn bytes_mut(&mut self, id: ObjRef) -> &mut BytesObject {
        match self.get_mut(id) {
            Object::Bytes(bytes) => bytes,
            _ => panic!("ObjRef {id:?} is not a BytesObject"),
        }
    }

    /// Returns the [`BytesObject`] behind `id`, or `None` if it is not one.
    pub fn as_bytes(&self, id: ObjRef) -> Option<&BytesObject> {
        match self.objects.get(id) {
            Some(Object::Bytes(bytes)) => Some(bytes),
            _ => None,
        }
    }

    /// Borrows the [`MapObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::MutMap`].
    pub fn mut_map(&self, id: ObjRef) -> &MapObject {
        match self.get(id) {
            Object::MutMap(map) => map,
            _ => panic!("ObjRef {id:?} is not an Object::MutMap"),
        }
    }

    /// Mutably borrows the [`MapObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::MutMap`].
    pub fn mut_map_mut(&mut self, id: ObjRef) -> &mut MapObject {
        match self.get_mut(id) {
            Object::MutMap(map) => map,
            _ => panic!("ObjRef {id:?} is not an Object::MutMap"),
        }
    }

    /// Returns the [`MapObject`] behind `id`, or `None` if it is not an
    /// [`Object::MutMap`].
    pub fn as_mut_map(&self, id: ObjRef) -> Option<&MapObject> {
        match self.objects.get(id) {
            Some(Object::MutMap(map)) => Some(map),
            _ => None,
        }
    }

    /// Borrows the [`MapObject`] behind `id`, treating it as an
    /// [`Object::MutSet`]'s keys-only backing store.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::MutSet`].
    pub fn mut_set(&self, id: ObjRef) -> &MapObject {
        match self.get(id) {
            Object::MutSet(set) => set,
            _ => panic!("ObjRef {id:?} is not an Object::MutSet"),
        }
    }

    /// Mutably borrows the [`MapObject`] behind `id`, treating it as an
    /// [`Object::MutSet`]'s keys-only backing store.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::MutSet`].
    pub fn mut_set_mut(&mut self, id: ObjRef) -> &mut MapObject {
        match self.get_mut(id) {
            Object::MutSet(set) => set,
            _ => panic!("ObjRef {id:?} is not an Object::MutSet"),
        }
    }

    /// Returns the [`MapObject`] behind `id`, or `None` if it is not an
    /// [`Object::MutSet`].
    pub fn as_mut_set(&self, id: ObjRef) -> Option<&MapObject> {
        match self.objects.get(id) {
            Some(Object::MutSet(set)) => Some(set),
            _ => None,
        }
    }

    /// Borrows the persistent [`PersistentKeyedObject`] behind `id`, treating it
    /// as an [`Object::Set`].
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Set`].
    pub fn set(&self, id: ObjRef) -> &super::PersistentKeyedObject {
        match self.get(id) {
            Object::Set(set) => set,
            _ => panic!("ObjRef {id:?} is not an Object::Set"),
        }
    }

    /// Returns the persistent keyed object behind `id`, or `None` if it is not an
    /// [`Object::Set`].
    pub fn as_set(&self, id: ObjRef) -> Option<&super::PersistentKeyedObject> {
        match self.objects.get(id) {
            Some(Object::Set(set)) => Some(set),
            _ => None,
        }
    }

    /// Borrows the persistent [`PersistentKeyedObject`] behind `id`, treating it
    /// as an [`Object::Map`].
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Map`].
    pub fn map(&self, id: ObjRef) -> &super::PersistentKeyedObject {
        match self.get(id) {
            Object::Map(map) => map,
            _ => panic!("ObjRef {id:?} is not an Object::Map"),
        }
    }

    /// Returns the persistent keyed object behind `id`, or `None` if it is not an
    /// [`Object::Map`].
    pub fn as_map(&self, id: ObjRef) -> Option<&super::PersistentKeyedObject> {
        match self.objects.get(id) {
            Some(Object::Map(map)) => Some(map),
            _ => None,
        }
    }

    /// Borrows the native traversal cursor behind `id`, treating it as an
    /// [`Object::SetIter`].
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::SetIter`].
    pub fn set_iter_mut(&mut self, id: ObjRef) -> &mut super::KeyedIterObject {
        match self.get_mut(id) {
            Object::SetIter(iter) => iter,
            _ => panic!("ObjRef {id:?} is not an Object::SetIter"),
        }
    }

    /// Borrows the native traversal cursor behind `id`, treating it as an
    /// [`Object::MapIter`].
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::MapIter`].
    pub fn map_iter_mut(&mut self, id: ObjRef) -> &mut super::KeyedIterObject {
        match self.get_mut(id) {
            Object::MapIter(iter) => iter,
            _ => panic!("ObjRef {id:?} is not an Object::MapIter"),
        }
    }

    /// Borrows a native mutable bag.
    pub fn mutable_bag(&self, id: ObjRef) -> &super::MutableBagObject {
        match self.get(id) {
            Object::MutableBag(bag) => bag,
            _ => panic!("ObjRef {id:?} is not an Object::MutableBag"),
        }
    }

    /// Mutably borrows a native mutable bag.
    pub fn mutable_bag_mut(&mut self, id: ObjRef) -> &mut super::MutableBagObject {
        match self.get_mut(id) {
            Object::MutableBag(bag) => bag,
            _ => panic!("ObjRef {id:?} is not an Object::MutableBag"),
        }
    }

    /// Returns a native mutable bag, or `None` for another object arm.
    pub fn as_mutable_bag(&self, id: ObjRef) -> Option<&super::MutableBagObject> {
        match self.objects.get(id) {
            Some(Object::MutableBag(bag)) => Some(bag),
            _ => None,
        }
    }

    pub fn indexed_dict(&self, id: ObjRef) -> &super::IndexedDictObject {
        match self.get(id) {
            Object::IndexedDict(dict) => dict,
            _ => panic!("ObjRef {id:?} is not an Object::IndexedDict"),
        }
    }

    pub fn indexed_dict_mut(&mut self, id: ObjRef) -> &mut super::IndexedDictObject {
        match self.get_mut(id) {
            Object::IndexedDict(dict) => dict,
            _ => panic!("ObjRef {id:?} is not an Object::IndexedDict"),
        }
    }

    pub fn as_indexed_dict(&self, id: ObjRef) -> Option<&super::IndexedDictObject> {
        match self.objects.get(id) {
            Some(Object::IndexedDict(dict)) => Some(dict),
            _ => None,
        }
    }

    pub fn ordered_set(&self, id: ObjRef) -> &super::OrderedSetObject {
        match self.get(id) {
            Object::OrderedSet(set) => set,
            _ => panic!("ObjRef {id:?} is not an Object::OrderedSet"),
        }
    }

    pub fn ordered_set_mut(&mut self, id: ObjRef) -> &mut super::OrderedSetObject {
        match self.get_mut(id) {
            Object::OrderedSet(set) => set,
            _ => panic!("ObjRef {id:?} is not an Object::OrderedSet"),
        }
    }

    pub fn as_ordered_set(&self, id: ObjRef) -> Option<&super::OrderedSetObject> {
        match self.objects.get(id) {
            Some(Object::OrderedSet(set)) => Some(set),
            _ => None,
        }
    }

    /// Borrows a private persistent hash trie node.
    pub fn persistent_hash_node(&self, id: ObjRef) -> &super::PersistentHashNode {
        match self.get(id) {
            Object::PersistentHashNode(node) => node,
            _ => panic!("ObjRef {id:?} is not an Object::PersistentHashNode"),
        }
    }

    /// Returns a private persistent hash trie node, or `None` if not one.
    pub fn as_persistent_hash_node(&self, id: ObjRef) -> Option<&super::PersistentHashNode> {
        match self.objects.get(id) {
            Some(Object::PersistentHashNode(node)) => Some(node),
            _ => None,
        }
    }

    /// Borrows a persistent Bag.
    pub fn bag(&self, id: ObjRef) -> &super::BagObject {
        match self.get(id) {
            Object::Bag(bag) => bag,
            _ => panic!("ObjRef {id:?} is not an Object::Bag"),
        }
    }

    /// Returns a persistent Bag, or `None` for another object arm.
    pub fn as_bag(&self, id: ObjRef) -> Option<&super::BagObject> {
        match self.objects.get(id) {
            Some(Object::Bag(bag)) => Some(bag),
            _ => None,
        }
    }

    /// Borrows a persistent Bijection.
    pub fn bijection(&self, id: ObjRef) -> &super::BijectionObject {
        match self.get(id) {
            Object::Bijection(b) => b,
            _ => panic!("ObjRef {id:?} is not an Object::Bijection"),
        }
    }

    /// Returns a persistent Bijection, or `None` for another object arm.
    pub fn as_bijection(&self, id: ObjRef) -> Option<&super::BijectionObject> {
        match self.objects.get(id) {
            Some(Object::Bijection(b)) => Some(b),
            _ => None,
        }
    }

    /// Borrows the [`TupleObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Tuple`].
    pub fn tuple(&self, id: ObjRef) -> &TupleObject {
        match self.get(id) {
            Object::Tuple(tuple) => tuple,
            _ => panic!("ObjRef {id:?} is not an Object::Tuple"),
        }
    }

    /// Returns the [`TupleObject`] behind `id`, or `None` if it is not an
    /// [`Object::Tuple`].
    ///
    /// There is deliberately no `tuple_mut` — `Tuple` is immutable by
    /// representation (`docs/spec/v0.2/core/tuple-and-range.md` §1); a mutable
    /// accessor here would be the one way a later diff could accidentally
    /// reintroduce mutation.
    pub fn as_tuple(&self, id: ObjRef) -> Option<&TupleObject> {
        match self.objects.get(id) {
            Some(Object::Tuple(tuple)) => Some(tuple),
            _ => None,
        }
    }

    /// Returns the [`super::TupleSliceObject`] behind `id`, if it is an [`Object::TupleSlice`].
    pub fn as_tuple_slice(&self, id: ObjRef) -> Option<&super::TupleSliceObject> {
        match self.objects.get(id) {
            Some(Object::TupleSlice(slice)) => Some(slice),
            _ => None,
        }
    }

    /// Returns the [`super::MetadataTupleObject`] behind `id`, if it is an [`Object::MetadataTuple`].
    pub fn as_metadata_tuple(&self, id: ObjRef) -> Option<&super::MetadataTupleObject> {
        match self.objects.get(id) {
            Some(Object::MetadataTuple(meta)) => Some(meta),
            _ => None,
        }
    }

    /// Returns true when `id` refers to a dense root [`Object::Tuple`], an
    /// immutable [`Object::TupleSlice`], or a lazy [`Object::MetadataTuple`].
    pub fn is_tuple_like(&self, id: ObjRef) -> bool {
        matches!(self.objects.get(id), Some(Object::Tuple(_) | Object::TupleSlice(_) | Object::MetadataTuple(_)))
    }

    /// Borrows the immutable [`RecordObject`] behind `id`.
    pub fn record(&self, id: ObjRef) -> &RecordObject {
        match self.get(id) {
            Object::Record(record) => record,
            _ => panic!("ObjRef {id:?} is not an Object::Record"),
        }
    }

    /// Returns the immutable [`RecordObject`] behind `id`, if present.
    /// There is deliberately no `record_mut`.
    pub fn as_record(&self, id: ObjRef) -> Option<&RecordObject> {
        match self.objects.get(id) {
            Some(Object::Record(record)) => Some(record),
            _ => None,
        }
    }

    /// Borrows the [`RangeObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Range`].
    pub fn range(&self, id: ObjRef) -> &RangeObject {
        match self.get(id) {
            Object::Range(range) => range,
            _ => panic!("ObjRef {id:?} is not an Object::Range"),
        }
    }

    /// Returns the [`RangeObject`] behind `id`, or `None` if it is not an
    /// [`Object::Range`].
    ///
    /// There is deliberately no `range_mut`: bound descriptors are immutable.
    pub fn as_range(&self, id: ObjRef) -> Option<&RangeObject> {
        match self.objects.get(id) {
            Some(Object::Range(range)) => Some(range),
            _ => None,
        }
    }

    /// Borrows the [`FiberObject`] behind `id`
    /// ([ADR-0030](../../../docs/adr/accepted/0030-fibers-and-futures-cooperative-concurrency.md) §2).
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Fiber`].
    pub fn fiber(&self, id: ObjRef) -> &FiberObject {
        match self.get(id) {
            Object::Fiber(fiber) => fiber,
            _ => panic!("ObjRef {id:?} is not a FiberObject"),
        }
    }

    /// Mutably borrows the [`FiberObject`] behind `id`
    /// ([ADR-0030](../../../docs/adr/accepted/0030-fibers-and-futures-cooperative-concurrency.md) §2).
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Fiber`].
    pub fn fiber_mut(&mut self, id: ObjRef) -> &mut FiberObject {
        match self.get_mut(id) {
            Object::Fiber(fiber) => fiber,
            _ => panic!("ObjRef {id:?} is not a FiberObject"),
        }
    }

    /// Returns the [`FiberObject`] behind `id`, or `None` if it is not one
    /// ([ADR-0030](../../../docs/adr/accepted/0030-fibers-and-futures-cooperative-concurrency.md) §2).
    pub fn as_fiber(&self, id: ObjRef) -> Option<&FiberObject> {
        match self.objects.get(id) {
            Some(Object::Fiber(fiber)) => Some(fiber),
            _ => None,
        }
    }

    /// Borrows the [`FamilyObject`] behind `id` (selectors.md §3).
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Family`].
    pub fn family(&self, id: ObjRef) -> &FamilyObject {
        match self.get(id) {
            Object::Family(family) => family,
            _ => panic!("ObjRef {id:?} is not an Object::Family"),
        }
    }

    /// Returns the [`FamilyObject`] behind `id`, or `None` if it is not one.
    ///
    /// There is deliberately no `family_mut` — a `Family` is immutable once
    /// constructed (all fields are immutable and set once at
    /// [`crate::bytecode::Bytecode::MakeFamily`]).
    pub fn as_family(&self, id: ObjRef) -> Option<&FamilyObject> {
        match self.objects.get(id) {
            Some(Object::Family(family)) => Some(family),
            _ => None,
        }
    }

    pub fn unbound_family(&self, id: ObjRef) -> &UnboundFamilyObject {
        match self.get(id) {
            Object::UnboundFamily(family) => family,
            _ => panic!("ObjRef {id:?} is not an Object::UnboundFamily"),
        }
    }

    pub fn as_unbound_family(&self, id: ObjRef) -> Option<&UnboundFamilyObject> {
        match self.objects.get(id) {
            Some(Object::UnboundFamily(family)) => Some(family),
            _ => None,
        }
    }

    pub fn selector_pattern(&self, id: ObjRef) -> &SelectorPatternObject {
        match self.get(id) {
            Object::SelectorPattern(pat) => pat,
            _ => panic!("ObjRef {id:?} is not an Object::SelectorPattern"),
        }
    }

    pub fn as_selector_pattern(&self, id: ObjRef) -> Option<&SelectorPatternObject> {
        match self.objects.get(id) {
            Some(Object::SelectorPattern(pat)) => Some(pat),
            _ => None,
        }
    }

    /// Borrows the immutable [`MethodFamilyObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::MethodFamily`].
    pub fn method_family(&self, id: ObjRef) -> &MethodFamilyObject {
        match self.get(id) {
            Object::MethodFamily(family) => family,
            _ => panic!("ObjRef {id:?} is not a MethodFamilyObject"),
        }
    }

    /// Borrows the immutable [`BoundMethodFamilyObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::BoundMethodFamily`].
    pub fn bound_method_family(&self, id: ObjRef) -> &BoundMethodFamilyObject {
        match self.get(id) {
            Object::BoundMethodFamily(family) => family,
            _ => panic!("ObjRef {id:?} is not a BoundMethodFamilyObject"),
        }
    }

    /// Borrows the [`BlockObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Block`].
    pub fn block(&self, id: ObjRef) -> &BlockObject {
        match self.get(id) {
            Object::Block(block) => block,
            _ => panic!("ObjRef {id:?} is not a BlockObject"),
        }
    }

    /// Mutably borrows the [`BlockObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Block`].
    pub fn block_mut(&mut self, id: ObjRef) -> &mut BlockObject {
        match self.get_mut(id) {
            Object::Block(block) => block,
            _ => panic!("ObjRef {id:?} is not a BlockObject"),
        }
    }

    /// Borrows the [`BoundMethodObject`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::BoundMethod`].
    pub fn bound_method(&self, id: ObjRef) -> &BoundMethodObject {
        match self.get(id) {
            Object::BoundMethod(bound) => bound,
            _ => panic!("ObjRef {id:?} is not a BoundMethodObject"),
        }
    }

    /// Borrows the [`Upvalue`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Upvalue`].
    pub fn upvalue(&self, id: ObjRef) -> &Upvalue {
        match self.get(id) {
            Object::Upvalue(upvalue) => upvalue,
            _ => panic!("ObjRef {id:?} is not an Upvalue"),
        }
    }

    /// Mutably borrows the [`Upvalue`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::Upvalue`].
    pub fn upvalue_mut(&mut self, id: ObjRef) -> &mut Upvalue {
        match self.get_mut(id) {
            Object::Upvalue(upvalue) => upvalue,
            _ => panic!("ObjRef {id:?} is not an Upvalue"),
        }
    }

    /// Returns the [`ClosureObject`] behind `id`, or `None` if it is not one.
    pub fn as_closure(&self, id: ObjRef) -> Option<&ClosureObject> {
        match self.objects.get(id) {
            Some(Object::Closure(closure)) => Some(closure),
            _ => None,
        }
    }

    /// Borrows the [`num_bigint::BigInt`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or does not refer to an [`Object::LargeInt`].
    pub fn large_int(&self, id: ObjRef) -> &num_bigint::BigInt {
        match self.get(id) {
            Object::LargeInt(val) => val,
            _ => panic!("ObjRef {id:?} is not a LargeInt"),
        }
    }

    /// Returns the [`num_bigint::BigInt`] behind `id`, or `None` if it is not one.
    pub fn as_large_int(&self, id: ObjRef) -> Option<&num_bigint::BigInt> {
        match self.objects.get(id) {
            Some(Object::LargeInt(val)) => Some(val),
            _ => None,
        }
    }

    pub fn project(&self, id: ObjRef) -> &crate::heap::reflection::ProjectObject {
        match self.get(id) {
            Object::Project(proj) => proj,
            _ => panic!("ObjRef {id:?} is not a ProjectObject"),
        }
    }

    pub fn debug_formatter(&self, id: ObjRef) -> &crate::heap::debug_format::DebugFormatterObject {
        match self.get(id) {
            Object::DebugFormatter(fmt) => fmt,
            _ => panic!("ObjRef {id:?} is not a DebugFormatterObject"),
        }
    }

    pub fn debug_builder(&self, id: ObjRef) -> &crate::heap::debug_format::DebugBuilderObject {
        match self.get(id) {
            Object::DebugBuilder(b) => b,
            _ => panic!("ObjRef {id:?} is not a DebugBuilderObject"),
        }
    }

    pub fn debug_builder_mut(&mut self, id: ObjRef) -> &mut crate::heap::debug_format::DebugBuilderObject {
        match self.get_mut(id) {
            Object::DebugBuilder(b) => b,
            _ => panic!("ObjRef {id:?} is not a DebugBuilderObject"),
        }
    }

    pub fn export_table(&self, id: ObjRef) -> &crate::heap::reflection::ExportTableObject {
        match self.get(id) {
            Object::ExportTable(t) => t,
            _ => panic!("ObjRef {id:?} is not an ExportTableObject"),
        }
    }

    pub fn export_table_mut(&mut self, id: ObjRef) -> &mut crate::heap::reflection::ExportTableObject {
        match self.get_mut(id) {
            Object::ExportTable(t) => t,
            _ => panic!("ObjRef {id:?} is not an ExportTableObject"),
        }
    }

    pub fn child_module_table(&self, id: ObjRef) -> &crate::heap::reflection::ChildModuleTableObject {
        match self.get(id) {
            Object::ChildModuleTable(t) => t,
            _ => panic!("ObjRef {id:?} is not a ChildModuleTableObject"),
        }
    }

    pub fn child_module_table_mut(&mut self, id: ObjRef) -> &mut crate::heap::reflection::ChildModuleTableObject {
        match self.get_mut(id) {
            Object::ChildModuleTable(t) => t,
            _ => panic!("ObjRef {id:?} is not a ChildModuleTableObject"),
        }
    }

    pub fn module_identity(&self, id: ObjRef) -> &crate::heap::reflection::ModuleIdentityObject {
        match self.get(id) {
            Object::ModuleIdentity(mid) => mid,
            _ => panic!("ObjRef {id:?} is not a ModuleIdentityObject"),
        }
    }

    pub fn package_identity(&self, id: ObjRef) -> &crate::heap::reflection::PackageIdentityObject {
        match self.get(id) {
            Object::PackageIdentity(pid) => pid,
            _ => panic!("ObjRef {id:?} is not a PackageIdentityObject"),
        }
    }

    pub fn project_identity(&self, id: ObjRef) -> &crate::heap::reflection::ProjectIdentityObject {
        match self.get(id) {
            Object::ProjectIdentity(pid) => pid,
            _ => panic!("ObjRef {id:?} is not a ProjectIdentityObject"),
        }
    }

    pub fn as_typing_object(&self, id: ObjRef) -> Option<&crate::heap::TypingObject> {
        match self.objects.get(id) {
            Some(Object::Typing(t)) => Some(t),
            _ => None,
        }
    }

    pub fn as_typing_object_mut(&mut self, id: ObjRef) -> Option<&mut crate::heap::TypingObject> {
        match self.objects.get_mut(id) {
            Some(Object::Typing(t)) => Some(t),
            _ => None,
        }
    }

    pub fn typing_object(&self, id: ObjRef) -> &crate::heap::TypingObject {
        match self.get(id) {
            Object::Typing(t) => t,
            _ => panic!("ObjRef {id:?} is not a TypingObject"),
        }
    }

    pub fn typing_object_mut(&mut self, id: ObjRef) -> &mut crate::heap::TypingObject {
        match self.get_mut(id) {
            Object::Typing(t) => t,
            _ => panic!("ObjRef {id:?} is not a TypingObject"),
        }
    }

    pub fn as_data(&self, id: ObjRef) -> Option<&crate::heap::DataObject> {
        match self.objects.get(id) {
            Some(Object::Data(d)) => Some(d),
            _ => None,
        }
    }

    pub fn as_data_mut(&mut self, id: ObjRef) -> Option<&mut crate::heap::DataObject> {
        match self.objects.get_mut(id) {
            Some(Object::Data(d)) => Some(d),
            _ => None,
        }
    }

    pub fn data(&self, id: ObjRef) -> &crate::heap::DataObject {
        match self.get(id) {
            Object::Data(d) => d,
            _ => panic!("ObjRef {id:?} is not a DataObject"),
        }
    }

    pub fn data_mut(&mut self, id: ObjRef) -> &mut crate::heap::DataObject {
        match self.get_mut(id) {
            Object::Data(d) => d,
            _ => panic!("ObjRef {id:?} is not a DataObject"),
        }
    }
}
