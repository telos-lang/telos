//! Bounded, strictly non-dispatching passive runtime heap inspection.
//!
//! NEVER invokes Telos `toString`, getters, methods, or compiles/runs code.
//! NEVER calls `Heap::iter_objects`. Starts solely from approved session roots
//! and walks via `VM::visit_loaded_classes` and raw `Heap::try_get`.

use crate::system::identity::RuntimeIdentityTable;
use crate::system::limits::HostLimits;
use crate::system::protocol::{
    RuntimeClassDto, RuntimeObjectDto, RuntimeOwnDataSlotDto, RuntimeScalarDto,
    RuntimeSnapshotDto, RuntimeTruncationDto, RuntimeTruncationReasonDto, RuntimeValueDto,
};
use crate::system::static_world::RuntimeStaticLinks;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use telos_core::heap::{ClassId, ObjRef, Object};
use telos_core::value::Value;
use telos_core::vm::VM;

#[derive(Default)]
struct BudgetTracker {
    bytes_used: usize,
    max_bytes: usize,
    truncation: RuntimeTruncationDto,
}

impl BudgetTracker {
    fn account(&mut self, approx_bytes: usize) -> bool {
        if self.bytes_used.saturating_add(approx_bytes) > self.max_bytes {
            self.truncation.byte_limit_reached = true;
            return false;
        }
        self.bytes_used += approx_bytes;
        true
    }
}

/// Projects one cell return `Value` cleanly without dispatching.
pub fn project_cell_value_passive(
    vm: &VM,
    value: Value,
    identities: &mut RuntimeIdentityTable,
    limits: &HostLimits,
) -> RuntimeValueDto {
    let mut tracker = BudgetTracker {
        bytes_used: 0,
        max_bytes: limits.runtime_max_total_bytes,
        truncation: RuntimeTruncationDto::default(),
    };
    project_value(vm, value, identities, limits, &mut tracker)
}

