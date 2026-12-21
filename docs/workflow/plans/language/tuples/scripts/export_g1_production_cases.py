#!/usr/bin/env python3
"""Export independent finite G1 witnesses for production Rust tests.

Run from any directory; --check verifies the checked-in corpus byte-for-byte.
No compiler calls, no external dependencies.
"""
import argparse
import itertools as it
import json
from pathlib import Path

from verify_tuple_shape_calculus import (
    ATOMS, fixture_cases, generated_subtype_shapes,
    member, shape, subtype, witnesses,
)

REPO = Path(__file__).resolve().parents[6]
OUTPUT = REPO / "telos-semantic/tests/fixtures/tuples/relations.json"


def payload(t):
    return "Any" if t == ATOMS else "|".join(sorted(t)) or "Never"


def encode(s):
    return dict(p=[payload(t) for t in s.p],
                l=[[k, payload(t)] for k, t in s.l],
                pt=payload(s.pt), lt=payload(s.lt))


def corpus():
    shapes, ids = [], {}
    values, value_ids = [], {}
    relations, memberships = [], {}

    def intern(s):
        key = json.dumps(s, sort_keys=True)
        if key not in ids:
            ids[key] = len(shapes)
            shapes.append(s)
        return ids[key]

    def intern_value(v):
        entries = [[e.label, e.atom] for e in v]
        key = json.dumps(entries)
        if key not in value_ids:
            value_ids[key] = len(values)
            values.append(entries)
        return value_ids[key]

    def pair(name, source, target, expected, horizon):
        a, b = shape(source), shape(target)
        concrete = list(witnesses(a, horizon, [k for k, _ in b.l]))
        verdicts = [member(v, b) for v in concrete]
        assert subtype(a, b) == expected == all(verdicts), name
        si, ti = intern(source), intern(target)
        relations.append([name, si, ti, expected])
        for v, verdict in zip(concrete, verdicts):
            vi = intern_value(v)
            for i, result in [(si, True), (ti, verdict)]:
                old = memberships.setdefault((vi, i), result)
                assert old == result, (v, shapes[i])

    for c in fixture_cases("subtyping"):
        pair(c["id"], c["source"], c["target"], c["expected"], 3)

    grid = generated_subtype_shapes()
    for i, j in it.product(range(len(grid)), repeat=2):
        a, b = grid[i], grid[j]
        pair(f"grid-{i}-{j}", encode(a), encode(b), subtype(a,b), 2)

    # Cross-lane patterns, typed Any admission,
    # a bottom required labeled component and nonalphabetical label order.
    # The extra grid intentionally remains within the finite atom model.
    extra = [
        {}, {"pt": "Any"}, {"lt": "Any"}, {"pt": "Any", "lt": "Any"},
        {"p": ["Int"], "pt": "Never", "lt": "String"},
        {"p": ["Int"], "l": [["#z", "Bool"], ["#a", "String"]]},
        {"p": ["Int"], "l": [["#a", "String"], ["#z", "Bool"]]},
        {"p": ["Int"], "pt": "String", "l": [["#z", "Bool"]], "lt": "Symbol"},
        {"l": [["#a", "Never"]], "pt": "Any"},
        {"p": ["Never"], "lt": "Any"},
        {"p": ["Any"], "l": [["#a", "Int"]]},
        {"p": ["Int|String"], "l": [["#a", "Int|Bool"]]},
    ]
    for i, j in it.product(range(len(extra)), repeat=2):
        a, b = extra[i], extra[j]
        pair(f"mixed-{i}-{j}", a, b, subtype(shape(a), shape(b)), 1)
    return dict(shapes=shapes, values=values, relations=relations,
                memberships=[[v, s, r] for (v,s),r in sorted(memberships.items())])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    data = corpus()
    # One compact line per case array entry, stable and easy to regenerate.
    text = "{\n" + ",\n".join(
        '  ' + json.dumps(k) + ': [\n' + ',\n'.join(
            '    ' + json.dumps(x, separators=(",", ":")) for x in v) + '\n  ]'
        for k, v in data.items()) + "\n}\n"
    if args.check:
        assert OUTPUT.read_text() == text, "G1 production corpus is stale"
    else:
        OUTPUT.write_text(text)
    print({k: len(v) for k,v in data.items()})


if __name__ == "__main__":
    main()
