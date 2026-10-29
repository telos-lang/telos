//! Proleptic Gregorian calendar dates.
//!
//! Defines [`Date`] representing a civil calendar day (year, month, day),
//! along with date arithmetic, day-of-week calculation, and overflow handling
//! via [`DateOverflow`].

from universe.time.calendar.month import Month, Gregorian
from universe.time.calendar.period import Period
from universe.time.calendar.weekday import Weekday
from universe.time.timezone import TimeZone
from universe.time.timestamp import Timestamp

/// Strategy for resolving month-end day overflow when advancing dates.
data DateOverflow {
  /// Clamps the day to the last valid day of the target month.
  Constrain
  /// Raises an [`ArgumentError`] when the day is invalid in the target month.
  Reject
}

/// Proleptic Gregorian calendar date without time of day or time zone.
data Date private(_ year: Int, _ month: Month, _ day: Int)

impl Date {
  /// Constructs a validated calendar date.
  ///
  /// @param year — Gregorian calendar year.
  /// @param month — Calendar [`Month`].
  /// @param day — Day of the month (1..31).
  /// @returns A validated [`Date`].
  /// @raises ArgumentError — When `day` is outside the valid range for that month and year.
  @class
  new(_ year: Int, _ month: Month, _ day: Int) -> Date {
    let lastDay = Gregorian.daysInMonth(year, month.number)
    if day < 1 or day > lastDay {
      ArgumentError.new("Date.new: day is outside the month").raise()
    }
    Date(year, month, day)
  }

  /// Parses an ISO 8601 calendar date formatted as `YYYY-MM-DD`.
  ///
  /// @param text — String representation to parse.
  /// @returns Parsed [`Date`].
  /// @raises ArgumentError — When `text` is malformed or represents an invalid date.
  @class
  parse(_ text: String) -> Date {
    let parts = text.split("-")
    if parts.size != 3 { ArgumentError.new("Date.parse: expected YYYY-MM-DD").raise() }
    Date.new(Date.parseInteger(parts.at(0)), Month.fromNumber(Date.parseInteger(parts.at(1))), Date.parseInteger(parts.at(2)))
  }

  @class
  private parseInteger(_ text: String) -> Int {
    if text.size == 0 { ArgumentError.new("Date.parse: invalid integer").raise() }
    let mut sign = 1
    let mut index = 0
    if text.codePointAt(0) == 45 { sign = -1; index = 1 }
    let mut value = 0
    while index < text.size {
      let cp = text.codePointAt(index)
      if cp < 48 or cp > 57 { ArgumentError.new("Date.parse: invalid digit").raise() }
      value = value * 10 + cp - 48
      index = index + 1
    }
    value * sign
  }

  /// Returns the current date according to the system default time zone.
  @class
  today -> Date { Date.fromLocalParts(TimeZone.system.localNative(Timestamp.now.unixNanoseconds)) }

  /// Returns the current date in the specified time zone.
  ///
  /// @param zone — Time zone in which to evaluate today's date.
  /// @returns Current local [`Date`].
  @class
  todayIn(_ zone: TimeZone) -> Date { Date.fromLocalParts(zone.localNative(Timestamp.now.unixNanoseconds)) }

  @class
  private fromLocalParts(_ parts: List<Int>) -> Date {
    Date.new(parts.at(0), Month.fromNumber(parts.at(1)), parts.at(2))
  }

  /// Returns the number of days in this date's month and year.
  daysInMonth -> Int { Gregorian.daysInMonth(self.year, self.month.number) }

  /// Returns `true` if this date falls within a leap year.
  isLeapYear -> Bool { Gregorian.isLeapYear(self.year) }

  /// Returns the 1-based day of the year (1 through 366).
  dayOfYear -> Int {
    let start = Gregorian.daysFromCivil(self.year, 1, 1)
    Gregorian.daysFromCivil(self.year, self.month.number, self.day) - start + 1
  }

  /// Returns the day of the week for this date.
  weekday -> Weekday {
    let epochDay = self.daysSince
    let mut number = (epochDay + 4) % 7
    if number < 0 { number = number + 7 }
    Weekday.fromNumber(number + 1)
  }

  /// Returns the signed number of days from 1970-01-01 to this date.
  daysSince -> Int { Gregorian.daysFromCivil(self.year, self.month.number, self.day) }

  /// Compares this date with another chronologically.
  compare(_ other: Date) -> Ordering {
    self.daysSince.compare(other.daysSince)
  }

  /// Returns `true` if this date is strictly before `other`.
  <(_ other: Date) -> Bool { self.compare(other) === Ordering::Less }

  /// Returns `true` if this date is on or before `other`.
  <=(_ other: Date) -> Bool {
    let order = self.compare(other)
    if order === Ordering::Less { true } else { order === Ordering::Equal }
  }

  /// Returns `true` if this date is strictly after `other`.
  >(_ other: Date) -> Bool { self.compare(other) === Ordering::Greater }

  /// Returns `true` if this date is on or after `other`.
  >=(_ other: Date) -> Bool {
    let order = self.compare(other)
    if order === Ordering::Greater { true } else { order === Ordering::Equal }
  }

  /// Returns `true` if `other` is an identical calendar date.
  ==(_ other: Dynamic) -> Bool {
    if not other.is(Date) { return false }
    (self.year == other.year) and (self.month === other.month) and (self.day == other.day)
  }

  /// Computes a hash code based on year, month, and day.
  hash -> Int { (self.year * 1_000_000) + (self.month.number * 10_000) + self.day }

  /// Advances this date by a calendar `period`, resolving month-end differences with `overflowStrategy`.
  ///
  /// @param period — Span of months and days to add.
  /// @param overflowStrategy — How to handle days exceeding the target month's length.
  /// @returns Resulting [`Date`].
  /// @raises ArgumentError — When `overflowStrategy` is `Reject` and the day overflows.
  advance(_ period: Period, onOverflow overflowStrategy: DateOverflow) -> Date {
    if not period.is(Period) {
        ArgumentError.new("Date.advance: period must be a Period").raise()
    }

    if not overflowStrategy.is(DateOverflow) {
        ArgumentError.new("Date.advance: overflow must be a DateOverflow").raise()
    }

    let targetYear = Gregorian.addMonthsYear(self.year, self.month.number, period.months)
    let targetMonthNumber = Gregorian.addMonthsNumber(self.year, self.month.number, period.months)
    let targetMonth = Month.fromNumber(targetMonthNumber)
    let targetLastDay = Gregorian.daysInMonth(targetYear, targetMonthNumber)

    let mut targetDay = self.day
    if targetDay > targetLastDay {
      if overflowStrategy === DateOverflow::Constrain {
        targetDay = targetLastDay
      } else {
        ArgumentError.new("Date.advance: target month cannot contain the original day").raise()
      }
    }

    let monthAdjusted = Gregorian.daysFromCivil(targetYear, targetMonth.number, targetDay)
    let result = Gregorian.civilFromDays(monthAdjusted + period.days)
    Date.new(
      result.get(#year).unwrapOr(-1),
      Month.fromNumber(result.get(#month).unwrapOr(-1)),
      result.get(#day).unwrapOr(-1)
    )
  }

  /// Formats this date as `YYYY-MM-DD`.
  toString -> String {
    let yearText = "\(self.year)"
    let monthText = if self.month.number < 10 { "0\(self.month.number)" } else { "\(self.month.number)" }
    let dayText = if self.day < 10 { "0\(self.day)" } else { "\(self.day)" }
    "\(yearText)-\(monthText)-\(dayText)"
  }
}

export Date, DateOverflow
