#!/usr/bin/env python3
"""Local, dependency-free ticket index and lifecycle manager."""
import argparse
import collections
import datetime
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
WORK = ROOT / "docs/tasks"
STATES = ("needs-triage", "ready", "in-progress", "blocked", "deferred",
          "done", "rejected", "superseded")
CLOSED = {"done", "rejected", "superseded"}
KINDS = ("bug", "failure", "investigation", "design", "feature", "probe", "maintenance")
AREAS = ("artifact", "compiler", "concurrency", "docs", "editor", "perf",
         "runtime", "semantic", "static-eval", "stdlib", "syntax", "toolchain",
         "verification")
SEVERITIES = ("critical", "blocker", "high", "major", "medium", "minor", "low", "unrated")
PRIORITIES = ("p0", "p1", "p2", "p3", "unranked")

def today():
    return datetime.date.today().isoformat()

def write(path, text):
    tmp = path.with_name(path.name + ".tmp")
    tmp.write_text(text, encoding="utf-8")
    tmp.replace(path)

def dump(path, obj):
    write(path, json.dumps(obj, indent=2, ensure_ascii=False) + "\n")

def load():
    return [json.loads(p.read_text()) for p in sorted(WORK.glob("tickets/*/*/ticket.json"))]

def slug(text):
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")[:72].rstrip("-") or "item"

def folder(t):
    return WORK / t["path"]

def lookup(rows, identity):
    return [t for t in rows if t["id"] == identity or identity in t["legacy_ids"]]

def one(rows, identity):
    matches = lookup(rows, identity)
    if len(matches) != 1:
        raise SystemExit(f"{identity}: expected one ticket, got {[t['id'] for t in matches]}")
    return matches[0]

def validate(rows):
    errors = []
    byid = {t["id"]: t for t in rows}
    if len(byid) != len(rows):
        errors.append("duplicate ticket ID")
    observed_tests = set()
    for t in rows:
        id = t["id"]
        f = folder(t)
        expected = f"tickets/{t['area']}/"
        if not re.fullmatch(r"TASK-\d{4,}", id) or not t["path"].startswith(expected) or not f.name.startswith(id + "-"):
            errors.append(f"{id}: invalid identity or folder")
        if t["area"] not in AREAS or t["kind"] not in KINDS or t["status"] not in STATES:
            errors.append(f"{id}: invalid area, kind or status")
        if t["severity"] not in SEVERITIES or t["priority"] not in PRIORITIES:
            errors.append(f"{id}: invalid severity/priority")
        if not t["title"].strip() or not t["acceptance"].strip():
            errors.append(f"{id}: empty scope/acceptance")
        for name in ("README.md", "LOG.md", "ticket.json"):
            if not (f/name).is_file():
                errors.append(f"{id}: missing {name}")
        if t["status"] in CLOSED and not t["resolution"]:
            errors.append(f"{id}: closed without disposition")
        if t["status"] == "blocked" and not t.get("blocked_reason"):
            errors.append(f"{id}: blocked without reason")
        for k in ("depends_on", "related"):
            for x in t[k]:
                if x not in byid or x == id:
                    errors.append(f"{id}: invalid {k} reference {x}")
        for o in t["observations"]:
            q = (WORK / o["source"]).resolve()
            if not q.is_relative_to(WORK.resolve()) or not q.is_file():
                errors.append(f"{id}: missing or external evidence {o['source']}")
        if "test" in t:
            test = t["test"]
            key = (test["crate"], test["target"], test["name"])
            if key in observed_tests:
                errors.append(f"{id}: duplicate test identity {key}")
            observed_tests.add(key)
        if t["status"] == "superseded":
            dest = t["resolution"].get("ticket")
            if dest not in byid or dest == id:
                errors.append(f"{id}: invalid superseding ticket")
    # Dependency cycles make all participants impossible to complete.
    visited, active = set(), set()
    def visit(id):
        if id in active:
            errors.append(f"dependency cycle at {id}")
            return
        if id in visited or id not in byid:
            return
        active.add(id)
        for dep in byid[id]["depends_on"]:
            visit(dep)
        active.remove(id)
        visited.add(id)
    for id in byid:
        visit(id)
    if errors:
        raise SystemExit("\n".join(errors))
    print(f"PASS: {len(rows)} tickets; {len(observed_tests)} unique test identities")

