#!/usr/bin/env python3
"""Attribute weighted main-thread samples without double-counting nested frames."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re

# Names occur in Rust v0 symbols and in demangled symbols. Match the
# function token, not a guessed address; raw call trees remain authoritative.
PATTERNS = {
    "capture": ("capture_intercepted_call_inner",),
    "handler_setup": ("begin_generated_interception_handler",),
    "continuation_resume": ("resume_interception",),
    "handler_result": ("finish_interception_handler",),
    "proceed_result": ("finish_interception_proceed",),
    "target_surface": ("check_interception_target_as",),
    "route_resolution": ("resolve_interception_route",),
    "structural_route": ("structural_proxy_route_with_arms",),
    "value_contract": ("check_interception_value_as", "check_interception_value_with_viewer"),
    "map_result_grounding": ("ground_transformed_result", "ground_mapped_result"),
    "semantic_subtype": ("8relation7subtype", "typing::relation::subtype"),
    "adapter_construction": ("new_with_recipes_and_snapshot_mode", "RuntimeTypes3new", "RuntimeTypes::new"),
    "parameter_interning": ("intern_parameter",),
    "generic_conformance": ("resolve_runtime_conformance_environment",),
}
PHASES = ("capture", "handler_setup", "continuation_resume", "handler_result", "proceed_result")


def attribute(text):
    """Fold a sample(1) tree to weighted terminal paths.

    Internal nodes may contain samples with no reported child. Preserve
    those residuals, validate parent counts, and ignore all other threads.
    Inclusive categories overlap; exclusive phases assign each sample once.
    """
    tree = text.split("Call graph:", 1)[1].split("Total number in stack", 1)[0]
    root = re.search(r"^\s*(\d+) Thread_.*com\.apple\.main-thread.*$", tree, re.M)
    if root is None:
        raise ValueError("main thread missing")
    total = int(root.group(1))
    stack = []
    weights = []
    roots = 0

    def close():
        depth, count, symbol, children = stack.pop()
        residual = count - children
        if residual < 0:
            raise ValueError("sample tree has more child than parent samples")
        if residual:
            weights.append((residual, tuple(item[2] for item in stack) + (symbol,)))

    for line in tree[root.end():].splitlines():
        if re.match(r"^\s*\d+ Thread_", line):
            break
        match = re.match(r"^([ +!|:]+)(\d+) (.+)$", line)
        if not match:
            continue
        prefix, n, symbol = match.groups()
        if not any(c in prefix for c in "+!|:"):
            continue
        depth, count = len(prefix), int(n)
        while stack and stack[-1][0] >= depth:
            close()
        if stack:
            p = stack[-1]
            stack[-1] = (*p[:3], p[3] + count)
        else:
            roots += count
        stack.append((depth, count, symbol.split("  (in ", 1)[0], 0))
    while stack:
        close()
    if roots != total or sum(weight for weight, _ in weights) != total:
        raise ValueError(f"incomplete main-thread tree: root={total}, parsed={roots}")
    inclusive = Counter()
    exclusive = Counter()
    capture_subphases = Counter()
    for weight, path in weights:
        matches = {key for key, patterns in PATTERNS.items() if any(token in frame for frame in path for token in patterns)}
        for key in matches:
            inclusive[key] += weight
        phase = next((key for frame in path for key in PHASES if any(token in frame for token in PATTERNS[key])), "other")
        exclusive[phase] += weight
        if phase == "capture":
            if "adapter_construction" in matches and "semantic_subtype" in matches:
                subphase = "subtype_adapter"
            elif "semantic_subtype" in matches:
                subphase = "subtype_other"
            elif "route_resolution" in matches:
                subphase = "route_resolution"
            elif "target_surface" in matches:
                subphase = "target_surface"
            elif "map_result_grounding" in matches:
                subphase = "map_result_grounding"
            else:
                subphase = "other_capture"
            capture_subphases[subphase] += weight
    assert sum(exclusive.values()) == total
    assert sum(capture_subphases.values()) == exclusive["capture"]
    return {"main_thread_samples": total,
            "inclusive": dict(inclusive),
            "exclusive": dict(exclusive),
            "capture_exclusive_subphases": dict(capture_subphases)}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("directory", type=Path)
    args = p.parse_args()
    report = {path.stem.removesuffix("-sample"): attribute(path.read_text())
              for path in sorted(args.directory.glob("*-sample.txt"))}
    if not report:
        p.error("no sample reports")
    output = json.dumps(report, indent=2) + "\n"
    (args.directory / "attribution.json").write_text(output)
    print(output, end="")


if __name__ == "__main__":
    main()
