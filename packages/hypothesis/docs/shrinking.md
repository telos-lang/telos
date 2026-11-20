# Current shrinking

A recorded `Example` holds the primitive choices and a preorder list of
structural regions. Each region carries a half-open span, nesting depth,
kind, and an optional controlling choice. Replaying an unedited recording
requires the same topology and full choice consumption.

The passes run in this order:

1. Structural deletion rewrites the presence or size choice and removes one
   complete optional payload or list element. Replay records the new spans.
2. Primitive simplification proposes integer and index values toward their
   target and flips Boolean choices toward their target. Structural control
   choices belong to the first pass.

A successful shrink must reproduce the same failure and reduce the
lexicographic key: region count, choice count, structural cost, then primitive
distance from the shrink targets. Structural cost counts list elements and
selected variant indices. After an accepted shrink, passes start again at
structural deletion.

The engine separately limits candidate evaluations and accepted shrinks. It
verifies the final tape twice and keeps the original generation phase and
ordinal in the failure. Failing explicit examples bypass shrinking.

The same-failure check compares property identity and failure category.
Assertion failures also compare their source sites. Raised failures compare
runtime error class identity and a source site when supplied. Ordinary
catchable Telos errors currently expose class and message to this evaluator.
