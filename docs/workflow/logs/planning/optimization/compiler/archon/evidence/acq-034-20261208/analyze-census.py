#!/usr/bin/env python3
"""Diagnostic candidate census; NOT a reuse certificate or latency benchmark."""
import argparse, collections, json, re
from pathlib import Path

def summarize(path):
    report = json.loads(path.read_text())
    spans = report["spans"]
    by_id = {s["id"]: s for s in spans}
    requests = [s for s in spans if s["phase"] == "callable_body.request"]
    assert requests and all("acq_shape" in r["tags"] for r in requests), "missing opt-in census tags"
    checker = collections.Counter()
    checker_calls = collections.Counter()
    orphan_checker = 0
    for s in spans:
        if s["phase"] != "callable_body.checker":
            continue
        p = s.get("parent_id")
        seen = set()
        while p is not None and p not in seen:
            seen.add(p)
            parent = by_id.get(p)
            if not parent:
                break
            if parent["phase"] == "callable_body.request":
                checker[p] += s["duration_ns"]
                checker_calls[p] += 1
                break
            p = parent.get("parent_id")
        else:
            parent = None
        if p not in checker_calls:
            orphan_checker += 1
    grouped = collections.defaultdict(list)
    for r in requests:
        grouped[r["tags"]["callable_key"]].append(r)

    def candidate(t):
        # Intentionally conservative screen. No proof of original/imported
        # field equality, dependency completeness, or value relocatability.
        return (t.get("acq_shape") == "single_literal"
                and t.get("acq_primary_getter") == "true"
                and t.get("acq_owner_generic") == "false"
                and t.get("acq_source_context") == "true"
                and t.get("acq_explicit_contract") == "true"
                and t.get("acq_complete") == "true"
                and t.get("acq_current") == "true"
                and t.get("acq_retained_source") == "true"
                and t.get("acq_diagnostic_count") == "0"
                and t.get("acq_omitted_fields") == ""
                and t.get("acq_stale_edges") == "0"
                and t.get("acq_nonstructural_edges") == "0"
                and int(t.get("acq_edge_count", "0")) > 0
                and "acq_input_fingerprint" in t)

    def counts(rows):
        return {"distinct_callable_keys": len(rows),
                "request_count": sum(len(rs) for _, rs, _ in rows),
                "checker_invocations": sum(checker_calls[r["id"]] for _, rs, _ in rows for r in rs),
                "checker_ms": sum(checker[r["id"]] for _, rs, _ in rows for r in rs)/1e6,
                "request_ms": sum(r["duration_ns"] for _, rs, _ in rows for r in rs)/1e6}

    def distribution(rows, field):
        bins = collections.defaultdict(list)
        for k, rs, t in rows:
            bins[t.get(field, "<missing>")].append((k, rs, t))
        return {k: counts(v) for k,v in sorted(bins.items())}

    rows = []
    never_ready = 0
    for k, rs in grouped.items():
        ready = [r for r in rs if "acq_complete" in r["tags"]]
        if not ready:
            never_ready += 1
            continue
        # Latest successful return is only an observation at request time;
        # this is not a final-session snapshot census.
        latest = max(ready, key=lambda r: r["start_offset_ns"]+r["duration_ns"])
        rows.append((k, rs, latest["tags"]))
    selected = [r for r in rows if candidate(r[2])]
    # Screen funnel, from broad source shapes to strict diagnostic candidate.
    predicates = [
        ("single_literal", lambda t: t.get("acq_shape") == "single_literal"),
        ("primary_getter", lambda t: t.get("acq_primary_getter") == "true"),
        ("nongeneric", lambda t: t.get("acq_owner_generic") == "false"),
        ("ordinary_source_context", lambda t: t.get("acq_source_context") == "true"),
        ("explicit_contract", lambda t: t.get("acq_explicit_contract") == "true"),
        ("complete_current_source_clean", lambda t: all(t.get(k)=="true" for k in ("acq_complete","acq_current","acq_retained_source")) and t.get("acq_diagnostic_count")=="0"),
        ("no_known_omissions", lambda t: t.get("acq_omitted_fields")==""),
        ("nonempty_current_structural_frontier", lambda t: t.get("acq_stale_edges")=="0" and t.get("acq_nonstructural_edges")=="0" and int(t.get("acq_edge_count","0"))>0 and "acq_input_fingerprint" in t),
    ]
    funnel = {}
    remaining = rows
    for name, pred in predicates:
        remaining = [r for r in remaining if pred(r[2])]
        funnel[name] = counts(remaining)
    assert len(remaining)==len(selected)
    omitted = collections.Counter()
    edge_families = collections.Counter()
    for _,_,t in rows:
        for field, counter in [("acq_omitted_fields",omitted),("acq_edge_families",edge_families)]:
            for item in t.get(field,"").split(","):
                if item:
                    name, count = item.rsplit(":",1)
                    counter[name] += int(count)
    projects = collections.defaultdict(list)
    for k, rs, t in rows:
        match = re.search(r"ResolvedProjectId\((\d+)\)",k)
        projects[match.group(1) if match else "other"].append((k,rs,t))
    result = {
        "source_report": str(path),
        "all_requests": len(requests),
        "distinct_requested": len(grouped),
        "never_ready": never_ready,
        "all_checker_spans": sum(s["phase"]=="callable_body.checker" for s in spans),
        "orphan_checker_spans": orphan_checker,
        "ready": counts(rows),
        "shape": distribution(rows,"acq_shape"),
        "body_family": distribution(rows,"body_family"),
        "funnel": funnel,
        "known_omissions_occurrences": dict(omitted.most_common()),
        "edge_family_occurrences": dict(edge_families.most_common()),
        "any_known_omissions": counts([r for r in rows if r[2].get("acq_omitted_fields","")]),
        "nonstructural_frontier": counts([r for r in rows if int(r[2].get("acq_nonstructural_edges","0"))>0]),
        "relaxed_intersection": counts([r for r in rows if not r[2].get("acq_omitted_fields","") and int(r[2].get("acq_nonstructural_edges","0"))==0]),
        "expensive_bodies": [
            {"key": k, "tags": t, "checker_ms": sum(checker[r["id"]] for r in rs)/1e6,
             "checker_invocations": sum(checker_calls[r["id"]] for r in rs)}
            for k,rs,t in sorted(rows, key=lambda row: sum(checker[r["id"]] for r in row[1]), reverse=True)[:50]
        ],
        "projects": {k: {"ready": counts(v), "shape": distribution(v,"acq_shape"),"candidate":counts([r for r in v if candidate(r[2])])} for k,v in sorted(projects.items())},
        "candidates": [{"key":k,"tags":t,"checker_ms":sum(checker[r["id"]] for r in rs)/1e6,"checker_invocations":sum(checker_calls[r["id"]] for r in rs)} for k,rs,t in selected],
    }
    return result

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("reports",nargs="+",type=Path)
    p.add_argument("--output",required=True,type=Path)
    args=p.parse_args()
    results=[summarize(path) for path in args.reports]
    args.output.write_text(json.dumps(results,indent=2)+"\n")
    for r in results:
        print(r["source_report"],"requests",r["all_requests"],"distinct",r["distinct_requested"],"ready",r["ready"],"orphan checker",r["orphan_checker_spans"])
        print("shapes", {k:(v["distinct_callable_keys"],round(v["checker_ms"],2)) for k,v in r["shape"].items()})
        print("funnel", {k:(v["distinct_callable_keys"],round(v["checker_ms"],2)) for k,v in r["funnel"].items()})
        print("omissions",r["known_omissions_occurrences"])
        print("edges",r["edge_family_occurrences"])
        print("projects", {k:(v["ready"]["distinct_callable_keys"],v["candidate"]["distinct_callable_keys"],round(v["candidate"]["checker_ms"],2)) for k,v in r["projects"].items()})
if __name__=="__main__":
    main()
