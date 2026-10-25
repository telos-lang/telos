//! Streaming text output sink protocol.
//!
//! Defines [`TextWriter`] implemented by string buffers and I/O streams
//! to receive string and character writes.

/// Trait for types capable of receiving streaming text output.
trait TextWriter {
  /// Writes a string slice to this sink.
  ///
  /// @param text — String to append.
  write(_ text: String) -> Unit

  /// Writes a single Unicode character to this sink.
  ///
  /// @param char — Character to append.
  writeChar(_ char: Char) -> Unit
}

export TextWriter
