// TOML syntax tree: values, statements, and source-ordered documents.
from parse.core.pair import Pair
from parse.core.span import Spanned

/// A TOML value. Inline tables keep source order as key/value pairs;
/// keys are dotted paths (`a.b` is `["a", "b"]`).
data TomlValue {
  Str(_ value: String)
  Integer(_ value: Int)
  Boolean(_ value: Bool)
  Array(_ values: List<TomlValue>)
  InlineTable(_ entries: List<Pair<List<String>, TomlValue>>)
}

/// One top-level TOML statement.
data TomlStatement {
  Assignment(_ key: List<String>, _ value: TomlValue)
  Table(_ key: List<String>)
  ArrayTable(_ key: List<String>)
}

/// Statements in source order, each with its source span. Table
/// assembly (key-collision rules, implicit tables) is a separate pass.
data TomlDocument(
  statements: List<Spanned<TomlStatement>>
)

export TomlValue, TomlStatement, TomlDocument
