---
id: LANG010.C1.PR3
kind: walkthrough
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# PR3 walkthrough

The missing `LineMap.init` local attachment reproduced in a small resolved
module. The source site and body analysis existed, but the rebuilt source shard
did not include the hidden initializer analysis in its attachment inventory.
The source-index build now includes authored callable IDs alongside its existing
analysis candidates.

Initializer parameters exposed a second distinction: the formal parameter
can belong to the public factory while the lexical source parameter belongs to
the hidden initializer. The attachment path uses the canonical source
constructor product to relate those identities. It checks the source owner,
parameter index, name, and site, and preserves the range-rebase behavior for
reused analysis. Ambiguous initializer products are not used as authority.

Focused checks passed for resolved-module initializer and method bindings, the
constructor identity and parameter attachment, and source-shift rebasing
against cold analysis. Scoped semantic-world export and binding-row import
preserve the initializer local's owner, site ID, and range. These checks do not
alone establish a complete package artifact. P2.T9 was retried once and did not
report the previous `LineMap.init` failure; it failed before provider
construction because `universe:collections.bytes::OpenMode.name` lacks a
canonical semantic signature. P2 remains blocked on that later failure.
