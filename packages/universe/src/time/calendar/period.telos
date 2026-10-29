//! Calendar-based date duration intervals.
//!
//! Defines [`Period`] representing date spans expressed in months and days,
//! preserving calendar boundaries when adding to civil dates.

/// Calendar-based date interval expressed in whole months and days.
data Period private(_ months: Int, _ days: Int)

impl Period {
  /// Creates a period from a whole number of years.
  ///
  /// @param value — Number of years.
  /// @returns A [`Period`] representing `value * 12` months.
  @class
  years(_ value: Int) -> Period {
    Period.months(value * 12)
  }

  /// Creates a period from a whole number of months.
  ///
  /// @param value — Number of months.
  /// @returns A [`Period`].
  @class
  months(_ value: Int) -> Period {
    Period(value, 0)
  }

  /// Creates a period from a whole number of weeks.
  ///
  /// @param value — Number of weeks.
  /// @returns A [`Period`] representing `value * 7` days.
  @class
  weeks(_ value: Int) -> Period {
    Period.days(value * 7)
  }

  /// Creates a period from a whole number of days.
  ///
  /// @param value — Number of days.
  /// @returns A [`Period`].
  @class
  days(_ value: Int) -> Period {
    Period(0, value)
  }

  /// Returns a zero-length period (`P0M0D`).
  @class
  zero -> Period { Period(0, 0) }

  /// Parses an ISO 8601 calendar period formatted as `P<months>M<days>D`.
  ///
  /// @param text — String representation to parse.
  /// @returns Parsed [`Period`].
  /// @raises ArgumentError — When `text` is malformed or missing fields.
  @class
  parse(_ text: String) -> Period {
    if text.size < 5 or text.codePointAt(0) != 80 { ArgumentError.new("Period.parse: expected P<months>M<days>D").raise() }
    let monthEnd = text.indexOf("M")
    let dayEnd = text.indexOf("D")
    if monthEnd < 2 or dayEnd <= monthEnd { ArgumentError.new("Period.parse: invalid fields").raise() }
    let monthText = text.slice(1, monthEnd).toString
    let dayText = text.slice(monthEnd + 1, dayEnd).toString
    Period.newParsed(Period.parseInteger(monthText), Period.parseInteger(dayText))
  }

  @class
  private newParsed(_ months: Int, _ days: Int) -> Period { Period(months, days) }

  @class
  private parseInteger(_ text: String) -> Int {
    let mut sign = 1
    let mut index = 0
    if text.size > 0 and text.codePointAt(0) == 45 { sign = -1; index = 1 }
    if index >= text.size { ArgumentError.new("Period.parse: invalid integer").raise() }
    let mut value = 0
    while index < text.size {
      let cp = text.codePointAt(index)
      if cp < 48 or cp > 57 { ArgumentError.new("Period.parse: invalid digit").raise() }
      value = value * 10 + cp - 48
      index = index + 1
    }
    value * sign
  }

  /// Adds another period to this one component-wise.
  +(_ other: Period) -> Period {
    Period(self.months + other.months, self.days + other.days)
  }

  /// Subtracts another period from this one component-wise.
  -(_ other: Period) -> Period {
    Period(self.months - other.months, self.days - other.days)
  }

  /// Multiplies both month and day components by an integer factor.
  *(_ factor: Int) -> Period {
    Period(self.months * factor, self.days * factor)
  }

  /// Returns the negated period.
  negated -> Period { Period(-self.months, -self.days) }

  /// Returns `true` if both month and day components are zero.
  isZero -> Bool {
    if self.months == 0 { self.days == 0 } else { false }
  }

  /// Returns an ISO 8601 string representation (`P<months>M<days>D`).
  toString -> String { "P\(self.months)M\(self.days)D" }
}

export Period