/// Captures a bounded, passive runtime snapshot starting from `module_ref` globals,
/// loaded non-privileged user/package modules, and optional `last_value`.
pub fn inspect_runtime_passive(
    vm: &VM,
    module_ref: ObjRef,
    last_value: Option<Value>,
    runtime_version: &str,
    identities: &mut RuntimeIdentityTable,
    limits: &HostLimits,
    static_links: &RuntimeStaticLinks,
) -> RuntimeSnapshotDto {
    identities.prune_collected(|obj| vm.heap.try_get(obj).is_some());

    let mut tracker = BudgetTracker {
        bytes_used: 0,
        max_bytes: limits.runtime_max_total_bytes,
        truncation: RuntimeTruncationDto::default(),
    };

    // Build canonical runtime ClassId -> static declarationIdentityKey map without name matching.
    let mut class_to_decl_key: HashMap<ClassId, String> = HashMap::new();
    for (decl_id, decl_key_opt, meta_key_opt) in &static_links.declarations {
        if let Ok(class_id) = vm.resolve_declaration_class(decl_id) {
            if let Some(decl_key) = decl_key_opt {
                class_to_decl_key.insert(class_id, decl_key.clone());
            }
            if let Some(meta_key) = meta_key_opt
                && let Some(Object::Class(c)) = vm.heap.try_get(class_id)
            {
                class_to_decl_key.insert(c.class, meta_key.clone());
            }
        }
    }

    // 1. Project loaded classes via VM::visit_loaded_classes (zero heap scan).
    let mut loaded_classes = Vec::new();
    let mut seen_classes = HashSet::new();
    let mut ordered_classes: Vec<(ClassId, String, ClassId, Option<ClassId>)> = Vec::new();
    vm.visit_loaded_classes(|class_id, class_obj| {
        if seen_classes.insert(class_id) {
            ordered_classes.push((
                class_id,
                class_obj.name.clone(),
                class_obj.class,
                class_obj.superclass,
            ));
        }
    });
    ordered_classes.sort_by(|a, b| {
        class_to_decl_key
            .contains_key(&b.0)
            .cmp(&class_to_decl_key.contains_key(&a.0))
            .then_with(|| a.1.cmp(&b.1))
    });
    for (class_id, display_name, meta_id, super_id) in
        ordered_classes.into_iter().take(limits.runtime_max_classes)
    {
        if !tracker.account(128 + display_name.len()) {
            break;
        }
        let runtime_identity_key = identities.key_for_obj(class_id);
        let metaclass_runtime_identity_key = identities.key_for_obj(meta_id);
        let superclass_runtime_identity_key = Some(super_id.map(|sid| identities.key_for_obj(sid)));
        loaded_classes.push(RuntimeClassDto {
            runtime_identity_key,
            declaration_identity_key: class_to_decl_key.get(&class_id).cloned(),
            display_name,
            metaclass_runtime_identity_key,
            superclass_runtime_identity_key,
        });
    }

    // 2. Collect root ObjRefs from session module globals, non-Universe loaded modules, and last cell value.
    let mut queue: VecDeque<(ObjRef, usize)> = VecDeque::new();
    let mut queued: HashSet<ObjRef> = HashSet::new();

    if let Some(Object::Module(mod_obj)) = vm.heap.try_get(module_ref) {
        for &val in &mod_obj.globals {
            if let Some(obj) = val.as_obj()
                && is_inspectable_object(vm, obj)
                && queued.insert(obj)
            {
                queue.push_back((obj, 0));
            }
        }
    }
    let mut extra_modules: Vec<(String, ObjRef)> = vm
        .module_registry
        .iter()
        .filter(|(mod_id, record)| {
            !mod_id.project.is_universe()
                && !vm.privileged_modules.contains(&record.object)
                && record.object != module_ref
        })
        .map(|(mod_id, record)| (mod_id.to_string(), record.object))
        .collect();
    extra_modules.sort_by(|a, b| a.0.cmp(&b.0));
    for (_name, mod_obj_ref) in extra_modules {
        if let Some(Object::Module(mod_obj)) = vm.heap.try_get(mod_obj_ref) {
            for &val in &mod_obj.globals {
                if let Some(obj) = val.as_obj()
                    && is_inspectable_object(vm, obj)
                    && queued.insert(obj)
                {
                    queue.push_back((obj, 0));
                }
            }
        }
    }
    if let Some(last) = last_value
        && let Some(obj) = last.as_obj()
        && is_inspectable_object(vm, obj)
        && queued.insert(obj)
    {
        queue.push_back((obj, 0));
    }

    // 3. Bounded BFS over approved roots using raw Heap::try_get.
    let mut objects = Vec::new();
    while let Some((obj_ref, depth)) = queue.pop_front() {
        if objects.len() >= limits.runtime_max_objects {
            tracker.truncation.object_limit_reached = true;
            break;
        }
        let Some(heap_obj) = vm.heap.try_get(obj_ref) else {
            continue;
        };
        let (class_id, display_name, raw_slots) = match extract_object_slots(
            vm,
            heap_obj,
            &class_to_decl_key,
            static_links,
        ) {
            Some(parts) => parts,
            None => continue,
        };
        if !tracker.account(96) {
            break;
        }

        let runtime_key = identities.key_for_obj(obj_ref);
        let class_key = identities.key_for_obj(class_id);

        let mut own_data_slots = Vec::new();
        for (slot_idx, (slot_name, member_identity_key, slot_val)) in
            raw_slots.into_iter().enumerate()
        {
            if slot_idx >= limits.runtime_max_slots_per_object {
                tracker.truncation.slot_limit_reached = true;
                break;
            }
            if !tracker.account(32 + slot_name.len()) {
                break;
            }
            let next_depth = depth + 1;
            let mut enqueue_child = None;
            if let Some(child_ref) = slot_val.as_obj()
                && is_inspectable_object(vm, child_ref)
            {
                if next_depth > limits.runtime_max_depth {
                    tracker.truncation.depth_limit_reached = true;
                    own_data_slots.push(RuntimeOwnDataSlotDto {
                        name: slot_name,
                        member_identity_key,
                        value: RuntimeValueDto::Truncated {
                            reason: RuntimeTruncationReasonDto::DepthLimit,
                        },
                    });
                    continue;
                }
                if objects.len() + queue.len() >= limits.runtime_max_objects
                    && !queued.contains(&child_ref)
                {
                    tracker.truncation.object_limit_reached = true;
                } else if queued.insert(child_ref) {
                    enqueue_child = Some((child_ref, next_depth));
                }
            }
            if let Some(next) = enqueue_child {
                queue.push_back(next);
            }
            let projected_val =
                project_value(vm, slot_val, identities, limits, &mut tracker);
            own_data_slots.push(RuntimeOwnDataSlotDto {
                name: slot_name,
                member_identity_key,
                value: projected_val,
            });
        }

        objects.push(RuntimeObjectDto {
            runtime_identity_key: runtime_key,
            class_runtime_identity_key: class_key,
            display_name,
            own_data_slots,
        });
    }

    RuntimeSnapshotDto {
        runtime_version: runtime_version.to_string(),
        loaded_classes,
        objects,
        truncation: tracker.truncation,
    }
}

