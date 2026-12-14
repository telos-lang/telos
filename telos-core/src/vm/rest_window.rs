//! Virtual rest-parameter window for eliding `Tuple` allocation when a rest
//! parameter (`*pos`, `**lab`, `***tail`) is only inspected via count or
//! indexed/labeled lookup opcodes (`161..=165`).

use crate::error::RuntimeError;
use crate::interner::Symbol;
use crate::value::Value;
use num_traits::ToPrimitive;

/// Active virtual rest-parameter window attached to one live `CallFrame`.
#[derive(Clone, Debug)]
pub(crate) struct ActiveRestWindow {
    pub(crate) frame_generation: u64,
    pub(crate) slot: u16,
    pub(crate) positional: Vec<Value>,
    pub(crate) labeled: Vec<(Symbol, Value)>,
}

impl ActiveRestWindow {
    #[inline]
    pub(crate) fn total_len(&self) -> usize {
        self.positional.len() + self.labeled.len()
    }

    #[inline]
    pub(crate) fn positional_len(&self) -> usize {
        self.positional.len()
    }

    #[inline]
    pub(crate) fn labeled_len(&self) -> usize {
        self.labeled.len()
    }

    /// Reads an element by integer index (supporting negative indices relative to total length).
    pub(crate) fn get_at(&self, heap: &crate::heap::Heap, key: Value) -> Result<Option<Value>, RuntimeError> {
        let len = self.total_len();
        let idx = if let Some(n) = key.as_int() {
            n
        } else if let Some(bi) = key.as_obj().and_then(|id| heap.as_large_int(id)) {
            let Some(n) = bi.to_i64() else {
                return Ok(None);
            };
            n
        } else {
            return Err(RuntimeError::Type {
                expected: "Int",
                found: key.type_name(),
            });
        };
        let normalized = if idx < 0 {
            let abs = idx.checked_add(len as i64).unwrap_or(-1);
            if abs < 0 { None } else { Some(abs as usize) }
        } else {
            Some(idx as usize)
        };
        let Some(pos) = normalized.filter(|&i| i < len) else {
            return Ok(None);
        };
        if pos < self.positional.len() {
            Ok(Some(self.positional[pos]))
        } else {
            Ok(Some(self.labeled[pos - self.positional.len()].1))
        }
    }

    /// Looks up a labeled element by exact Symbol.
    pub(crate) fn lookup_label(&self, label: Symbol) -> Option<Value> {
        self.labeled.iter().find(|&&(sym, _)| sym == label).map(|&(_, value)| value)
    }

    pub(crate) fn trace_values(&self, out: &mut Vec<crate::heap::ObjRef>) {
        for value in &self.positional {
            if let Some(id) = value.gc_obj_ref() {
                out.push(id);
            }
        }
        for (_, value) in &self.labeled {
            if let Some(id) = value.gc_obj_ref() {
                out.push(id);
            }
        }
    }
}
