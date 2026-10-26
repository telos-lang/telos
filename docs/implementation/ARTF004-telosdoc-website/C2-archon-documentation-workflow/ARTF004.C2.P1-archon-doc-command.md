---
id: ARTF004.C2.P1
program: ARTF004
checkpoint: ARTF004.C2
kind: implementation-plan
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# ARTF004.C2.P1 — Archon documentation commands

## Goal

Deliver the first complete Archon-owned path to build, locally serve, and
remove the modern API website for the current package, while preserving the
authority and output boundaries in the approved command contract.

## Tasks

1. Add the narrow `archon doc` grammar (`build`, `serve`, `clean`) and shared
   project options without executable-target selectors.
2. Reuse Archon's resolved graph and selected toolchain to obtain the root
   package documentation and render the existing React website beneath the
   documentation output root.
3. Add a loopback-only static server, `--host`, `--port`, and `--open`; keep
   source watching and browser reload as explicit follow-up work until their
   renderer and toolchain-resource contracts are executable.
4. Add docs-only cleanup and focused CLI/vertical tests for output ownership,
   argument parsing, root build, and serving.
5. Record the remaining collection/dependency, watch/reload, and installed
   renderer packaging work as the next plan rather than claiming it here.

## Collection amendment

The React application owns `DocumentationCollection` schema 1. It contains a
default resolved package identity and unique `ApiDocBundle` entries; Archon
produces this document for `--dependencies`, and the site uses canonical
`/packages/<package>/<version>/…` routes with a package selector. Cross-package
symbol references still need a package-qualified compiler link representation.

## Acceptance

- `archon doc` equals `archon doc build`.
- The generated site is rooted at `.telos/doc/site/` by default and honors
  `--target-dir`.
- `archon doc serve` defaults to `127.0.0.1:4000`, serves only generated
  files, and shuts down cleanly on interruption.
- `archon doc clean` removes documentation products only.
- No code in the React application resolves packages or reads source packages.

## Verification

Run focused Archon CLI and vertical tests first. Broader ARTF004 gates remain
separate and are recorded only after they have actually completed.