fn is_inspectable_object(vm: &VM, obj: ObjRef) -> bool {
    matches!(
        vm.heap.try_get(obj),
        Some(Object::Instance(_) | Object::List(_) | Object::Array(_))
    )
}

fn extract_object_slots(
    vm: &VM,
    heap_obj: &Object,
    class_to_decl_key: &HashMap<ClassId, String>,
    static_links: &RuntimeStaticLinks,
) -> Option<(ClassId, Option<String>, Vec<(String, Option<String>, Value)>)> {
    match heap_obj {
        Object::Instance(inst) => {
            let class_name = vm
                .heap
                .try_get(inst.class)
                .and_then(|o| match o {
                    Object::Class(c) => Some(c.name.clone()),
                    _ => None,
                });
            let slot_meta = collect_class_field_slots(vm, inst.class);
            let slots = inst
                .slots
                .iter()
                .enumerate()
                .map(|(idx, &v)| {
                    if let Some((defining_class_id, field_name)) = slot_meta.get(&(idx as u16)) {
                        let member_key = class_to_decl_key
                            .get(defining_class_id)
                            .and_then(|decl_key| {
                                static_links
                                    .field_member_keys
                                    .get(&(decl_key.clone(), field_name.clone()))
                                    .cloned()
                            });
                        (field_name.clone(), member_key, v)
                    } else {
                        (format!("slot[{idx}]"), None, v)
                    }
                })
                .collect();
            Some((inst.class, class_name, slots))
        }
        Object::List(list) => {
            let list_class = vm.universe.classes.list_class;
            let slots = list
                .elements()
                .iter()
                .enumerate()
                .map(|(i, &v)| (format!("[{i}]"), None, v))
                .collect();
            Some((list_class, Some(format!("List({})", list.len())), slots))
        }
        Object::Array(arr) => {
            let arr_class = vm.universe.classes.array_class;
            let slots = arr
                .elements()
                .iter()
                .enumerate()
                .map(|(i, &v)| (format!("[{i}]"), None, v))
                .collect();
            Some((arr_class, Some(format!("Array({})", arr.len())), slots))
        }
        _ => None,
    }
}

fn collect_class_field_slots(vm: &VM, class_id: ClassId) -> BTreeMap<u16, (ClassId, String)> {
    let mut chain = Vec::new();
    let mut cursor = Some(class_id);
    while let Some(cid) = cursor {
        if chain.len() >= 64 {
            break;
        }
        let Some(Object::Class(class_obj)) = vm.heap.try_get(cid) else {
            break;
        };
        chain.push(cid);
        cursor = class_obj.superclass;
    }
    // Walk ancestors from base -> leaf so inherited slots are attributed to the defining superclass.
    chain.reverse();
    let mut map = BTreeMap::new();
    for cid in chain {
        if let Some(Object::Class(class_obj)) = vm.heap.try_get(cid) {
            for (&sym, &slot) in &class_obj.field_slots {
                map.entry(slot)
                    .or_insert_with(|| (cid, vm.resolve_symbol(sym).to_string()));
            }
        }
    }
    map
}

