//! Standard error and exception hierarchy.
//!
//! Exposes language and runtime error types:
//! - [`Error`] — Primordial base class for all catchable exceptions.
//! - [`ArgumentError`], [`KeyError`], [`IndexError`], [`SliceError`], [`DuplicateKeyError`]
//! - Contract verification errors ([`PreconditionError`], [`PostconditionError`], [`InvariantError`])
//! - Unsupported and unimplemented sentinels ([`Unsupported`], [`Unimplemented`])

expose .error
expose .argument
expose .iteration
expose .indexing
expose .contracts
expose .unsupported
expose .unimplemented

from .argument import ArgumentError, KeyError, IndexError, SliceError, DuplicateKeyError, BijectionConflictError, InvalidIntervalError, RangeOverlapError
export ArgumentError, KeyError, IndexError, SliceError, DuplicateKeyError, BijectionConflictError, InvalidIntervalError, RangeOverlapError
