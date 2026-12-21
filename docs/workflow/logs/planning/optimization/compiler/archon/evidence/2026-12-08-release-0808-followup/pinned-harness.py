#!/usr/bin/env python3
"""Release archon-check benchmark with isolated compiler state.

The harness copies the selected package roots and their path dependencies into
a standalone temporary sandbox. This isolates package-local .telos state from
the developer worktree without activating repository-workspace discovery.
Each cold sample removes every .telos directory in the sandbox and the package
target directory. Warm samples reuse both while still launching a new archon
process per sample.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import platform
import re
import shutil
import statistics
import subprocess
import tempfile
import time
from datetime import datetime, timezone
from pathlib import Path
from typing import Any


def run_text(args: list[str], *, cwd: Path) -> str:
    return subprocess.run(
        args,
        cwd=cwd,
        check=True,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    ).stdout.strip()


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def path_dependency_manifests(manifest_path: Path) -> list[Path]:
    dependencies: list[Path] = []
    section = ""
    path_pattern = re.compile(r'\bpath\s*=\s*"([^"]+)"')
    for line in manifest_path.read_text().splitlines():
        stripped = line.strip()
        if stripped.startswith("[") and stripped.endswith("]"):
            section = stripped.strip("[]")
            continue
        if not (section == "dependencies" or section.startswith("dependencies.") or section == "dev-dependencies" or section.startswith("dev-dependencies.")):
            continue
        match = path_pattern.search(line)
        if match:
            dependencies.append((manifest_path.parent / match.group(1) / "Archon.toml").resolve())
    return dependencies


def copy_package_closure(repo: Path, sandbox: Path, manifest_rel: str, copied: set[str], *, include_state: bool = True) -> None:
    manifest = (repo / manifest_rel).resolve()
    try:
        manifest.relative_to(repo)
    except ValueError as error:
        raise SystemExit(f"path dependency is outside repository: {manifest}") from error
    if not manifest.is_file():
        raise SystemExit(f"missing package manifest: {manifest}")

    package_root = manifest.parent
    relative_root = package_root.relative_to(repo)
    key = str(relative_root)
    if key in copied:
        return

    def ignore_generated(directory, names):
        ignored = set(shutil.ignore_patterns("target", ".git")(directory, names))
        if not include_state and Path(directory) == package_root and ".telos" in names and (Path(directory) / ".telos").is_dir():
            ignored.add(".telos")
        return ignored

    shutil.copytree(
        package_root,
        sandbox / relative_root,
        dirs_exist_ok=True,
        ignore=ignore_generated,
    )
    copied.add(key)

    for dependency_manifest in path_dependency_manifests(manifest):
        try:
            dependency_rel = dependency_manifest.relative_to(repo)
        except ValueError as error:
            raise SystemExit(f"path dependency is outside repository: {dependency_manifest}") from error
        copy_package_closure(repo, sandbox, str(dependency_rel), copied, include_state=include_state)


def clear_package_state(sandbox: Path, package_roots: set[str]) -> list[str]:
    removed: list[str] = []
    for relative_root in sorted(package_roots):
        state = sandbox / relative_root / ".telos"
        if state.is_dir():
            removed.append(str(state.relative_to(sandbox)))
            shutil.rmtree(state)
    return removed


def sample(
    *,
    binary: Path,
    toolchain: Path,
    worktree: Path,
    manifest: str,
    target_dir: Path,
    log_dir: Path,
    label: str,
    index: int,
    perf_report: Path | None = None,
    perf_level: str = "detailed",
    perf_run_id: str | None = None,
) -> dict[str, Any]:
    command = [str(binary)]
    if perf_report is not None:
        command.extend([
            "--perf-report",
            str(perf_report),
            "--perf-level",
            perf_level,
            "--perf-run-id",
            perf_run_id or f"{label}-{index:02d}",
        ])
    command.extend([
        "check",
        "--toolchain",
        str(toolchain),
        "--manifest-path",
        str(worktree / manifest),
        "--target-dir",
        str(target_dir),
        "--offline",
        "--plain",
    ])
    started = time.perf_counter()
    proc = subprocess.run(
        command,
        cwd=worktree,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    elapsed_ms = (time.perf_counter() - started) * 1000.0
    prefix = log_dir / f"{label}-{index:02d}"
    prefix.with_suffix(".stdout.log").write_text(proc.stdout)
    prefix.with_suffix(".stderr.log").write_text(proc.stderr)
    sample_result = {
        "index": index,
        "elapsed_ms": elapsed_ms,
        "returncode": proc.returncode,
        "command": command,
    }
    if perf_report is not None:
        sample_result["perf_report"] = str(perf_report)
        sample_result["perf_report_exists"] = perf_report.is_file()
        if perf_report.is_file():
            sample_result["perf_report_sha256"] = sha256(perf_report)
    return sample_result


def summary(samples: list[dict[str, Any]]) -> dict[str, Any]:
    successful = [sample["elapsed_ms"] for sample in samples if sample["returncode"] == 0]
    if not successful:
        return {
            "successful": 0,
            "failed": len(samples),
            "median_ms": None,
            "mad_ms": None,
            "min_ms": None,
            "max_ms": None,
        }
    median_ms = statistics.median(successful)
    mad_ms = statistics.median(abs(value - median_ms) for value in successful)
    return {
        "successful": len(successful),
        "failed": len(samples) - len(successful),
        "median_ms": median_ms,
        "mad_ms": mad_ms,
        "min_ms": min(successful),
        "max_ms": max(successful),
    }


def markdown(report: dict[str, Any]) -> str:
    lines = [
        "# Release `archon check` isolated-state benchmark",
        "",
        f"- Timestamp: `{report['timestamp_utc']}`",
        f"- Source ref: `{report['source_ref']}`",
        f"- Source commit: `{report['source_commit']}`",
        f"- Archon SHA-256: `{report['archon_sha256']}`",
        f"- Universe artifact SHA-256: `{report['universe_sha256']}`",
        f"- Host: `{report['host']}`",
        f"- Rustc: `{report['rustc']}`",
        "",
        "## Protocol",
        "",
        "- Every timed sample launches a fresh `archon` process.",
        "- State-cold samples remove package-root `.telos` compiler-state directories in the standalone sandbox and remove the package target directory before every sample.",
        "- State-warm samples reuse the package-local `.telos` state and target directory left by the final state-cold sample.",
        "- Sandbox creation, state cleanup and report I/O are outside timed regions.",
        "",
        "## Results",
        "",
        "| Package | Cold median | Cold MAD | Warm median | Warm MAD | Warm / cold | Exit |",
        "|---|---:|---:|---:|---:|---:|---:|",
    ]
    for package in report["packages"]:
        cold = package["cold_summary"]
        warm = package["warm_summary"]
        ratio = (
            warm["median_ms"] / cold["median_ms"]
            if cold["median_ms"] and warm["median_ms"]
            else None
        )
        exit_code = package["cold_samples"][-1]["returncode"] if package["cold_samples"] else None
        lines.append(
            f"| `{package['name']}` | "
            f"{cold['median_ms']:.2f} ms | {cold['mad_ms']:.2f} ms | "
            f"{warm['median_ms']:.2f} ms | {warm['mad_ms']:.2f} ms | "
            f"{ratio:.3f}× | {exit_code} |"
            if ratio is not None
            else f"| `{package['name']}` | n/a | n/a | n/a | n/a | n/a | {exit_code} |"
        )
    lines.extend(["", "## Raw samples", ""])
    for package in report["packages"]:
        cold_values = [round(s["elapsed_ms"], 2) for s in package["cold_samples"]]
        warm_values = [round(s["elapsed_ms"], 2) for s in package["warm_samples"]]
        lines.append(f"- **{package['name']}** cold: `{cold_values}`; warm: `{warm_values}`")
    lines.append("")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "manifests",
        nargs="+",
        help="Manifest paths relative to the repository root.",
    )
    parser.add_argument("--binary", default="target/release/archon")
    parser.add_argument("--cold-runs", type=int, default=3)
    parser.add_argument("--warm-runs", type=int, default=5)
    parser.add_argument("--output", required=True)
    parser.add_argument(
        "--perf-reports",
        action="store_true",
        help="Request one telos-observability JSON report per sample. Requires an observability-enabled Archon binary.",
    )
    parser.add_argument(
        "--perf-level",
        choices=("summary", "detailed", "trace"),
        default="detailed",
        help="Observability detail level used with --perf-reports.",
    )
    parser.add_argument("--keep-sandbox", action="store_true")
    args = parser.parse_args()

    repo = Path(run_text(["git", "rev-parse", "--show-toplevel"], cwd=Path.cwd())).resolve()
    binary = (repo / args.binary).resolve() if not Path(args.binary).is_absolute() else Path(args.binary).resolve()
    if not binary.is_file():
        raise SystemExit(f"missing archon binary: {binary}")

    output = Path(args.output).resolve()
    output.mkdir(parents=True, exist_ok=True)
    temp_root = Path(tempfile.mkdtemp(prefix="archon-check-bench-"))
    isolated = temp_root / "sandbox"
    isolated.mkdir()
    targets = temp_root / "targets"
    targets.mkdir()

    copied: set[str] = set()
    for manifest in args.manifests:
        copy_package_closure(repo, isolated, manifest, copied)

    try:
        source_commit = run_text(["git", "rev-parse", "HEAD"], cwd=repo)
        dirty_status = run_text(["git", "status", "--porcelain"], cwd=repo)
        universe = Path('/Users/altunhasanli/telos-perf-targets/qualification-toolchain-1821b335-20261208') / "artifacts/universe.telosc"
        report: dict[str, Any] = {
            "timestamp_utc": datetime.now(timezone.utc).isoformat(),
            "source_ref": "working-tree package snapshot",
            "source_commit": source_commit,
            "developer_worktree_dirty": bool(dirty_status),
            "developer_worktree_status": dirty_status.splitlines(),
            "sandbox_packages": sorted(copied),
            "archon_binary": str(binary),
            "archon_sha256": sha256(binary),
            "universe_sha256": sha256(universe),
            "host": f"{platform.system()} {platform.release()} {platform.machine()}",
            "rustc": run_text(["rustc", "--version"], cwd=repo),
            "cold_runs": args.cold_runs,
            "warm_runs": args.warm_runs,
            "perf_reports": args.perf_reports,
            "perf_level": args.perf_level if args.perf_reports else None,
            "packages": [],
        }
        for manifest in args.manifests:
            manifest_path = isolated / manifest
            if not manifest_path.is_file():
                raise SystemExit(f"missing manifest in isolated sandbox: {manifest}")
            package_name = manifest_path.parent.name
            package_log_dir = output / package_name
            package_log_dir.mkdir(parents=True, exist_ok=True)
            package_perf_dir = package_log_dir / "perf"
            if args.perf_reports:
                package_perf_dir.mkdir(parents=True, exist_ok=True)
            target_dir = targets / package_name
            cold_samples: list[dict[str, Any]] = []
            warm_samples: list[dict[str, Any]] = []
            cold_state_removed: list[list[str]] = []

            for index in range(1, args.cold_runs + 1):
                cold_state_removed.append(clear_package_state(isolated, copied))
                shutil.rmtree(target_dir, ignore_errors=True)
                cold_samples.append(
                    sample(
                        binary=binary,
                        toolchain=Path('/Users/altunhasanli/telos-perf-targets/qualification-toolchain-1821b335-20261208'),
                        worktree=isolated,
                        manifest=manifest,
                        target_dir=target_dir,
                        log_dir=package_log_dir,
                        label="state-cold",
                        index=index,
                        perf_report=(package_perf_dir / f"state-cold-{index:02d}.json") if args.perf_reports else None,
                        perf_level=args.perf_level,
                        perf_run_id=f"archon.check.{package_name}.state-cold.{index:02d}",
                    )
                )

            for index in range(1, args.warm_runs + 1):
                warm_samples.append(
                    sample(
                        binary=binary,
                        toolchain=Path('/Users/altunhasanli/telos-perf-targets/qualification-toolchain-1821b335-20261208'),
                        worktree=isolated,
                        manifest=manifest,
                        target_dir=target_dir,
                        log_dir=package_log_dir,
                        label="state-warm",
                        index=index,
                        perf_report=(package_perf_dir / f"state-warm-{index:02d}.json") if args.perf_reports else None,
                        perf_level=args.perf_level,
                        perf_run_id=f"archon.check.{package_name}.state-warm.{index:02d}",
                    )
                )

            report["packages"].append(
                {
                    "name": package_name,
                    "manifest": manifest,
                    "target_dir": str(target_dir),
                    "cold_state_removed": cold_state_removed,
                    "cold_samples": cold_samples,
                    "warm_samples": warm_samples,
                    "cold_summary": summary(cold_samples),
                    "warm_summary": summary(warm_samples),
                }
            )

        (output / "results.json").write_text(json.dumps(report, indent=2) + "\n")
        (output / "RESULTS.md").write_text(markdown(report))
        print(output / "RESULTS.md")
        return 0
    finally:
        if args.keep_sandbox:
            print(f"isolated sandbox retained at {isolated}")
        else:
            shutil.rmtree(temp_root, ignore_errors=True)


if __name__ == "__main__":
    raise SystemExit(main())
