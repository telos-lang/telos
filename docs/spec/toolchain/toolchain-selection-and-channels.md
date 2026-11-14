# Toolchain Selection and Channels

**Status:** Proposed specification

This specification defines how the `archon` and `telos` commands resolve an exact installed Telos toolchain generation from explicit versions, channels, project selection, environment overrides, and the user's default.

The governing rule is:

> **Exact toolchain generations are immutable. `stable`, `nightly`, and user defaults are mutable references that select immutable generations.**

Selection does not install a toolchain. Selection resolves among already-installed authority.

---

## Toolchain vocabulary

The toolchain model distinguishes five concepts.

### Exact toolchain version

A human-facing immutable version label, for example:

```text
0.4.0
0.4.1-dev.3
0.5.0-nightly.20261025.ra563731a
```

An exact version refers to one locally published/released toolchain version for the current host.

### Exact toolchain generation

The actual installed immutable generation, identified by at least:

```text
version
host target
toolchain generation digest
```

The generation digest binds the concrete installed components.

Two directories with the same human version but different component authority are a publication conflict, not two interchangeable versions.

### Channel

A mutable named reference to an exact version/generation.

Initial channels:

```text
stable
nightly
```

### User default

The selector used when no explicit, environment, or project selection applies.

The default MAY be:

```text
stable
nightly
<exact-version>
```

`default` is not itself a channel.

### Project selection

A selector recorded for a project/workspace.

It may follow a channel or require an exact version.

---

## Immutable versions

### CHAN-I1 — exact versions do not move

After publication, an exact version such as:

```text
0.4.0
```

MUST NOT be silently rebound to different toolchain bytes.

If the candidate differs, a new version is required.

This rule applies equally to stable, nightly, and development versions.

### Nightly versions

`nightly` itself is mutable, but its target is exact.

A recommended exact nightly form is:

```text
0.5.0-nightly.20261025.ra563731a
```

A later nightly is another immutable version:

```text
0.5.0-nightly.20261026.r0123abcd
```

Moving `nightly` changes the reference, not either generation.

---

## Stable and nightly

### `stable`

`stable` names the exact release-grade generation currently promoted as stable.

Example:

```text
stable -> 0.4.0
```

After promotion:

```text
stable -> 0.4.1
```

`0.4.0` remains installed and directly selectable until explicitly uninstalled.

### `nightly`

`nightly` points to the currently promoted nightly generation.

Example:

```text
nightly -> 0.5.0-nightly.20261025.ra563731a
```

The nightly marker may move frequently.

### CHAN-I2 — channels do not contain mutable toolchain files

Implementations MUST NOT model:

```text
toolchains/stable/bin/telos
```

as a mutable installed compiler generation.

A channel is metadata resolving to immutable authority.

---

## User default

The user default is a preference, not a channel.

Examples:

```text
default -> stable
default -> nightly
default -> 0.4.0
```

The difference is intentional.

If:

```text
default -> stable
stable -> 0.4.0
```

and `stable` later moves to `0.4.1`, ordinary invocations resolve `0.4.1`.

If:

```text
default -> 0.4.0
```

then moving `stable` has no effect on the user's default.

---

## Project selection

A workspace SHOULD be able to declare a toolchain selector independently of package publication metadata.

The initial proposed file is:

```text
Archon.toolchain.toml
```

A channel-following project may use:

```toml
[toolchain]
channel = "stable"
```

An exactly pinned project may use:

```toml
[toolchain]
version = "0.4.0"
```

A toolchain selection file MUST NOT specify both `channel` and `version`.

Project toolchain selection is development/build policy and is not part of a package release's dependency surface.

A package consumer does not inherit the toolchain selection file from a dependency release.

---

## Selection precedence

Both proxies MUST use the same precedence:

```text
1. command-line toolchain selector
2. explicit toolchain environment override
3. project/workspace toolchain selection
4. user default
5. configured `stable` fallback, if present
6. error
```

### Command-line selector

Examples:

```bash
archon +nightly build
archon +stable test
archon +0.4.0 check

telos +nightly inspect foo.telosc
telos +0.4.0 verify foo.telosc
```

The `+selector` is consumed by the proxy before dispatching to the exact toolchain binary.

It does not become an argument to the selected Archon/Telos command.

### Environment override

The initial environment selector is:

```text
ARCHON_TOOLCHAIN
```

Examples:

```bash
ARCHON_TOOLCHAIN=nightly archon build
ARCHON_TOOLCHAIN=0.4.0 telos inspect foo.telosc
```

This selector has lower precedence than an explicit `+selector`.

### Project selection

Project discovery follows Archon's workspace discovery rules.

The proxy may perform only the minimum manifest/toolchain-selection discovery required to resolve the toolchain. Full package resolution remains the selected Archon driver's responsibility.

### User default

If no stronger selector applies, resolve the configured user default.

### Stable fallback

If no explicit default exists, an installed/configured `stable` channel MAY be used as the default fallback.

If no selector can be resolved, fail.

---

## Missing toolchains

### CHAN-I3 — selection does not silently install

If a selector resolves to a version that is not installed, the proxy MUST fail.

Initial behavior:

```text
error: required toolchain `0.4.0` is not installed
```

The proxy MUST NOT silently download a remote release.

Future remote installation may provide an explicit command such as:

```bash
archon toolchain install 0.4.0
```

without changing this rule unless auto-install is separately specified.

---

## Selection introspection

The command:

```bash
archon toolchain which
```

should report the exact selected generation.

An explanatory form:

```bash
archon toolchain which --explain
```

MUST expose the selection chain.

Example:

```text
command override     none
environment          none
project selector     stable
user default         nightly

selected by          project
requested            stable
channel target       0.4.0
generation           <generation digest>
path                 ~/.local/share/archon/toolchains/0.4.0/...
```

This output is diagnostic/observability information. The structured form SHOULD be machine-readable.

---

## Toolchain listing

The toolchain manager should support:

```bash
archon toolchain list
archon toolchain show <selector>
```

A human listing should distinguish exact generations from references:

```text
VERSION                                      CHANNELS
0.4.0                                        stable
0.4.1-dev.3
0.5.0-nightly.20261025.ra563731a              nightly

default: stable
```

---

## Channel management

Initial commands:

```bash
archon toolchain channel list
archon toolchain channel set stable 0.4.0
archon toolchain channel set nightly 0.5.0-nightly.20261025.ra563731a
```

A channel update MUST:

1. resolve the target exact generation;
2. verify that generation is installed and valid;
3. enforce any channel policy;
4. atomically update the reference.

It MUST NOT modify the target generation.

---

## Default management

Commands:

```bash
archon toolchain default
archon toolchain default stable
archon toolchain default nightly
archon toolchain default 0.4.0
```

Reading the default reports both the requested selector and its current exact resolution.

---

## Stable promotion policy

The `stable` channel SHOULD only accept release-grade versions.

A version containing a development or nightly prerelease marker SHOULD be rejected for `stable` unless an explicit future policy defines otherwise.

Stable promotion is separate from toolchain publication.

For convenience, release tooling may perform:

```text
publish exact generation
then promote stable
```

but both actions must remain observable.

---

## Nightly promotion policy

`nightly` SHOULD select a version explicitly identified as a nightly generation.

A local developer build may be selected exactly or set as the user's default without being promoted to `nightly`.

---

## Archon and Telos coherence

### CHAN-I4 — both proxies resolve identically

For the same working directory, environment, and explicit selector:

```bash
archon ...
telos ...
```

MUST resolve the same exact toolchain generation.

Direct `telos` use must not accidentally bypass project toolchain selection.

This preserves consistency between:

```text
archon build
telos inspect
telos verify
telos run
```

when invoked in the same project environment.

---

## Version output

The selected toolchain should be observable.

Basic:

```bash
archon --version
telos --version
```

Verbose output SHOULD include:

```text
Archon version
Telos version
requested selector
resolved exact version
toolchain generation digest
source revision
Universe artifact digest
compatibility digest
host target
installed path
```

Version/provenance output must not depend on debug-only compiler state.

---

## Uninstall safety

Uninstalling an exact generation:

```bash
archon toolchain uninstall 0.4.0
```

MUST fail or require explicit reassignment if the generation is currently required by:

- a channel;
- the user default by exact version;
- another strong Archon-managed installation reference.

Project files are not automatically rewritten.

A project may legitimately continue to request an uninstalled version and then receive a clear "not installed" diagnostic.

---

## Non-goals

This specification does not define:

- remote version discovery;
- GitHub release download;
- auto-install;
- remote channels;
- cryptographic release signing.

Those may later feed the same installed exact-generation and selector model.
