# Host and Archon integration

The `cli` package owns no host-specific parser.

## Runtime floor

The expected general-purpose process surface is:

```telos
System.args
System.argsBytes
System.env(_)
System.envBytes(_)
System.exit(_)
```

The core package does not require these APIs: callers can always pass `List<String>` directly.

## Archon transport

For:

```sh
archon run --bin server -- --port 8080
```

the Telos program should observe only:

```text
["--port", "8080"]
```

Program argv transport is an Archon/VM launch-context responsibility.

## Static tooling

A future compiler-owned derived `CliSchema` product can support:

- `archon inspect cli`;
- shell completion script generation;
- Phaldoc command reference pages;
- LSP hover/diagnostics;
- CLI API compatibility diffing.

Those consumers should use descriptive schema products without executing application initialization.
