import re, glob, sys, collections
root = sys.argv[1]
src = {f: open(f).read() for f in sorted(glob.glob(root + '/src/standard/kinds.telos') + glob.glob(root + '/src/standard/kinds/*.telos'))}
allsrc = "\n".join(src.values())
errors = []
if not src:
    errors.append(f"NO KIND SOURCES: {root}/src/standard/kinds.telos")
class D(dict):
    def __mul__(a, b):
        r = D(a)
        for k, v in b.items(): r[k] = r.get(k, 0) + v
        return D({k: v for k, v in r.items() if v})
    def __truediv__(a, b): return a * (b ** -1)
    def __pow__(a, n): return D({k: v * n for k, v in a.items()})
    def __eq__(a, b): return dict(a) == dict(b)
    def __hash__(a): return hash(tuple(sorted(a.items())))
consts = {}
for m in re.finditer(r'const (\w+) = Dimension\.base\("([^"]+)"\)', allsrc):
    consts[m.group(1)] = D({m.group(2): 1})
dims_src = dict(re.findall(r'impl QuantityKind for (\w+) \{.*?(?:const )?dimension -> Dimension = ([^\n]+)', allsrc, re.S))
dims = {}
def ev(name, seen=()):
    if name in dims: return dims[name]
    e = dims_src[name]
    e = re.sub(r'(\w+)\(\)\.dimension', lambda m: f'ev("{m.group(1)}")', e)
    e = e.replace('Dimension.one', 'D()')
    dims[name] = eval(e, {'D': D, 'ev': ev, **consts})
    return dims[name]
for k in dims_src: ev(k)
laws = []
for f, s in src.items():
    for m in re.finditer(r'impl (ProductKind|QuotientKind)<(\w+)> for (\w+) \{\s*type Output = (\w+)(?:\s*\n\s*\w+\(_ \w+: (\w+)\) -> (\w+))?', s):
        t, r, l, o, p, ret = m.groups()
        laws.append((t, l, r, o, f.split('/')[-1]))
        if p is not None and (p != r or ret != o):
            errors.append(f"WITNESS MISMATCH {f} {m.group(0).splitlines()[0]} {p} {ret}")
    for m in re.finditer(r'impl QuantityKind for (\w+)\s*\{(.*?)^\}', s, re.S | re.M):
        kind, body = m.groups()
        canonical = re.search(
            rf'\bconst\s+Self\.canonical\s*->\s*{re.escape(kind)}\s*=\s*{re.escape(kind)}\(\)',
            body,
        )
        if canonical is None:
            errors.append(f"MISSING CANONICAL {f} {kind}")
print("kinds", len(dims), "law impls", len(laws), collections.Counter(t for t, *_ in laws))
if not dims:
    errors.append(f"NO KIND DIMENSIONS: {root}/src/standard/kinds.telos")
if not laws:
    errors.append(f"NO KIND LAWS: {root}/src/standard/kinds.telos")
if len(sys.argv) == 2:
    validation_file = root + '/src/standard/validation.telos'
    try:
        validation_src = open(validation_file).read()
    except OSError:
        validation_src = None
        errors.append(f"MISSING VALIDATION FILE: {validation_file}")
    if validation_src is not None:
        entry_re = re.compile(
            r'if\s+not\s*\(\s*(\w+)\(\)\.dimension\s*([*/])\s*'
            r'(\w+)\(\)\.dimension\s*\)\.equivalent\(\s*'
            r'(\w+)\(\)\.dimension\s*\)\s*\{\s*'
            r'throw\s+InvalidSemanticLawError\.new\("([^"]*)"\)\s*\}'
        )
        entries = [
            (operator, left, right, output, message)
            for left, operator, right, output, message in entry_re.findall(validation_src)
        ]
        print("validator entries", len(entries))
        conditions = len(re.findall(r'\bif\s+not\s*\(', validation_src))
        throws = len(re.findall(r'\bthrow\s+InvalidSemanticLawError\.new\s*\(', validation_src))
        if len(entries) != conditions or len(entries) != throws:
            errors.append(
                f"MALFORMED VALIDATION ENTRIES: parsed {len(entries)} of "
                f"{conditions} conditions and {throws} law-error throws"
            )
        expected_entries = collections.Counter()
        for kind, left, right, output, _ in laws:
            operator = '*' if kind == 'ProductKind' else '/'
            expected_entries[(operator, left, right, output, f"{left} {operator} {right} != {output}")] += 1
        actual_entries = collections.Counter(entries)
        for (operator, left, right, output, _), count in (expected_entries - actual_entries).items():
            errors.append(f"MISSING VALIDATION: {left} {operator} {right} -> {output} ({count})")
        for (operator, left, right, output, _), count in (actual_entries - expected_entries).items():
            errors.append(f"UNEXPECTED VALIDATION: {left} {operator} {right} -> {output} ({count})")
