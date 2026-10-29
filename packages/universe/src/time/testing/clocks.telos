//! Manual and mock clocks for deterministic time testing.
//!
//! Provides [`ManualClock`] and [`ManualWallClock`] allowing test suites
//! to advance or set simulated time without relying on system hardware clocks.

from universe.time.clock import Clock, Instant
from universe.time.duration import Duration
from universe.time.timestamp import Timestamp
from universe.time.timestamp import WallClock

/// Monotonic clock with manual tick advancement for testing.
class ManualClock is Clock {
  mut _ticks

  /// Creates a new manual clock initialized with `initialTicks` nanoseconds.
  ///
  /// @param initialTicks — Starting tick counter in nanoseconds.
  @constructor
  new(_ initialTicks: Int) {
    _ticks = initialTicks
  }

  /// Returns an [`Instant`] representing the current manual tick state.
  now -> Instant { self.instant(_ticks) }

  /// Advances this clock by a non-negative `duration`.
  ///
  /// @param duration — Amount of simulated time to advance.
  /// @returns This manual clock for chaining.
  /// @raises ArgumentError — When `duration` is negative.
  advance(_ duration: Duration) {
    if duration.isNegative { ArgumentError.new("ManualClock.advance: duration must not be negative").raise() }
    _ticks = _ticks + duration.nanoseconds
    self
  }
}

/// Wall-clock with manual timestamp control for testing.
class ManualWallClock is WallClock {
  mut _current

  /// Creates a new manual wall clock initialized to `initial`.
  ///
  /// @param initial — Starting [`Timestamp`].
  @constructor
  new(_ initial: Timestamp) {
    _current = initial
  }

  /// Returns the current simulated wall-clock [`Timestamp`].
  now -> Timestamp { _current }

  /// Advances this wall clock by `duration`.
  ///
  /// @param duration — Amount of simulated time to advance.
  /// @returns This manual wall clock for chaining.
  advance(_ duration: Duration) {
    _current = _current + duration
    self
  }

  /// Explicitly sets this wall clock to a specific `timestamp`.
  ///
  /// @param timestamp — New current [`Timestamp`].
  /// @returns This manual wall clock for chaining.
  set(_ timestamp: Timestamp) {
    _current = timestamp
    self
  }
}

export ManualClock, ManualWallClock
