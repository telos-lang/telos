#!/usr/bin/env python3
"""Independent finite reference model for Stable Tuples specs 02 and 25.

No Telos compiler, dependencies, network, or generated files are required.
Run with python3 scripts/verify_tuple_shape_calculus.py [--json].
"""
from __future__ import annotations

import argparse
import itertools as it
import json
from collections import Counter
from dataclasses import dataclass
from pathlib import Path
from typing import Optional

ROOT = Path(__file__).resolve().parents[1]
DOMAINS = ("integer-lookup", "symbol-lookup", "subtyping", "construction",
           "slicing", "generic-substitution")
# Finite, disjoint atom universe for the model, not Telos's actual type lattice.
ATOMS = frozenset(("Int", "String", "Bool", "Symbol", "Other"))
BOTTOM = frozenset()
Type = frozenset[str]
Slot = tuple[str, int]


def require(condition, detail):
    if not condition:
        raise AssertionError(detail)


def ty(text: str) -> Type:
    names = set(text.split("|"))
    if "Any" in names:
        return ATOMS
    names.discard("Never")
    require(names <= ATOMS, ("unknown fixture atom", text))
    return frozenset(names)


@dataclass(frozen=True)
class Shape:
    p: tuple[Type, ...] = ()
    l: tuple[tuple[str, Type], ...] = ()
    pt: Type = BOTTOM
    lt: Type = BOTTOM

    def __post_init__(self):
        require(len({k for k, _ in self.l}) == len(self.l),
                ("duplicate fixed canonical label", self.l))

    @property
    def inhabited(self):
        return all(self.p) and all(t for _, t in self.l)

    @property
    def minimum(self):
        return len(self.p) + len(self.l)

    @property
    def maximum(self):
        return None if self.pt or self.lt else self.minimum

    def segments(self):
        # A repeat is one abstract candidate, not a fixed component.
        return ([(("P", i), t, False) for i, t in enumerate(self.p)]
                + ([(("PT", 0), self.pt, True)] if self.pt else [])
                + [(("L", i), t, False) for i, (_, t) in enumerate(self.l)]
                + ([(("LT", 0), self.lt, True)] if self.lt else []))


def shape(obj):
    require(set(obj) <= {"p", "l", "pt", "lt"}, ("unknown shape field", obj))
    return Shape(tuple(map(ty, obj.get("p", []))),
                 tuple((k, ty(t)) for k, t in obj.get("l", [])),
                 ty(obj.get("pt", "Never")), ty(obj.get("lt", "Never")))


@dataclass(frozen=True)
class Facts:
    payload: Type
    presence: str
    slot: Optional[Slot] = None


UNINHABITED = Facts(BOTTOM, "Uninhabited")
ABSENT = Facts(BOTTOM, "Impossible")


def join(types):
    return BOTTOM.union(*types)


def integer(s: Shape, k: int):
    """Segment-interval algorithm from spec 25; never expands by key size."""
    if not s.inhabited:
        return UNINHABITED, frozenset()
    d = k if k >= 0 else -(k + 1)
    low, high = 0, 0
    candidates = []
    segments = s.segments()
    for slot, t, repeat in segments if k >= 0 else reversed(segments):
        if repeat:
            if d >= low:
                candidates.append((slot, t))
            high = None
        else:
            if low <= d and (high is None or d <= high):
                candidates.append((slot, t))
            low += 1
            if high is not None:
                high += 1
    presence = ("Guaranteed" if d < s.minimum else
                "Impossible" if s.maximum is not None and d >= s.maximum
                else "Conditional")
    slot = None
    if presence == "Guaranteed" and len(candidates) == 1:
        candidate = candidates[0][0]
        if candidate[0] in ("P", "L"):
            slot = candidate
    return Facts(join(t for _, t in candidates), presence, slot), frozenset(
        slot for slot, _ in candidates)


def symbol(s: Shape, key: str):
    if not s.inhabited:
        return UNINHABITED
    for i, (label, t) in enumerate(s.l):
        if label == key:
            return Facts(t, "Guaranteed", ("L", i))
    return Facts(s.lt, "Conditional") if s.lt else ABSENT


def combine(facts):
    live = [f for f in facts if f.presence != "Uninhabited"]
    if not live:
        return UNINHABITED
    presence = live[0].presence
    if any(f.presence != presence for f in live):
        presence = "Conditional"
    slot = live[0].slot
    if presence != "Guaranteed" or any(f.slot != slot for f in live):
        slot = None
    return Facts(join(f.payload for f in live), presence, slot)