for t, l, r, o, f in laws:
    exp = dims[l] * dims[r] if t == 'ProductKind' else dims[l] / dims[r]
    if exp != dims[o]: errors.append(f"INVALID {t} {l} {r} {o} {f}")
prod = {(l, r): o for t, l, r, o, f in laws if t == 'ProductKind'}
quot = {(l, r): o for t, l, r, o, f in laws if t == 'QuotientKind'}
triples = set()
for (l, r), o in prod.items(): triples.add((o, frozenset([l, r]) if l != r else frozenset([l])))
for (c, d), o in quot.items(): triples.add((c, frozenset([d, o]) if d != o else frozenset([d])))
print("unordered product triples", len(triples))
missing = []
for o, fs in sorted(triples, key=lambda x: (x[0], sorted(x[1]))):
    a = sorted(fs); a, b = (a[0], a[-1])
    for need in [('P', a, b, o), ('P', b, a, o), ('Q', o, a, b), ('Q', o, b, a)]:
        k, x, y, z = need
        table = prod if k == 'P' else quot
        if table.get((x, y)) != z: missing.append(need)
print("missing directions", len(missing))
for m in missing: errors.append(f"MISSING DIRECTION {m}")
for error in errors: print(error)
if errors: sys.exit(1)

if len(sys.argv) > 2:
    if sys.argv[2] == "--validator":
        val = ["type ValidateKindLaws: Bool {"]
        for t, l, r, o, f in laws:
            op = "*" if t == 'ProductKind' else "/"
            val.append(f"  if not ({l}().dimension {op} {r}().dimension).equivalent({o}().dimension) {{")
            val.append(f'    throw InvalidSemanticLawError.new("{l} {op} {r} != {o}")')
            val.append("  }")
        val.append("  true")
        val.append("}")
        val.append("")
        val.append("const kindLawsValid: Bool = ValidateKindLaws<>")
        print("\n".join(val))
        sys.exit(0)

    rows = sorted({(o, tuple(sorted(fs)) if len(fs) == 2 else (next(iter(fs)),) * 2) for o, fs in triples})
    kinds = sorted(dims)
    out = ["trait ProductKind<Rhs> { type Output }", "trait QuotientKind<Rhs> { type Output }", ""]
    out += [f"data {k}()" for k in kinds] + [""]
    out.append("type KindProduct<A: Type, B: Type>: Type {")
    for o, (a, b) in rows:
        out.append(f"  if Equivalent<A, {a}> {{ if Equivalent<B, {b}> {{ return {o} }} }}")
        if a != b:
            out.append(f"  if Equivalent<A, {b}> {{ if Equivalent<B, {a}> {{ return {o} }} }}")
    out.append("  if Conforms<A, ProductKind<B>> { return (<A as ProductKind<B>>::Output) }")
    out.append("  if Conforms<B, ProductKind<A>> { return (<B as ProductKind<A>>::Output) }")
    out.append('  throw Error.new("MissingKindLaw.product")')
    out.append("}")
    out.append("")
    out.append("type KindQuotient<C: Type, D: Type>: Type {")
    for o, (a, b) in rows:
        out.append(f"  if Equivalent<C, {o}> {{ if Equivalent<D, {a}> {{ return {b} }} }}")
        if a != b:
            out.append(f"  if Equivalent<C, {o}> {{ if Equivalent<D, {b}> {{ return {a} }} }}")
    out.append("  if Conforms<C, QuotientKind<D>> { return (<C as QuotientKind<D>>::Output) }")
    out.append('  throw Error.new("MissingKindLaw.quotient")')
    out.append("}")
    open(sys.argv[2], "w").write("\n".join(out) + "\n")
    print("rows", len(rows), "wrote", sys.argv[2])
