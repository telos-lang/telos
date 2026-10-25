//! Re-export facade for string splitting iterators.
//!
//! Exposes [`Split`] and [`SplitWhitespace`] iterators from `universe.text.substring`.

from .substring import (
  Split,
  SplitIterator,
  SplitWhitespace,
  SplitWhitespaceIterator
)

export (
  Split,
  SplitIterator,
  SplitWhitespace,
  SplitWhitespaceIterator
)
