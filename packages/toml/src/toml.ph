// Public entry point for parsing TOML text.
from .grammar import TomlGrammar
from .value import TomlDocument, TomlValue
from parse.core.result import RunResult
from parse.run import Parse
from parse.source.text_source import TextSource

/// Parses TOML source text into typed syntax.
class Toml {
  /// Parses a whole TOML document.
  @class
  parse(_ input: String) -> RunResult<TomlDocument> {
    Parse.runAll(TomlGrammar.document, TextSource.new(input))
  }

  /// Parses a single TOML value.
  @class
  parseValue(_ input: String) -> RunResult<TomlValue> {
    Parse.runAll(TomlGrammar.value, TextSource.new(input))
  }
}

export Toml
