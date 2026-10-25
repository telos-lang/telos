//! Civil date-time and zoned date-time representations.
//!
//! Combines civil dates and times into [`DateTime`], maps them onto physical
//! instants using [`TimeZone`] to create [`ZonedDateTime`], and models
//! daylight-saving gaps and overlaps via [`LocalTimeResolution`].

from universe.time.calendar.date import Date, DateOverflow
from universe.time.calendar.period import Period
from universe.time.calendar.time import Time
from universe.time.calendar.month import Month
from universe.time.offset import UtcOffset
from universe.time.timezone import TimeZone
from universe.time.timestamp import Timestamp
from universe.time.duration import Duration

/// Civil calendar date and wall-clock time without a time zone.
data DateTime private(_ date: Date, _ time: Time)

impl DateTime {
  /// Combines a [`Date`] and [`Time`] into a [`DateTime`].
  ///
  /// @param date — Civil calendar date.
  /// @param time — Civil wall-clock time.
  /// @returns A composite [`DateTime`].
  @class
  new(_ date: Date, _ time: Time) -> DateTime {
    DateTime(date, time)
  }

  /// Parses an ISO 8601 date-time string formatted as `<date>T<time>`.
  ///
  /// @param text — String representation to parse.
  /// @returns Parsed [`DateTime`].
  /// @raises ArgumentError — When `text` does not contain a `T` separator or components are invalid.
  @class
  parse(_ text: String) -> DateTime {
    let separator = text.indexOf("T")
    if separator <= 0 { ArgumentError.new("DateTime.parse: expected <date>T<time>").raise() }
    DateTime.new(Date.parse(text.slice(0, separator).toString), Time.parse(text.slice(separator + 1, text.size).toString))
  }

  /// Compares this date-time with another chronologically.
  compare(_ other: DateTime) -> Ordering {
    let dateOrder = self.date.compare(other.date)
    if dateOrder != Ordering::Equal { return dateOrder }
    self.time.compare(other.time)
  }

  /// Returns `true` if this date-time is strictly earlier than `other`.
  <(_ other: DateTime) -> Bool { self.compare(other) === Ordering::Less }

  /// Returns `true` if this date-time is earlier than or equal to `other`.
  <=(_ other: DateTime) -> Bool {
    let order = self.compare(other)
    if order === Ordering::Less { true } else { order === Ordering::Equal }
  }

  /// Returns `true` if this date-time is strictly later than `other`.
  >(_ other: DateTime) -> Bool { self.compare(other) === Ordering::Greater }

  /// Returns `true` if this date-time is later than or equal to `other`.
  >=(_ other: DateTime) -> Bool {
    let order = self.compare(other)
    if order === Ordering::Greater { true } else { order === Ordering::Equal }
  }

  /// Returns `true` if `other` is an identical civil date and time.
  ==(_ other: Dynamic) -> Bool {
    if not other.is(DateTime) { return false }
    if self.date == other.date { self.time == other.time } else { false }
  }

  /// Computes a composite hash code based on date and time.
  hash -> Int { (self.date.hash * 1_000_000_000) + self.time.hash }

  /// Formats this date-time as `YYYY-MM-DDTHH:MM:SS[.fraction]`.
  toString -> String { "\(self.date)T\(self.time)" }

  /// Advances this date-time by a calendar `period`, using `overflow` for month-end adjustments.
  ///
  /// @param period — Period of months and days to add.
  /// @param overflow — Overflow strategy when days exceed the target month length.
  /// @returns Resulting [`DateTime`].
  advance(_ period: Period, overflow: DateOverflow) -> DateTime {
    DateTime.new(self.date.advance(period, overflow), self.time)
  }

  private timestampFromResolution(_ encoded: List<Int>, _ index: Int) -> Timestamp {
    Timestamp.seconds(encoded.at(index)) + Duration.nanoseconds(encoded.at(index + 1))
  }

