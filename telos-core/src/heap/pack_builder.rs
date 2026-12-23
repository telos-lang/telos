//! Private, GC-traced assembly state for dynamically shaped outgoing packs.

use crate::interner::Symbol;
use crate::value::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackBuilderError {
    DuplicateLabel(Symbol),
    MissingPendingLabel,
    PendingLabelExists,
    AlreadyConsumed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BuilderLifecycle {
    #[default]
    Open,
    Consumed,
}

/// A complete immutable Tuple copied into the suffix of each argument lane.
/// Coordinates are recorded at assembly time, never inferred from value equality.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CompleteTupleSource {
    pub value: Value,
    pub positional_start: usize,
    pub labeled_start: usize,
}

/// Sealed, label-unique argument lanes transferred out of an [`ArgumentPackBuilderObject`].
#[derive(Debug, Clone)]
pub struct CompletedArguments {
    pub positionals: Vec<Value>,
    pub labels: Vec<Symbol>,
    pub labeled_values: Vec<Value>,
    /// Original immutable Tuple contributing the final suffix of both lanes.
    pub(crate) complete_tuple_source: Option<CompleteTupleSource>,
}

const LABEL_INDEX_THRESHOLD: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PackBuilderKind {
    #[default]
    Argument,
    Tuple,
}

/// Compiler-owned, deliberately unobservable outgoing-argument accumulator.
#[derive(Default)]
pub struct ArgumentPackBuilderObject {
    kind: PackBuilderKind,
    positionals: Vec<Value>,
    labels: Vec<Symbol>,
    labeled_values: Vec<Value>,
    label_index: Option<std::collections::HashSet<Symbol>>,
    pending_label: Option<usize>,
    lifecycle: BuilderLifecycle,
    complete_tuple_source: Option<CompleteTupleSource>,
}

impl ArgumentPackBuilderObject {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn new_tuple() -> Self {
        Self {
            kind: PackBuilderKind::Tuple,
            ..Self::default()
        }
    }

    pub fn kind(&self) -> PackBuilderKind {
        self.kind
    }

    pub fn push_positional(&mut self, value: Value) {
        self.complete_tuple_source = None;
        self.positionals.push(value);
    }

    #[inline]
    pub fn contains_label(&self, label: Symbol) -> bool {
        if let Some(ref index) = self.label_index {
            index.contains(&label)
        } else {
            self.labels.contains(&label)
        }
    }

    fn record_label(&mut self, label: Symbol) {
        self.complete_tuple_source = None;
        self.labels.push(label);
        if let Some(ref mut index) = self.label_index {
            index.insert(label);
        } else if self.labels.len() >= LABEL_INDEX_THRESHOLD {
            let mut index = std::collections::HashSet::with_capacity(self.labels.len());
            index.extend(self.labels.iter().copied());
            self.label_index = Some(index);
        }
    }

    pub fn reserve_label(&mut self, label: Symbol) -> Result<(), PackBuilderError> {
        if self.pending_label.is_some() {
            return Err(PackBuilderError::PendingLabelExists);
        }
        if self.contains_label(label) {
            return Err(PackBuilderError::DuplicateLabel(label));
        }
        self.record_label(label);
        self.labeled_values.push(Value::nil());
        self.pending_label = Some(self.labels.len() - 1);
        Ok(())
    }

    pub fn fill_reserved(&mut self, value: Value) -> Result<(), PackBuilderError> {
        let index = self.pending_label.take().ok_or(PackBuilderError::MissingPendingLabel)?;
        self.labeled_values[index] = value;
        Ok(())
    }

    pub fn append_labeled(&mut self, label: Symbol, value: Value) -> Result<(), PackBuilderError> {
        if self.pending_label.is_some() {
            return Err(PackBuilderError::PendingLabelExists);
        }
        if self.contains_label(label) {
            return Err(PackBuilderError::DuplicateLabel(label));
        }
        self.record_label(label);
        self.labeled_values.push(value);
        Ok(())
    }

    pub(crate) fn complete_tuple_source(&self) -> Option<CompleteTupleSource> {
        self.complete_tuple_source
    }

    /// Called only after a complete Tuple expansion has copied every visible
    /// slot successfully. Any later write invalidates this suffix identity.
    pub(crate) fn retain_complete_tuple_source(&mut self, source: CompleteTupleSource) {
        debug_assert!(!self.has_pending());
        self.complete_tuple_source = Some(source);
    }

    pub fn has_pending(&self) -> bool {
        self.pending_label.is_some()
    }
    pub fn positionals(&self) -> &[Value] {
        &self.positionals
    }
    pub fn labels(&self) -> &[Symbol] {
        &self.labels
    }
    pub fn labeled_values(&self) -> &[Value] {
        &self.labeled_values
    }

