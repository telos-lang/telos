"""Check each compiler contract in a standalone consumer of the staged package."""

from __future__ import annotations

import argparse
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

from surfaces import CONSUMERS, EXPORTS, PACKAGE, ROOT, provider

TESTS = PACKAGE / "tests"

# Match both the diagnostic class and the offending expression. A linker error,
# an invalid fixture, or a successful compile is never a negative-test pass.
REJECTIONS = {
    "cross_domain_key": ("type.call.argument_mismatch", "consume(source.id)"),
    "write_on_read_signal": ("member.unknown|type.member.missing|type.call.missing_selector", "view.set(1)"),
    "dynamic_proxy_target": ("type.generic.constraint_unsatisfied|type.proxy.target_dynamic", "reactive<Reader, Dynamic>"),
    "unmatched_proxy_surface": ("type.generic.constraint_unsatisfied", "reactive<CartSurface, Account>"),
    "readonly_setter_call": ("member.unknown|type.member.missing|type.call.missing_selector", "read.items = 5"),
    "readonly_api_write": ("member.unknown|type.member.missing|type.call.missing_selector", "view.items = 5"),
    "readonly_subscript_write": ("member.unknown|type.member.missing|type.call.missing_selector", "view[3] = 8"),
    "computed_on_mutable_field": ("attribute.illegal-target", "@computed"),
    "reactive_on_immutable_property": ("attribute.illegal-target", "@reactive"),
    "observable_selector_collision": ("type.generic.constraint_unsatisfied|type.surface.conflict", "observable<DocWithVersion"),
    "ambiguous_pipeline_overload": ("type.generic.constraint_unsatisfied|type.transform.not_admitted", "liftPipeline<AmbiguousFormatter"),
}


def check(archon: str, work: Path, source: Path, negative: bool) -> bool:
    integration = source.name.endswith("_test.telos")
    unit = work / ("tests" if integration else "src")
    unit.mkdir(exist_ok=True)
    (unit / ".telos").write_text("expose .fixture\n")
    (unit / "fixture.telos").write_text(source.read_text())
    if integration:
        (work / "src").mkdir(exist_ok=True)
        (work / "src/.telos").write_text("//! Test consumer.\n")
    command = [archon, "test" if integration else "check", "--offline", "--color", "never"]
    result = subprocess.run(command, cwd=work, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    output = result.stdout
    if negative:
        allowed, expression = REJECTIONS[source.stem]
        codes = re.findall(r"^error\[([^\]]+)\]", output, flags=re.M)
        valid = (
            result.returncode != 0
            and bool(codes)
            and set(codes) <= set(allowed.split("|"))
            and expression in output
        )
    else:
        valid = result.returncode == 0 and (
            not integration or re.search(r"test result: ok\. [1-9]\d* passed", output)
        )
    print("PASS" if valid else "FAIL", source.stem, flush=True)
    if not valid:
        print(output.rstrip(), flush=True)
    return bool(valid)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("names", nargs="*", help="Fixture names without .telos. Omit to check every contract.")
    parser.add_argument("--archon", default=os.environ.get("ARCHON", str(ROOT / "target/debug/archon")))
    parser.add_argument("--surface", choices=("auto", "current", "full", *EXPORTS), default="auto",
                        help="auto includes the relevant provider module for each consumer")
    parser.add_argument("--provider-only", action="store_true", help="check the selected library surface alone")
    parser.add_argument("--list", action="store_true", help="list fixture names and their provider modules")
    args = parser.parse_args()
    if args.provider_only and (args.names or args.surface == "auto"):
        parser.error("--provider-only needs an explicit --surface and no consumer names")
    os.environ.setdefault("ARCHON_TOOLCHAIN", str(ROOT))
    sources = {
        p.stem: p for directory in ("negative", "contracts") for p in sorted((TESTS / directory).glob("*.telos"))
    }
    if args.list:
        for name in sources:
            print(name, CONSUMERS.get(name, "current"))
        return 0
    names = args.names or list(sources)
    if unknown := set(names) - sources.keys():
        parser.error(f"unknown fixtures: {sorted(unknown)}")
    passed = 0
    with tempfile.TemporaryDirectory(prefix="reactive-contracts-") as tmp:
        if args.provider_only:
            package = provider(Path(tmp), args.surface)
            return subprocess.run([args.archon, "check", "--offline", "--color", "never"], cwd=package).returncode
        for name in names:
            surface = CONSUMERS.get(name, "current") if args.surface == "auto" else args.surface
            package = provider(Path(tmp), surface)
            source = sources[name]
            # Each fixture gets a fresh namespace and publication cache.
            work = Path(tmp) / name
            work.mkdir()
            extra = ""
            if name == "clamped_test":
                extra = f'attribute-ergonomics-demo = {{ path = "{ROOT / "packages/attributes"}" }}\n'
            (work / "Archon.toml").write_text(
                '[package]\nname = "consumer"\nnamespace = "consumer"\nversion = "0.1.0"\n'
                '[lib]\n[dependencies]\n'
                f'reactive = {{ path = "{package}" }}\n'
                f'state = {{ path = "{ROOT / "packages/state"}" }}\n'
                f'{extra}'
                '[tests]\nnamespace = "consumer_tests"\n'
            )
            passed += check(args.archon, work, source, source.parent.name == "negative")
            shutil.rmtree(work)
    print(f"{passed}/{len(names)} contracts satisfied")
    return int(passed != len(names))


if __name__ == "__main__":
    sys.exit(main())
