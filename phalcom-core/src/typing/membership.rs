//! Canonical runtime value-membership relation for compiler-certified type
//! tests (`docs/specs/typing/type-tests.md` §9, §29, §31).
//!
//! Compiled `is` executes membership through this module directly. It never
//! dispatches a user-visible selector, so an overriding `is` method cannot
//! change a type-test result. Reflection-facing validation is a separate,
//! capability-checked entry point and must share this relation rather than
//! re-implementing it.

use crate::heap::ClassId;
use crate::value::Value;
use crate::vm::VM;

/// Returns whether `value`'s runtime class is `class` or inherits from it.
///
/// This is complete membership evidence only for a non-generic runtime class
/// declaration, which is the only nominal plan the checker certifies.
pub(crate) fn value_in_class_ancestry(vm: &VM, value: Value, class: ClassId) -> bool {
    let mut current = Some(value.class(vm));
    while let Some(candidate) = current {
        if candidate == class {
            return true;
        }
        current = vm.heap.class(candidate).superclass;
    }
    false
}
