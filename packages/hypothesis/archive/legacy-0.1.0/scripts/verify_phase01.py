#!/usr/bin/env python3
"""Observed Phase 01 compatibility verification for the final package."""
from __future__ import annotations

from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]

STABLE_NAMES = {
    "Given", "GivenArgs", "Case", "WithSettings", "Settings", "Phase", "Strategy", "Gen",
    "StrategyRegistry", "arbitrary", "strategy", "Property", "PropertyBuilder", "PropertySuite", "Assert",
    "PropertyResult", "PropertyId", "Failure", "Statistics",
    "PropertyAssertionError", "StrategyResolutionError", "PropertyDiscoveryError",
    "DatabaseKey", "ExampleDatabase", "MemoryDatabase", "DirectoryDatabase", "StateMachine", "Stateful", "Rule",
    "Initialize", "StateInvariant", "When", "Teardown", "Bundle", "Reporter", "ConsoleReporter", "JsonReporter",
    "Choice", "Example", "PropertyRun", "PropertySuiteResult", "ReportEvent", "NullReporter", "RecordingReporter",
    "CompositeReporter", "ReproductionToken", "Reproduction",
}
COMPATIBILITY_NAMES = {
    "Check", "CheckConfig", "PropertyRunner", "PropertyReporter", "RuleBasedStateMachine", "Invariant",
}
PLANNED_SOURCE_FILES = {
    "src/hypothesis.telos",
    "src/core/errors.telos", "src/core/settings.telos", "src/core/phase.telos", "src/core/status.telos",
    "src/core/failure.telos", "src/core/statistics.telos", "src/core/context.telos",
    "src/choices/choice.telos", "src/choices/request.telos", "src/choices/span.telos", "src/choices/example.telos",
    "src/choices/buffer.telos", "src/choices/provider.telos", "src/choices/data.telos",
    "src/strategies/strategy.telos", "src/strategies/combinators.telos", "src/strategies/primitives.telos",
    "src/strategies/collections.telos", "src/strategies/composite.telos", "src/strategies/attributes.telos",
    "src/strategies/derivation.telos", "src/strategies/registry.telos", "src/strategies/gen.telos",
    "src/engine/specification.telos", "src/engine/evaluator.telos", "src/engine/complexity.telos",
    "src/engine/shrink_pass.telos", "src/engine/shrinker.telos", "src/engine/search.telos", "src/engine/engine.telos",
    "src/property/attributes.telos", "src/property/assertion.telos", "src/property/target.telos",
    "src/property/inference.telos", "src/property/discovery.telos", "src/property/builder.telos", "src/property/runner.telos",
    "src/database/key.telos", "src/database/database.telos", "src/database/memory.telos", "src/database/codec.telos",
    "src/database/directory.telos", "src/stateful/attributes.telos", "src/stateful/machine.telos", "src/stateful/rule.telos",
    "src/stateful/bundle.telos", "src/stateful/argument.telos", "src/stateful/action.telos", "src/stateful/scenario.telos",
    "src/stateful/runner.telos", "src/reporting/event.telos", "src/reporting/reporter.telos", "src/reporting/console.telos",
    "src/reporting/json.telos", "src/reporting/reproduction.telos", "src/_internal/sequences.telos",
    "src/_internal/fingerprints.telos", "src/_internal/ordering.telos",
}


def fail(message: str) -> None:
    raise AssertionError(message)


def read(path: str) -> str:
    return (ROOT / path).read_text(encoding="utf-8")


def facade_aliases(source: str) -> set[str]:
    return set(re.findall(r"(?m)^const\s+([A-Za-z_][A-Za-z0-9_]*)\s*=", source))


def imported_names(source: str) -> set[str]:
    return set(re.findall(r"(?m)^import\s+([A-Za-z_][A-Za-z0-9_]*)\s+from\s+hypothesis\s*$", source))


def strip_comments_and_strings(source: str) -> str:
    source = re.sub(r"//.*", "", source)
    return re.sub(r'"(?:\\.|[^"\\])*"', '""', source)


