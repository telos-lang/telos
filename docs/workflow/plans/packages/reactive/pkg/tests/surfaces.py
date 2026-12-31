"""Compile the checked-in upstream-dependent modules without editing the working tree."""

from __future__ import annotations

import shutil
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
ROOT = next(p for p in PACKAGE.parents if (p / "toolchain.toml").is_file())


def overloads(name: str) -> str:
    return ", ".join(
        f"{name}({params})"
        for params in ("of: _", "of: _, in: _", "of: _, options: _", "of: _, in: _, options: _")
    )


# The only difference between these builds is the public module preamble.
# Each provider compiles the exact same Telos implementation files.
EXPORTS = {
    "readonly": ("proxy", "ReadOnlySurface, readonlyView(_), readonlyViewAs(_)"),
    "observable": ("proxy", overloads("observable")),
    "pipeline": ("transform", "LiftingTransformer, " + overloads("liftPipeline")),
}

CONSUMERS = {
    "all_modes_test": "full",
    "readonly_api_test": "readonly",
    "readonly_api_write": "readonly",
    "readonly_subscript_write": "readonly",
    "observable_test": "observable",
    "observable_selector_collision": "observable",
    "pipeline_test": "pipeline",
    "ambiguous_pipeline_overload": "pipeline",
}


def copy_provider(project: Path) -> None:
    shutil.copytree(PACKAGE / "src", project / "src")
    # Resolve local dependencies from the original package before relocation.
    manifest = (PACKAGE / "Archon.toml").read_text().split("[dev-dependencies]")[0]
    manifest = manifest.replace("../../../../../../packages/", str(ROOT / "packages") + "/")
    (project / "Archon.toml").write_text(manifest)


def provider(work: Path, surface: str) -> Path:
    """Select public exports in an isolated provider. Never reuse a prior run's cache."""
    if surface == "current":
        return PACKAGE
    project = work / ("provider-" + surface)
    if project.is_dir():
        return project
    copy_provider(project)
    for module, (parent, names) in EXPORTS.items():
        if surface not in ("full", module):
            continue
        root = project / "src" / parent / ".telos"
        preamble = root.read_text()
        if f"expose .{module}\n" in preamble:
            continue
        root.write_text(f"expose .{module}\nexport ({names}) from .{module}\n" + preamble)
    return project
