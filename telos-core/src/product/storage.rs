//! Word-packed product storage for data objects and enum payloads.

use super::layout::{ProductLayout, ProductLayoutId, ProductSlotRepr};
use crate::interner::Symbol;
use crate::value::Value;

#[derive(Debug, Clone)]
enum ProductWords {
    Inline { len: u8, words: [u64; 2] },
    Heap(Box<[u64]>),
}

impl ProductWords {
    #[inline]
    fn as_slice(&self) -> &[u64] {
        match self {
            Self::Inline { len, words } => &words[..usize::from(*len)],
            Self::Heap(slice) => slice,
        }
    }

    #[inline]
    fn as_mut_slice(&mut self) -> &mut [u64] {
        match self {
            Self::Inline { len, words } => &mut words[..usize::from(*len)],
            Self::Heap(slice) => slice,
        }
    }
}

impl PartialEq for ProductWords {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl Eq for ProductWords {}

impl std::hash::Hash for ProductWords {
    #[inline]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_slice().hash(state);
    }
}

/// Word-packed storage buffer for one product instance.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProductStorage {
    layout: ProductLayoutId,
    words: ProductWords,
}

impl ProductStorage {
    /// Returns the layout ID of this storage.
    pub fn layout_id(&self) -> ProductLayoutId {
        self.layout
    }

    /// Returns the raw word slice.
    #[inline]
    pub fn words(&self) -> &[u64] {
        self.words.as_slice()
    }

    /// Returns the number of 64-bit words in this storage buffer.
    #[inline]
    pub fn word_len(&self) -> usize {
        self.words.as_slice().len()
    }

    /// Encodes exactly one complete product before publication to the heap.
    pub fn from_values(layout_id: ProductLayoutId, layout: &ProductLayout, values: &[Value]) -> Result<Self, &'static str> {
        if values.len() != layout.components.len() {
            return Err("product component count does not match layout");
        }
        let mut storage = Self::new(layout_id, layout);
        for (index, value) in values.iter().copied().enumerate() {
            storage.store_component(layout, index as u32, value)?;
        }
        Ok(storage)
    }

    /// Allocates zeroed product storage matching the specified layout.
    #[inline]
    pub fn new(layout_id: ProductLayoutId, layout: &ProductLayout) -> Self {
        let word_len = layout.word_len as usize;
        let words = if word_len <= 2 {
            ProductWords::Inline {
                len: word_len as u8,
                words: [0u64; 2],
            }
        } else {
            ProductWords::Heap(vec![0u64; word_len].into_boxed_slice())
        };
        Self { layout: layout_id, words }
    }

    /// Stores a component into the storage buffer according to its physical layout.
    pub fn store_component(&mut self, layout: &ProductLayout, logical_index: u32, value: Value) -> Result<(), &'static str> {
        let words = self.words.as_mut_slice();
        if layout.word_len as usize != words.len() {
            return Err("storage size does not match layout word count");
        }
        let comp = layout.component(logical_index).ok_or("component index out of bounds")?;
        let offset = comp.word_offset as usize;

        match comp.repr {
            ProductSlotRepr::Int64 => {
                let int_val = value.as_int().ok_or("expected Int for Int64 component slot")?;
                words[offset] = int_val as u64;
            }
            ProductSlotRepr::Float64 => {
                let float_val = value.as_float().ok_or("expected Float for Float64 component slot")?;
                words[offset] = float_val.to_bits();
            }
            ProductSlotRepr::Bool => {
                let bool_val = value.as_bool().ok_or("expected Bool for Bool component slot")?;
                words[offset] = if bool_val { 1 } else { 0 };
            }
            ProductSlotRepr::Symbol => {
                let sym = value.symbol_value().ok_or("expected Symbol for Symbol component slot")?;
                words[offset] = sym.0 as u64;
            }
            ProductSlotRepr::Value => {
                let (payload, meta) = value.raw_words();
                words[offset] = payload;
                words[offset + 1] = meta;
            }
        }
        Ok(())
    }

    /// Loads a component from the storage buffer as a uniform `Value`.
    #[inline]
    pub fn load_component(&self, layout: &ProductLayout, logical_index: u32) -> Result<Value, &'static str> {
        let words = self.words.as_slice();
        if layout.word_len as usize != words.len() {
            return Err("storage size does not match layout word count");
        }
        let comp = layout.component(logical_index).ok_or("component index out of bounds")?;
        let offset = comp.word_offset as usize;

        match comp.repr {
            ProductSlotRepr::Int64 => {
                let raw = words[offset] as i64;
                Ok(Value::int(raw))
            }
            ProductSlotRepr::Float64 => {
                let raw = f64::from_bits(words[offset]);
                Ok(Value::float(raw))
            }
            ProductSlotRepr::Bool => {
                let raw = words[offset] != 0;
                Ok(Value::bool(raw))
            }
            ProductSlotRepr::Symbol => {
                let raw = Symbol(words[offset] as u32);
                Ok(Value::symbol(raw))
            }
            ProductSlotRepr::Value => {
                let payload = words[offset];
                let meta = words[offset + 1];
                Ok(Value::from_raw_words(payload, meta))
            }
        }
    }
}
