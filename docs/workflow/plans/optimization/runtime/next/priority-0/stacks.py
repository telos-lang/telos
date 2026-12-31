"""Read sample's main-thread tree. Count each named ancestor only once per sampled stack."""
import csv
from collections import Counter
import gzip
import json
from pathlib import Path
import re
import sys


out = Path(sys.argv[1]).resolve() if len(sys.argv)>1 else Path(__file__).resolve().parent
policies = ("supervised", "unrestricted")
rows = []
totals = []
partition = []
paths = []
work = []
for policy in policies:
    root = out / ("sample-" + policy)
    info = json.loads(root.with_suffix(".json").read_text())
    valid = min(info["start_margin_ns"], info["end_margin_ns"]) > 0
    assert info["status"] == info["sample_status"] == 0
    text = gzip.decompress(root.with_suffix(".txt.gz").read_bytes()).decode()
    tree = text.split("Call graph:\n")[1].split("\nTotal number")[0]
    lines = tree.splitlines()
    assert "main-thread" in lines[0]
    n = int(lines[0].split()[0])
    frames = []
    parents = []
    for line in lines[1:]:
        if not line.strip() or "Thread_" in line:
            break
        m = re.match(r"^([ +!:|]+)(\d+) (.+?) +\(in (.+?)\)", line)
        assert m, line
        col, count, name, module = m.groups()
        count = int(count)
        while parents and parents[-1][0] >= len(col):
            parents.pop()
        if parents:
            frames[parents[-1][1]][0] -= count
        parents.append((len(col), len(frames)))
        frames.append([count, name, [k for _, k in parents], module])
    assert sum(x[0] for x in frames) == n
    assert min(x[0] for x in frames) >= 0
    inclusive, exclusive = Counter(), Counter()
    stacks = []
    for count, name, indices, module in frames:
        if not count:
            continue
        names = tuple(frames[k][1] for k in indices)
        stacks.append((names, count))
        exclusive[name] += count
        for key in set(names):
            inclusive[key] += count
    # Each candidate can overlap another one in the same branch. Explicitly
    # count the union of stable-metadata candidates inside the predicate.
    candidates = {
        "callable_definition": ["EffectiveCallableDefinitionE3get"],
        "snapshot": ["callable_semantic_snapshot"],
        "declaration": ["lookup_declaration_metadata"],
        "identity": ["callable_identity"],
    }
    candidates["any_above"] = [sym for group in candidates.values() for sym in group]
    candidates["selector_decode"] = ["try_decode_exact"]
    candidates["generic_evidence"] = ["callable_generic_evidence"]
    for anchor in ("method_requires_runtime_environment", "resolve_runtime_conformance_environment_impl"):
        subtrees = [(names, count) for names, count in stacks if any(anchor in name for name in names)]
        denom = sum(count for _, count in subtrees)
        for subject, needles in candidates.items():
            hits = sum(count for names, count in subtrees if any(s in name for s in needles for name in names))
            paths.append((policy, anchor, subject, hits, denom, n, hits / denom if denom else "", hits/n))
    # Inclusive observations and a residual for families that could be
    # independent of both typing paths. A hit is presence on one stack.
    def found(keys, names):
        return any(all(k in sym for k in conjunction) for conjunction in keys for sym in names)
    workloads = {
        "typing_union": [("method_requires_runtime_environment",), ("resolve_runtime_conformance_environment_impl",)],
        "identity": [("callable_identity",)],
        "layout": [("callable_generic_evidence",)],
        "inherent_domain": [("inherent_impl_domain_for_callable",)],
        "receiver_type": [("value_receiver_runtime_type",)],
        "owner_clone": [("StableTypeParameterOwnerRef", "clone")],
        "env_clone": [("RuntimeTypeEnvironment", "clone")],
        "recipe_clone": [("RuntimeCallEnvironmentRecipe", "clone")],
        "materialize_bindings": [("materialize_type_bindings_against",)],
        "intern_environment": [("RuntimeTypeEnvironmentRegistry", "intern")],
        "allocator": [("_xzm_",), ("_free",), ("_malloc_",), ("_realloc",)],
    }
    workloads["clone_union"] = workloads["owner_clone"] + workloads["env_clone"] + workloads["recipe_clone"]
    for subject, patterns in workloads.items():
        match = [(names, count) for names, count in stacks if found(patterns, names)]
        hits = sum(count for names, count in match)
        residual = sum(count for names, count in match if not found(workloads["typing_union"], names))
        work.append((policy, subject, hits, residual, n, hits/n, residual/n))
    for symbol, hits in sorted(inclusive.items(), key=lambda item: (-item[1],item[0])):
        rows.append((policy, valid, n, symbol, hits, exclusive[symbol], hits/n, exclusive[symbol]/n))
    print(policy, valid, n, "samples")
    for symbol, hits in inclusive.most_common():
        if hits >= 0.025*n and hits < n:
            print(hits, exclusive[symbol], symbol[-71:])
    # One observation per main-thread sample. Attribute to the first matching
    # subtree. Also retain the unpartitioned inclusive counts for comparison.
    disjoint = Counter()
    groups = {
        "metadata_predicate": ["method_requires_runtime_environment"],
        "conformance_resolution": ["resolve_runtime_conformance_environment_impl"],
        "return_boundary": ["finalize_frame_return", "callee_return_integrity", "checked_return"],
        "family": ["activate_family", "activate_acquired_exact_family", "activate_bound_method"],
        "heap_collect": ["Heap7collect"],
        "heap_insert": ["Heap6insert"],
        "controller": ["check_execution_control", "charge_step"],
        "transform": ["execute_intrinsic_transform"],
        "other_invoke": ["invoke_at"],
        "other_dispatch": ["run_until_inner"],
    }
    for names, count in stacks:
        group = next((key for key, symbols in groups.items() if any(sym in name for sym in symbols for name in names)), "other")
        disjoint[group] += count
    assert sum(disjoint.values()) == n
    for key, hits in disjoint.most_common():
        partition.append((policy, key, valid, hits, n, hits/n))
    groups["invoke"] = groups.pop("other_invoke")
    groups["dispatch"] = groups.pop("other_dispatch")
    groups["identity"] = ["callable_identity", "module_identity"]
    for group, functions in groups.items():
        hits = sum(count for names, count in stacks if any(key in name for key in functions for name in names))
        totals.append((policy, group, valid, hits, n, hits/n))
for name, columns, data in [("stack-work", "policy subject hits outside_two_typing_paths samples fraction outside_fraction", work),
                            ("stack-paths", "policy anchor subject hits subtree_samples samples fraction_subtree fraction_total", paths),
                            ("stack-symbols", "policy in_window samples symbol inclusive self inclusive_fraction self_fraction", rows),
                            ("stack-groups", "policy group in_window hits samples fraction", totals),
                            ("stack-partition", "policy group in_window hits samples fraction", partition)]:
    with (out / (name+".csv")).open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(columns.split())
        writer.writerows(data)