def assert_balanced(path: Path) -> None:
    source = strip_comments_and_strings(path.read_text(encoding="utf-8"))
    pairs = {"(": ")", "[": "]", "{": "}"}
    stack: list[str] = []
    for char in source:
        if char in pairs:
            stack.append(char)
        elif char in pairs.values():
            if not stack or pairs[stack.pop()] != char:
                fail(f"unbalanced delimiter in {path.relative_to(ROOT)}")
    if stack:
        fail(f"unclosed delimiter in {path.relative_to(ROOT)}")


def active_files() -> list[Path]:
    files: list[Path] = []
    for base in (ROOT / "src", ROOT / "tests/integration", ROOT / "examples"):
        files.extend(sorted(base.rglob("*.telos")))
    return files


def check_package_imports() -> None:
    missing = sorted(path for path in PLANNED_SOURCE_FILES if not (ROOT / path).is_file())
    if missing:
        fail("missing planned source files: " + ", ".join(missing))
    manifest = read("telos.toml")
    if 'name = "hypothesis"' not in manifest or 'root-module = "hypothesis"' not in manifest:
        fail("manifest does not expose hypothesis")
    facade = read("src/hypothesis.telos")
    expected = STABLE_NAMES | COMPATIBILITY_NAMES
    aliases = facade_aliases(facade)
    if expected - aliases:
        fail("missing façade aliases: " + ", ".join(sorted(expected - aliases)))
    imported = imported_names(read("tests/integration/package_loads.telos"))
    if expected - imported:
        fail("package import fixture lost Phase 01 names: " + ", ".join(sorted(expected - imported)))
    if "legacy_adapter" in facade or "phase01_surface" in facade:
        fail("final façade still depends on a compatibility implementation module")
    for path in active_files():
        assert_balanced(path)


def check_compatibility_acceptance() -> None:
    facade = read("src/hypothesis.telos")
    acceptance = read("tests/integration/current_acceptance.telos")
    migration = read("tests/integration/broad_v1_migration.telos")
    direct_aliases = (
        "const Check = propertyAttributes.WithSettings",
        "const CheckConfig = coreSettings.Settings",
        "const RuleBasedStateMachine = statefulMachine.StateMachine",
        "const Invariant = statefulAttributes.StateInvariant",
    )
    for marker in direct_aliases:
        if marker not in facade:
            fail(f"compatibility alias does not delegate directly: {marker}")
    if not (ROOT / "src/reporting/console.telos").read_text(encoding="utf-8").count("class PropertyReporter"):
        fail("compatibility reporter factory is missing")
    if "seed(20260723)" not in acceptance or "self.assertTrue(n < 10)" not in acceptance:
        fail("deterministic broad-v1 acceptance behavior was lost")
    if "PropertyReporter.console.report(run)" not in acceptance:
        fail("compatibility reporter is not exercised")
    if 'from "hypothesis"' not in migration or "if (" in migration:
        fail("broad-v1 migration fixture is not an executable current-syntax fixture")
    forbidden = {
        "retired constructor syntax": re.compile(r"\bconstruct\s+"),
        "parenthesized if": re.compile(r"\bif\s+\("),
        "parenthesized while": re.compile(r"\bwhile\s+\("),
        "parenthesized for": re.compile(r"\bfor\s+\("),
    }
    for path in active_files():
        source = path.read_text(encoding="utf-8")
        for label, pattern in forbidden.items():
            if pattern.search(source):
                fail(f"{label} found in {path.relative_to(ROOT)}")
    builder = read("src/property/builder.telos")
    context = read("src/core/context.telos")
    if "}.ensure {" not in builder + "\n" + context:
        fail("property-context cleanup is not structurally guaranteed")
    for marker in ("Property.current.note(value)", "Property.current.event(label)", "Property.event(as)"):
        if marker not in builder:
            fail(f"public observation is not connected: {marker}")
    if "target(score: Number" in builder:
        fail("public targeting remains exposed without an optimizer")


def main() -> int:
    checks = [
        ("package imports", check_package_imports),
        ("broad-v1 compatibility through authoritative aliases", check_compatibility_acceptance),
    ]
    failures: list[tuple[str, str]] = []
    for name, check in checks:
        try:
            check()
        except Exception as error:  # noqa: BLE001
            failures.append((name, str(error)))
            print(f"FAIL {name}")
            print(f"  {error}")
        else:
            print(f"PASS {name}")
    print()
    print(f"{len(checks)-len(failures)} passed, {len(failures)} failed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