# Concrete witness model: values carry a lane, optional exact canonical label,
# atomic payload type, and originating component identity for lookup proofs.
@dataclass(frozen=True)
class Entry:
    lane: str
    label: Optional[str]
    atom: str
    origin: Slot


Value = tuple[Entry, ...]


def labels_for(s, extra=()):
    keys = list(dict.fromkeys([k for k, _ in s.l] + list(extra)))
    i = 0
    while len([k for k in keys if k not in {x for x, _ in s.l}]) < 2:
        key = f"#fresh{i}"
        i += 1
        if key not in keys:
            keys.append(key)
    return keys


def witnesses(s: Shape, max_tail: int, keys=()):
    """Enumerate all atom assignments and distinct label permutations in domain."""
    if not s.inhabited:
        return
    fixed_labels = {k for k, _ in s.l}
    fresh = [k for k in labels_for(s, keys) if k not in fixed_labels]
    for np, nl in it.product(range(max_tail + 1) if s.pt else [0],
                             range(min(max_tail, len(fresh)) + 1) if s.lt else [0]):
        for ls in it.permutations(fresh, nl):
            descriptors = ([("P", None, t, ("P", i)) for i, t in enumerate(s.p)]
                           + [("P", None, s.pt, ("PT", 0)) for _ in range(np)]
                           + [("L", k, t, ("L", i)) for i, (k, t) in enumerate(s.l)]
                           + [("L", k, s.lt, ("LT", 0)) for k in ls])
            for atoms in it.product(*(sorted(t) for _, _, t, _ in descriptors)):
                yield tuple(Entry(lane, k, a, origin)
                            for (lane, k, _, origin), a in zip(descriptors, atoms))


def compact_integer_witnesses(s, distance):
    """Witness all origins and types without exponential atom/label permutations.

    Enumerate concrete arities and index the resulting origin/payload-domain
    sequence. Payload sets stand for all independent atomic choices at that
    coordinate; no Cartesian product of unrelated payload assignments is needed.
    Distinct fresh labels always exist in the abstract integer model.
    """
    if not s.inhabited:
        return
    for np, nl in it.product(range(distance + 2) if s.pt else [0],
                             range(distance + 2) if s.lt else [0]):
        seq = ([(("P", i), t) for i, t in enumerate(s.p)]
               + [(("PT", 0), s.pt)] * np
               + [(("L", i), t) for i, (_, t) in enumerate(s.l)]
               + [(("LT", 0), s.lt)] * nl)
        yield seq


def concrete_facts(results):
    results = list(results)
    if not results:
        return UNINHABITED, frozenset()
    hits = [r for r in results if r is not None]
    if not hits:
        return ABSENT, frozenset()
    origins = frozenset(slot for slot, _ in hits)
    guaranteed = len(hits) == len(results)
    slot = next(iter(origins)) if guaranteed and len(origins) == 1 else None
    if slot is not None and slot[0] not in ("P", "L"):
        slot = None
    return Facts(join(t for _, t in hits),
                 "Guaranteed" if guaranteed else "Conditional", slot), origins


def brute_integer(s, k):
    d = k if k >= 0 else -k - 1
    return concrete_facts(seq[k] if -len(seq) <= k < len(seq) else None
                          for seq in compact_integer_witnesses(s, d))


def brute_symbol(s, key):
    return concrete_facts(
        next(((e.origin, frozenset([e.atom])) for e in v if e.label == key), None)
        for v in witnesses(s, 1, [key]))[0]


def member(v: Value, s: Shape):
    """Direct concrete membership, independent of the shape subtype algorithm."""
    p = [e for e in v if e.lane == "P"]
    l = [e for e in v if e.lane == "L"]
    if tuple(p + l) != v or any(e.label is not None for e in p):
        return False
    if any(e.label is None for e in l) or len({e.label for e in l}) != len(l):
        return False
    if len(p) < len(s.p) or len(l) < len(s.l):
        return False
    return (all(e.atom in t for e, t in zip(p, s.p))
            and all(e.label == k and e.atom in t for e, (k, t) in zip(l, s.l))
            and all(e.atom in s.pt for e in p[len(s.p):])
            and all(e.atom in s.lt for e in l[len(s.l):]))


