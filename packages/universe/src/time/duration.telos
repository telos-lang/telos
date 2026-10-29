//! Nanosecond-precision duration and measurement types.
//!
//! Defines [`Duration`] representing signed spans of elapsed time, along with
//! conversion helpers and arithmetic operators, and [`Measurement`] pairing a
//! computed result with its execution duration.

/// Exact elapsed time represented as signed nanoseconds.
///
/// Construction is private so factories remain the ordinary validation and
/// construction boundary while the value itself stays transparent data.
data Duration private(_ nanoseconds: Int)

impl Duration {
  /// Creates a duration from whole nanoseconds.
  ///
  /// @param value — Number of nanoseconds.
  /// @returns A [`Duration`] representing `value` nanoseconds.
  @class
  nanoseconds(_ value: Int) -> Duration {
    Duration(value)
  }

  /// Creates a duration from microseconds.
  ///
  /// @param value — Number of microseconds.
  /// @returns A [`Duration`] representing `value * 1_000` nanoseconds.
  @class
  microseconds(_ value: Int) -> Duration {
    Duration(value * 1_000)
  }

  /// Creates a duration from milliseconds.
  ///
  /// @param value — Number of milliseconds.
  /// @returns A [`Duration`] representing `value * 1_000_000` nanoseconds.
  @class
  milliseconds(_ value: Int) -> Duration {
    Duration(value * 1_000_000)
  }

  /// Creates a duration from seconds.
  ///
  /// @param value — Number of seconds.
  /// @returns A [`Duration`] representing `value * 1_000_000_000` nanoseconds.
  @class
  seconds(_ value: Int) -> Duration {
    Duration(value * 1_000_000_000)
  }

  /// Creates a duration from minutes.
  ///
  /// @param value — Number of minutes.
  /// @returns A [`Duration`] representing `value * 60` seconds.
  @class
  minutes(_ value: Int) -> Duration {
    Duration.seconds(value * 60)
  }

  /// Creates a duration from hours.
  ///
  /// @param value — Number of hours.
  /// @returns A [`Duration`] representing `value * 3_600` seconds.
  @class
  hours(_ value: Int) -> Duration {
    Duration.minutes(value * 60)
  }

  /// Parses an ISO 8601 nanosecond duration formatted as `PT<nanoseconds>NS`.
  ///
  /// @param text — String representation to parse.
  /// @returns Parsed [`Duration`].
  /// @raises ArgumentError — When `text` is malformed or missing nanosecond digits.
  @class
  parse(_ text: String) -> Duration {
    if text.size < 5 or text.slice(0, 2) != "PT" or text.slice(text.size - 2, text.size) != "NS" {
      ArgumentError.new("Duration.parse: expected PT<nanoseconds>NS").raise()
    }
    let body = text.slice(2, text.size - 2)
    let mut sign = 1
    let mut index = 0
    if body.size > 0 and body.codePointAt(0) == 45 {
      sign = -1
      index = 1
    }
    if index >= body.size { ArgumentError.new("Duration.parse: missing nanoseconds").raise() }
    let mut value = 0
    while index < body.size {
      let cp = body.codePointAt(index)
      if cp < 48 or cp > 57 { ArgumentError.new("Duration.parse: invalid digit").raise() }
      value = value * 10 + cp - 48
      index = index + 1
    }
    Duration.nanoseconds(value * sign)
  }

  /// Converts this duration to fractional microseconds.
  microseconds -> Float { self.nanoseconds / 1_000 }

  /// Converts this duration to fractional milliseconds.
  milliseconds -> Float { self.nanoseconds / 1_000_000 }

  /// Converts this duration to fractional seconds.
  seconds -> Float { self.nanoseconds / 1_000_000_000 }

  /// Returns the sum of this duration and `other`.
  +(_ other: Duration) -> Duration {
    Duration(self.nanoseconds + other.nanoseconds)
  }

  /// Returns the difference of this duration and `other`.
  -(_ other: Duration) -> Duration {
    Duration(self.nanoseconds - other.nanoseconds)
  }

  /// Scales this duration by an integer factor.
  *(_ factor: Int) -> Duration {
    Duration(self.nanoseconds * factor)
  }

  /// Returns the negated duration.
  negated -> Duration { Duration(-self.nanoseconds) }

  /// Returns the absolute (non-negative) duration.
  abs -> Duration {
    if self.isNegative {
      return self.negated
    }
    self
  }

  /// Compares this duration with another by nanosecond value.
  compare(_ other: Duration) -> Ordering {
    self.nanoseconds.compare(other.nanoseconds)
  }

  /// Returns `true` if this duration is strictly less than `other`.
  <(_ other: Duration) -> Bool {
    self.compare(other) === Ordering::Less
  }

  /// Returns `true` if this duration is less than or equal to `other`.
  <=(_ other: Duration) -> Bool {
    let order = self.compare(other)
    if order === Ordering::Less { true } else { order === Ordering::Equal }
  }

  /// Returns `true` if this duration is strictly greater than `other`.
  >(_ other: Duration) -> Bool {
    self.compare(other) === Ordering::Greater
  }

  /// Returns `true` if this duration is greater than or equal to `other`.
  >=(_ other: Duration) -> Bool {
    let order = self.compare(other)
    if order === Ordering::Greater { true } else { order === Ordering::Equal }
  }

  /// Returns `true` if this duration represents zero elapsed time.
  isZero -> Bool { self.nanoseconds == 0 }

  /// Returns `true` if this duration represents a negative time offset.
  isNegative -> Bool { self.nanoseconds < 0 }

  /// Returns an ISO 8601 string representation (`PT<nanoseconds>NS`).
  toString -> String {
    "PT\(self.nanoseconds)NS"
  }
}

/// A value observed over an elapsed interval.
///
/// Pairs a computed result `value` with the [`Duration`] required to produce it.
/// The generic argument remains part of the canonical data identity; no runtime
/// measurement side channel is introduced.
data Measurement<T>(_ value: T, _ duration: Duration)

export Duration, Measurement