fn project_value(
    vm: &VM,
    value: Value,
    identities: &mut RuntimeIdentityTable,
    limits: &HostLimits,
    tracker: &mut BudgetTracker,
) -> RuntimeValueDto {
    if value.is_nil() || value.is_none() {
        return RuntimeValueDto::Scalar {
            scalar: RuntimeScalarDto::Nil,
        };
    }
    if let Some(b) = value.as_bool() {
        return RuntimeValueDto::Scalar {
            scalar: RuntimeScalarDto::Bool { value: b },
        };
    }
    if let Some(i) = value.as_int() {
        return RuntimeValueDto::Scalar {
            scalar: RuntimeScalarDto::Int {
                value: i.to_string(),
            },
        };
    }
    if let Some(f) = value.as_float() {
        if f.is_finite() {
            return RuntimeValueDto::Scalar {
                scalar: RuntimeScalarDto::Float { value: f },
            };
        }
        return RuntimeValueDto::Truncated {
            reason: RuntimeTruncationReasonDto::UnsupportedRuntimeKind,
        };
    }
    if let Ok(sym) = value.as_symbol() {
        return RuntimeValueDto::Scalar {
            scalar: RuntimeScalarDto::Symbol {
                value: vm.resolve_symbol(sym).to_string(),
            },
        };
    }
    if let Some(obj_ref) = value.as_obj() {
        let Some(heap_obj) = vm.heap.try_get(obj_ref) else {
            return RuntimeValueDto::Truncated {
                reason: RuntimeTruncationReasonDto::UnsupportedRuntimeKind,
            };
        };
        match heap_obj {
            Object::Str(s) => {
                let raw = s.as_str();
                if raw.len() > limits.runtime_max_string_bytes {
                    let mut end = limits.runtime_max_string_bytes;
                    while !raw.is_char_boundary(end) && end > 0 {
                        end -= 1;
                    }
                    let slice = raw[..end].to_string();
                    let _ = tracker.account(slice.len());
                    RuntimeValueDto::Scalar {
                        scalar: RuntimeScalarDto::String {
                            value: slice,
                            truncated: true,
                        },
                    }
                } else {
                    let _ = tracker.account(raw.len());
                    RuntimeValueDto::Scalar {
                        scalar: RuntimeScalarDto::String {
                            value: raw.to_string(),
                            truncated: false,
                        },
                    }
                }
            }
            Object::LargeInt(bi) => RuntimeValueDto::Scalar {
                scalar: RuntimeScalarDto::Int {
                    value: bi.to_string(),
                },
            },
            other => {
                let (class_id, display_name) = match other {
                    Object::Instance(inst) => {
                        let name = vm
                            .heap
                            .try_get(inst.class)
                            .and_then(|o| match o {
                                Object::Class(c) => Some(c.name.clone()),
                                _ => None,
                            });
                        (inst.class, name)
                    }
                    Object::Class(c) => (c.class, Some(c.name.clone())),
                    Object::List(l) => (
                        vm.universe.classes.list_class,
                        Some(format!("List({})", l.len())),
                    ),
                    Object::Array(a) => (
                        vm.universe.classes.array_class,
                        Some(format!("Array({})", a.len())),
                    ),
                    _ => (obj_ref, None),
                };
                RuntimeValueDto::Reference {
                    runtime_identity_key: identities.key_for_obj(obj_ref),
                    class_runtime_identity_key: identities.key_for_obj(class_id),
                    display_name,
                }
            }
        }
    } else {
        RuntimeValueDto::Truncated {
            reason: RuntimeTruncationReasonDto::UnsupportedRuntimeKind,
        }
    }
}