def subtype(a: Shape, b: Shape):
    if not a.inhabited:
        return True
    if not b.inhabited:
        return False
    return (len(a.p) >= len(b.p) and len(a.l) >= len(b.l)
            and all(x <= y for x, y in zip(a.p, b.p))
            and all(k == j and x <= y for (k, x), (j, y) in zip(a.l, b.l))
            and all(x <= b.pt for x in a.p[len(b.p):])
            and all(x <= b.lt for _, x in a.l[len(b.l):])
            and a.pt <= b.pt and a.lt <= b.lt)


def envelope(s):
    return Shape(pt=join([*s.p, s.pt]), lt=join([*(t for _, t in s.l), s.lt]))


class DuplicateFixedLabel(ValueError):
    pass


def concatenate(parts):
    """Prefix-safe inference for ordered contribution shapes."""
    p, l, pt, lt = [], [], BOTTOM, BOTTOM
    for s in parts:
        require(s.inhabited, "uninhabited construction contribution outside model")
        if pt:
            pt |= join(s.p)
        else:
            p.extend(s.p)
        pt |= s.pt
        if lt:
            lt |= join(t for _, t in s.l)
        else:
            l.extend(s.l)
        lt |= s.lt
    if len({k for k, _ in l}) != len(l):
        raise DuplicateFixedLabel("duplicate required labels in fixed prefix")
    return Shape(tuple(p), tuple(l), pt, lt)


def contribution_bound(part):
    if "computed" in part:
        require(set(part) == {"computed"}, part)
        return Shape(lt=ty(part["computed"]))
    return shape(part)


def contribution_witnesses(part, keys, max_tail=2):
    if "computed" in part:
        # Exactly one runtime label, not a zero-or-more expansion.
        return [(Entry("L", key, atom, ("LT", 0)),)
                for key, atom in it.product(keys, sorted(ty(part["computed"])))]
    return list(witnesses(shape(part), max_tail, keys))


def concrete_concat(parts):
    p = tuple(e for v in parts for e in v if e.lane == "P")
    l = tuple(e for v in parts for e in v if e.lane == "L")
    if len({e.label for e in l}) != len(l):
        return None  # duplicate labels reject construction
    return p + l


def closed_shape(v):
    return Shape(tuple(frozenset([e.atom]) for e in v if e.lane == "P"),
                 tuple((e.label, frozenset([e.atom])) for e in v if e.lane == "L"))


def select_fixed(s, slots):
    p, l = [], []
    for lane, i in slots:
        if lane == "P":
            p.append(s.p[i])
        elif lane == "L":
            l.append(s.l[i])
        else:
            raise AssertionError("not a fixed component")
    return Shape(tuple(p), tuple(l))


def raw_range_bounds(n, r):
    """Integral Range.rawSliceBounds, before descending-empty normalization."""
    lo, hi, inclusive = r
    if any(x is not None and type(x) is not int for x in (lo, hi)):
        raise ValueError("nonintegral slice coordinate outside integer model")
    start = 0 if lo is None else min(n, max(0, n + lo if lo < 0 else lo))
    if hi is None:
        end = n
    elif hi < -n:
        end = 0
    else:
        end = min(n, max(0, (n + hi if hi < 0 else hi) + int(inclusive)))
    return start, end


def normalize_range(n, r):
    start, end = raw_range_bounds(n, r)
    return start, max(start, end)


def concrete_slice(v, r):
    """Independent concrete index selection, including far-negative inclusive end."""
    lo, hi, inclusive = r
    n = len(v)
    start = 0 if lo is None else (n + lo if lo < 0 else lo)
    end = n if hi is None else (n + hi if hi < 0 else hi)
    # A negative endpoint before the first element stays before it, even inclusive.
    if hi is not None and inclusive and end >= 0:
        end += 1
    return tuple(e for i, e in enumerate(v) if start <= i < end)


