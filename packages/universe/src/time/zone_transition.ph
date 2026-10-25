//! Time zone transition boundaries.
//!
//! Defines [`ZoneTransition`] recording the instant and surrounding UTC offsets
//! when a time zone shifts between standard and daylight saving time.

from universe.time.timestamp import Timestamp
from universe.time.offset import UtcOffset

/// Records a daylight-saving transition timestamp and the offsets before and after it.
data ZoneTransition private(
  _ timestamp: Timestamp,
  _ offsetBefore: UtcOffset,
  _ offsetAfter: UtcOffset
)

impl ZoneTransition {
  /// Creates a new time zone transition record.
  ///
  /// @param timestamp — Instant when the offset shift occurs.
  /// @param offsetBefore — UTC offset active immediately prior to the transition.
  /// @param offsetAfter — UTC offset active immediately following the transition.
  /// @returns A new [`ZoneTransition`].
  @class
  new(_ timestamp: Timestamp, _ offsetBefore: UtcOffset, _ offsetAfter: UtcOffset) -> ZoneTransition {
    ZoneTransition(timestamp, offsetBefore, offsetAfter)
  }

  /// Formats this transition as `<timestamp><offsetBefore>-><offsetAfter>`.
  toString -> String { "\(self.timestamp)\(self.offsetBefore)->\(self.offsetAfter)" }
}

export ZoneTransition
