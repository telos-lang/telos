//! Monotonic clock and time measurement primitives.
//!
//! Defines [`Instant`] representing an opaque, monotonic point in time, [`Clock`]
//! as the abstract monotonic time source, and [`SystemClock`] backed by host
//! high-resolution monotonic timers.

from universe.time.duration import Duration, Measurement

/// An opaque, monotonic point in time tied to a specific [`Clock`].
///
/// Instants can only be meaningfully compared or subtracted if they were
/// produced by the same clock instance.
class Instant {
  mut _clock
  mut _ticks
  @constructor
  private create(_ clock: Clock, _ ticks: Int) {
    _clock = clock
    _ticks = ticks
  }

  @class
  internal from(_ clock: Clock, _ ticks: Int) -> Instant {
    Instant.create(clock, ticks)
  }

  internal clock -> Clock { _clock }

  internal ticks -> Int { _ticks }

  /// Returns the elapsed duration from this instant to the current time on its clock.
  ///
  /// @returns Elapsed [`Duration`].
  elapsed -> Duration {
    _clock.since(self)
  }

  /// Computes the elapsed duration between `earlier` and this instant.
  ///
  /// @param earlier — Previous instant on the same clock.
  /// @returns Elapsed [`Duration`].
  /// @raises ArgumentError — When `earlier` belongs to a different clock.
  since(_ earlier: Instant) -> Duration {
    self.requireSameClock(earlier)
    Duration.nanoseconds(_ticks - earlier.ticks)
  }

  /// Returns a new instant advanced forward by `duration`.
  ///
  /// @param duration — Amount of time to add.
  /// @returns New advanced [`Instant`].
  plus(_ duration: Duration) -> Instant {
    Instant.from(_clock, _ticks + duration.nanoseconds)
  }

  /// Returns a new instant shifted backward by `duration`.
  ///
  /// @param duration — Amount of time to subtract.
  /// @returns New earlier [`Instant`].
  minus(_ duration: Duration) -> Instant {
    Instant.from(_clock, _ticks - duration.nanoseconds)
  }

  /// Compares this instant with another instant from the same clock.
  ///
  /// @param other — Instant to compare against.
  /// @returns An [`Ordering`] indicating relative time order.
  /// @raises ArgumentError — When `other` belongs to a different clock.
  compare(_ other: Instant) -> Ordering {
    self.requireSameClock(other)
    _ticks.compare(other.ticks)
  }

  /// Returns `true` if this instant is strictly earlier than `other`.
  <(_ other: Instant) -> Bool {
    self.compare(other) === Ordering::Less
  }

  /// Returns `true` if this instant is earlier than or equal to `other`.
  <=(_ other: Instant) -> Bool {
    let order = self.compare(other)
    if order === Ordering::Less { true } else { order === Ordering::Equal }
  }

  /// Returns `true` if this instant is strictly later than `other`.
  >(_ other: Instant) -> Bool {
    self.compare(other) === Ordering::Greater
  }

  /// Returns `true` if this instant is later than or equal to `other`.
  >=(_ other: Instant) -> Bool {
    let order = self.compare(other)
    if order === Ordering::Greater { true } else { order === Ordering::Equal }
  }

  /// Returns `true` if `other` is an [`Instant`] with the same clock and tick value.
  ==(_ other: Dynamic) -> Bool {
    if not other.is(Instant) {
      return false
    }
    (_clock === other.clock) and (_ticks == other.ticks)
  }

  /// Computes a hash code based on clock identity and tick count.
  hash -> Int {
    (_clock.hash * 31) + _ticks.hash
  }

  private requireSameClock(_ other: Instant) -> Unit {
    if (_clock === other.clock) {
      return ()
    }
    ArgumentError.new("Instant values belong to different clocks").raise()
  }
}

/// Abstract monotonic clock source for measuring elapsed time.
class Clock {
  /// Returns the current monotonic [`Instant`].
  now -> Instant

  /// Computes the elapsed duration from `instant` to now on this clock.
  ///
  /// @param instant — Previous instant to measure from.
  /// @returns Elapsed [`Duration`].
  since(_ instant: Instant) -> Duration {
    self.now.since(instant)
  }

  /// Measures the duration required to execute `action`.
  ///
  /// @typeparam T — Return type of the measured block.
  /// @param action — Closure to execute and measure.
  /// @returns A [`Measurement`] containing the block result and elapsed [`Duration`].
  measure<T>(_ action: () -> T) -> Measurement<T> {
    let started = self.now
    let value = action.call()
    let elapsed = self.now.since(started)
    Measurement(value, elapsed)
  }

  protected instant(_ ticks: Int) -> Instant {
    Instant.from(self, ticks)
  }
}

/// System-wide default monotonic clock backed by the host operating system.
class SystemClock is Clock {
  @class mut _instance

  /// Returns the shared singleton instance of [`SystemClock`].
  @class
  instance -> SystemClock {
    if (_instance == None) {
      _instance = SystemClock.create()
    }
    _instance
  }

  @constructor
  private create() { self }

  @class
  internal native primitive monotonicNanoseconds -> Int

  /// Samples current monotonic time in nanoseconds from the host environment.
  now -> Instant {
    self.instant(SystemClock.monotonicNanoseconds)
  }
}

export Clock, Instant, SystemClock