def slice_bound(s, r):
    """Exact raw-affine predicates over all feasible integer cardinalities.

    Sample both sides of each raw-bound breakpoint, then prove the slope
    on the final unbounded interval. Never sample max(start, end): its
    additional crossing can lie arbitrarily far beyond these breakpoints.
    """
    require(s.inhabited, "uninhabited slice outside model")
    segments = s.segments()
    if s.maximum is not None:
        start, end = normalize_range(s.minimum, r)
        return select_fixed(s, [slot for slot, _, _ in segments[start:end]])
    lo, hi, inclusive = r
    m = s.minimum
    pivots = {m}
    for x, inc in ((lo, False), (hi, inclusive)):
        if x is not None:
            bp = -x if x < 0 else x + int(inc)
            if bp > m:
                pivots.update((bp - 1, bp))
    last = max(pivots)
    def a(n): return raw_range_bounds(n, r)[0]
    def b(n): return raw_range_bounds(n, r)[1]
    def zero(f):
        return all(f(n) == 0 for n in pivots) and f(last + 1) == 0
    def nonnegative(f):
        return all(f(n) >= 0 for n in pivots) and f(last + 1) >= f(last)
    if zero(a) and zero(lambda n: b(n) - n):
        return s
    if nonnegative(lambda n: a(n) - b(n)):
        return Shape()
    prefix, suffix = [], []
    for slot, _, repeat in segments:
        if repeat:
            break
        prefix.append(slot)
    for slot, _, repeat in reversed(segments):
        if repeat:
            break
        suffix.insert(0, slot)
    a0, b0 = raw_range_bounds(m, r)
    if a0 < b0 <= len(prefix) and zero(lambda n: a(n)-a0) and zero(lambda n: b(n)-b0):
        return select_fixed(s, prefix[a0:b0])
    da, db = m-a0, m-b0
    if 0 <= db < da <= len(suffix) and zero(lambda n: n-a(n)-da) and zero(lambda n: n-b(n)-db):
        return select_fixed(s, suffix[len(suffix)-da:len(suffix)-db])
    if a0 <= len(prefix) and zero(lambda n: a(n)-a0) and zero(lambda n: b(n)-n):
        drop_p = sum(lane == "P" for lane, _ in prefix[:a0])
        drop_l = a0 - drop_p
        return Shape(s.p[drop_p:], s.l[drop_l:], s.pt, s.lt)
    return envelope(s)


def direct_selected(n, r):
    """Independent concrete selection, not the raw-affine algorithm."""
    lo, hi, inc = r
    lower = 0 if lo is None else (n + lo if lo < 0 else lo)
    upper = n if hi is None else (n + hi if hi < 0 else hi)
    return tuple(i for i in range(n) if i >= lower and
                 (i < upper or (hi is not None and inc and i == upper)))


def generated_slice_boundaries():
    """Independent targeted sweep spanning endpoint sums and crossings.

    Seven minimum lengths and all 1,352 small range configurations.
    A homogeneous open subject isolates universal emptiness; direct index
    selection witnesses both presence and absence through a cardinality
    beyond the sum of endpoint magnitudes. No large-key expansion.
    """
    count = 0
    keys = [None, *range(-12, 13)]
    for minimum in range(7):
        s = Shape((ty("Int"),)*minimum, pt=ty("Int"))
        for r in it.product(keys, keys, [False, True]):
            lo, hi, _ = r
            horizon = max(minimum, abs(lo or 0) + abs(hi or 0)) + 3
            empty = all(not direct_selected(n,r) for n in range(minimum,horizon+1))
            bound = slice_bound(s,r)
            require((bound == Shape()) == empty, ("boundary empty",s,r,bound))
            count += 1
    return count


def expect_facts(f, obj):
    slot = tuple(obj["slot"]) if obj.get("slot") is not None else None
    require(f == Facts(ty(obj["payload"]), obj["presence"], slot), (f, obj))


def fixture_cases(domain):
    path = ROOT / "scripts" / "cases" / domain / "cases.json"
    data = json.loads(path.read_text())
    require(isinstance(data, list) and data, ("empty fixtures", path))
    ids = [x["id"] for x in data]
    require(len(ids) == len(set(ids)), ("duplicate fixture ID", path))
    return data


def generated_integer():
    count = 0
    for p, l, po, lo in it.product(range(4), range(4), [False, True], [False, True]):
        s = Shape(tuple(ty("Int" if i % 2 == 0 else "String") for i in range(p)),
                  tuple((f"#label{i}", ty("Bool" if i % 2 == 0 else "Symbol")) for i in range(l)),
                  ty("String") if po else BOTTOM, ty("Bool") if lo else BOTTOM)
        for k in range(-9, 9):
            require(integer(s, k) == brute_integer(s, k), ("integer", s, k))
            count += 1
    return count


