// TOML grammar expressed as typed parse rules over TextSource.
from .value import TomlDocument, TomlStatement, TomlValue
from parse.core.pair import Pair
from parse.core.rule import Rule
from parse.core.span import Spanned
from parse.source.text_source import TextSource
from parse.text import Text

/// TOML grammar rules. Each accessor builds a fresh rule graph.
class TomlGrammar {
  /// Bytes allowed in a bare key: `A-Za-z0-9_-`.
  @class
  isBareKeyByte(_ byte: Int) -> Bool {
    if (byte >= 97 and byte <= 122) or (byte >= 65 and byte <= 90) or (byte >= 48 and byte <= 57) or byte == 45 or byte == 95 {
      true
    } else {
      false
    }
  }

  /// `# ...` up to, not including, the line terminator.
  @class
  comment -> Rule<TextSource, Unit> {
    Text.char("#").then(Text.takeWhile() |byte| {
      if byte != 10 and byte != 13 { true } else { false }
    }).discard
  }

  /// Whitespace, newlines, and comments, as allowed inside arrays.
  @class
  trivia -> Rule<TextSource, Unit> {
    let space = Text.takeWhile1("whitespace") |byte| {
      if byte == 32 or byte == 9 or byte == 10 or byte == 13 { true } else { false }
    }
    space.discard.orElse(TomlGrammar.comment).skipMany
  }

  /// Basic string `"..."` with escapes `\" \\ \n \t \r`.
  @class
  basicString -> Rule<TextSource, String> {
    let chunk = Text.takeWhile1("string character") |byte| {
      if byte != 34 and byte != 92 and byte != 10 and byte != 13 { true } else { false }
    }
    let escapeBody = Text.char("\"").replaceWith("\"")
      .orElse(Text.char("\\").replaceWith("\\"))
      .orElse(Text.char("n").replaceWith("\n"))
      .orElse(Text.char("t").replaceWith("\t"))
      .orElse(Text.char("r").replaceWith("\r"))
      .named("escape sequence")
    let escape = Text.char("\\").then(escapeBody.cut)
    Text.char("\"")
      .then(chunk.orElse(escape).many)
      .before(Text.char("\""))
      .map |parts| {
        let mut text = ""
        let mut i = 0
        while i < parts.size {
          text = text + parts.at(i)
          i = i + 1
        }
        text
      }
      .named("basic string")
  }

  /// Literal string `'...'`: no escapes, single line.
  @class
  literalString -> Rule<TextSource, String> {
    let body = Text.takeWhile() |byte| {
      if byte != 39 and byte != 10 and byte != 13 { true } else { false }
    }
    Text.char("'").then(body).before(Text.char("'")).named("literal string")
  }

  /// Decimal integer with optional sign and `_` digit separators.
  @class
  integer -> Rule<TextSource, Int> {
    let sign = Text.oneOf("+-").optional
    let digits = Text.asciiDigit.zip(Text.oneOf("0123456789_").many)
    sign.zip(digits).map |parts| {
      let mut number = parts.second.first - 48
      let rest = parts.second.second
      let mut i = 0
      while i < rest.size {
        let byte = rest.at(i)
        if byte != 95 {
          number = number * 10 + (byte - 48)
        }
        i = i + 1
      }
      match parts.first {
        Option::Some(signByte) => {
          if signByte == 45 { 0 - number } else { number }
        }
        Option::None => { number }
      }
    }.named("integer")
  }

  /// A key segment: bare, basic-quoted, or literal-quoted.
  @class
  simpleKey -> Rule<TextSource, String> {
    let bare = Text.takeWhile1("bare key") |byte| { TomlGrammar.isBareKeyByte(byte) }
    bare.orElse(TomlGrammar.basicString).orElse(TomlGrammar.literalString).named("key")
  }

  /// Dotted key `a."b c".d`.
  @class
  key -> Rule<TextSource, List<String>> {
    let hws = Text.horizontalSpace
    TomlGrammar.simpleKey.sepBy1(hws.then(Text.char(".")).then(hws).attempt)
  }

