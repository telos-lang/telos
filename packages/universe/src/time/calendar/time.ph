//! Wall-clock civil time of day.
//!
//! Defines [`Time`] representing a time of day with nanosecond precision
//! (hour, minute, second, nanosecond) independent of time zone.

/// Wall-clock civil time of day with nanosecond precision.
data Time private(_ hour: Int, _ minute: Int, _ second: Int, _ nanosecond: Int)

impl Time {
  /// Constructs a validated time of day.
  ///
  /// @param hour — Hour of the day (0..23).
  /// @param minute — Minute of the hour (0..59).
  /// @param second — Second of the minute (0..59).
  /// @param nanosecond — Subsecond nanoseconds (0..999,999,999).
  /// @returns A validated [`Time`].
  /// @raises ArgumentError — When any field is outside its valid range.
  @class
  new(_ hour: Int, _ minute: Int, _ second: Int, _ nanosecond: Int) -> Time {
    if hour < 0 or hour > 23 { ArgumentError.new("Time.new: hour must be between 0 and 23").raise() }
    if minute < 0 or minute > 59 { ArgumentError.new("Time.new: minute must be between 0 and 59").raise() }
    if second < 0 or second > 59 { ArgumentError.new("Time.new: second must be between 0 and 59").raise() }
    if nanosecond < 0 or nanosecond > 999_999_999 {
      ArgumentError.new("Time.new: nanosecond must be between 0 and 999999999").raise()
    }
    Time(hour, minute, second, nanosecond)
  }

  /// Parses an ISO 8601 time string formatted as `HH:MM:SS[.fraction]`.
  ///
  /// @param text — String representation to parse.
  /// @returns Parsed [`Time`].
  /// @raises ArgumentError — When `text` is malformed or components are out of range.
  @class
  parse(_ text: String) -> Time {
    let parts = text.split(":")
    if parts.size != 3 { ArgumentError.new("Time.parse: expected HH:MM:SS[.fraction]").raise() }
    let secondParts = parts.at(2).split(".")
    if secondParts.size > 2 { ArgumentError.new("Time.parse: invalid fraction").raise() }
    let mut nanos = 0
    if secondParts.size == 2 {
      let fraction = secondParts.at(1)
      if fraction.size == 0 or fraction.size > 9 { ArgumentError.new("Time.parse: fraction must contain 1-9 digits").raise() }
      let mut digits = 0
      let mut index = 0
      while index < fraction.size {
        let cp = fraction.codePointAt(index)
        if cp < 48 or cp > 57 { ArgumentError.new("Time.parse: invalid fraction").raise() }
        digits = digits * 10 + cp - 48
        index = index + 1
      }
      let mut scale = fraction.size
      while scale < 9 { digits = digits * 10; scale = scale + 1 }
      nanos = digits
    }
    Time.new(Time.parseField(parts.at(0)), Time.parseField(parts.at(1)), Time.parseField(secondParts.at(0)), nanos)
  }

  @class
  private parseField(_ text: String) -> Int {
    if text.size != 2 { ArgumentError.new("Time.parse: fields must have two digits").raise() }
    let a = text.codePointAt(0)
    let b = text.codePointAt(1)
    if a < 48 or a > 57 or b < 48 or b > 57 { ArgumentError.new("Time.parse: invalid digit").raise() }
    ((a - 48) * 10) + b - 48
  }

  /// Returns the midnight time value (`00:00:00`).
  @class
  midnight -> Time { Time(0, 0, 0, 0) }

  /// Returns the noon time value (`12:00:00`).
  @class
  noon -> Time { Time(12, 0, 0, 0) }

  /// Compares this time with another chronologically.
  compare(_ other: Time) -> Ordering {
    if self.hour != other.hour { return self.hour.compare(other.hour) }
    if self.minute != other.minute { return self.minute.compare(other.minute) }
    if self.second != other.second { return self.second.compare(other.second) }
    self.nanosecond.compare(other.nanosecond)
  }

  /// Returns `true` if this time is strictly earlier than `other`.
  <(_ other: Time) -> Bool { self.compare(other) === Ordering::Less }

  /// Returns `true` if this time is earlier than or equal to `other`.
  <=(_ other: Time) -> Bool {
    let order = self.compare(other)
    if order === Ordering::Less { true } else { order === Ordering::Equal }
  }

  /// Returns `true` if this time is strictly later than `other`.
  >(_ other: Time) -> Bool { self.compare(other) === Ordering::Greater }

  /// Returns `true` if this time is later than or equal to `other`.
  >=(_ other: Time) -> Bool {
    let order = self.compare(other)
    if order === Ordering::Greater { true } else { order === Ordering::Equal }
  }

  /// Formats this time as `HH:MM:SS[.fraction]`.
  toString -> String {
    let hourText = if self.hour < 10 { "0\(self.hour)" } else { "\(self.hour)" }
    let minuteText = if self.minute < 10 { "0\(self.minute)" } else { "\(self.minute)" }
    let secondText = if self.second < 10 { "0\(self.second)" } else { "\(self.second)" }
    let fraction = if self.nanosecond == 0 { "" } else { ".\(self.nanosecond)" }
    "\(hourText):\(minuteText):\(secondText)\(fraction)"
  }

  /// Returns `true` if `other` is an identical [`Time`].
  ==(_ other: Dynamic) -> Bool {
    if not other.is(Time) { return false }
    (self.hour == other.hour) and (self.minute == other.minute) and (self.second == other.second) and (self.nanosecond == other.nanosecond)
  }

  /// Computes a hash code based on the total nanosecond count from midnight.
  hash -> Int {
    (((self.hour * 60) + self.minute) * 60 + self.second) * 1_000_000_000 + self.nanosecond
  }
}

export Time
