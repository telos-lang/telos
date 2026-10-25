// Smoke example for `archon run --example digits`: parses one ASCII digit.
from parse.core.result import RunResult
from parse.run import Parse
from parse.source.text_source import TextSource
from parse.text import Text

let digit = Text.asciiDigit.map |byte| { byte - 48 }

match Parse.run(digit, TextSource.new("7x")) {
  RunResult::Ok(value) => { System.print("digit: " + value.toString) }
  RunResult::Err(error) => { System.print("error: " + error.describe) }
}
