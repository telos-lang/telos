//! The concrete [`BlockObject`] heap representation.
//!
//! Realizes [ADR-0013](../../docs/adr/accepted/0013-block-closure-upvalues.md) and
//! [ADR-0006](../../docs/adr/accepted/0006-function-as-abstract-callable-root.md).
//! A block is a first-class lexical closure. It wraps a [`ClosureObject`](crate::heap::ClosureObject)
//! (the compiled bytecode and its captured upvalues) along with a [`FrameToken`]
//! identifying the home stack frame where the block was created (used for non-local returns).

use crate::frame::FrameToken;
use crate::heap::ObjRef;
use crate::typing::environment::RuntimeTypeEnvironmentId;
use crate::typing::RuntimeConformanceEnvironmentId;

/// A first-class block (lexical closure) object.
///
/// Realizes [ADR-0013](../../docs/adr/accepted/0013-block-closure-upvalues.md).
/// Internal wrapper for a `Closure` and its home-frame token. It has no public
/// `Block` class; `Value::class` surfaces it as `Closure` until Task Set 4.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockObject {
    /// Handle to the underlying [`ClosureObject`](crate::heap::ClosureObject).
    pub closure: ObjRef,
    /// The frame token of the activation in which this block was created.
    pub home_frame_token: FrameToken,
    /// The runtime type environment of the activation in which this block was created.
    pub type_environment: RuntimeTypeEnvironmentId,
    /// The runtime conformance environment of the activation in which this block was created.
    pub conformance_environment: RuntimeConformanceEnvironmentId,
}

impl BlockObject {
    /// Creates a new `BlockObject` wrapping `closure` and stamped with `home_frame_token`.
    pub fn new(closure: ObjRef, home_frame_token: FrameToken) -> Self {
        BlockObject {
            closure,
            home_frame_token,
            type_environment: RuntimeTypeEnvironmentId::EMPTY,
            conformance_environment: RuntimeConformanceEnvironmentId::EMPTY,
        }
    }

    /// Creates a new `BlockObject` wrapping `closure`, `home_frame_token`, and lexical `type_environment`.
    pub fn with_type_environment(closure: ObjRef, home_frame_token: FrameToken, type_environment: RuntimeTypeEnvironmentId) -> Self {
        Self::with_environments(
            closure,
            home_frame_token,
            type_environment,
            RuntimeConformanceEnvironmentId::EMPTY,
        )
    }

    /// Creates a block with the lexical type and conformance environments active at its creation.
    pub fn with_environments(
        closure: ObjRef,
        home_frame_token: FrameToken,
        type_environment: RuntimeTypeEnvironmentId,
        conformance_environment: RuntimeConformanceEnvironmentId,
    ) -> Self {
        BlockObject {
            closure,
            home_frame_token,
            type_environment,
            conformance_environment,
        }
    }
}
