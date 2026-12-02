# Semantic diagram model format (v1)

Each UTF-8 JSON file ends in `.diagram.json`; its generated neighbor is `.diagram.svg`. The [machine-readable schema](schemas/diagram.schema.json) documents the supported structural format. The Python validator additionally checks cross-field invariants and repository source existence; it requires no JSON Schema dependency.

## Envelope

```json
{
  "version": 1,
  "id": "example-organization",
  "kind": "organization-map",
  "title": "Example organization",
  "description": "Editorial grouping, not nominal inheritance.",
  "scope": "illustrative",
  "sources": ["docs/spec/lang/objects/traits.md"],
  "body": {
    "groups": [
      {
        "label": "Contracts",
        "members": [
          {"label": "Readable", "kind": "trait"},
          {"label": "Writer", "kind": "protocol"}
        ]
      }
    ]
  }
}
```

IDs must be unique within the full developer-resource scan. Scope is specification, source-backed, illustrative or editorial. Sources must exist within the repository. Illustrative declarations are not asserted to exist at the referenced paths. Text must be nonempty and single-line; keep labels concise. Extra keys are rejected.

A card contains label plus optional kind and detail. Kinds: class, metaclass, data, value, shape, trait, protocol, callable, static, neutral, family, method, evidence, object. Missing kind defaults to neutral.

## Bodies

| Kind | Body and semantics |
|---|---|
| organization-map / anatomy | groups: array of label, optional kind/detail, members (cards) |
| hierarchy | root: recursively nested card plus unique id, optional children; edge_label explains direction |
| parallel-hierarchy | left_label, right_label, pairs of left/right cards (root first), vertical_relation: superclass, horizontal_relation; optional closure labels child-to-parent |
| relation-graph | nodes (card + unique id + rank), relations (from, to, kind); ranks start at 0 and are contiguous; edges connect distinct nodes, including same-rank and skipped-rank endpoints |
| pipeline | stages (card + input/output), connections (kind: equal/mismatch/illustrative), exactly one per adjacent stage pair |
| matrix | row_axis, column_axis, columns, rows (label, cells); each cell label and optional status |
| composition | inputs (id, label, optional kind, member strings), result (label, members with from + label); exact flat input membership and provenance preserved |
| sequence | participants (card + id), messages (from, to, label, kind: call/return/signal, optional detail); ordered messages, distinct endpoints |
| state-machine | states (card + id, optional terminal), initial state ID, transitions (from, to, label, optional guard/effect); all states reachable, no outgoing transitions from terminal states |
| type-lattice | nodes and relations as in relation-graph; every edge is subtype and points upward to a strictly lower rank; no isolated nodes |
| structural-lanes | lanes (label, kind: positional/keyed/replay, cells: cards); preserve declared coordinate order |
| coordinate-map | source_label, target_label, source and target identified cards with type, mappings (from, to, optional label) |
| declaration-map | declarations (identified card + sections of label and identified member cards) |
| dispatch-resolution | axes (label, values), identified routes, cases with args and explicit candidate statuses/reasons |
| authority-boundary | identified boundaries with members and labeled grants (from, to, status) |
| derivation | identified premises, rule, identified conclusion, optional obligations |
| evaluation-phases | ordered phases (label, identified steps), labeled adjacent-phase transfers |
| storage-graph | identified nodes and labeled directed references; acyclic |

The pipeline's equal/mismatch checks compare displayed port strings, not canonical Telos type identity. A model must not infer semantic equality solely from spelling. Composition validates flat exact member labels; it is not a type-checker and does not establish legal Telos coordinate composition. Relation graph checks endpoints, ranks and relation vocabulary; it does not derive conformance. Sequence messages model selected traces, not proof of call-stack matching. The current format excludes self messages. State-machine validation establishes reachability and terminal-state constraints, not guard satisfiability or transition determinism. The UI explores possible paths; it never evaluates language guards. Type-lattice validation checks direction and connectivity to an edge, not completeness, canonical identity, or existence of joins and meets. Structural-lane cells are display coordinates, not an independent argument binder. The schema validates the structural envelope and body; runtime validation is the additional authority for these format restrictions.

## Examples

Inspect the actual models and outputs in the [gallery](gallery/README.md). Use chapter-local models as templates and maintain one source of truth. Do not edit generated SVGs by hand. The current format has bounded layouts and no manual pixel-position API. This is intentional: source models should describe meaning rather than coordinates.

Optional envelope \`source_links\` entries contain element, path, line and text; the exact source text must match the current file. Optional \`navigation\` entries contain element and kind: atlas uses a verified target ID; api uses a provenance bundle path, package_id, symbol_id, identity_key and optional member_id/anchor. Navigation is never inferred from a displayed label.

Sequence models can additionally declare \`activations\` (participant, start, end) and \`fragments\` (kind: alt/opt/loop/exception, start, end, label). Indices are zero-based inclusive message ranges. Alternative fragments may include a contiguous partition of their message range as branches (label/start/end). Playback selects one authored branch; guards and branch labels are never evaluated. Nested overlapping alternatives are excluded. Message kinds include call, return, signal and exception. No trace proves stack discipline or actual execution.
