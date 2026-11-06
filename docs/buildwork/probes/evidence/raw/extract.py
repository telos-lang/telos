import re, os, glob, json
PROBES = "/Users/altunhasanli/telos-lang/telos/docs/buildwork/probes"
OUT = os.environ["S"] + "/probes"
blocks = []
for md in sorted(glob.glob(PROBES + "/*.md")):
    base = os.path.basename(md)
    if base == "README.md":
        continue
    lines = open(md, encoding="utf-8").read().split("\n")
    heading, gate, title = None, None, None
    i = 0
    n = 0
    while i < len(lines):
        ln = lines[i]
        m = re.match(r"^### (\S+?)\. (.*)$", ln)
        if m:
            heading, title, gate = m.group(1), m.group(2), None
            n = 0
        g = re.match(r"^- \*\*Gate:\*\* (.*)$", ln)
        if g:
            gate = g.group(1)
        if ln.strip() == "```telos":
            j = i + 1
            body = []
            while j < len(lines) and lines[j].strip() != "```":
                body.append(lines[j]); j += 1
            n += 1
            key = f"{base[:2]}_{heading}_{n}" if heading else f"{base[:2]}_pre_{n}"
            blocks.append({"file": base, "probe": heading, "title": title, "gate": gate,
                           "n": n, "key": key, "src": "\n".join(body) + "\n",
                           "line": i + 1, "multi": body[:1] == ["// module a"] or body[:1] == ["// module b"]})
            i = j
        i += 1
for b in blocks:
    with open(f"{OUT}/{b['key']}.telos", "w", encoding="utf-8") as f:
        f.write(b["src"])
json.dump(blocks, open(os.environ["S"] + "/blocks.json", "w"), indent=1)
print(len(blocks), "blocks")
from collections import Counter
print(Counter(b["file"] for b in blocks))
