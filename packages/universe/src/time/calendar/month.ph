//! Gregorian calendar calculations and month enumeration.
//!
//! Provides the [`Month`] enumeration (January through December) and the
//! [`Gregorian`] utility class implementing proleptic Gregorian calendar
//! date conversions and leap year rules.

/// Proleptic Gregorian calendar arithmetic and day-count conversions.
///
/// Serves as the source-level authority for Gregorian calendar rules.
class Gregorian {
  /// Determines whether `year` is a leap year in the proleptic Gregorian calendar.
  ///
  /// @param year — Astronomical year number (e.g. 2024, -4).
  /// @returns `true` if `year` is divisible by 4 and not by 100, or is divisible by 400.
  @class
  isLeapYear(_ year: Int) -> Bool {
    (year % 4) == 0 and ((year % 100) != 0 or (year % 400) == 0)
  }

  /// Returns the number of days in the specified month for a given year.
  ///
  /// @param year — Gregorian calendar year.
  /// @param month — Month number (1 for January through 12 for December).
  /// @returns Number of days (28, 29, 30, or 31).
  /// @raises ArgumentError — When `month` is not in `1..12`.
  @class
  daysInMonth(_ year: Int, _ month: Int) -> Int {
    if month < 1 or month > 12 {
      ArgumentError.new("Gregorian.daysInMonth: month must be between 1 and 12").raise()
    }
    if month == 1 { return 31 }
    if month == 2 {
      if Gregorian.isLeapYear(year) { return 29 } else { return 28 }
    }
    if month == 3 { return 31 }
    if month == 4 { return 30 }
    if month == 5 { return 31 }
    if month == 6 { return 30 }
    if month == 7 { return 31 }
    if month == 8 { return 31 }
    if month == 9 { return 30 }
    if month == 10 { return 31 }
    if month == 11 { return 30 }
    31
  }

  /// Converts a proleptic Gregorian civil date to days since 1970-01-01.
  ///
  /// @param year — Gregorian year.
  /// @param month — Month number (1..12).
  /// @param day — Day of the month (1..31).
  /// @returns Signed days since 1970-01-01 (Unix epoch day).
  /// @raises ArgumentError — When `day` is outside the valid range for that month and year.
  @class
  daysFromCivil(_ year: Int, _ month: Int, _ day: Int) -> Int {
    let monthLength = Gregorian.daysInMonth(year, month)
    if day < 1 or day > monthLength {
      ArgumentError.new("Gregorian.daysFromCivil: day is outside the month").raise()
    }
    let mut adjustedYear = year
    if month <= 2 { adjustedYear = adjustedYear - 1 }
    let era = Gregorian.floorDiv(adjustedYear, 400)
    let yearOfEra = adjustedYear - (era * 400)
    let mut monthPrime = month
    if monthPrime > 2 { monthPrime = monthPrime - 3 } else { monthPrime = monthPrime + 9 }
    let dayOfYear = ((153 * monthPrime + 2) ~/ 5) + day - 1
    let dayOfEra = (yearOfEra * 365) + (yearOfEra ~/ 4) - (yearOfEra ~/ 100) + dayOfYear
    (era * 146097) + dayOfEra - 719468
  }

  /// Converts a day count since 1970-01-01 into civil year, month, and day components.
  ///
  /// @param days — Signed days from 1970-01-01.
  /// @returns A record containing `year`, `month` (1..12), and `day` (1..31).
  @class
  civilFromDays(_ days: Int) -> Record<**{ year: Int, month: Int, day: Int }> {
    let adjustedDays = days + 719468
    let era = Gregorian.floorDiv(adjustedDays, 146097)
    let dayOfEra = adjustedDays - (era * 146097)
    let yearOfEra = (dayOfEra - (dayOfEra ~/ 1460) + (dayOfEra ~/ 36524) - (dayOfEra ~/ 146096)) ~/ 365
    let yearBase = yearOfEra + (era * 400)
    let dayOfYear = dayOfEra - ((365 * yearOfEra) + (yearOfEra ~/ 4) - (yearOfEra ~/ 100))
    let monthPrime = (5 * dayOfYear + 2) ~/ 153
    let day = dayOfYear - ((153 * monthPrime + 2) ~/ 5) + 1
    let mut month = monthPrime
    if monthPrime < 10 { month = month + 3 } else { month = month - 9 }
    let mut resultYear = yearBase
    if month <= 2 { resultYear = resultYear + 1 }
    return { year: resultYear, month: month, day: day }
  }

