#!/usr/bin/env python3
"""Measure diagnostic fan-out before inlay refresh in a temporary workspace."""

from __future__ import annotations

import hashlib
import importlib.util
import json
import sys
import tempfile
import time
from pathlib import Path


ROOT = Path.cwd()
DRIVER = ROOT / "docs/workflow/logs/opt/results/ide-inference-2026-12-13/hints.py"
SPEC = importlib.util.spec_from_file_location("hint_driver", DRIVER)
assert SPEC is not None and SPEC.loader is not None
hint_driver = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(hint_driver)


class TraceClient(hint_driver.Client):
    def receive(self):
        received_at, message = self.messages.get(timeout=30)
        if message is None:
            raise RuntimeError("server EOF")
        method = message.get("method")
        params = message.get("params", {})
        if "id" in message and method:
            self.send(id=message["id"], result=None)
        if method == "telos/analysisLog":
            self.events.append((received_at, params["event"], params.get("epoch")))
        elif method == "workspace/inlayHint/refresh":
            self.events.append((received_at, "refresh", None))
        elif method == "textDocument/publishDiagnostics":
            self.events.append(
                (
                    received_at,
                    "diagnostics",
                    {
                        "uri": params.get("uri"),
                        "version": params.get("version"),
                        "count": len(params.get("diagnostics", [])),
                        "codes": sorted(
                            {
                                str(item.get("code"))
                                for item in params.get("diagnostics", [])
                                if item.get("code") is not None
                            }
                        ),
                    },
                )
            )
        elif method == "window/logMessage" and params.get("type") == 1:
            self.events.append((received_at, "error", params.get("message", "")[:300]))
        return received_at, message


def sha(text: str) -> str:
    return hashlib.sha256(text.encode()).hexdigest()


def make_sources(root: Path, document_count: int, calls_per_consumer: int):
    marker = root / ".telos"
    marker.write_text("expose .provider\n", encoding="utf-8")
    provider = root / "provider.telos"
    provider_text = "class Provider { value() -> Int { 1 } }\nexport Provider\n"
    provider.write_text(provider_text, encoding="utf-8")
    documents = [(provider, provider_text)]
    for index in range(document_count - 1):
        methods = "\n".join(
            f"  read{call}(_ provider: Provider) -> Int {{ provider.value() }}"
            for call in range(calls_per_consumer)
        )
        text = (
            "from .provider import Provider\n"
            f"class Consumer{index} {{\n{methods}\n}}\n"
            f"export Consumer{index}\n"
        )
        path = root / f"consumer{index}.telos"
        path.write_text(text, encoding="utf-8")
        documents.append((path, text))
    return marker, documents, provider


def exact_source(client: TraceClient, uri: str, text: str, deadline: float):
    while time.monotonic() < deadline:
        _, exact = client.call("telos/exactSourcePublished", {"uri": uri, "text": text})
        if exact:
            return True
        time.sleep(0.05)
    return False


