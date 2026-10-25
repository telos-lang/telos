//! Three-way comparison outcome enum.
//!
//! [`Ordering`] represents the result of bilateral comparisons (`<=>`),
//! categorizing relations into [`Ordering::Less`], [`Ordering::Equal`],
//! [`Ordering::Greater`], or [`Ordering::Unordered`].

/// Outcome of a three-way comparison (`<=>`).
native data Ordering {
    /// Indicates the first operand is strictly less than the second.
    Less
    /// Indicates both operands are equal.
    Equal
    /// Indicates the first operand is strictly greater than the second.
    Greater
    /// Indicates operands cannot be compared in a total ordering (e.g. NaN floats).
    Unordered
}

impl Ordering {
    /// Returns [`Ordering::Less`].
    @class
    less { Ordering::Less }

    /// Returns [`Ordering::Equal`].
    @class
    equal { Ordering::Equal }

    /// Returns [`Ordering::Greater`].
    @class
    greater { Ordering::Greater }

    /// Returns [`Ordering::Unordered`].
    @class
    unordered { Ordering::Unordered }

    /// Reverses the ordering outcome: Less becomes Greater, Greater becomes Less.
    ///
    /// [`Ordering::Equal`] and [`Ordering::Unordered`] remain unchanged.
    reverse {
        match self {
            Less => Ordering::Greater
            Equal => Ordering::Equal
            Greater => Ordering::Less
            Unordered => Ordering::Unordered
        }
    }

    /// Returns a human-readable string representation of this ordering.
    toString { toRepr }

    /// Returns the debug representation of this ordering.
    toRepr {
        match self {
            Less => "Ordering.less"
            Equal => "Ordering.equal"
            Greater => "Ordering.greater"
            Unordered => "Ordering.unordered"
        }
    }
}

export Ordering