  /// Computes the resulting calendar year when adding `months` to `(year, month)`.
  ///
  /// @param year — Starting year.
  /// @param month — Starting month number (1..12).
  /// @param months — Signed number of months to add.
  /// @returns Resulting calendar year.
  @class
  addMonthsYear(_ year: Int, _ month: Int, _ months: Int) -> Int {
    if month < 1 or month > 12 {
      ArgumentError.new("Gregorian.addMonthsYear: month must be between 1 and 12").raise()
    }
    let totalMonths = (year * 12) + (month - 1) + months
    Gregorian.floorDiv(totalMonths, 12)
  }

  /// Computes the resulting calendar month (1..12) when adding `months` to `(year, month)`.
  ///
  /// @param year — Starting year.
  /// @param month — Starting month number (1..12).
  /// @param months — Signed number of months to add.
  /// @returns Resulting month number in `1..12`.
  @class
  addMonthsNumber(_ year: Int, _ month: Int, _ months: Int) -> Int {
    if month < 1 or month > 12 {
      ArgumentError.new("Gregorian.addMonthsNumber: month must be between 1 and 12").raise()
    }
    let totalMonths = (year * 12) + (month - 1) + months
    let targetYear = Gregorian.floorDiv(totalMonths, 12)
    totalMonths - (targetYear * 12) + 1
  }

  @class
  private floorDiv(_ value: Int, _ divisor: Int) -> Int {
    let quotient = value ~/ divisor
    let remainder = value % divisor
    if remainder < 0 { quotient - 1 } else { quotient }
  }
}

/// Months of the year in the Gregorian calendar.
data Month {
  January
  February
  March
  April
  May
  June
  July
  August
  September
  October
  November
  December
}

impl Month {
  /// Converts a 1-based month number into the corresponding [`Month`].
  ///
  /// @param number — Month index (1 for January, 12 for December).
  /// @returns Corresponding [`Month`] variant.
  /// @raises ArgumentError — When `number` is not between 1 and 12.
  @class
  fromNumber(_ number: Int) -> Month {
    if not number.is(Int) { ArgumentError.new("Month.fromNumber: number must be an Int").raise() }
    if number == 1 { return Month::January }
    if number == 2 { return Month::February }
    if number == 3 { return Month::March }
    if number == 4 { return Month::April }
    if number == 5 { return Month::May }
    if number == 6 { return Month::June }
    if number == 7 { return Month::July }
    if number == 8 { return Month::August }
    if number == 9 { return Month::September }
    if number == 10 { return Month::October }
    if number == 11 { return Month::November }
    if number == 12 { return Month::December }
    ArgumentError.new("Month.fromNumber: number must be between 1 and 12").raise()
  }

  /// Returns the 1-based index of this month (1 for January through 12 for December).
  number -> Int {
    match self {
      January => 1
      February => 2
      March => 3
      April => 4
      May => 5
      June => 6
      July => 7
      August => 8
      September => 9
      October => 10
      November => 11
      December => 12
    }
  }

  /// Returns the number of days in this month for the specified year.
  ///
  /// @param inYear — Gregorian calendar year.
  /// @returns Number of days in the month.
  days(inYear: Int) -> Int {
    Gregorian.daysInMonth(inYear, self.number)
  }

  /// Returns the English name of the month.
  toString -> String {
    match self {
      January => "January"
      February => "February"
      March => "March"
      April => "April"
      May => "May"
      June => "June"
      July => "July"
      August => "August"
      September => "September"
      October => "October"
      November => "November"
      December => "December"
    }
  }
}

export Month, Gregorian
