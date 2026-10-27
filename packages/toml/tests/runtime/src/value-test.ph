// test: toml-values
// Scalar, array, and inline-table values through Toml.parseValue.
import toml_tests.support.test as Testing
from parse.core.result import RunResult
from toml.toml import Toml
from toml.value import TomlValue
from testkit import Suite

/// Typed assertions over parsed TOML values.
class Values {
  @class
  parse(_ input: String) -> TomlValue {
    match Toml.parseValue(input) {
      RunResult::Ok(parsed) => { parsed }
      RunResult::Err(error) => { throw Error.new("Unexpected value failure for " + input + ": " + error.describe) }
    }
  }

  @class
  rejects(_ input: String, _ message: String) -> Unit {
    match Toml.parseValue(input) {
      RunResult::Ok(parsed) => { throw Error.new("Expected failure: " + message) }
      RunResult::Err(error) => {}
    }
  }

  @class
  str(_ input: String, _ expected: String) -> Unit {
    match Values.parse(input) {
      TomlValue::Str(text) => { Testing.Test.expect(text == expected, "string payload of " + input) }
      _ => { throw Error.new("Expected TomlValue::Str for " + input) }
    }
  }

  @class
  integer(_ input: String, _ expected: Int) -> Unit {
    match Values.parse(input) {
      TomlValue::Integer(number) => { Testing.Test.expect(number == expected, "integer payload of " + input) }
      _ => { throw Error.new("Expected TomlValue::Integer for " + input) }
    }
  }

  @class
  boolean(_ input: String, _ expected: Bool) -> Unit {
    match Values.parse(input) {
      TomlValue::Boolean(flag) => { Testing.Test.expect(flag == expected, "Boolean payload of " + input) }
      _ => { throw Error.new("Expected TomlValue::Boolean for " + input) }
    }
  }

  @class
  arraySize(_ input: String) -> Int {
    match Values.parse(input) {
      TomlValue::Array(items) => { items.size }
      _ => { throw Error.new("Expected TomlValue::Array for " + input) }
    }
  }

  /// Entry count and the segment count of entry `index`'s key.
  @class
  tableShape(_ input: String, _ index: Int) -> String {
    match Values.parse(input) {
      TomlValue::InlineTable(entries) => {
        if index < entries.size {
          entries.size.toString + "/" + entries.at(index).first.size.toString
        } else {
          entries.size.toString
        }
      }
      _ => { throw Error.new("Expected TomlValue::InlineTable for " + input) }
    }
  }
}

let suite = Suite.new("toml-values")
suite.case("strings") || {
  Values.str("\"demo\"", "demo")
  Values.str("\"a\\tb\"", "a\tb")
  Values.str("\"q\\\"x\\\\\"", "q\"x\\")
  Values.str("\"\"", "")
  Values.str("'C:\\path'", "C:\\path")
}

suite.case("string-errors") || {
  Values.rejects("\"open", "unterminated basic string")
  Values.rejects("\"bad \\q\"", "unknown escape")
  Values.rejects("'two\nlines'", "multi-line literal string")
}

suite.case("scalars") || {
  Values.integer("42", 42)
  Values.integer("-17", -17)
  Values.integer("+5", 5)
  Values.integer("1_000_000", 1000000)
  Values.boolean("true", true)
  Values.boolean("false", false)
  Values.rejects("trueish", "Boolean followed by key bytes")
}

suite.case("arrays") || {
  Testing.Test.expect(Values.arraySize("[]") == 0, "empty array")
  Testing.Test.expect(Values.arraySize("[1, 2, 3]") == 3, "flat array")
  Testing.Test.expect(Values.arraySize("[1, 2,]") == 2, "trailing comma")
  Testing.Test.expect(Values.arraySize("[\n  1, # one\n  'two',\n  [true],\n]") == 3, "multi-line array with comments")
  Testing.Test.expect(Values.arraySize("[1, 2 ]") == 2, "space before closing bracket")
  Testing.Test.expect(Values.arraySize("[1,\n  2\n]") == 2, "newline before closing bracket")
  Values.rejects("[1 2]", "missing array separator")
}

suite.case("inline-tables") || {
  Testing.Test.expect(Values.tableShape("{ a = 1, b.c = \"x\" }", 1) == "2/2", "inline table with dotted key")
  Testing.Test.expect(Values.tableShape("{}", 0) == "0", "empty inline table")
}

export suite
