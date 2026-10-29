//! Time zone abstractions and transition resolution.
//!
//! Defines [`TimeZone`] for representing fixed-offset and named Olson/IANA
//! time zones, querying daylight saving transitions, and converting between
//! physical timestamps and civil dates and times.

from universe.time.offset import UtcOffset
from universe.time.duration import Duration
from universe.time.timestamp import Timestamp
from universe.time.zone_transition import ZoneTransition

/// Time zone abstraction supporting fixed offsets and Olson/IANA named zones.
class TimeZone {
  /// Returns the UTC time zone (`Etc/UTC`).
  @class
  utc -> TimeZone {
    TimeZone.utcNative
  }

  /// Creates a time zone with a fixed, invariant UTC offset.
  ///
  /// @param offset — Constant UTC displacement.
  /// @returns A fixed [`TimeZone`].
  @class
  fixed(_ offset: UtcOffset) -> TimeZone {
    TimeZone.fixedNative(offset.seconds)
  }

  /// Resolves an Olson/IANA time zone by canonical name.
  ///
  /// @param identifier — Time zone name (e.g. `"America/New_York"`, `"Europe/London"`).
  /// @returns The named [`TimeZone`].
  @class
  named(_ identifier: String) -> TimeZone {
    TimeZone.namedNative(identifier)
  }

  /// Returns the current local system default time zone.
  @class
  system -> TimeZone {
    TimeZone.systemNative
  }

  @class
  internal native utcNative -> TimeZone

  @class
  internal native fixedNative(_ seconds: Int) -> TimeZone

  @class
  internal native namedNative(_ identifier: String) -> TimeZone

  @class
  internal native primitive systemNative -> TimeZone

  /// Returns the active UTC displacement in seconds at the specified `timestamp`.
  ///
  /// @param timestamp — Instant to check.
  /// @returns Offset in seconds from UTC.
  offsetSeconds(_ timestamp: Timestamp) -> Int {
    self.offsetSecondsNative(timestamp.unixNanoseconds)
  }

  internal native offsetSecondsNative(_ timestampNanoseconds: Int) -> Int

  internal native identityNative -> Int
  internal native displayNative -> String

  /// Returns `true` if this time zone shares runtime identity with `other`.
  ==(_ other: Dynamic) -> Bool {
    if not other.is(TimeZone) { return false }
    self.identityNative == other.identityNative
  }

  /// Computes a hash code based on internal zone identity.
  hash -> Int { self.identityNative }

  /// Returns the canonical display name or identifier of this time zone.
  toString -> String { self.displayNative }

  internal native localNative(_ timestampNanoseconds: Int) -> List<Int>

  internal native resolveNative(
    _ year: Int,
    _ month: Int,
    _ day: Int,
    _ hour: Int,
    _ minute: Int,
    _ second: Int,
    _ nanosecond: Int
  ) -> List<Int>

  /// Finds the time zone transition immediately preceding `timestamp`, if any.
  ///
  /// @param timestamp — Reference instant.
  /// @returns `Some(ZoneTransition)` if a prior transition exists, otherwise `None`.
  transitionBefore(_ timestamp: Timestamp) -> Option<ZoneTransition> {
    self.transitionValue(self.transitionBeforeNative(timestamp.unixNanoseconds))
  }

  /// Finds the time zone transition immediately following `timestamp`, if any.
  ///
  /// @param timestamp — Reference instant.
  /// @returns `Some(ZoneTransition)` if a future transition exists, otherwise `None`.
  transitionAfter(_ timestamp: Timestamp) -> Option<ZoneTransition> {
    self.transitionValue(self.transitionAfterNative(timestamp.unixNanoseconds))
  }

  private transitionValue(_ encoded: List<Int>) -> Option<ZoneTransition> {
    if encoded.size == 0 { return None }
    Some(ZoneTransition.new(
      Timestamp.seconds(encoded.at(0)) + Duration.nanoseconds(encoded.at(1)),
      UtcOffset.seconds(encoded.at(2)),
      UtcOffset.seconds(encoded.at(3))
    ))
  }

  internal native transitionBeforeNative(_ timestampNanoseconds: Int) -> List<Int>
  internal native transitionAfterNative(_ timestampNanoseconds: Int) -> List<Int>
}

export TimeZone
