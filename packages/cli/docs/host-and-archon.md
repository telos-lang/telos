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

the Telos program observes only:

```text
["--port", "8080"]
```

Program argv transport is an Archon/VM launch-context responsibility.

## Static tooling

Compiler-derived schemas support:

- `archon cli` and `telos cli` artifact tooling;
- shell completion script generation;
- Phaldoc command reference pages;
- LSP hover and attribute completion;
- CLI API compatibility diffing.

The command-line tooling reads descriptive artifact sections without executing application initialization. LSP hover reads the current semantic snapshot. Project-backed hover verification is tracked in the [platform status](../../../docs/workflow/plans/tooling/cli/STATUS.md).
