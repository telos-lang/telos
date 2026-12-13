"""Run from the optimization checkout. Measure the server protocol, excluding editor paint."""

import argparse
import hashlib
import json
import os
import pathlib
import queue
import resource
import subprocess
import sys
import tempfile
import threading
import time

Path = pathlib.Path
repo = Path.cwd()
sys.path.insert(0, str(repo / "scripts"))
from archon_check_benchmark import copy_package_closure

clock = time.perf_counter_ns


def digest(text):
    return hashlib.sha256(text).hexdigest()


def fixture(root, name):
    if name in ("leaf", "siblings", "import"):
        (root / ".telos").write_text("")
        path = root / "leaf.telos"
        prelude = (
            "from universe.diagnostic import ArgumentError\n"
            if name == "import"
            else ""
        )
        siblings = ""
        if name == "siblings":
            siblings = "".join(
                f"  method{i}(_ x: Int) -> Int {{\n    let y = x + {i}\n    y\n  }}\n"
                for i in range(64)
            )
        path.write_text(
            prelude
            + "class Leaf {\n  sample(_ a: Int) -> Int {\n    a\n  }\n"
            + siblings
            + "}\n"
        )
        return root, path, "    a\n", "a"
    if name == "rational":
        (root / ".telos").write_text("")
        path = root / "rational.telos"
        path.write_bytes(
            (repo / "packages/measure/src/exact/rational.telos").read_bytes()
        )
        return root, path, "    let mut x = if a < 0", "a"
    project, file, anchor, var = {
        "ecom": (
            "examples/ecom",
            "manufacturing.telos",
            "  match node {",
            "multiplier",
        ),
        "semver": (
            "packages/semver",
            "version/version.telos",
            "    if major < 0 or minor < 0 or patch < 0 {",
            "major",
        ),
        "measure": (
            "packages/measure",
            "exact/rational.telos",
            "    let mut x = if a < 0",
            "a",
        ),
    }[name.removesuffix("-src")]
    copy_package_closure(
        repo, root, project + "/Archon.toml", set(), include_state=False
    )
    workspace = root / project / "src" if name.endswith("-src") else root / project
    return workspace, root / project / "src" / file, anchor, var


class Client:
    def __init__(self, binary, err):
        env = {
            k: v
            for k, v in os.environ.items()
            if not k.startswith(("TELOS_", "ARCHON_"))
        }
        env["RUST_MIN_STACK"] = "33554432"
        self.p = subprocess.Popen(
            [binary], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err, env=env
        )
        self.messages = queue.Queue()
        self.sequence = 0
        self.events = []
        self.start = clock()
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        f = self.p.stdout
        try:
            while True:
                headers = {}
                while (line := f.readline()) != b"\r\n":
                    if not line:
                        return
                    name, value = line.split(b":", 1)
                    headers[name.lower()] = value
                body = json.loads(f.read(int(headers[b"content-length"])))
                self.messages.put((clock(), body))
        finally:
            self.messages.put((clock(), None))

    def send(self, **message):
        body = json.dumps(
            dict(jsonrpc="2.0", **message), separators=(",", ":")
        ).encode()
        stamp = clock()
        self.p.stdin.write(f"Content-Length: {len(body)}\r\n\r\n".encode() + body)
        self.p.stdin.flush()
        return stamp

    def receive(self):
        ns, msg = self.messages.get(timeout=30)
        if msg is None:
            raise RuntimeError("server EOF")
        method = msg.get("method")
        params = msg.get("params", {})
        if "id" in msg and method:
            self.send(id=msg["id"], result=None)
        if method == "telos/analysisLog":
            self.events.append((ns, params["event"], params.get("epoch")))
        elif method == "workspace/inlayHint/refresh":
            self.events.append((ns, "refresh", None))
        elif method == "window/logMessage" and params.get("type") == 1:
            self.events.append((ns, "error", params.get("message", "")[:240]))
        elif method == "textDocument/publishDiagnostics":
            self.events.append(
                (ns, "diagnostics", [params.get("version"), len(params["diagnostics"])])
            )
        return ns, msg

    def call(self, method, params):
        self.sequence += 1
        self.send(
            id=self.sequence,
            method=method,
            **({"params": params} if params is not None else {}),
        )
        while True:
            ns, msg = self.receive()
            if "method" not in msg and msg.get("id") == self.sequence:
                if "error" in msg:
                    raise RuntimeError(msg["error"])
                return ns, msg["result"]

    def close(self):
        self.p.stdin.close()
        try:
            self.p.wait(5)
        except subprocess.TimeoutExpired:
            self.p.kill()
            self.p.wait()


