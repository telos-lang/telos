# `universe.time`

This package combines clock, duration, timestamp, calendar, and time-zone
utilities. It includes monotonic `Clock` and `Instant` values, `Duration`,
wall-clock `Timestamp`, UTC offsets, time zones and transitions, zoned date
times, local-time resolution, and manually controlled clocks.

Civil dates, times, periods, and partial dates are grouped in
[`universe.time.calendar`](time.calendar.md).

```telos
from universe.time import Clock, Duration, Timestamp, TimeZone
from universe.time.calendar import Date, Time, DateTime
```
