#!/usr/bin/env python3
"""Observed source/static verification for Phase 11 extension hardening."""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

DEFAULT_ROOT = Path(__file__).resolve().parents[1]


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, default=DEFAULT_ROOT)
    return parser.parse_args()


def verifier(root: Path) -> int:
    def read(path: str) -> str:
        return (root / path).read_text(encoding="utf-8")

    def require(source: str, marker: str, context: str) -> None:
        if marker not in source:
            raise AssertionError(f"{context}: missing {marker!r}")

    def reject(source: str, marker: str, context: str) -> None:
        if marker in source:
            raise AssertionError(f"{context}: unexpected {marker!r}")

    def check_contract_files() -> None:
        required = {
            "tests/conformance/provider.telos",
            "tests/conformance/strategy.telos",
            "tests/conformance/shrink_pass.telos",
            "tests/conformance/database.telos",
            "tests/conformance/reporter.telos",
            "tests/integration/provider_equivalence.telos",
            "tests/regression/duplicate_shrink_candidates.telos",
            "tests/regression/span_stack_linear.telos",
            "tests/regression/database_merge_on_write.telos",
            "tests/regression/database_signature_roundtrip.telos",
            "tests/regression/reporter_failure_boundary.telos",
            "benchmarks/primitive_generation.telos",
            "benchmarks/nested_lists.telos",
            "benchmarks/replay.telos",
            "benchmarks/integer_shrinking.telos",
            "benchmarks/stateful_shrinking.telos",
            "benchmarks/README.md",
            "scripts/verify_phase11_mutations.py",
        }
        missing = sorted(path for path in required if not (root / path).is_file())
        if missing:
            raise AssertionError("missing Phase 11 contracts: " + ", ".join(missing))
        require(read("tests/integration/provider_equivalence.telos"), "systemData.example.choices", "provider equivalence")
        require(read("tests/regression/duplicate_shrink_candidates.telos"), "DuplicatePass", "shrink regression")
        require(read("tests/regression/database_signature_roundtrip.telos"), "record.signature", "database signature regression")
        require(read("benchmarks/README.md"), "No benchmark timing is simulated", "benchmark boundary")

    def check_providers() -> None:
        source = read("src/choices/provider.telos")
        for marker in (
            "protocol ChoiceProvider",
            "protocol ChoiceProviderFactory",
            "class SystemRandomChoiceProvider",
            "class ScriptedChoiceProvider",
            "class SystemRandomProviderFactory",
            "class ScriptedProviderFactory",
            "class _ChoiceNormalization",
            "_ChoiceNormalization.normalize",
            "_ScriptedProviderExhausted",
        ):
            require(source, marker, "choice providers")
        data = read("src/choices/data.telos")
        require(data, "generate(provider: ChoiceProvider", "DrawData provider overload")
        engine = read("src/engine/engine.telos")
        require(engine, "resolvedChoiceProviderFactory", "engine provider factory")
        require(engine, "factory.create", "fresh provider per example")
        settings = read("src/core/settings.telos")
        require(settings, "choiceProvider(factory: ChoiceProviderFactory)", "settings provider factory")

    def check_strategy_and_shrink_extensions() -> None:
        strategy = read("src/strategies/strategy.telos")
        combinators = read("src/strategies/combinators.telos")
        shrinker = read("src/engine/shrinker.telos")
        shrink_pass = read("src/engine/shrink_pass.telos")
        require(strategy, "protocol Strategy<out T>", "strategy protocol")
        require(combinators, "class StrategyBase<T>", "public strategy base")
        require(shrink_pass, "protocol ShrinkPass", "shrink-pass protocol")
        require(shrinker, "new(passes: List<ShrinkPass>)", "typed shrink pipeline")
        require(shrinker, "seenSignatures", "duplicate candidate suppression")
        require(shrinker, "proposal.signature", "candidate signature dedupe")
        reject(combinators, "class _StrategyBase<T>", "retired private strategy base")

    def check_database_and_reporter_hardening() -> None:
        directory = read("src/database/directory.telos")
        reporter = read("src/reporting/reporter.telos")
        engine = read("src/engine/engine.telos")
        errors = read("src/core/errors.telos")
        for marker in (
            "class _DirectoryLockTable",
            "withPathLock",
            "self._records(key)",
            "merge-on-write",
        ):
            require(directory, marker, "directory hardening")
        for marker in (
            "class _CheckedReporter",
            "ReporterFailure",
            "extension failure",
        ):
            require(reporter + "\n" + errors, marker, "reporter boundary")
        require(engine, "_CheckedReporter.new", "engine checked reporter")
        require(reporter, "for reporter in _reporters", "composite forwarding")

    def check_performance_fixes() -> None:
        buffer = read("src/choices/buffer.telos")
        data = read("src/choices/data.telos")
        example = read("src/choices/example.telos")
        database = read("src/database/database.telos")
        codec = read("src/database/codec.telos")
        require(buffer, "_openSpans.removeAt(_openSpans.size - 1)", "span stack pop")
        require(buffer, "_closedSpans.at(id, put: Some.new(closed))", "linear span ordering")
        require(data, "_labelStack.removeAt(_labelStack.size - 1)", "label stack pop")
        require(data, "_sizeStack.removeAt(_sizeStack.size - 1)", "size stack pop")
        require(example, "parts.join", "example signature builder")
        require(database, "parts.join", "database signature builder")
        require(codec, "databaseModel._DatabaseSignatures.example(example)", "database signature validation")
        reject(buffer, "while id < _nextSpanId {\n      for span in _spans", "quadratic span ordering")

    def check_public_api_docs_version() -> None:
        facade = read("src/hypothesis.telos")
        docs = read("docs/extension-api.md")
        design = read("docs/design/phase-11-hardening.md")
        manifest = read("telos.toml")
        for marker in (
            "const ChoiceProvider =",
            "const ChoiceProviderFactory =",
            "const SystemRandomChoiceProvider =",
            "const ScriptedChoiceProvider =",
            "const StrategyBase =",
            "const ShrinkPass =",
            "const Shrinker =",
            "const ReporterFailure =",
        ):
            require(facade, marker, "root facade")
        for marker in (
            "Provider contract",
            "Strategy contract",
            "Shrink-pass contract",
            "Database contract",
            "Reporter contract",
            "Conformance matrix",
            "Performance boundary",
        ):
            require(docs, marker, "extension docs")
        require(design, "Phase 11 Extension Hardening Design", "phase design")
        if 'version = "0.1.0"' not in manifest:
            require(manifest, 'version = "0.1.0-phase.11"', "manifest version")

    def check_imports_privacy_and_placeholders() -> None:
        missing: list[str] = []
        for path in sorted((root / "src").rglob("*.telos")):
            source = path.read_text(encoding="utf-8")
            for module in re.findall(r'(?m)^import\s+[^\n]+\s+from\s+"([^"]+)"', source):
                if not (root / "src" / f"{module}.telos").exists():
                    missing.append(f"{path.relative_to(root)} -> {module}")
        if missing:
            raise AssertionError("missing internal imports: " + ", ".join(missing))
        reject(read("docs/extension-api.md"), "remain Phase 11 work", "stale Phase 11 deferral")
        reject(read("README.md"), "remain Phase 11 work", "stale README deferral")
        reject(read("src/hypothesis.telos"), "Stable root façade for the Phase 10 package", "stale facade phase")

    checks = [
        ("Phase 11 contracts exist", check_contract_files),
        ("choice providers and engine injection", check_providers),
        ("strategy and shrink-pass extensions", check_strategy_and_shrink_extensions),
        ("database and reporter hardening", check_database_and_reporter_hardening),
        ("performance corrections", check_performance_fixes),
        ("public API docs and version", check_public_api_docs_version),
        ("imports privacy and placeholders", check_imports_privacy_and_placeholders),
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
    print(f"{len(checks) - len(failures)} passed, {len(failures)} failed")
    return 1 if failures else 0


def main() -> int:
    args = parse_args()
    return verifier(args.root.resolve())


if __name__ == "__main__":
    sys.exit(main())