def run_case(binary: Path, document_count: int, calls_per_consumer: int):
    output = {
        "open_documents": document_count,
        "calls_per_consumer": calls_per_consumer,
        "change": "change Provider.value from Int to String",
    }
    with tempfile.TemporaryDirectory(prefix="telos-hint-fanout-") as tmp:
        root = Path(tmp).resolve()
        marker, documents, provider = make_sources(root, document_count, calls_per_consumer)
        output["source_sha256"] = {
            ".telos": sha(marker.read_text(encoding="utf-8")),
            **{str(path.relative_to(root)): sha(text) for path, text in documents},
        }
        output["workspace_sha256"] = sha(
            json.dumps(output["source_sha256"], sort_keys=True)
        )
        stderr_path = Path(sys.argv[2]).with_name(f"fanout-{document_count}.stderr.txt")
        with stderr_path.open("wb") as stderr:
            client = TraceClient(binary, stderr)
            try:
                _, response = client.call(
                    "initialize",
                    {
                        "processId": None,
                        "rootUri": root.as_uri(),
                        "capabilities": {
                            "workspace": {"inlayHint": {"refreshSupport": True}}
                        },
                        "initializationOptions": {
                            "analysis": {"mode": "local"},
                            "inlayHints": {"types": "stable", "suppressObvious": True},
                        },
                    },
                )
                output["hint_capability"] = bool(response["capabilities"].get("inlayHintProvider"))
                client.send(method="initialized", params={})
                for version, (path, text) in enumerate(documents, start=1):
                    client.send(
                        method="textDocument/didOpen",
                        params={
                            "textDocument": {
                                "uri": path.as_uri(),
                                "version": version,
                                "languageId": "telos",
                                "text": text,
                            }
                        },
                    )
                deadline = time.monotonic() + 60
                initial_exact = {
                    path.as_uri(): exact_source(client, path.as_uri(), text, deadline)
                    for path, text in documents
                }
                output["initial_sources_exact"] = all(initial_exact.values())
                output["initial_exact_by_uri"] = initial_exact
                time.sleep(0.25)
                client.events.clear()

                changed_text = 'class Provider { value() -> String { "changed" } }\nexport Provider\n'
                revision = document_count + 1
                edit_started = client.send(
                    method="textDocument/didChange",
                    params={
                        "textDocument": {"uri": provider.as_uri(), "version": revision},
                        "contentChanges": [{"text": changed_text}],
                    },
                )
                deadline = time.monotonic() + 45
                while time.monotonic() < deadline:
                    client.receive()
                    if any(event == "refresh" and stamp >= edit_started for stamp, event, _ in client.events):
                        break
                refreshes = [stamp for stamp, event, _ in client.events if event == "refresh" and stamp >= edit_started]
                measurement_end = refreshes[0] if refreshes else float("inf")
                if refreshes:
                    output["refresh_received"] = True
                    output["refresh_ms"] = (refreshes[0] - edit_started) / 1e6
                    output["edited_source_exact"] = exact_source(
                        client, provider.as_uri(), changed_text, time.monotonic() + 30
                    )
                else:
                    output["refresh_received"] = False
                output["events"] = [
                    {
                        "ms": round((stamp - edit_started) / 1e6, 3),
                        "kind": event,
                        "info": info,
                    }
                    for stamp, event, info in client.events
                ]
                output["diagnostic_messages"] = sum(
                    event == "diagnostics" and edit_started <= stamp <= measurement_end
                    for stamp, event, _ in client.events
                )
                output["diagnostic_items"] = sum(
                    info.get("count", 0)
                    for stamp, event, info in client.events
                    if event == "diagnostics" and edit_started <= stamp <= measurement_end
                )
                output["consumer_diagnostic_messages"] = sum(
                    event == "diagnostics"
                    and edit_started <= stamp <= measurement_end
                    and info.get("uri", "").endswith(tuple(f"consumer{i}.telos" for i in range(document_count - 1)))
                    for stamp, event, info in client.events
                )
                output["returncode_before_shutdown"] = client.p.poll()
                client.call("shutdown", None)
                client.send(method="exit")
            except Exception as exc:
                output["failure"] = repr(exc)
            finally:
                output["last_events"] = [
                    {"kind": event, "info": info} for _, event, info in client.events[-24:]
                ]
                client.close()
                output["returncode"] = client.p.returncode
        if stderr_path.exists() and stderr_path.stat().st_size == 0:
            stderr_path.unlink()
    return output


def main():
    binary = Path(sys.argv[1]).resolve()
    output_path = Path(sys.argv[2]).resolve()
    records = {
        "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
        "cases": [
            run_case(binary, 1, 0),
            run_case(binary, 5, 1),
            run_case(binary, 20, 5),
        ],
    }
    output_path.write_text(json.dumps(records, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(records, indent=2))


if __name__ == "__main__":
    main()