    pub fn complete(&mut self) -> Result<CompletedArguments, PackBuilderError> {
        if self.lifecycle == BuilderLifecycle::Consumed {
            return Err(PackBuilderError::AlreadyConsumed);
        }
        if self.pending_label.is_some() {
            return Err(PackBuilderError::PendingLabelExists);
        }
        self.lifecycle = BuilderLifecycle::Consumed;
        self.label_index = None;
        Ok(CompletedArguments {
            positionals: std::mem::take(&mut self.positionals),
            labels: std::mem::take(&mut self.labels),
            labeled_values: std::mem::take(&mut self.labeled_values),
            complete_tuple_source: self.complete_tuple_source.take(),
        })
    }

    pub fn take_parts(&mut self) -> (Vec<Value>, Vec<Symbol>, Vec<Value>) {
        self.complete_tuple_source = None;
        self.label_index = None;
        (
            std::mem::take(&mut self.positionals),
            std::mem::take(&mut self.labels),
            std::mem::take(&mut self.labeled_values),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reservation_targets_its_exact_placeholder() {
        let a = Symbol(1);
        let b = Symbol(2);
        let mut pack = ArgumentPackBuilderObject::new();
        pack.reserve_label(a).unwrap();
        pack.fill_reserved(Value::int(1)).unwrap();
        pack.reserve_label(b).unwrap();
        pack.fill_reserved(Value::int(2)).unwrap();
        assert_eq!(pack.labeled_values(), &[Value::int(1), Value::int(2)]);
        assert_eq!(pack.append_labeled(a, Value::int(3)), Err(PackBuilderError::DuplicateLabel(a)));
    }

    #[test]
    fn complete_tuple_source_is_transferred_once_and_revoked_on_writes() {
        let source = CompleteTupleSource {
            value: Value::unit(),
            positional_start: 0,
            labeled_start: 0,
        };
        let mut builder = ArgumentPackBuilderObject::new();
        builder.retain_complete_tuple_source(source);
        assert_eq!(builder.complete_tuple_source(), Some(source));
        builder.push_positional(Value::int(1));
        assert_eq!(builder.complete_tuple_source(), None);
        builder.retain_complete_tuple_source(source);
        builder.reserve_label(Symbol(9)).unwrap();
        builder.fill_reserved(Value::bool(true)).unwrap();
        assert_eq!(builder.complete_tuple_source(), None);
        builder.retain_complete_tuple_source(source);
        assert_eq!(builder.complete().unwrap().complete_tuple_source, Some(source));
        assert_eq!(builder.complete_tuple_source(), None);
        assert_eq!(builder.complete().unwrap_err(), PackBuilderError::AlreadyConsumed);
        let mut builder = ArgumentPackBuilderObject::new();
        builder.retain_complete_tuple_source(source);
        builder.take_parts();
        assert_eq!(builder.complete_tuple_source(), None);
    }

    #[test]
    fn complete_tuple_suffix_preserves_independent_lane_offsets() {
        let mut builder = ArgumentPackBuilderObject::new();
        builder.push_positional(Value::int(1));
        builder.append_labeled(Symbol(1), Value::int(2)).unwrap();
        let source = CompleteTupleSource {
            value: Value::unit(),
            positional_start: builder.positionals().len(),
            labeled_start: builder.labels().len(),
        };
        builder.retain_complete_tuple_source(source);
        let completed = builder.complete().unwrap();
        assert_eq!(completed.complete_tuple_source, Some(source));
        assert_eq!(completed.positionals, vec![Value::int(1)]);
        assert_eq!(completed.labels, vec![Symbol(1)]);
    }

    #[test]
    fn test_label_indexing_threshold_crossover() {
        let mut pack = ArgumentPackBuilderObject::new();
        for i in 1..=12 {
            pack.append_labeled(Symbol(i), Value::int(i as i64)).unwrap();
        }
        assert!(pack.label_index.is_some());
        assert_eq!(pack.append_labeled(Symbol(5), Value::int(99)), Err(PackBuilderError::DuplicateLabel(Symbol(5))));
        assert_eq!(pack.reserve_label(Symbol(12)), Err(PackBuilderError::DuplicateLabel(Symbol(12))));
        let (pos, labels, vals) = pack.take_parts();
        assert!(pos.is_empty());
        assert_eq!(labels.len(), 12);
        assert_eq!(vals.len(), 12);
        assert!(pack.label_index.is_none());
    }
}
