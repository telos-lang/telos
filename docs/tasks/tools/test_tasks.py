#!/usr/bin/env python3
"""Exercise ticket lifecycle in isolated temporary storage, not the repository."""
import argparse
import contextlib
import importlib.util
import io
import sys
import tempfile
from pathlib import Path

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("task_tool", Path(__file__).with_name("tasks.py"))
tool = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tool)

def invoke(args):
    old = sys.argv
    sys.argv = ["tasks.py", *args]
    try:
        with contextlib.redirect_stdout(io.StringIO()) as out:
            tool.main()
        return out.getvalue()
    finally:
        sys.argv = old

def fails(args, fragment):
    try:
        invoke(args)
    except SystemExit as e:
        assert fragment in str(e), str(e)
    else:
        raise AssertionError(f"unexpected success: {args}")

with tempfile.TemporaryDirectory(prefix="telos-tasks-test-") as tmp:
    tool.ROOT = Path(tmp)
    tool.WORK = tool.ROOT / "docs/tasks"
    tool.WORK.mkdir(parents=True)
    cmd = ["new", "--area", "semantic", "--title", "Isolated lifecycle probe",
           "--acceptance", "Reproduce one test"]
    invoke(cmd)
    row = tool.load()[0]
    assert row["id"] == "TASK-0001" and row["status"] == "needs-triage"
    assert tool.folder(row).is_dir()
    invoke(["validate"])
    invoke(["index", "--check"])
    fails(["status", row["id"], "done", "--note", "No evidence"], "requires --evidence")
    invoke(["status", row["id"], "ready", "--note", "Scope established"])
    invoke(["status", row["id"], "in-progress", "--note", "Running isolated action"])
    evidence = tool.folder(row)/"evidence.txt"
    evidence.write_text("Synthetic smoke-test evidence, not a Telos result.\n")
    invoke(["status", row["id"], "done", "--note", "Completed synthetic case",
            "--evidence", str(evidence.relative_to(tool.ROOT))])
    assert tool.load()[0]["resolution"]["kind"] == "done"
    assert "in-progress → done" in (tool.folder(row)/"LOG.md").read_text()
    invoke(["status", row["id"], "needs-triage", "--note", "Synthetic reopen"])
    assert tool.load()[0]["resolution"] is None
    invoke(cmd)
    assert {t["id"] for t in tool.load()} == {"TASK-0001", "TASK-0002"}
    fails(["status", "TASK-0001", "superseded", "--note", "Duplicate"], "requires --superseded-by")
    invoke(["status", "TASK-0002", "superseded", "--note", "Same synthetic scope",
            "--superseded-by", "TASK-0001"])
    assert tool.one(tool.load(),"TASK-0002")["resolution"]["ticket"] == "TASK-0001"
    invoke(["validate"])
    invoke(["index", "--check"])
    (tool.WORK/".mutation-lock").mkdir()
    fails(cmd, "another ticket mutation")
    (tool.WORK/".mutation-lock").rmdir()
    assert len(tool.load()) == 2
print("PASS: isolated creation, index, validation, status transitions, evidence guard, reopen, supersession, ID allocation and lock")