def cell(s):
    return str(s).replace("|", r"\|").replace("\n", " ")

def index_text(rows):
    counts = collections.Counter(t["status"] for t in rows)
    out = ["# Ticket index", "", "Generated from ticket.json by tools/tasks.py index; do not edit.", "",
           f"Total: **{len(rows)}**. " + " · ".join(f"{s}: {counts[s]}" for s in STATES if counts[s]), "",
           "Imported needs-triage records are historical observations, not confirmed current failures.", "",
           "| Area | Active/parked | Closed | Total |", "|---|---:|---:|---:|"]
    for a in AREAS:
        r = [t for t in rows if t["area"] == a]
        n = sum(t["status"] in CLOSED for t in r)
        out.append(f"| {a} | {len(r)-n} | {n} | {len(r)} |")
    for a in AREAS:
        r = [t for t in rows if t["area"] == a]
        if not r:
            continue
        out.extend(["", f"## {a}", "", "| Ticket | Scope | Status | Priority | Legacy IDs |", "|---|---|---|---|---|"])
        for t in sorted(r, key=lambda t:(t["status"] in CLOSED, PRIORITIES.index(t["priority"]), t["id"])):
            out.append(f"| [{t['id']}]({t['path']}/README.md) | {cell(t['title'])} | {t['status']} | {t['priority']} | {', '.join(t['legacy_ids'])} |")
    return "\n".join(out) + "\n"

def refresh(rows):
    write(WORK/"INDEX.md", index_text(rows))

def migration_verify():
    d = json.loads((WORK/"migration.json").read_text())
    unchanged = 0
    for row in d["files"]:
        p = ROOT/row["to"]
        if not p.is_file():
            raise SystemExit(f"missing migrated source {p}")
        h = hashlib.sha256(p.read_bytes()).hexdigest()
        if h != row["sha256_after"]:
            raise SystemExit(f"migrated source changed since import: {p}")
        unchanged += h == row["sha256_before"]
    for path in ("docs/audit", "docs/failures", "docs/work/deferred", "docs/work/errors"):
        if (ROOT/path).exists():
            raise SystemExit(f"old directory still exists: {path}")
    print(f"PASS: {len(d['files'])} imported files, {unchanged} unchanged byte-for-byte")

def new(args, rows):
    id = f"TASK-{max((int(t['id'].split('-')[1]) for t in rows), default=0)+1:04d}"
    rel = f"tickets/{args.area}/{id}-{slug(args.title)}"
    p = WORK/rel
    t = dict(id=id, area=args.area, title=args.title, kind=args.kind,
             status="needs-triage", severity=args.severity, priority=args.priority,
             owner=None, created=today(), updated=today(), legacy_ids=[],
             depends_on=[], related=[], observations=[], acceptance=args.acceptance,
             resolution=None, verification="unverified", blocked_reason=None, path=rel)
    p.mkdir(parents=True, exist_ok=False)
    dump(p/"ticket.json", t)
    write(p/"README.md", f"# {id} — {args.title}\n\n## Scope\n\n{args.title}\n\n## Acceptance / next action\n\n{args.acceptance}\n\n## Evidence\n\nRecord exact reproduction, observed and expected behavior, relevant source/spec and links here.\n\n## Working notes\n\nSee [LOG.md](LOG.md) and [ticket.json](ticket.json).\n")
    write(p/"LOG.md", f"# {id} event log\n\n- {today()} — Created as needs-triage.\n")
    refresh(rows+[t])
    print(f"{id}: {p}")

