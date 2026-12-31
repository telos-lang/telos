//! Interned registry of physical product layouts.

use super::layout::{ProductComponentLayout, ProductLayout, ProductLayoutId, ProductSlotRepr};
use std::collections::HashMap;
use std::sync::Arc;

/// Heap-owned registry interning physical product layouts.
#[derive(Debug, Clone, Default)]
pub struct ProductLayoutRegistry {
    layouts: Vec<Arc<ProductLayout>>,
    interner: HashMap<ProductLayout, ProductLayoutId>,
    /// O(1) cache for uniform all-`Value` layouts of arity `0..=16` (`P13`).
    all_value_layouts: [Option<ProductLayoutId>; 17],
}

impl ProductLayoutRegistry {
    pub fn new() -> Self {
        let mut reg = Self {
            layouts: Vec::new(),
            interner: HashMap::new(),
            all_value_layouts: [None; 17],
        };
        // Register default empty layout at id 0
        let empty = ProductLayout::empty();
        let empty_id = reg.register(empty);
        reg.all_value_layouts[0] = Some(empty_id);
        reg
    }

    #[cfg(feature = "runtime-counters")]
    pub(crate) fn has_cached_all_value_layout(&self, arity: usize) -> bool {
        self.all_value_layouts.get(arity).is_some_and(Option::is_some)
    }

    /// Returns (and caches) the uniform all-`Value` layout for `arity` in O(1) for `arity <= 16`.
    pub fn all_value_layout(&mut self, arity: usize) -> ProductLayoutId {
        if arity < self.all_value_layouts.len()
            && let Some(id) = self.all_value_layouts[arity]
        {
            return id;
        }
        let components = (0..arity)
            .map(|i| ProductComponentLayout {
                logical_index: i as u32,
                repr: ProductSlotRepr::Value,
                word_offset: (i * 2) as u32,
            })
            .collect();
        let layout = ProductLayout::new(components).expect("valid all-value layout");
        let id = self.register(layout);
        if arity < self.all_value_layouts.len() {
            self.all_value_layouts[arity] = Some(id);
        }
        id
    }

    /// Registers/interns a physical layout and returns its unique ID.
    pub fn register(&mut self, layout: ProductLayout) -> ProductLayoutId {
        if let Some(&id) = self.interner.get(&layout) {
            return id;
        }
        let id = ProductLayoutId(self.layouts.len() as u32);
        let arc = Arc::new(layout.clone());
        self.layouts.push(arc);
        self.interner.insert(layout, id);
        id
    }

    /// Looks up an interned layout by its ID.
    pub fn get(&self, id: ProductLayoutId) -> Option<&ProductLayout> {
        self.layouts.get(id.0 as usize).map(|a| a.as_ref())
    }
}
