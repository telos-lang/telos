use crate::interner::Symbol;
use telos_common::selector::Selector;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectorObject {
    pub selector: Selector,
    pub symbol: Symbol,
}
