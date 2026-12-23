# Process and environment

Status: **accepted normative specification**.

Each VM owns an immutable `ProgramLaunchContext` supplied by its host before
guest code executes. Two VMs running in the same process never share launch
arguments, environment snapshots, or exit status.

## Arguments

The host strips host flags and the host delimiter (`--`) before populating the
guest launch context. Guest arguments exclude `argv[0]`.

- `System.args -> List<String>` returns a fresh list containing the lossy text
  projection of each preserved program argument.
- `System.argsBytes -> List<Bytes>` returns a fresh list containing the exact
  platform argument bytes, one entry per argument:
  - Unix: raw argument bytes (`OsStrExt::as_bytes()`).
  - Windows: UTF-16LE code units.
  - Other platforms without a ratified byte encoding fail with
    `RuntimeError::NotAllowed`.

## Environment

- `System.env(_ name: String) -> Option<String>` reads the VM's immutable
  launch snapshot and returns `None` when the variable is absent.
- Embedded VMs default to an empty environment snapshot unless the host
  explicitly supplies entries.

## Process exit

- `System.exit(_ code: Int) -> Never` accepts integers in `0..=255`.
- Values outside `0..=255` raise an ordinary argument/type error without
  terminating the VM.
- A valid exit is a non-catchable requested-exit outcome (`VmExecutionOutcome::Exit(status)`).
  It bypasses `Block.on` handlers and `Block.ensure` unwinds.
- The VM executes its shutdown owners (`Reactor::shutdown`, leak reporting,
  `ResourceTable::drain`, and `RuntimeIo` flush) once and returns the status to
  its host. It must never call `std::process::exit` inside a VM primitive.
- An exited VM rejects subsequent re-entry.

## Related specifications

- [`telos` CLI driver contract](../toolchain/telos-cli.md)
- [`archon` CLI driver contract](../toolchain/archon-cli.md)
