# Staged Universe modernization

This directory is an isolated source-tree copy of the canonical `universe`
package. It keeps the canonical package name, namespace, and `universe.*`
module paths so that planned source can retain its intended declaration
identity. It is not registered as a package and is not a buildable replacement
for `packages/universe`.

The starting package snapshot was taken from `packages/universe` at revision
`3e4e8a7d6b7b25ad1a3a6c6cfae15925480e351d`. Generated `.telos` cache data and
`.DS_Store` files were left out.

## How to use the snapshot

The [collection facade](src/collection/.telos) declares the complete planned
import surface. New implementations are mirrored from
[the collection sources](../universe/collection/). Existing Map and Set
modules carry the candidate builder and conversion changes here. The
[validator](../../scripts/validate-source-drafts.sh) compares the selected
copies. Unrelated files retain their original review context.

The [consumer runner](../../scripts/check-collections.sh) starts with
the current live Universe, installs only the chosen modules in a temporary
copy and compiles the selected client. This keeps current native signatures,
iteration and the existing MutableBag contract. It never installs the R005
experiment. See [status](../../STATUS.md) for the exact checked subset.

The historical text and iteration material remains separate. The
[iteration checks](../../../../../tasks/closed/universe.iteration-capabilities.md)
cover the live Universe. No check of the selected files certifies the whole
snapshot as a replacement package.
