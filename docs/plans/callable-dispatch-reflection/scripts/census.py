#!/usr/bin/env python3
"""Read-only repo census; writes review aids inside this plan only."""
import csv, hashlib, pathlib, re, subprocess, sys
plan = pathlib.Path(sys.argv[1] if len(sys.argv)>1 else ".").resolve()
root = pathlib.Path(subprocess.check_output(["git","-C",str(plan),"rev-parse","--show-toplevel"],text=True).strip())
spec = root/"docs/spec/lang"
e = plan/"evidence"
e.mkdir(exist_ok=True)
paths = sorted([p for d in ("dispatch","callables","reflection") for p in (spec/d).glob("*.md")] + [spec/"typing/type-values.md",spec/"typing/static-evaluation.md",spec/"objects/source-declarations.md",spec/"diagnostic/method-acquisition-errors.md"])
decl = re.compile(r"^\s*(?:(?:export|public|internal|private|const|native|intrinsic|primitive|abstract|base|final|sealed|open|static)\s+)*(class|data|enum|trait|type)\s+([A-Z][A-Za-z0-9_]*)\b")
rule = re.compile(r"\*\*([A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+)\b|^\|\s*([A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+)\s*\|")
source = {}
def tsv(name, header, rows):
    with (e/name).open("w",newline="") as f:
        w=csv.writer(f,delimiter="\t"); w.writerow(header); w.writerows(rows)
for p in sorted((root/"packages/universe/src").rglob("*.telos")):
    for i,l in enumerate(p.read_text(errors="replace").splitlines(),1):
        m=decl.match(l)
        if m: source.setdefault(m[2],[]).append((str(p.relative_to(root)),i,m[1],l.strip()))
tsv("source-declarations.tsv",["name","path","line","kind","source"],[(n,*v) for n,vs in sorted(source.items()) for v in vs])
types=[]; rules=[]; out=["# Spec API excerpts (generated review aid)\n","Only relevant fenced blocks; prose requirements remain normative.\n"]
for p in paths:
    if not p.exists(): continue
    rel=str(p.relative_to(root)); lines=p.read_text().splitlines(); fence=False; block=[]; start=0; heading=""
    out.append(f"\n## {rel}\n")
    for i,l in enumerate(lines,1):
        if l.startswith("##"): heading=l.strip()
        for m in rule.finditer(l): rules.append((m[1] or m[2],rel,i,heading,l.strip()))
        if l.startswith("```"):
            if not fence: fence=True; start=i; block=[]
            else:
                fence=False
                if any(decl.match(x) for x in block) or re.search(r"\b(?:Family|Method|Behavior|Message|Protocol|Selector|Descriptor|Invocation|Proxy|TypeForm|Closure|Function)\b","\n".join(block)):
                    out.extend([f"\nLines {start}–{i}:\n","```telos","\n".join(block),"```"])
            continue
        if fence:
            block.append(l); m=decl.match(l)
            if m: types.append((m[2],m[1],rel,i,heading,"; ".join(f"{x[0]}:{x[1]}" for x in source.get(m[2],[])) or "NO NAME MATCH","review required"))
tsv("type-register.tsv",["name","kind","spec","line","section","source-name-match","disposition"],types)
tsv("rule-register.tsv",["rule","spec","line","section","text"],rules)
(e/"spec-api-excerpts.md").write_text("\n".join(out)+"\n")
tsv("spec-hashes.tsv",["path","sha256"],[(str(p.relative_to(root)),hashlib.sha256(p.read_bytes()).hexdigest()) for p in paths if p.exists()])
print(f"{len(paths)} spec files; {len(types)} declaration occurrences; {len(rules)} rule occurrences; {sum(map(len,source.values()))} Universe source declaration occurrences")
