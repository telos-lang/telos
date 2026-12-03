# C5 — typed CLI end-to-end acceptance

## Objective

Prove the actual product:

~~~text
shell -> host driver -> VM -> System.args -> packages/cli -> typed T
~~~

C5 is the first checkpoint allowed to claim that Telos CLI applications work end-to-end.

## Fixture

Create a dedicated executable fixture using manual CliArguments. Do not wait for derivation.

Suggested value:

~~~telos
data ServerArgs(
  verbose: Int,
  port: Int,
  config: String,
  label: Option<String>,
  rest: List<String>,
)
~~~

Its CLI should include:

- -v/--verbose count flag;
- -p/--port defaulted Int;
- required --config string;
- optional positional label;
- rest positional values;
- at least one constraint;
- version/help;
- at least one subcommand fixture.

## Entry behavior

Explicitly perform:

~~~telos
match ServerArgs.cli.parse(System.args) {
  Result::Ok(CliOutcome::Value(args)) => ...
  Result::Ok(CliOutcome::Help(text)) => ...
  Result::Ok(CliOutcome::Version(text)) => ...
  Result::Error(error) => ...
}
~~~

Before C6, usage failure may emit a deterministic marker and return normally. C6 upgrades status semantics.

## Stable success output

Use machine-oriented output, not prose, for example:

~~~text
verbose=2 port=8080 config=app.toml label=dev rest=[a,b]
~~~

## Acceptance matrix

Successful:

- --port 8080;
- --port=8080;
- -p 8080;
- -p8080;
- -vvv;
- guest-level -- before positional values;
- optional positional absent/present;
- rest values;
- default port;
- subcommand selection.

Errors:

- unknown option;
- missing required option;
- missing option value;
- invalid Int;
- duplicate scalar option;
- constraint violation;
- unknown/missing subcommand.

Special:

- --help;
- -h;
- --version.

## Run through both hosts

Execute equivalent cases through telos run and archon run. The same guest argv must produce the same package behavior.

## Critical classification test

For:

~~~text
archon run --bin server -- --unknown
~~~

Archon itself must parse successfully and launch the guest. The resulting usage failure belongs to the Telos application, not the host parser.

## Exit criteria

A manual typed CliArguments executable works through both drivers, scanner/value/constraint behavior survives the real process path, and host-vs-guest usage errors remain distinguishable.
