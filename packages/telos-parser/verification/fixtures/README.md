# Grammar fixtures

The raw fixture corpus is deliberately separate from active Testkit source.

- `reference/`: intended to be accepted by the existing Rust syntax parser.
  These files are syntax-only examples and do not need to resolve every type.
- `ratified/`: accepted language design targets that the existing Rust frontend
  may reject while the implementation migration is incomplete. Do not weaken
  the self-hosted grammar to match a known lagging implementation.

The Testkit tests assert AST shape and diagnostic behavior independently.
A Rust syntax audit of fixture input is not a self-hosted parser execution.