def run(args, record):
    with (
        tempfile.TemporaryDirectory(prefix="telos-hint-") as tmp,
        args.out.with_suffix(".stderr.txt").open("xb") as err,
    ):
        root = Path(tmp).resolve()
        workspace, path, anchor, var = fixture(root, args.package)
        uri = path.as_uri()
        original = path.read_text()
        indent = anchor[: len(anchor) - len(anchor.lstrip())]
        prefix = indent + "let hintValue"
        line = original[: original.index(anchor)].count("\n")
        position = {"line": line, "character": len(prefix)}
        record["fixture"] = {
            "path": str(path.relative_to(root)),
            "file_sha": digest(original.encode()),
            "position": position,
        }
        record["inventory"] = digest(
            json.dumps(
                {
                    str(p.relative_to(root)): digest(p.read_bytes())
                    for p in sorted(root.rglob("*"))
                    if p.is_file()
                },
                sort_keys=True,
            ).encode()
        )

        def source(op, number):
            return original.replace(
                anchor, f"{prefix} = {var} {op} {number}\n" + anchor, 1
            )

        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        client = Client(args.binary, err)
        print("pid", client.p.pid, flush=True)
        try:
            _, init = client.call(
                "initialize",
                {
                    "processId": None,
                    "rootUri": workspace.as_uri(),
                    "capabilities": {
                        "workspace": {"inlayHint": {"refreshSupport": True}}
                    },
                    "initializationOptions": {
                        "analysis": {"mode": "local"},
                        "inlayHints": {"types": "stable", "suppressObvious": True},
                    },
                },
            )
            assert init["capabilities"]["inlayHintProvider"]
            client.send(method="initialized", params={})
            version = 0
            for i in range(args.rounds + 2):
                phase = (
                    "open" if i == 0 else ("burst" if i == args.rounds + 1 else "edit")
                )
                trial = {"phase": phase, "index": i}
                record["samples"].append(trial)
                client.events = []
                expected = ": Bool" if i % 2 else ": Int"
                count = 10 if phase == "burst" else 1
                for step in range(count):
                    version += 1
                    op = "<" if (i + (count - 1 - step)) % 2 else "+"
                    text = source(op, version)
                    doc = {"uri": uri, "version": version}
                    if i == 0:
                        start = client.send(
                            method="textDocument/didOpen",
                            params={
                                "textDocument": dict(doc, languageId="telos", text=text)
                            },
                        )
                    else:
                        start = client.send(
                            method="textDocument/didChange",
                            params={
                                "textDocument": doc,
                                "contentChanges": [{"text": text}],
                            },
                        )
                    if step < count - 1:
                        time.sleep(0.005)
                trial.update(
                    version=version, expected=expected, text_sha=digest(text.encode())
                )
                requested = set()
                while clock() - start < 30_000_000_000:
                    refresh = next(
                        (
                            ns
                            for ns, event, _ in client.events
                            if event == "refresh"
                            and ns >= start
                            and ns not in requested
                        ),
                        None,
                    )
                    if refresh is None:
                        client.receive()
                        continue
                    requested.add(refresh)
                    end, hints = client.call(
                        "textDocument/inlayHint",
                        {
                            "textDocument": {"uri": uri},
                            "range": {
                                "start": {"line": line, "character": 0},
                                "end": {"line": line + 1, "character": 0},
                            },
                        },
                    )
                    _, exact = client.call(
                        "telos/exactSourcePublished", {"uri": uri, "text": text}
                    )
                    if not exact:
                        continue
                    labels = [
                        h["label"] for h in hints or [] if h["position"] == position
                    ]
                    if labels != [expected]:
                        raise AssertionError((expected, position, hints))
                    trial.update(
                        label=labels[0],
                        wall_ms=(end - start) / 1e6,
                        refresh_ms=(refresh - start) / 1e6,
                        after_refresh_ms=(end - refresh) / 1e6,
                    )
                    break
                assert "label" in trial, trial
                trial["events"] = [
                    (round((ns - start) / 1e6, 3), event, info)
                    for ns, event, info in client.events
                ]
                print(args.package, i, expected, round(trial["wall_ms"], 2), flush=True)
            client.call("shutdown", None)
            client.send(method="exit")
            record["completed"] = True
        finally:
            record["last_events"] = [(event, info) for _, event, info in client.events][
                -18:
            ]
            client.close()
            after = resource.getrusage(resource.RUSAGE_CHILDREN)
            record["process_cpu_s"] = (after.ru_utime - before.ru_utime) + (
                after.ru_stime - before.ru_stime
            )
            record["returncode"] = client.p.returncode
            if not err.tell():
                args.out.with_suffix(".stderr.txt").unlink()


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("binary", type=Path)
    p.add_argument(
        "package",
        choices=[
            "leaf",
            "siblings",
            "rational",
            "import",
            "ecom",
            "measure",
            "ecom-src",
            "measure-src",
            "semver",
            "semver-src",
        ],
    )
    p.add_argument("out", type=Path)
    p.add_argument("--rounds", type=int, default=16)
    a = p.parse_args()
    data = {
        "binary": digest(a.binary.read_bytes()),
        "package": a.package,
        "completed": False,
        "samples": [],
    }
    with a.out.open("x") as f:
        try:
            run(a, data)
        except Exception as exc:
            data["failure"] = repr(exc)
            raise
        finally:
            json.dump(data, f, indent=2)
            f.write("\n")
