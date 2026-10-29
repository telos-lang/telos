from .toml import Toml
from parse.core.result import RunResult

let input = "# config\ntitle = \"demo\"\n[server]\nport = 8_080\nhosts = [\n  'a', # first\n  \"b\\tc\",\n]\n[[peers]]\nmeta = { id = -1, ok = true }\n"

match Toml.parse(input) {
  RunResult::Ok(parsed) => {
    System.print(parsed.statements.size)
  }
  RunResult::Err(error) => {
    System.print(error.describe)
  }
}
