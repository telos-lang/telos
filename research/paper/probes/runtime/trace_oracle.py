"""Offline checker for complete, serialized dispatch traces. NOT RUN.

The manifest is an independently reviewed expectation, never a runtime-generated
list of claimed successes. This checker checks traces, not world compatibility,
body typing, actual CPU memory order, or log completeness. Python 3.10+, stdlib.
"""

import argparse
import json
from pathlib import Path


class TraceError(ValueError):
    pass


def require(condition, message):
    if not condition:
        raise TraceError(message)


def check(document):
    require(document.get("schema") == 1, "unsupported trace schema")
    require(document.get("complete") is True, "incomplete trace: no verdict")
    worlds = document["worlds"]
    code = document["code"]
    contracts = document["contracts"]
    current = document["initial_world"]
    require(current in worlds, "unknown initial world")
    require(worlds[current]["admissible"] is True, "inadmissible initial world")
    published = {current}
    calls, sends, completed = {}, {}, []
    commits = 0
    for index, event in enumerate(document["events"]):
        require(event.get("seq") == index, "sequence is missing, duplicated, or reordered")
        kind = event["event"]
        if kind == "enter":
            cid = event["call"]
            require(cid not in calls, "duplicate activation identity")
            require(event["code"] in code, "unknown code identity")
            require(isinstance(event["digest"], str) and bool(event["digest"]), "missing code digest")
            require(code[event["code"]] == event["digest"], "code identity/digest changed")
            calls[cid] = {"code": event["code"], "live": True, "entered_at": commits}
        elif kind == "operands":
            sid = event["send"]
            require(sid not in sends, "duplicate send identity")
            require(calls[event["call"]]["live"], "send outside live activation")
            owner = calls[event["call"]]["code"]
            contract = contracts[owner][event["site"]]
            require(event["query"] == contract["query"], "query differs from independent callsite manifest")
            require(isinstance(contract["allowed_results"], list), "missing manifest result domain")
            sends[sid] = {"call": event["call"], "query": event["query"],
                          "allowed": frozenset(contract["allowed_results"]), "stage": 0}
        elif kind == "publish":
            world = event["world"]
            require(world in worlds and world not in published, "unknown or reused world identity")
            require(worlds[world]["admissible"] is True, "publication of rejected candidate")
            current = world
            published.add(world)
            commits += 1
        elif kind == "reject":
            require(event["world"] not in published, "rejected candidate was already visible")
            # No mutation of current. Why rejection is justified is a separate probe.
        elif kind == "capture":
            send = sends[event["send"]]
            require(send["stage"] == 0, "capture repeated or operands missing")
            require(event["world"] == current, "capture did not observe current world")
            require(send["query"] in worlds[current]["queries"], "expectation missing for query")
            send.update(world=current, stage=1, captured_at=commits)
        elif kind in {"lookup", "applicability", "select", "bind"}:
            send = sends[event["send"]]
            stages = {"lookup": 1, "applicability": 2, "select": 3, "bind": 4}
            require(send["stage"] == stages[kind], "dispatch phase missing or reordered")
            require(event["world"] == send["world"], "world recapture inside one send")
            expected = worlds[send["world"]]["queries"][send["query"]]
            if kind == "select":
                require(event["arm"] == expected["arm"], "selected arm differs from independent oracle")
            if kind == "bind":
                require(event["body"] == expected["body"], "wrong exact executable binding")
            send["stage"] += 1
        elif kind == "return":
            send = sends[event["send"]]
            require(send["stage"] == 5, "return without complete dispatch")
            expected = worlds[send["world"]]["queries"][send["query"]]
            tag = event["result_tag"]
            require(tag in send["allowed"], "return outside static caller contract")
            require(tag in expected["result_tags"], "return outside selected body declaration")
            send["stage"] = 6
            completed.append({"send": event["send"], "world": send["world"],
                              "old_activation": calls[send["call"]]["entered_at"] < send["captured_at"]})
        elif kind == "exit":
            cid = event["call"]
            require(calls[cid]["live"], "activation already ended")
            require(all(s["stage"] == 6 for s in sends.values() if s["call"] == cid), "unfinished send")
            calls[cid]["live"] = False
        else:
            raise TraceError(f"unknown event {kind!r}")
    require(bool(completed), "zero completed sends are not evidence")
    require(all(s["stage"] == 6 for s in sends.values()), "truncated send trace")
    require(all(not c["live"] for c in calls.values()), "truncated activation trace")
    return {"status": "trace_consistent", "completed_sends": len(completed),
            "publications": commits, "cross_publication_sends": sum(x["old_activation"] for x in completed)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("trace", type=Path)
    args = parser.parse_args()
    try:
        result = check(json.loads(args.trace.read_text()))
    except (TraceError, KeyError, TypeError, json.JSONDecodeError) as error:
        print(json.dumps({"status": "invalid_or_inconsistent_trace", "reason": str(error)}))
        raise SystemExit(1)
    print(json.dumps(result, sort_keys=True))


if __name__ == "__main__":
    main()
