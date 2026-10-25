//! Unix/POSIX epoch timestamps and wall-clock time sources.
//!
//! Defines [`Timestamp`] representing points in physical time as signed nanoseconds
//! from 1970-01-01T00:00:00Z, and [`WallClock`] / [`SystemWallClock`] for sampling
//! current system wall-clock time.

from universe.time.duration import Duration

/// Abstract wall-clock time source providing current physical timestamps.
class WallClock {
  /// Returns the current wall-clock [`Timestamp`].
  now -> Timestamp
}

/// Host system wall-clock providing real-time clock timestamps.
class SystemWallClock is WallClock {
  @class mut _instance

  /// Returns the shared singleton instance of [`SystemWallClock`].
  @class
  instance -> SystemWallClock {
    if (_instance == None) {
      _instance = SystemWallClock.create()
    }
    _instance
  }

  @constructor
  private create() { self }

  @class
  internal native primitive unixNanoseconds -> Int

  /// Samples the current POSIX time as a [`Timestamp`].
  now -> Timestamp {
    Timestamp.nanoseconds(SystemWallClock.unixNanoseconds)
  }
}

/// Default system wall-clock instance.
let mut wallClock = SystemWallClock.instance

/// Absolute Unix/POSIX time represented as signed nanoseconds from the epoch (1970-01-01T00:00:00Z).
data Timestamp private(_ unixNanoseconds: Int)

impl Timestamp {
  /// Returns the Unix epoch instant (1970-01-01T00:00:00Z).
  @class
  epoch -> Timestamp { Timestamp.nanoseconds(0) }

  /// Creates a timestamp from signed nanoseconds since the Unix epoch.
  ///
  /// @param value — Signed nanoseconds since 1970-01-01T00:00:00Z.
  /// @returns A [`Timestamp`].
  @class
  nanoseconds(_ value: Int) -> Timestamp {
    Timestamp(value)
  }

  /// Creates a timestamp from signed microseconds since the Unix epoch.
  ///
  /// @param value — Signed microseconds since 1970-01-01T00:00:00Z.
  /// @returns A [`Timestamp`].
  @class
  microseconds(_ value: Int) -> Timestamp {
    Timestamp(value * 1_000)
  }

  /// Creates a timestamp from signed milliseconds since the Unix epoch.
  ///
  /// @param value — Signed milliseconds since 1970-01-01T00:00:00Z.
  /// @returns A [`Timestamp`].
  @class
  milliseconds(_ value: Int) -> Timestamp {
    Timestamp(value * 1_000_000)
  }

  /// Creates a timestamp from signed whole seconds since the Unix epoch.
  ///
  /// @param value — Signed seconds since 1970-01-01T00:00:00Z.
  /// @returns A [`Timestamp`].
  @class
  seconds(_ value: Int) -> Timestamp {
    Timestamp(value * 1_000_000_000)
  }

  /// Converts this timestamp to fractional microseconds since the epoch.
  microseconds -> Float { self.unixNanoseconds / 1_000 }

  /// Converts this timestamp to fractional milliseconds since the epoch.
  milliseconds -> Float { self.unixNanoseconds / 1_000_000 }

  /// Converts this timestamp to fractional seconds since the epoch.
  seconds -> Float { self.unixNanoseconds / 1_000_000_000 }

  /// Returns the current system wall-clock timestamp.
  @class
  now -> Timestamp { wallClock.now }

  /// Returns a new timestamp advanced by `duration`.
  ///
  /// @param duration — Amount of time to add.
  /// @returns New advanced [`Timestamp`].
  plus(_ duration: Duration) -> Timestamp {
    Timestamp(self.unixNanoseconds + duration.nanoseconds)
  }

  /// Returns a new timestamp shifted backward by `duration`.
  ///
  /// @param duration — Amount of time to subtract.
  /// @returns New earlier [`Timestamp`].
  minus(_ duration: Duration) -> Timestamp {
    Timestamp(self.unixNanoseconds - duration.nanoseconds)
  }

  /// Adds a duration to this timestamp.
  +(_ duration: Duration) -> Timestamp {
    self.plus(duration)
  }

  /// Subtracts a duration from this timestamp.
  -(_ duration: Duration) -> Timestamp {
    self.minus(duration)
  }

  /// Computes the elapsed duration between `earlier` and this timestamp.
  ///
  /// @param earlier — Previous timestamp.
  /// @returns Elapsed [`Duration`].
  since(_ earlier: Timestamp) -> Duration {
    Duration.nanoseconds(self.unixNanoseconds - earlier.unixNanoseconds)
  }