def generated_symbols():
    count = 0
    for p, l, po, lo in it.product(range(3), range(3), [False, True], [False, True]):
        s = Shape((ty("Int"),) * p, tuple((f"#k{i}", ty("String")) for i in range(l)),
                  ty("Int") if po else BOTTOM, ty("Bool|Symbol") if lo else BOTTOM)
        for k in ("#k0", "#k1", "#missing", "#method(_)", "#method(_,to)"):
            require(symbol(s, k) == brute_symbol(s, k), ("symbol", s, k))
            count += 1
    return count


def generated_subtype_shapes():
    return [
        Shape(), Shape((ty("Int"),)), Shape((ty("String"),)),
        Shape((ty("Int|String"),)), Shape(pt=ty("Int")),
        Shape(pt=ty("Int|String")), Shape((ty("Int"),), pt=ty("String")),
        Shape(l=(("#a", ty("Int")),)), Shape(l=(("#b", ty("Int")),)),
        Shape(lt=ty("Int")), Shape(l=(("#a", ty("Int")),), lt=ty("String")),
        Shape((ty("Int"),), (("#a", ty("String")),)),
        Shape((BOTTOM,)),
    ]


def generated_subtypes():
    shapes = generated_subtype_shapes()
    count = 0
    for a, b in it.product(shapes, repeat=2):
        concrete = list(witnesses(a, 2, [k for k, _ in b.l]))
        require(subtype(a,b) == all(member(v,b) for v in concrete), ("subtyping",a,b))
        if subtype(a,b):
            for k in range(-3, 3):
                require(integer(a,k)[0].payload <= integer(b,k)[0].payload,
                        ("At monotonicity",a,b,k))
        count += 1
    return count


def generated_slices():
    count = 0
    for p,l,po,lo in it.product(range(3),range(3),[False,True],[False,True]):
        s = Shape((ty("Int"),)*p, tuple((f"#k{i}",ty("Bool")) for i in range(l)),
                  ty("String") if po else BOTTOM, ty("Symbol") if lo else BOTTOM)
        concrete = list(witnesses(s,3,["#x","#y","#z"]))
        for r in it.product((None,-4,-1,0,1,4),(None,-4,-1,0,1,4),(False,True)):
            bound = slice_bound(s,r)
            for v in concrete:
                a,b = normalize_range(len(v),r)
                got = concrete_slice(v,r)
                require(v[a:b] == got, ("range normalization",v,r))
                require(member(got,bound), ("slice bound",s,r,bound,v,got))
                if s.maximum is not None:
                    require(closed_shape(got) == bound, ("closed exactness",s,r))
            count += 1
    return count + generated_slice_boundaries()


@dataclass(frozen=True)
class DeferredAt:
    receiver: str
    key: int | str

    def substitute(self, bindings):
        receiver = bindings.get(self.receiver)
        key = bindings.get(self.key) if isinstance(self.key,str) else self.key
        if receiver is None or key is None:
            return self
        return combine(integer(s,key)[0] for s in receiver)


