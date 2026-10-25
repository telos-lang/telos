//! Day-of-week enumeration.
//!
//! Defines the [`Weekday`] enumeration (Monday through Sunday) according
//! to ISO 8601 numbering where Monday is 1 and Sunday is 7.

/// Days of the week according to ISO 8601.
data Weekday {
  Monday
  Tuesday
  Wednesday
  Thursday
  Friday
  Saturday
  Sunday
}

impl Weekday {
  /// Converts an ISO 8601 weekday number (1 for Monday through 7 for Sunday) to a [`Weekday`].
  ///
  /// @param number — Integer between 1 and 7.
  /// @returns Corresponding [`Weekday`] variant.
  /// @raises ArgumentError — When `number` is not between 1 and 7.
  @class
  fromNumber(_ number: Int) -> Weekday {
    if number == 1 { return Weekday::Monday }
    if number == 2 { return Weekday::Tuesday }
    if number == 3 { return Weekday::Wednesday }
    if number == 4 { return Weekday::Thursday }
    if number == 5 { return Weekday::Friday }
    if number == 6 { return Weekday::Saturday }
    if number == 7 { return Weekday::Sunday }
    ArgumentError.new("Weekday.fromNumber: number must be between 1 and 7").raise()
  }

  /// Returns the ISO 8601 weekday number (1 for Monday through 7 for Sunday).
  number -> Int {
    match self {
      Monday => 1
      Tuesday => 2
      Wednesday => 3
      Thursday => 4
      Friday => 5
      Saturday => 6
      Sunday => 7
    }
  }

  /// Returns the English name of the weekday.
  toString -> String {
    match self {
      Monday => "Monday"
      Tuesday => "Tuesday"
      Wednesday => "Wednesday"
      Thursday => "Thursday"
      Friday => "Friday"
      Saturday => "Saturday"
      Sunday => "Sunday"
    }
  }
}

export Weekday
