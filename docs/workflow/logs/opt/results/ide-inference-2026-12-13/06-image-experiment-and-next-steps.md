# Measure needs an ownership decision before the LSP can use an image

13 December 2026 · Isolated debug experiment · No change to server authority

The [module incident](04-package-publication-incident.md) raised a specific
question. Can the existing immutable Universe image provide the missing
linked rows and still handle an ordinary edit? A direct constructor switch
failed before the first hint.

## What the probe did

The [standalone Rust program](authority_probe.rs) submitted the same 38
Measure source files to two sessions. It first requested discovery with
an empty deep-analysis set, then attempted to add a local to
`Rational.gcd` through an overlay. The program used the public session
methods and a single sorted batch. It did not run the LSP scanner, the
VM or an editor. It reads the checkout and keeps changes in memory.

| Session | Discovery | Overlay |
|---|---|---|
| Ordinary source baseline | Missing linked prerequisite for Universe.any | Never submitted |
| Shared canonical formal image | Published a snapshot with 41 diagnostics | Panicked in TraitHeaderTable::insert |

The [first run](evidence/authority-measure.txt) and the
[backtrace](evidence/authority-measure-backtrace.txt) agree. Both debug
processes exited 101. The count of 41 includes the whole snapshot.
There was no valid second result for a diagnostic comparison.

```text
thread 'main' (2020728) panicked at telos-semantic/src/traits.rs:1888:9:
cannot overwrite a canonical trait header
```

The trace reaches LinkedTypeResolver::publish_trait_header while the
semantic session is building a candidate. The table has a parent that
already owns the declaration. The trace does not identify that declaration
or establish whether it belongs to a retained workspace snapshot or the
Universe image. Capture its ID, the parent owner, the selected source
module and the deep-analysis frontier before choosing a correction.
Keep the assertion in place.

Use the [recorded libraries](evidence/authority-inputs.txt) in DEPS, the
debug target's deps directory. The following diagnostic exits on the
assertion in this checkout.

```sh
N=docs/workflow/logs/opt/results/ide-inference-2026-12-13
rustc --edition 2024 -L "dependency=$DEPS" \
  --extern "telos_modules=$DEPS/libtelos_modules-71e97a3785ab4f0c.rlib" \
  --extern "telos_semantic=$DEPS/libtelos_semantic-f6e5418027564595.rlib" \
  "$N/authority_probe.rs" -o "$SCRATCH/authority-probe"
RUST_BACKTRACE=1 "$SCRATCH/authority-probe" packages/measure/src/exact/rational.telos \
  $(find packages/measure/src -type f -name '*.telos' | LC_ALL=C sort)
```

## Next engineering decisions

1. Decide which layer supplies
   semantic prerequisites when the runtime linker rejects cycles. Keep
   provider-owned URI identity stable when a package marker arrives.
   Run the two minimal module cases, the 38-file scan, a second scan
   after adding a marker, then the overlay. Include the normal source
   baseline, an image session and a workspace that edits Universe itself.
2. Count requests, validations, replacements
   and first stale observations separately for declaration contracts,
   effective signatures and body checks. Attribute each to the changed
   method, another local method, an import or the baseline. Compare the
   same edit with zero and 64 sibling methods. Check that a changed
   return, dependency or witness still invalidates readers. A stable
   result must preserve source positions and diagnostics after a revert.
3. Test what the programmer sees. The extension passes local mode,
   stable hints and suppression of obvious literals by default. It can
   select a configured server, a bundled executable or one on PATH.
   Launch a test extension host pinned to the measured release binary.
   Record the edit event, notification send, refresh receipt, first
   provider result and rendered hint separately. Include several open
   files because diagnostics for affected documents precede refresh.
   An unchanged hint should stay correct during typing. A changed hint
   must never reuse the previous revision's type.

A package row counts only after the current binding and its location
agree with a fresh analysis. Preserve separate results for first open,
single edits, typing bursts and unsuccessful requests.