  /// Resolves this civil date-time in the specified [`TimeZone`], detecting gaps or overlaps.
  ///
  /// @param zone — Target time zone.
  /// @returns A [`LocalTimeResolution`] (Unique, Ambiguous, or Gap).
  resolve(_ zone: TimeZone) -> LocalTimeResolution {
    let encoded = zone.resolveNative(self.date.year, self.date.month.number, self.date.day, self.time.hour, self.time.minute, self.time.second, self.time.nanosecond)
    let tag = encoded.at(0)
    if tag == 0 { return LocalTimeResolution::Unique(value: ZonedDateTime.from(self.timestampFromResolution(encoded, 1), zone)) }
    if tag == 1 {
      return LocalTimeResolution::Ambiguous(
        earlier: ZonedDateTime.from(self.timestampFromResolution(encoded, 1), zone),
        later: ZonedDateTime.from(self.timestampFromResolution(encoded, 3), zone)
      )
    }
    LocalTimeResolution::Gap(
      before: ZonedDateTime.from(self.timestampFromResolution(encoded, 1), zone),
      after: ZonedDateTime.from(self.timestampFromResolution(encoded, 3), zone)
    )
  }

  /// Converts this civil date-time into a [`ZonedDateTime`], rejecting gaps or overlaps.
  ///
  /// @param zone — Target time zone.
  /// @returns Resulting [`ZonedDateTime`].
  /// @raises ArgumentError — When the local time is ambiguous or in a daylight saving gap.
  inZone(_ zone: TimeZone) -> ZonedDateTime { self.inZone(zone, LocalTimeDisambiguation::Reject) }

  /// Converts this civil date-time into a [`ZonedDateTime`] using `disambiguation` strategy.
  ///
  /// @param zone — Target time zone.
  /// @param disambiguation — Disambiguation policy for transitions.
  /// @returns Resulting [`ZonedDateTime`].
  inZone(_ zone: TimeZone, _ disambiguation: LocalTimeDisambiguation) -> ZonedDateTime {
    self.resolve(zone).resolve(disambiguation)
  }
}

/// Strategy for resolving ambiguous or non-existent local civil times during daylight saving transitions.
data LocalTimeDisambiguation {
  /// Raises an [`ArgumentError`] if the local time falls in a gap or overlap.
  Reject
  /// Selects the earlier offset (e.g. daylight saving before the fall-back transition).
  Earlier
  /// Selects the later offset (e.g. standard time after the fall-back transition).
  Later
  /// Selects a compatible offset avoiding unnecessary transition shifts.
  Compatible
}

/// An absolute instant paired with a specific [`TimeZone`].
data ZonedDateTime private(_ timestamp: Timestamp, _ timeZone: TimeZone)

/// Result of mapping a civil [`DateTime`] into a specific [`TimeZone`].
data LocalTimeResolution {
  /// Exactly one physical instant corresponds to the local date and time.
  Unique(value: ZonedDateTime)
  /// Two distinct instants share this local time (typically during fall-back transition).
  Ambiguous(earlier: ZonedDateTime, later: ZonedDateTime)
  /// No physical instant has this local time (spring-forward gap).
  Gap(before: ZonedDateTime, after: ZonedDateTime)
}

impl LocalTimeResolution {
  /// Resolves this outcome into a concrete [`ZonedDateTime`] according to `disambiguation`.
  ///
  /// @param disambiguation — Disambiguation rule.
  /// @returns Concrete [`ZonedDateTime`].
  /// @raises ArgumentError — When `disambiguation` is `Reject` and the resolution is ambiguous or a gap.
  resolve(_ disambiguation: LocalTimeDisambiguation) -> ZonedDateTime {
    match self {
      Unique(value) => value
      Ambiguous(earlier: earlier, later: later) => {
        if disambiguation === LocalTimeDisambiguation::Reject { ArgumentError.new("local time is ambiguous").raise() }
        if disambiguation === LocalTimeDisambiguation::Later { later } else { earlier }
      }
      Gap(before: before, after: after) => {
        if disambiguation === LocalTimeDisambiguation::Reject { ArgumentError.new("local time is in a gap").raise() }
        if disambiguation === LocalTimeDisambiguation::Earlier { before } else { after }
      }
    }
  }
}

