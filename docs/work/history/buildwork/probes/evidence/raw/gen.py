import json, os, re, glob
S = os.environ["S"]
OUTDIR = "/Users/altunhasanli/telos-lang/telos/docs/buildwork/probes/evidence"
os.makedirs(OUTDIR, exist_ok=True)
blocks = [b for b in json.load(open(S + "/blocks.json")) if b["multi"]]
results = {}
for rf in ["results.json", "results2.json", "rowresults.json", "nwresults.json", "nwresults2.json"]:
    if os.path.exists(S + "/" + rf):
        results.update(json.load(open(S + "/" + rf)))
ROWMAP = {"LS01": "04-lane-subtyping.md", "LS02": "04-lane-subtyping.md", "LS03": "04-lane-subtyping.md",
          "LS04": "04-lane-subtyping.md", "TP01": "03-tuple-and-pack.md", "NV04": "08-never-and-unit.md",
          "II04": "10-iteration-and-indexing.md"}
SUPERSEDED = {k for k in results if re.match(r"^TP01-\d\d$", k) and (k + "_nw") in results}
for k, rec in results.items():
    if k in SUPERSEDED:
        continue
    base = dict(rec)
    base.pop("check", None); base.pop("build", None); base.pop("run", None)
    base["key"] = k
    if k[:4] in ROWMAP:
        base["file"] = ROWMAP[k[:4]]
        base["title"] = "[row] " + base["title"].replace("[row] ", "")
    if base.get("multi") is None:
        base["multi"] = False
    if base.get("n") is None:
        base["n"] = 0
    if base.get("line") is None:
        base["line"] = 0
    if k.endswith("_nw") or k.endswith("_nw2") or k.endswith("_nw") :
        base["title"] = base["title"] if "[variant" in base["title"] else base["title"] + " [variant: C.new() replaced by C()]"
    if k.endswith("_nw") and "[variant" not in base["title"]:
        pass
    blocks.append(base)
# keep only one entry per key
seen = set(); uniq = []
for b in blocks:
    if b["key"] in seen: continue
    seen.add(b["key"]); uniq.append(b)
blocks = uniq
COMMIT = "575b7e6ad"
def codes(text):
    return [m for m in re.findall(r"^(?:error|warning|note)\[([^\]]+)\]", text, re.M)]

def first_msg(text):
    for ln in text.split("\n"):
        if ln.startswith("error") or ln.startswith("warning"):
            return ln.strip()
    return ""

SCRATCH = S + "/"
def clean(s):
    return s.replace(SCRATCH, "<scratch>/")

def spec_section(fname, probe):
    if not probe or probe.startswith("pre"):
        return None
    text = open("/Users/altunhasanli/telos-lang/telos/docs/buildwork/probes/" + fname, encoding="utf-8").read().split("\n")
    out, grab = [], False
    for ln in text:
        if ln.startswith("### "):
            if grab:
                break
            grab = ln.startswith("### " + probe + ". ")
        if grab:
            out.append(ln)
    return "\n".join(out).rstrip() + "\n" if out else None

def fence(s):
    s = s if s.endswith("\n") or s == "" else s + "\n"
    return "````text\n" + s + "````\n"

def summarize(key):
    r = results.get(key)
    if r is None:
        return None
    c = r["check"]
    out = {"check_exit": c["exit"], "check_codes": codes(c["stderr"]), "run_exit": None, "run_codes": [], "run_out": ""}
    if "run" in r:
        out["run_exit"] = r["run"]["exit"]
        out["run_codes"] = codes(r["run"]["stderr"])
        out["run_out"] = r["run"]["stdout"]
    elif "build" in r:
        out["run_exit"] = "build-failed:" + str(r["build"]["exit"])
    else:
        out["run_exit"] = "not-run (check failed)"
    return out

files = {}
for b in blocks:
    files.setdefault(b["file"], []).append(b)

