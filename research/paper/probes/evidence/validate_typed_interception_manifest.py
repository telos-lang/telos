"""Validate an independently authored typed-interception schema-3 manifest.

This validator checks only manifest structure and semantic self-consistency.
It does not compare against production execution and therefore cannot promote
CHECKED_IMPLEMENTATION.  It exists so future expected manifests can be reviewed
and validated before traces are acquired.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import sys
from typing import Any

from research.paper.probes.runtime.interception_trace_oracle import (
    SCHEMA_VERSION,
    Subtyping,
    TraceError,
    _check_manifest_call,
    _check_stack_links,
    _require_list,
    _require_object,
)


def validate_manifest(manifest: dict[str, Any]) -> tuple[str, ...]:
    if manifest.get("schema_version") != SCHEMA_VERSION:
        raise TraceError(f"manifest schema_version must be {SCHEMA_VERSION}")
    if manifest.get("template_only") is True:
        raise TraceError("manifest is still template_only")

    subtype = Subtyping(
        _require_list(manifest.get("subtype_pairs", []), "subtype_pairs"),
        _require_list(manifest.get("type_universe", []), "type_universe"),
    )
    raw_calls = _require_object(manifest.get("calls"), "calls")
    if not raw_calls:
        raise TraceError("calls must contain at least one invocation")

    calls = {
        invocation_id: _check_manifest_call(
            invocation_id,
            _require_object(spec, f"calls.{invocation_id}"),
            subtype,
        )
        for invocation_id, spec in raw_calls.items()
    }
    _check_stack_links(calls, subtype)

    return tuple(
        f"{invocation_id}:{spec['site_mode']}:"
        + ("mapped" if spec["mapped"] else "plain")
        for invocation_id, spec in calls.items()
    )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    args = parser.parse_args(argv)

    try:
        document = json.loads(args.manifest.read_text(encoding="utf-8"))
        if not isinstance(document, dict):
            raise TraceError("manifest top-level JSON must be an object")
        observations = validate_manifest(document)
    except (OSError, json.JSONDecodeError, TraceError) as error:
        print(f"FAIL: {error}")
        return 1

    print("PASS")
    for observation in observations:
        print(observation)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