  /// Any TOML value. Recursive through arrays and inline tables.
  @class
  value -> Rule<TextSource, TomlValue> {
    let value: Rule<TextSource, TomlValue> = Rule.defer
    let hws = Text.horizontalSpace
    let trivia = TomlGrammar.trivia
    let boundary = Text.satisfy("bare key character") |byte| { TomlGrammar.isBareKeyByte(byte) }
    let trueValue = Text.literal("true")
      .before(Text.notFollowedBy(boundary, "end of Boolean token"))
      .replaceWith(TomlValue::Boolean(true))
    let falseValue = Text.literal("false")
      .before(Text.notFollowedBy(boundary, "end of Boolean token"))
      .replaceWith(TomlValue::Boolean(false))
    let boolean = trueValue.orElse(falseValue).named("Boolean")
    let basic = TomlGrammar.basicString.map |text| { TomlValue::Str(text) }
    let literal = TomlGrammar.literalString.map |text| { TomlValue::Str(text) }
    let integer = TomlGrammar.integer.map |number| { TomlValue::Integer(number) }
    let comma = trivia.then(Text.char(",")).then(trivia)
    let array = Text.char("[")
      .then(trivia)
      .then(value.sepEndBy(comma))
      .before(trivia)
      .before(Text.char("]"))
      .map |items| { TomlValue::Array(items) }
      .named("array")
    let entry = TomlGrammar.key
      .before(hws)
      .before(Text.char("="))
      .before(hws)
      .zip(value)
    let inlineTable = Text.char("{")
      .then(hws)
      .then(entry.sepBy(hws.then(Text.char(",")).then(hws)))
      .before(hws)
      .before(Text.char("}"))
      .map |entries| { TomlValue::InlineTable(entries) }
      .named("inline table")
    value.define(basic.orElse(literal).orElse(boolean).orElse(integer).orElse(array).orElse(inlineTable).named("value"))
    value
  }

  /// Parses source-ordered statements, comments, and blank lines.
  @class
  document -> Rule<TextSource, TomlDocument> {
    let value = TomlGrammar.value
    let key = TomlGrammar.key
    let comment = TomlGrammar.comment
    let hws = Text.horizontalSpace
    let assignment = key
      .before(hws)
      .before(Text.char("="))
      .before(hws)
      .zip(value)
      .map |parts| { TomlStatement::Assignment(parts.first, parts.second) }
      .named("assignment")
    let arrayTable = Text.literal("[[")
      .then(hws)
      .then(key)
      .before(hws)
      .before(Text.literal("]]"))
      .map |name| { TomlStatement::ArrayTable(name) }
      .named("array table")
    let table = Text.char("[")
      .then(hws)
      .then(key)
      .before(hws)
      .before(Text.char("]"))
      .map |name| { TomlStatement::Table(name) }
      .named("table")
    let statement = arrayTable.attempt.orElse(table).orElse(assignment).named("statement")
    let lineEnd = Text.newline.orElse(Text.end)
    let triviaLine: Rule<TextSource, Unit> = hws
      .then(comment.optional)
      .then(Text.newline)
    let skipTrivia = triviaLine.attempt.skipMany
    let spaces1 = Text.takeWhile1("whitespace or comment") |byte| {
      if byte == 32 or byte == 9 { true } else { false }
    }
    let lastTrivia: Rule<TextSource, Unit> = spaces1
      .discard
      .orElse(comment)
      .skipMany
      .before(Text.end)
    // Commit to a statement only once its first byte is visible, so a
    // whitespace-only final line falls through to `lastTrivia`.
    let statementStart = Text.satisfy("statement") |byte| {
      if byte == 91 or byte == 34 or byte == 39 or TomlGrammar.isBareKeyByte(byte) { true } else { false }
    }
    let statementLine: Rule<TextSource, Spanned<TomlStatement>> = hws
      .before(statementStart.lookAhead)
      .attempt
      .then(statement.spanned)
      .before(hws)
      .before(comment.optional)
      .before(lineEnd)
      .named("statement line")
    skipTrivia
      .then(statementLine.before(skipTrivia).many)
      .before(lastTrivia)
      .map |statements| { TomlDocument(statements: statements) }
  }
}

export TomlGrammar