for fname, bl in sorted(files.items()):
    stem = fname[:-3]
    analysis_path = f"{S}/analysis/{stem}.md"
    analysis = open(analysis_path, encoding="utf-8").read() if os.path.exists(analysis_path) else "_Analysis pending._\n"
    L = []
    L.append(f"# Evidence: {fname}\n")
    L.append(f"Source spec: `docs/buildwork/probes/{fname}` (probes run at commit `{COMMIT}`, worktree clean except the new `evidence/` directory).\n")
    L.append("## Method\n")
    L.append("- Binary: `target/debug/telos` built from `575b7e6ad` with `cargo build -p telos-cli --bin telos -j 2`.")
    L.append("- Universe: `telos universe ensure` into a scratch state dir (`artifacts` not touched), output `universe.telosc`, ~1m26s, once for all runs.")
    L.append("- Each fenced `telos` block is one package: `main.telos` (the block) plus an empty root `.telos` marker, entry `main`, name `probe`, version `0.1.0`.")
    L.append("- Check: `telos check --package-root D --name probe --version 0.1.0 --entry main --universe U --color never --plain`.")
    L.append("- Run (only when check exits 0): `telos compile ... --output out.telosc --state state`, then `telos run --universe U out.telosc`.")
    L.append("- Deviation from the README: the README names `telos dev check` / `telos dev run`. Those recompile the Universe from source on every call (about 2.5 minutes each, measured), so 170+ blocks were not feasible. The canonical artifact pipeline is used instead. `dev` was spot-checked on six probes (see `README.md` in this directory). Exit codes: 0 ok, 3 check errors, 70 internal/project error, 5 runtime error.")
    L.append("- Original `C.new()` forms fail on both paths with `does not understand 'new()'` (this build; `C()` works). Blocks that used `.new()` were also run as `_nw` variants, where `.new()` is replaced by `()`. Both results are listed; the `_nw` result is the usable one. Rows marked `_nw` are such variants.")
    L.append("- Probe-spec predictions are quoted in each probe below as written by the spec author. They are not results.\n")
    L.append("## Summary\n")
    L.append("| Probe | Gate | Block | Check exit | Diagnostic codes | Run exit | Run output (stdout) |")
    L.append("|---|---|---|---|---|---|---|")
    probes_order = []
    for b in bl:
        if b["probe"] not in probes_order:
            probes_order.append(b["probe"])
    for b in bl:
        if b["multi"]:
            L.append(f"| {b['probe']} | {b['gate']} | {b['key']} | not run | multi-module block | — | — |")
            continue
        s = summarize(b["key"])
        if s is None:
            L.append(f"| {b['probe']} | {b['gate']} | {b['key']} | not run | — | — | — |")
            continue
        out = s["run_out"].strip().replace("\n", " ⏎ ")[:200]
        L.append(f"| {b['probe']} | {b['gate']} | {b['key']} | {s['check_exit']} | {', '.join(dict.fromkeys(s['check_codes'])) or '—'} | {s['run_exit']} | {out or '—'} |")
    L.append("")
    L.append("## Analysis\n")
    L.append(analysis)
    L.append("## Per-probe evidence\n")
    seen_probe = set()
    for b in bl:
        if b["probe"] not in seen_probe and not b["multi"]:
            seen_probe.add(b["probe"])
            sec = spec_section(fname, b["probe"])
            if sec:
                L.append(f"<!-- spec section {b['probe']} -->\n")
                L.append("Spec text, verbatim from the probe file (predictions are the spec author's, not results):\n")
                L.append("<blockquote>\n\n" + "\n".join("> " + x if x else ">" for x in sec.split("\n")) + "\n</blockquote>\n")
        L.append(f"### {b['probe']} — {b['title']}\n")
        L.append(f"- Gate: {b['gate']}; block `{b['key']}` (spec line {b['line']}).")
        L.append("- Source (`main.telos`):\n")
        L.append("```telos\n" + b["src"] + "```\n")
        if b["multi"]:
            L.append("Not run: two-module probe. Gate is B(surfaces)/B(proto) and the feature is absent (see Notes).\n")
            continue
        r = results.get(b["key"])
        if r is None:
            L.append("Not run.\n")
            continue
        c = r["check"]
        L.append(f"- `telos check` exit {c['exit']} ({c['secs']}s).")
        L.append("- check stderr:\n")
        L.append(fence(clean(c["stderr"].rstrip("\n")) if c["stderr"].strip() else "(empty)"))
        if c["stdout"].strip():
            L.append("- check stdout:\n")
            L.append(fence(c["stdout"]))
        if "build" in r:
            L.append(f"- `telos compile` exit {r['build']['exit']}.")
        if "run" in r:
            rr = r["run"]
            L.append(f"- `telos run` exit {rr['exit']} ({rr['secs']}s).")
            L.append("- run stdout:\n")
            L.append(fence(clean(rr["stdout"]) if rr["stdout"].strip() else "(empty)"))
            if rr["stderr"].strip():
                L.append("- run stderr:\n")
                L.append(fence(clean(rr["stderr"])))
        L.append("")
    open(f"{OUTDIR}/{stem}.evidence.md", "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("wrote", stem)
