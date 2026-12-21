#!/usr/bin/env python3
"""Freeze the independently verified Symbol and Range matrices for production tests."""
import argparse
import itertools as it
import json
from pathlib import Path
from verify_tuple_shape_calculus import (
    Shape, ty, brute_symbol, slice_bound, direct_selected,
    generated_slices, generated_symbols,
)
from export_g1_production_cases import encode, payload

REPO = Path(__file__).resolve().parents[6]
OUT = REPO / "telos-semantic/tests/fixtures/tuples/operations"


def symbols():
    for p,l,po,lo in it.product(range(3),range(3),[False,True],[False,True]):
        s = Shape((ty("Int"),)*p, tuple((f"#k{i}",ty("String")) for i in range(l)),
                  ty("Int") if po else ty("Never"), ty("Bool|Symbol") if lo else ty("Never"))
        for key in ("#k0","#k1","#missing","#method(_)","#method(_,to)"):
            f = brute_symbol(s,key)
            yield dict(id=f"symbol-{p}-{l}-{po}-{lo}-{key}", shape=encode(s),key=key,
                       expected=dict(payload=payload(f.payload),presence=f.presence,slot=f.slot))


def slices():
    for p,l,po,lo in it.product(range(3),range(3),[False,True],[False,True]):
        s = Shape((ty("Int"),)*p, tuple((f"#k{i}",ty("Bool")) for i in range(l)),
                  ty("String") if po else ty("Never"),ty("Symbol") if lo else ty("Never"))
        for r in it.product((None,-4,-1,0,1,4),(None,-4,-1,0,1,4),(False,True)):
            yield dict(id=f"slice-{p}-{l}-{po}-{lo}-{r}", shape=encode(s),range=r,expected=encode(slice_bound(s,r)))
    for minimum in range(7):
        s = Shape((ty("Int"),)*minimum,pt=ty("Int"))
        keys = [None,*range(-12,13)]
        for r in it.product(keys,keys,[False,True]):
            lo,hi,_ = r
            horizon = max(minimum,abs(lo or 0)+abs(hi or 0))+3
            empty = all(not direct_selected(n,r) for n in range(minimum,horizon+1))
            bound = slice_bound(s,r)
            assert (bound == Shape()) == empty
            yield dict(id=f"boundary-{minimum}-{r}",shape=encode(s),range=r,expected=encode(bound))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check",action="store_true")
    args = parser.parse_args()
    # Independent concrete witness verification precedes export.
    for name, rows, count in [
        ("generated-symbols",symbols(),generated_symbols()),
        ("generated-slices",slices(),generated_slices()),
    ]:
        rows = list(rows)
        assert len(rows) == count
        text = "[\n" + ",\n".join(json.dumps(r,separators=(",",":")) for r in rows) + "\n]\n"
        path = OUT / (name + ".json")
        if args.check:
            assert path.read_text() == text, f"stale {path}"
        else:
            path.write_text(text)
        print(name,count)


if __name__ == "__main__":
    main()