def run_fixture(domain, c):
    if domain == "integer-lookup":
        s,k = shape(c["shape"]),c["key"]
        f,origins = integer(s,k)
        expect_facts(f,c["expected"])
        if abs(k) <= 50:
            require((f,origins) == brute_integer(s,k), c)
    elif domain == "symbol-lookup":
        s = shape(c["shape"])
        if c.get("dynamic"):
            # Unknown Symbol keys use only the labeled-lane element domain.
            payload = join([*(t for _,t in s.l),s.lt])
            require(payload == ty(c["expected_payload"]),c)
            concrete_payload = frozenset(e.atom for v in witnesses(s,1)
                                         for e in v if e.lane == "L")
            require(payload == concrete_payload,c)
        else:
            k = c["key"]
            f = symbol(s,k)
            expect_facts(f,c["expected"])
            require(f == brute_symbol(s,k),c)
    elif domain == "subtyping":
        a,b = shape(c["source"]),shape(c["target"])
        verdict = subtype(a,b)
        require(verdict == c["expected"],c)
        require(verdict == all(member(v,b) for v in witnesses(a,3,[k for k,_ in b.l])),c)
    elif domain == "construction":
        parts = [contribution_bound(x) for x in c["parts"]]
        keys = list(dict.fromkeys([k for s in parts for k,_ in s.l] + ["#x","#y"]))
        concrete_parts = [contribution_witnesses(x, keys) for x in c["parts"]]
        try:
            bound = concatenate(parts)
        except DuplicateFixedLabel:
            require(c.get("reject") is True,c)
            require(all(concrete_concat(vs) is None
                        for vs in it.product(*concrete_parts)),c)
            return
        require(not c.get("reject"),c)
        require(bound == shape(c["expected"]), (c,bound))
        successes = rejected = 0
        for vs in it.product(*concrete_parts):
            value = concrete_concat(vs)
            if value is not None:
                require(member(value,bound),(c,value,bound))
                successes += 1
            else:
                rejected += 1
        require(successes > 0,c)
        if c.get("expect_runtime_duplicate"):
            require(rejected > 0,("expected duplicate witness",c))
    elif domain == "slicing":
        s = shape(c["shape"])
        if c.get("dynamic"):
            bound = envelope(s)
            require(bound == shape(c["expected"]),(c,bound))
            # Any normalized contiguous slice is representable by integer
            # half-open bounds. Enumerate all such intervals directly.
            for v in witnesses(s,3,["#x","#y","#z"]):
                for a,b in it.combinations_with_replacement(range(len(v)+1),2):
                    require(member(v[a:b],bound),(c,v,a,b,bound))
            return
        r = tuple(c["range"])
        bound = slice_bound(s,r)
        require(bound == shape(c["expected"]), (c,bound))
        for v in witnesses(s,5,["#x","#y","#z","#w","#q"]):
            a,b = normalize_range(len(v),r)
            actual = concrete_slice(v,r)
            require(v[a:b] == actual and member(actual,bound),(c,v,bound))
        if "witness_size" in c:
            n = c["witness_size"]
            require(s.pt and not s.l and not s.lt and n >= len(s.p),c)
            v = tuple(Entry("P",None,sorted(t)[0],("P",i))
                      for i,t in enumerate(s.p)) + tuple(
                      Entry("P",None,sorted(s.pt)[0],("PT",0)) for _ in range(n-len(s.p)))
            actual = concrete_slice(v,r)
            require(bool(actual) == c["witness_nonempty"] and member(actual,bound),(c,bound))
        if "bounds" in c:
            n,start,end = c["bounds"]
            require(normalize_range(n,r) == (start,end),c)
    elif domain == "generic-substitution":
        alternatives = [shape(x) for x in c["alternatives"]]
        projection = DeferredAt("T",c.get("symbolic_key","I"))
        require(projection.substitute({}) == projection,c)
        key = c["key"]
        if isinstance(projection.key, str):
            require(projection.substitute({"T":alternatives}) == projection,c)
            require(projection.substitute({"I":key}) == projection,c)
        else:
            require(projection.key == key,c)
        f = projection.substitute({"T":alternatives,"I":key})
        expect_facts(f,c["expected"])
        # Flatten the concrete inhabitants of all alternatives before classifying.
        # Do not use the analytical union-combination function as its own oracle.
        d = key if key >= 0 else -(key + 1)
        actual, _ = concrete_facts(
            seq[key] if -len(seq) <= key < len(seq) else None
            for s in alternatives for seq in compact_integer_witnesses(s,d))
        require(f == actual,(c,f,actual))
        require(f.payload == join(integer(s,key)[0].payload for s in alternatives),c)
    else:
        raise AssertionError(domain)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--domain", choices=DOMAINS, help="run one domain")
    parser.add_argument("--json", action="store_true", help="machine-readable counts")
    args = parser.parse_args()
    selected = (args.domain,) if args.domain else DOMAINS
    generated = {"integer-lookup":generated_integer,"symbol-lookup":generated_symbols,
                 "subtyping":generated_subtypes,"slicing":generated_slices}
    results = {}
    for domain in selected:
        fixtures = fixture_cases(domain)
        for case in fixtures:
            try:
                run_fixture(domain,case)
            except Exception as exc:
                raise AssertionError(f"{domain}/{case['id']}: {exc}") from exc
        results[domain] = {"fixtures":len(fixtures),
                           "generated":generated[domain]() if domain in generated else 0}
    total = sum(sum(x.values()) for x in results.values())
    if args.json:
        print(json.dumps({"status":"passed","domains":results,"total":total},sort_keys=True))
    else:
        for domain, counts in results.items():
            print(f"PASS {domain:22} {counts['fixtures']:3} fixtures + {counts['generated']:5} generated")
        print(f"PASS {total} cases (not counting nested concrete witness checks)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
