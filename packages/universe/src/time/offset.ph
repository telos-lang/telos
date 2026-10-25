//! Fixed displacement offsets from UTC.
//!
//! Defines [`UtcOffset`] representing a fixed signed displacement from UTC with
//! whole-second precision, bounded to the range -93,599 through +93,599 seconds.

/// Fixed signed displacement from UTC, represented with whole-second precision.
///
/// The public validation range is bounded between -93,599 and +93,599 seconds
/// (inclusive) and is intentionally symmetric so negation is total at both ends.
data UtcOffset private(_ seconds: Int)

impl UtcOffset {
  /// Returns a zero offset representing UTC (`+00:00`).
  @class
  utc -> UtcOffset { UtcOffset(0) }

  /// Creates an offset from whole seconds in the inclusive range -93,599 through 93,599.
  ///
  /// @param value — Signed offset in seconds.
  /// @returns A [`UtcOffset`].
  /// @raises ArgumentError — When `value` is outside the range `[-93599, 93599]`.
  @class
  seconds(_ value: Int) -> UtcOffset {
    if value < -93_599 or value > 93_599 {
      ArgumentError.new("UtcOffset.seconds: value must be between -93599 and 93599").raise()
    }
    UtcOffset(value)
  }

  /// Creates an offset from whole hours.
  ///
  /// @param value — Signed offset in hours.
  /// @returns A [`UtcOffset`].
  /// @raises ArgumentError — When resulting seconds are outside the valid range.
  @class
  hours(_ value: Int) -> UtcOffset {
    UtcOffset.seconds(value * 3_600)
  }

  /// Parses an ISO 8601 offset string formatted as `±HH:MM` or `±HH:MM:SS`.
  ///
  /// @param text — String to parse.
  /// @returns Parsed [`UtcOffset`].
  /// @raises ArgumentError — When `text` is malformed or out of range.
  @class
  parse(_ text: String) -> UtcOffset {
    if text.size < 6 { ArgumentError.new("UtcOffset.parse: expected signed offset").raise() }
    let signCode = text.codePointAt(0)
    if signCode != 43 and signCode != 45 { ArgumentError.new("UtcOffset.parse: expected sign").raise() }
    let parts = text.slice(1, text.size).split(":")
    if parts.size != 2 and parts.size != 3 { ArgumentError.new("UtcOffset.parse: expected HH:MM[:SS]").raise() }
    let hours = UtcOffset.parseField(parts.at(0))
    let minutes = UtcOffset.parseField(parts.at(1))
    let seconds = if parts.size == 3 { UtcOffset.parseField(parts.at(2)) } else { 0 }
    if minutes > 59 or seconds > 59 { ArgumentError.new("UtcOffset.parse: component out of range").raise() }
    let total = (hours * 3_600) + (minutes * 60) + seconds
    UtcOffset.seconds(if signCode == 45 { -total } else { total })
  }

  @class
  private parseField(_ text: String) -> Int {
    if text.size != 2 { ArgumentError.new("UtcOffset.parse: fields must have two digits").raise() }
    let first = text.codePointAt(0)
    let second = text.codePointAt(1)
    if first < 48 or first > 57 or second < 48 or second > 57 { ArgumentError.new("UtcOffset.parse: invalid digit").raise() }
    ((first - 48) * 10) + second - 48
  }

  /// Returns the negated offset.
  negated -> UtcOffset { UtcOffset.seconds(-self.seconds) }

  /// Compares this offset with another by displacement seconds.
  compare(_ other: UtcOffset) -> Ordering {
    self.seconds.compare(other.seconds)
  }

  /// Returns `true` if this offset is strictly less than `other`.
  <(_ other: UtcOffset) -> Bool { self.compare(other) === Ordering::Less }

  /// Returns `true` if this offset is less than or equal to `other`.
  <=(_ other: UtcOffset) -> Bool {
    let order = self.compare(other)
    if order === Ordering::Less { true } else { order === Ordering::Equal }
  }

  /// Returns `true` if this offset is strictly greater than `other`.
  >(_ other: UtcOffset) -> Bool { self.compare(other) === Ordering::Greater }

  /// Returns `true` if this offset is greater than or equal to `other`.
  >=(_ other: UtcOffset) -> Bool {
    let order = self.compare(other)
    if order === Ordering::Greater { true } else { order === Ordering::Equal }
  }

  /// Returns `true` if `other` is a [`UtcOffset`] with identical seconds.
  ==(_ other: Dynamic) -> Bool {
    if not other.is(UtcOffset) { return false }
    self.seconds == other.seconds
  }

  /// Computes a hash code based on displacement seconds.
  hash -> Int { self.seconds.hash }

  /// Formats this offset as `±HH:MM` (or `±HH:MM:SS` if seconds are non-zero).
  toString -> String {
    let sign = if self.seconds < 0 { "-" } else { "+" }
    let absolute = if self.seconds < 0 { -self.seconds } else { self.seconds }
    let hours = absolute ~/ 3_600
    let minuteTotal = (absolute % 3_600)
    let minutes = minuteTotal ~/ 60
    let seconds = absolute % 60
    let hourText = if hours < 10 { "0\(hours)" } else { "\(hours)" }
    let minuteText = if minutes < 10 { "0\(minutes)" } else { "\(minutes)" }
    if seconds == 0 {
      "\(sign)\(hourText):\(minuteText)"
    } else {
      let secondText = if seconds < 10 { "0\(seconds)" } else { "\(seconds)" }
      "\(sign)\(hourText):\(minuteText):\(secondText)"
    }
  }
}

export UtcOffset