impl ZonedDateTime {
  /// Creates a zoned date-time from a physical [`Timestamp`] and [`TimeZone`].
  ///
  /// @param timestamp — Point in physical time.
  /// @param timeZone — Time zone for civil representation.
  /// @returns A [`ZonedDateTime`].
  @class
  from(_ timestamp: Timestamp, _ timeZone: TimeZone) -> ZonedDateTime { ZonedDateTime(timestamp, timeZone) }

  /// Returns the current zoned date-time in the system time zone.
  @class
  now -> ZonedDateTime { ZonedDateTime.from(Timestamp.now, TimeZone.system) }

  /// Returns the current zoned date-time in the specified time zone.
  ///
  /// @param zone — Target time zone.
  /// @returns Current [`ZonedDateTime`].
  @class
  nowIn(_ zone: TimeZone) -> ZonedDateTime { ZonedDateTime.from(Timestamp.now, zone) }

  /// Returns the active UTC offset for this zoned date-time.
  offset -> UtcOffset { UtcOffset.seconds(self.timeZone.offsetSeconds(self.timestamp)) }

  internal localParts -> List<Int> { self.timeZone.localNative(self.timestamp.unixNanoseconds) }

  /// Returns the local calendar date component.
  date -> Date { Date.new(self.localParts.at(0), Month.fromNumber(self.localParts.at(1)), self.localParts.at(2)) }

  /// Returns the local wall-clock time component.
  time -> Time { Time.new(self.localParts.at(3), self.localParts.at(4), self.localParts.at(5), self.localParts.at(6)) }

  /// Returns a new zoned date-time representing the same physical instant in `zone`.
  ///
  /// @param zone — New target time zone.
  /// @returns Equivalent [`ZonedDateTime`] in `zone`.
  withTimeZone(_ zone: TimeZone) -> ZonedDateTime { ZonedDateTime(self.timestamp, zone) }

  /// Shifts this zoned date-time by a physical elapsed `duration`.
  ///
  /// @param duration — Amount of time to add.
  /// @returns Shifted [`ZonedDateTime`].
  shift(_ duration: Duration) -> ZonedDateTime { ZonedDateTime(self.timestamp + duration, self.timeZone) }

  /// Returns the civil date and time components without time zone information.
  dateTime -> DateTime { DateTime.new(self.date, self.time) }

  /// Advances this zoned date-time by a calendar `period`, preserving local time where possible.
  ///
  /// @param period — Span of months and days to add.
  /// @returns Resulting [`ZonedDateTime`].
  advance(_ period: Period) -> ZonedDateTime { self.dateTime.advance(period, DateOverflow::Constrain).inZone(self.timeZone, LocalTimeDisambiguation::Compatible) }

  /// Returns `true` if this zoned date-time represents the same physical instant as `other`.
  sameInstant(_ other: ZonedDateTime) -> Bool { self.timestamp == other.timestamp }

  /// Compares the physical instants of two zoned date-times.
  compareInstant(_ other: ZonedDateTime) -> Ordering { self.timestamp.compare(other.timestamp) }

  /// Returns `true` if `other` is a [`ZonedDateTime`] with identical timestamp and time zone.
  ==(_ other: Dynamic) -> Bool {
    if not other.is(ZonedDateTime) {
      return false
    }
    if self.timestamp == other.timestamp {
      self.timeZone == other.timeZone
    } else {
      false
    }
  }

  /// Formats this zoned date-time as `YYYY-MM-DDTHH:MM:SS±HH:MM[TimeZone]`.
  toString -> String { "\(self.date)T\(self.time)\(self.offset)[\(self.timeZone)]" }
}

export DateTime, ZonedDateTime, LocalTimeDisambiguation, LocalTimeResolution
