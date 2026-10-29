// test: toml-documents
// Statement structure, comments, and trailing input through Toml.parse.
import toml_tests.support.test as Testing
from parse.core.result import RunResult
from parse.core.span import Spanned
from toml.toml import Toml
from toml.value import TomlDocument, TomlStatement
from testkit import Suite

/// Typed assertions over parsed TOML documents.
class Documents {
  @class
  parse(_ input: String) -> TomlDocument {
    match Toml.parse(input) {
      RunResult::Ok(parsed) => { parsed }
      RunResult::Err(error) => { throw Error.new("Unexpected document failure: " + error.describe) }
    }
  }

  @class
  rejects(_ input: String, _ message: String) -> Unit {
    match Toml.parse(input) {
      RunResult::Ok(parsed) => { throw Error.new("Expected failure: " + message) }
      RunResult::Err(error) => {}
    }
  }

  /// Statement kind and key segment count, e.g. `table:2`.
  @class
  kind(_ statement: TomlStatement) -> String {
    match statement {
      TomlStatement::Assignment(key, value) => { "assign:" + key.size.toString }
      TomlStatement::Table(key) => { "table:" + key.size.toString }
      TomlStatement::ArrayTable(key) => { "array-table:" + key.size.toString }
    }
  }

  @class
  kindAt(_ parsed: TomlDocument, _ index: Int) -> String {
    let item: Spanned<TomlStatement> = parsed.statements.at(index)
    Documents.kind(item.value)
  }
}

let suite = Suite.new("toml-documents")
suite.case("sample-document") || {
  let sample = "# config\ntitle = \"demo\"\n\n[server]\nport = 8_080 # inline comment\nhosts = [\n  'a',\n  \"b\",\n]\n[[peers.list]]\nmeta = { id = -1, ok = true }\n"
  let parsed = Documents.parse(sample)
  Testing.Test.expect(parsed.statements.size == 6, "sample statement count")
  Testing.Test.expect(Documents.kindAt(parsed, 0) == "assign:1", "title assignment")
  Testing.Test.expect(Documents.kindAt(parsed, 1) == "table:1", "server table")
  Testing.Test.expect(Documents.kindAt(parsed, 2) == "assign:1", "port assignment")
  Testing.Test.expect(Documents.kindAt(parsed, 3) == "assign:1", "hosts assignment")
  Testing.Test.expect(Documents.kindAt(parsed, 4) == "array-table:2", "dotted array table")
  Testing.Test.expect(Documents.kindAt(parsed, 5) == "assign:1", "meta assignment")
}

suite.case("quoted-keys-and-crlf") || {
  let quoted = Documents.parse("\"a b\".c = 1\r\n[ 'x' . y ]\r\n")
  Testing.Test.expect(Documents.kindAt(quoted, 0) == "assign:2", "quoted dotted key")
  Testing.Test.expect(Documents.kindAt(quoted, 1) == "table:2", "spaced quoted table key")
}

suite.case("trivia") || {
  Testing.Test.expect(Documents.parse("").statements.size == 0, "empty document")
  Testing.Test.expect(Documents.parse("# only\n\n  # comments").statements.size == 0, "comment-only document")
  Testing.Test.expect(Documents.parse("a = 1").statements.size == 1, "no trailing newline")
  Testing.Test.expect(Documents.parse("a = 1\n   ").statements.size == 1, "whitespace-only final line")
}

suite.case("document-errors") || {
  Documents.rejects("a = 1 x\n", "trailing garbage after value")
  Documents.rejects("a = \n", "missing value")
  Documents.rejects("[table\n", "unclosed table header")
  Documents.rejects("= 1\n", "missing key")
}

export suite
