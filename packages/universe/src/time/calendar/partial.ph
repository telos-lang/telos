//! Partial civil date representations.
//!
//! Defines [`YearMonth`] for year-and-month combinations (such as billing cycles)
//! and [`MonthDay`] for recurring annual dates (such as anniversaries).

from universe.time.calendar.date import Date
from universe.time.calendar.month import Month, Gregorian

/// A year and month combination in the proleptic Gregorian calendar.
data YearMonth private(_ year: Int, _ month: Month)

impl YearMonth {
  /// Creates a year-month value.
  ///
  /// @param year — Gregorian year.
  /// @param month — Calendar [`Month`].
  /// @returns A [`YearMonth`].
  @class
  new(_ year: Int, _ month: Month) -> YearMonth {
    YearMonth(year, month)
  }

  /// Returns the number of days in this month and year.
  days -> Int { Gregorian.daysInMonth(self.year, self.month.number) }

  /// Returns `true` if this year is a leap year.
  isLeapYear -> Bool { Gregorian.isLeapYear(self.year) }

  /// Adds a signed number of months to this year-month.
  ///
  /// @param amount — Signed number of months to add.
  /// @returns Resulting [`YearMonth`].
  plusMonths(_ amount: Int) -> YearMonth {
    let resultYear = Gregorian.addMonthsYear(self.year, self.month.number, amount)
    let resultMonth = Gregorian.addMonthsNumber(self.year, self.month.number, amount)
    YearMonth.new(resultYear, Month.fromNumber(resultMonth))
  }

  /// Subtracts a signed number of months from this year-month.
  ///
  /// @param amount — Signed number of months to subtract.
  /// @returns Resulting [`YearMonth`].
  minusMonths(_ amount: Int) -> YearMonth { self.plusMonths(-amount) }

  /// Combines this year-month with a day of the month to form a [`Date`].
  ///
  /// @param day — Day of the month (1..31).
  /// @returns A [`Date`].
  /// @raises ArgumentError — When `day` is invalid for this month and year.
  atDay(_ day: Int) -> Date { Date.new(self.year, self.month, day) }
}

/// A recurring month-and-day date in the proleptic Gregorian calendar.
data MonthDay private(_ month: Month, _ day: Int)

impl MonthDay {
  /// Creates a validated recurring month and day.
  ///
  /// @param month — Calendar [`Month`].
  /// @param day — Day of the month (1..31).
  /// @returns A [`MonthDay`].
  /// @raises ArgumentError — When `day` is invalid for the month in a leap year.
  @class
  new(_ month: Month, _ day: Int) -> MonthDay {
    let maximum = Gregorian.daysInMonth(2000, month.number)
    if day < 1 or day > maximum {
      ArgumentError.new("MonthDay.new: day is outside the month").raise()
    }
    MonthDay(month, day)
  }

  /// Combines this month and day with a `year` to form a [`Date`].
  ///
  /// @param year — Gregorian calendar year.
  /// @returns A [`Date`].
  /// @raises ArgumentError — When February 29 is combined with a non-leap year.
  inYear(_ year: Int) -> Date {
    Date.new(year, self.month, self.day)
  }
}

export YearMonth, MonthDay