def set_status(args, rows):
    t = one(rows, args.id)
    old = t["status"]
    if old == args.status:
        raise SystemExit("status is unchanged; append a working log instead")
    if not args.note.strip():
        raise SystemExit("status transition requires a note")
    if args.status in CLOSED:
        if args.status == "superseded":
            if not args.superseded_by:
                raise SystemExit("superseded requires --superseded-by TASK-ID")
            target = one(rows,args.superseded_by)
            if target["id"] == t["id"]:
                raise SystemExit("cannot supersede with itself")
            t["resolution"] = {"kind":"duplicate", "ticket":target["id"], "note":args.note}
        else:
            if not args.evidence:
                raise SystemExit("done/rejected requires --evidence path to a retained log or decision")
            q = (ROOT/args.evidence).resolve()
            if not q.is_relative_to(ROOT.resolve()) or not q.is_file():
                raise SystemExit("evidence must be a retained repository file")
            t["resolution"] = {"kind":args.status, "repository_source":str(q.relative_to(ROOT.resolve())), "note":args.note}
            t["verification"] = "evidence-recorded"
    else:
        t["resolution"] = None
    if args.status in ("ready","in-progress"):
        deps = [x for x in t["depends_on"] if one(rows,x)["status"] not in CLOSED]
        if deps:
            raise SystemExit(f"unclosed dependencies: {deps}")
    t["blocked_reason"] = args.note if args.status == "blocked" else None
    t["status"] = args.status
    t["updated"] = today()
    p = folder(t)
    dump(p/"ticket.json",t)
    with (p/"LOG.md").open("a", encoding="utf-8") as f:
        f.write(f"\n- {today()} — {old} → {args.status}: {args.note}\n")
    refresh(rows)
    print(f"{t['id']}: {old} → {args.status}")

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="cmd", required=True)
    ls = commands.add_parser("list")
    ls.add_argument("--area", choices=AREAS);ls.add_argument("--status", choices=STATES)
    ls.add_argument("--all", action="store_true", help="include closed tickets")
    show = commands.add_parser("show");show.add_argument("id")
    idx = commands.add_parser("index");idx.add_argument("--check",action="store_true")
    commands.add_parser("validate");commands.add_parser("verify-migration")
    n = commands.add_parser("new")
    n.add_argument("--area",choices=AREAS,required=True);n.add_argument("--title",required=True)
    n.add_argument("--kind",choices=KINDS,default="investigation")
    n.add_argument("--severity",choices=SEVERITIES,default="unrated")
    n.add_argument("--priority",choices=PRIORITIES,default="unranked")
    n.add_argument("--acceptance",required=True)
    st=commands.add_parser("status");st.add_argument("id");st.add_argument("status",choices=STATES)
    st.add_argument("--note",required=True);st.add_argument("--evidence");st.add_argument("--superseded-by")
    args=parser.parse_args()
    if args.cmd in ("new","status","index") and not getattr(args,"check",False):
        lock=WORK/".mutation-lock"
        try:
            lock.mkdir()
        except FileExistsError:
            raise SystemExit("another ticket mutation is active; inspect lock before removing it")
        try:
            rows=load()
            if args.cmd=="new":new(args,rows)
            elif args.cmd=="status":set_status(args,rows)
            else:validate(rows);refresh(rows)
        finally:
            lock.rmdir()
        return
    rows=load()
    if args.cmd=="validate":validate(rows)
    elif args.cmd=="verify-migration":migration_verify()
    elif args.cmd=="index":
        if (WORK/"INDEX.md").read_text()!=index_text(rows):
            raise SystemExit("stale index; run tools/tasks.py index")
        print("PASS: index current")
    elif args.cmd=="show":
        found=lookup(rows,args.id)
        if not found:raise SystemExit(f"unknown ID: {args.id}")
        print(json.dumps(found,indent=2,ensure_ascii=False))
    elif args.cmd=="list":
        for t in sorted(rows,key=lambda t:t["id"]):
            if args.area and args.area!=t["area"]:continue
            if args.status and args.status!=t["status"]:continue
            if not args.all and not args.status and t["status"] in CLOSED:continue
            print(f"{t['id']}  {t['status']:12} {t['priority']:8} {t['area']:12} {t['title']}")

if __name__=="__main__":
    main()
