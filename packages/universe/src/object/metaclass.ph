//! Metaclass reflection for class objects.
//!
//! In Telos, every class is an instance of its metaclass. [`Metaclass`]
//! encapsulates class-side behavior and class methods.

from .behavior import Behavior

/// Metaclass defining class-side behavior for a specific class.
native primitive class Metaclass is Behavior {}

export Metaclass
