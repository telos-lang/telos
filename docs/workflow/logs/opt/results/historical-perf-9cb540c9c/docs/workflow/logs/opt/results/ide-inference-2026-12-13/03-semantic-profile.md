# Why a one-method edit still visits built-in callables

13 December 2026 · Diagnostic run before changing the semantic database

The tiny method needs one integer operation or comparison. The language
server also revisits the session's base callable signatures on each
revision. A fresh semantic revision requires current evidence for local
rows, even when the product fingerprint stayed the same.

## Evidence and limits

I sampled the debug LSP for five seconds at a requested 3 ms interval
after the first edit in [this run](evidence/diagnostic-debug.json).
The [selected stacks](evidence/debug-hot-stacks.txt) show 1,103 samples
under the semantic update. Of these, 538 had the candidate update at
offset 602216 calling the bootstrap signature provider. Nested sample
counts overlap. The release build strips symbols, so these counts locate
work and cannot predict release savings. The release build was running
during sampling. Exclude this run from every timing comparison.

The update function starts at offset 0xa7f878 from the image base.
The sampled return address is at 0xb128e0. The [preceding call](evidence/caller.txt)
at 0xb128dc follows checks for canonical ownership, current dependency
evidence, tracked edges and the replay trace switch. This identifies the
base callable loop in `telos-semantic/src/session.rs`. The other calls
publish trait members and effective surfaces.

## Bounded experiment

The effective signature provider calls
`SemanticDb::refresh_callable_signature_provenance`. The refresh can
validate a previous product, clone it to project new spans, journal two
product maps and replace both entries even when every field is identical.
Test retaining that product when the input fingerprint, product fingerprint,
contract edge, full signature, diagnostics and last known good row agree.
Keep the ordinary validation and transaction machinery. An input change,
a moved span or changed body evidence must follow the existing refresh
or recomputation path. A digest match alone cannot justify reuse.

Measure this change separately from the shorter queue wait. Compare
against a server with only the scheduling and syntax ownership changes.
Require exact type, current revision and publication behavior. Test
unchanged allocation reuse and moving source spans in the owning crate.
Leave any larger change to how the session obtains canonical declarations
for a separate decision.
