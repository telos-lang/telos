//! Time, duration, calendar, and monotonic clock utilities.
//!
//! Provides monotonic clocks ([`Clock`], [`Instant`]), elapsed intervals
//! ([`Duration`]), Unix timestamps ([`Timestamp`]), UTC offsets ([`UtcOffset`]),
//! time zones ([`TimeZone`]), civil dates and times ([`Date`], [`Time`], [`DateTime`]),
//! and zoned civil dates ([`ZonedDateTime`]).

expose .clock
expose .duration
expose .timestamp
expose .offset
expose .calendar
expose .timezone
expose .zone_transition
expose .zoned
expose .resolution
expose .testing
from universe.time.clock import (
  Clock,
  Instant,
  SystemClock
)
from universe.time.duration import (
  Duration,
  Measurement
)
from universe.time.timestamp import (
  Timestamp,
  WallClock,
  SystemWallClock,
  wallClock
)
from universe.time.offset import UtcOffset
from universe.time.timezone import TimeZone
from universe.time.zone_transition import ZoneTransition
from universe.time.zoned import ZonedDateTime
from universe.time.resolution import LocalTimeDisambiguation, LocalTimeResolution
from universe.time.calendar.month import Month
from universe.time.calendar.weekday import Weekday
from universe.time.calendar.period import Period
from universe.time.calendar.date import (
  Date,
  DateOverflow
)
from universe.time.calendar.time import Time
from universe.time.calendar.datetime import DateTime
from universe.time.calendar.partial import (
  YearMonth,
  MonthDay
)

/// Default system monotonic clock instance.
let mut clock = SystemClock.instance

export (
  Clock,
  Instant,
  SystemClock,
  Duration,
  Measurement,
  Timestamp,
  WallClock,
  SystemWallClock,
  UtcOffset,
  TimeZone,
  ZoneTransition,
  ZonedDateTime,
  LocalTimeDisambiguation,
  LocalTimeResolution,
  Month,
  Weekday,
  Period,
  Date,
  DateOverflow,
  Time,
  DateTime,
  YearMonth,
  MonthDay,
  clock,
  wallClock
)
