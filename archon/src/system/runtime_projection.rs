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
    let mut class_by_name = HashMap::new();
    vm.visit_loaded_classes(|class_id, class_obj| {
        class_by_name.entry(class_obj.name.clone()).or_insert(class_id);
    });
    project_value(vm, value, identities, limits, &mut tracker, &class_by_name)
}

/// Captures a bounded, passive runtime snapshot starting from `module_ref` globals
/// and optional `last_value`.
pub fn inspect_runtime_passive(
    vm: &VM,
    module_ref: ObjRef,
    last_value: Option<Value>,
    runtime_version: &str,
    identities: &mut RuntimeIdentityTable,
    limits: &HostLimits,
) -> RuntimeSnapshotDto {
    identities.prune_collected(|obj| vm.heap.try_get(obj).is_some());

    let mut tracker = BudgetTracker {
        bytes_used: 0,
        max_bytes: limits.runtime_max_total_bytes,
        truncation: RuntimeTruncationDto::default(),
    };

    // 1. Project loaded classes via VM::visit_loaded_classes (zero heap scan).
    let mut loaded_classes = Vec::new();
    let mut seen_classes = HashSet::new();
    let mut ordered_classes: Vec<(ClassId, String, ClassId, Option<ClassId>)> = Vec::new();
    let mut class_by_name: HashMap<String, ClassId> = HashMap::new();
    vm.visit_loaded_classes(|class_id, class_obj| {
        class_by_name.entry(class_obj.name.clone()).or_insert(class_id);
        if seen_classes.insert(class_id) {
            ordered_classes.push((
                class_id,
                class_obj.name.clone(),
                class_obj.class,
                class_obj.superclass,
            ));
        }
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
            declaration_identity_key: None,
            display_name,
            metaclass_runtime_identity_key,
            superclass_runtime_identity_key,
        });
    }

    // 2. Collect root ObjRefs from session module globals and last cell value.
    let mut queue: VecDeque<(ObjRef, usize)> = VecDeque::new();
    let mut queued: HashSet<ObjRef> = HashSet::new();

    if let Some(Object::Module(mod_obj)) = vm.heap.try_get(module_ref) {
        for &val in &mod_obj.globals {
            if let Some(obj) = val.as_obj()
                && queued.insert(obj)
            {
                queue.push_back((obj, 0));
            }
        }
    }
    if let Some(last) = last_value
        && let Some(obj) = last.as_obj()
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
        let (class_id, display_name, raw_slots) =
            match extract_object_slots(vm, obj_ref, heap_obj, &class_by_name) {
                Some(parts) => parts,
                None => continue,
            };
        if !tracker.account(96) {
            break;
        }

        let runtime_key = identities.key_for_obj(obj_ref);
        let class_key = identities.key_for_obj(class_id);

        let mut own_data_slots = Vec::new();
        for (slot_idx, (slot_name, slot_val)) in raw_slots.into_iter().enumerate() {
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
                && !matches!(vm.heap.try_get(child_ref), Some(Object::Str(_)) | Some(Object::LargeInt(_)) | None)
            {
                if next_depth > limits.runtime_max_depth {
                    tracker.truncation.depth_limit_reached = true;
                    own_data_slots.push(RuntimeOwnDataSlotDto {
                        name: slot_name,
                        member_identity_key: None,
                        value: RuntimeValueDto::Truncated {
                            reason: RuntimeTruncationReasonDto::DepthLimit,
                        },
                    });
                    continue;
                }
                if objects.len() + queue.len() >= limits.runtime_max_objects && !queued.contains(&child_ref) {
                    tracker.truncation.object_limit_reached = true;
                } else if queued.insert(child_ref) {
                    enqueue_child = Some((child_ref, next_depth));
                }
            }
            if let Some(next) = enqueue_child {
                queue.push_back(next);
            }
            let projected_val = project_value(
                vm,
                slot_val,
                identities,
                limits,
                &mut tracker,
                &class_by_name,
            );
            own_data_slots.push(RuntimeOwnDataSlotDto {
                name: slot_name,
                member_identity_key: None,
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

fn extract_object_slots(
    vm: &VM,
    obj_ref: ObjRef,
    heap_obj: &Object,
    class_by_name: &HashMap<String, ClassId>,
) -> Option<(ClassId, Option<String>, Vec<(String, Value)>)> {
    match heap_obj {
        Object::Instance(inst) => {
            let class_name = vm
                .heap
                .try_get(inst.class)
                .and_then(|o| match o {
                    Object::Class(c) => Some(c.name.clone()),
                    _ => None,
                });
            let slot_names = collect_class_field_names(vm, inst.class);
            let slots = inst
                .slots
                .iter()
                .enumerate()
                .map(|(idx, &v)| {
                    let name = slot_names
                        .get(&(idx as u16))
                        .cloned()
                        .unwrap_or_else(|| format!("slot[{idx}]"));
                    (name, v)
                })
                .collect();
            Some((inst.class, class_name, slots))
        }
        Object::List(list) => {
            let list_class = class_by_name.get("List").copied().unwrap_or(obj_ref);
            let slots = list
                .elements()
                .iter()
                .enumerate()
                .map(|(i, &v)| (format!("[{i}]"), v))
                .collect();
            Some((list_class, Some(format!("List({})", list.len())), slots))
        }
        Object::Array(arr) => {
            let arr_class = class_by_name.get("Array").copied().unwrap_or(obj_ref);
            let slots = arr
                .elements()
                .iter()
                .enumerate()
                .map(|(i, &v)| (format!("[{i}]"), v))
                .collect();
            Some((arr_class, Some(format!("Array({})", arr.len())), slots))
        }
        _ => None,
    }
}

fn collect_class_field_names(vm: &VM, class_id: ClassId) -> BTreeMap<u16, String> {
    let mut map = BTreeMap::new();
    let mut cursor = Some(class_id);
    let mut guard = 0;
    while let Some(cid) = cursor {
        guard += 1;
        if guard > 64 {
            break;
        }
        let Some(Object::Class(class_obj)) = vm.heap.try_get(cid) else {
            break;
        };
        for (&sym, &slot) in &class_obj.field_slots {
            map.entry(slot)
                .or_insert_with(|| vm.resolve_symbol(sym).to_string());
        }
        cursor = class_obj.superclass;
    }
    map
}

fn project_value(
    vm: &VM,
    value: Value,
    identities: &mut RuntimeIdentityTable,
    limits: &HostLimits,
    tracker: &mut BudgetTracker,
    class_by_name: &HashMap<String, ClassId>,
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
                        class_by_name.get("List").copied().unwrap_or(obj_ref),
                        Some(format!("List({})", l.len())),
                    ),
                    Object::Array(a) => (
                        class_by_name.get("Array").copied().unwrap_or(obj_ref),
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
