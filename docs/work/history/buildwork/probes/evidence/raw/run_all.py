import json, os, subprocess, sys, time, shutil
S = os.environ["S"]
BIN = "/Users/altunhasanli/telos-lang/telos/target/debug/telos"
U = S + "/universe.telosc"
blocks = json.load(open(S + "/blocks.json"))
only = sys.argv[1:]  # optional key filter prefixes
res_path = S + "/results.json"
results = json.load(open(res_path)) if os.path.exists(res_path) else {}

def run(cmd, cwd, timeout=180):
    t0 = time.time()
    try:
        p = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=timeout)
        return {"exit": p.returncode, "stdout": p.stdout, "stderr": p.stderr, "secs": round(time.time()-t0,1)}
    except subprocess.TimeoutExpired as e:
        return {"exit": "TIMEOUT", "stdout": (e.stdout or b"").decode() if isinstance(e.stdout, bytes) else (e.stdout or ""), "stderr": "", "secs": timeout}

for b in blocks:
    if b["multi"]:
        continue
    if only and not any(b["key"].startswith(o) for o in only):
        continue
    if b["key"] in results:
        continue
    d = f"{S}/pkg/{b['key']}"
    shutil.rmtree(d, ignore_errors=True)
    os.makedirs(d)
    open(f"{d}/.telos","w").write("")
    open(f"{d}/main.telos", "w", encoding="utf-8").write(b["src"])
    common = ["--package-root", d, "--name", "probe", "--version", "0.1.0", "--entry", "main", "--universe", U]
    rec = {"file": b["file"], "probe": b["probe"], "title": b["title"], "gate": b["gate"], "n": b["n"], "line": b["line"], "src": b["src"]}
    rec["check"] = run([BIN, "check"] + common + ["--color", "never", "--plain"], d)
    if rec["check"]["exit"] == 0:
        rec["build"] = run([BIN, "compile"] + common + ["--output", f"{d}/out.telosc", "--state", f"{d}/state", "--color", "never", "--plain"], d)
        if rec["build"]["exit"] == 0:
            rec["run"] = run([BIN, "run", "--universe", U, f"{d}/out.telosc", "--color", "never", "--plain"], d)
    results[b["key"]] = rec
    json.dump(results, open(res_path, "w"), indent=1)
    print(b["key"], "check=", rec["check"]["exit"], "run=", rec.get("run", {}).get("exit"), flush=True)