  /// Compares this timestamp with another by epoch nanoseconds.
  compare(_ other: Timestamp) -> Ordering {
    self.unixNanoseconds.compare(other.unixNanoseconds)
  }

  /// Returns `true` if this timestamp is strictly earlier than `other`.
  <(_ other: Timestamp) -> Bool {
    self.compare(other) === Ordering::Less
  }

  /// Returns `true` if this timestamp is earlier than or equal to `other`.
  <=(_ other: Timestamp) -> Bool {
    let order = self.compare(other)
    if order === Ordering::Less { true } else { order === Ordering::Equal }
  }

  /// Returns `true` if this timestamp is strictly later than `other`.
  >(_ other: Timestamp) -> Bool {
    self.compare(other) === Ordering::Greater
  }

  /// Returns `true` if this timestamp is later than or equal to `other`.
  >=(_ other: Timestamp) -> Bool {
    let order = self.compare(other)
    if order === Ordering::Greater { true } else { order === Ordering::Equal }
  }

  /// Returns `true` if `other` is a [`Timestamp`] at the same physical instant.
  ==(_ other: Dynamic) -> Bool {
    if not other.is(Timestamp) {
      return false
    }
    self.unixNanoseconds == other.unixNanoseconds
  }

  /// Computes a hash code based on epoch nanoseconds.
  hash -> Int { self.unixNanoseconds.hash }

  /// Formats this timestamp in ISO 8601 UTC representation (`YYYY-MM-DDTHH:MM:SS[.fraction]Z`).
  toString -> String {
    let billion = 1_000_000_000
    let mut seconds = self.unixNanoseconds ~/ billion
    let mut nanos = self.unixNanoseconds % billion
    if nanos < 0 {
      seconds = seconds - 1
      nanos = nanos + billion
    }
    let days = Timestamp.floorDiv(seconds, 86_400)
    let daySeconds = seconds - (days * 86_400)
    let civil = Timestamp.civilFromDays(days)
    let hour = daySeconds ~/ 3_600
    let minute = (daySeconds % 3_600) ~/ 60
    let second = daySeconds % 60
    let yearText = "\(civil.get(#year).unwrapOr(0))"
    let monthNumber = civil.get(#month).unwrapOr(0)
    let dayNumber = civil.get(#day).unwrapOr(0)
    let monthText = if monthNumber < 10 { "0\(monthNumber)" } else { "\(monthNumber)" }
    let dayText = if dayNumber < 10 { "0\(dayNumber)" } else { "\(dayNumber)" }
    let hourText = if hour < 10 { "0\(hour)" } else { "\(hour)" }
    let minuteText = if minute < 10 { "0\(minute)" } else { "\(minute)" }
    let secondText = if second < 10 { "0\(second)" } else { "\(second)" }
    let fraction = if nanos == 0 { "" } else { ".\(nanos)" }
    "\(yearText)-\(monthText)-\(dayText)T\(hourText):\(minuteText):\(secondText)\(fraction)Z"
  }

  @class
  internal floorDiv(_ value: Int, _ divisor: Int) -> Int {
    let quotient = value ~/ divisor
    let remainder = value % divisor
    if remainder < 0 { quotient - 1 } else { quotient }
  }

  @class
  internal civilFromDays(_ days: Int) -> Record<**{ year: Int, month: Int, day: Int }> {
    let adjustedDays = days + 719468
    let era = Timestamp.floorDiv(adjustedDays, 146097)
    let dayOfEra = adjustedDays - (era * 146097)
    let yearOfEra = (dayOfEra - (dayOfEra ~/ 1460) + (dayOfEra ~/ 36524) - (dayOfEra ~/ 146096)) ~/ 365
    let yearBase = yearOfEra + (era * 400)
    let dayOfYear = dayOfEra - ((365 * yearOfEra) + (yearOfEra ~/ 4) - (yearOfEra ~/ 100))
    let monthPrime = (5 * dayOfYear + 2) ~/ 153
    let day = dayOfYear - ((153 * monthPrime + 2) ~/ 5) + 1
    let mut month = monthPrime
    if monthPrime < 10 { month = month + 3 } else { month = month - 9 }
    let mut year = yearBase
    if month <= 2 { year = year + 1 }
    return { year: year, month: month, day: day }
  }
}

export Timestamp, WallClock, SystemWallClock, wallClock
