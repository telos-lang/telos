#!/usr/bin/env python3
"""Assemble and check the error sources without editing the live package or compiler."""
import argparse
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[5]
BASE = ROOT / "packages/universe"
OVERLAY = HERE / "universe"
RUST = HERE / "rust"
PREVIEW = RUST / "preview"


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def sources(directory):
    return sorted(p for p in directory.rglob("*.telos") if p.is_file())


def assemble(destination):
    """Copy full modules. A module root named .telos belongs in the package."""
    require(not destination.exists(), f"Choose a new output directory. {destination} exists")
    destination.mkdir(parents=True)
    shutil.copyfile(BASE / "Archon.toml", destination / "Archon.toml")
    for root in (BASE, OVERLAY):
        for folder in ("src", "tests"):
            for path in sources(root / folder):
                output = destination / path.relative_to(root)
                output.parent.mkdir(exist_ok=True, parents=True)
                shutil.copyfile(path, output)
    # Collection modules added after ratification still use the class ABI.
    # Apply only the reviewed hunks to the assembled copy, never the checkout.
    env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
    subprocess.run(["git", "apply", "--no-index", str(HERE / "collections.patch")],
                   cwd=destination, env=env, check=True)


def content(module_dir):
    # A migration tripwire for the old source spellings. The parser owns syntax.
    return "\n".join(line.split("//", 1)[0] for path in sources(module_dir)
                     for line in path.read_text().splitlines())


def descendants(source):
    edges = re.findall(r"\bclass\s+(\w+)\s+is\s+(\w+)", source)
    reached = {"Error"}
    while True:
        new = {child for child, parent in edges if parent in reached} - reached
        if not new:
            return reached - {"Error"}
        reached.update(new)


def inventory(package):
    before = descendants(content(BASE / "src"))
    merged = content(package / "src")
    require("UnwrapError" not in before and "data UnwrapError" in content(BASE / "src"),
            "UnwrapError must remain a structured value in the live package")
    require(len(before) == 30, "The live hierarchy changed. Reconcile migration.md before checking this snapshot.")
    require(not descendants(merged), "A legacy Error subclass survived assembly")
    require(len(re.findall(r"\btrait Error\b", merged)) == 1, "Expected one Error trait")
    require(not re.search(r"\bclass Error\b", merged), "The legacy Error root survived assembly")
    names = set(re.findall(r"\b(?:data|trait|class)\s+(\w+)", merged))
    retired = before - names
    combined = merged + "\n" + content(package / "tests")
    leftovers = set(re.findall(r"\b\w+\b", combined)) & retired
    require(not leftovers, f"Retired names still referenced: {sorted(leftovers)}")
    require(not re.search(r"\bthrow\s+Error\s*\(|(?<!:)\bError\(\"|,\s*Error\s*>", combined),
            "A legacy constructor or broad Result signature survived assembly")
    print(f"{len(before)} remaining legacy Error subclasses, zero in the assembled package. "
          f"{len(sources(OVERLAY / 'src'))} overlaid source modules. "
          f"{len(sources(package / 'src'))} assembled source modules.", flush=True)


def run(args, cwd, env):
    subprocess.run(args, cwd=cwd, env=env, check=True)


def preview(temp, env):
    # Copy only source. Depend on the original telos-common, exactly like
    # the reference crate. No patch operation ever targets the checkout.
    mirror = temp / "mirror"
    ast = mirror / "telos-ast"
    shutil.copytree(ROOT / "telos-ast/src", ast / "src")
    manifest = (ROOT / "telos-ast/Cargo.toml").read_text().split("[dev-dependencies]")[0]
    manifest = manifest.replace("../telos-common", str(ROOT / "telos-common"))
    manifest += '\n[workspace]\n\n[[test]]\nname = "syntax"\npath = "tests/syntax.rs"\n'
    (ast / "Cargo.toml").write_text(manifest)
    shutil.copyfile(RUST / "Cargo.lock", ast / "Cargo.lock")
    (ast / "tests").mkdir()
    for name in ("syntax.rs", "language.telos"):
        shutil.copyfile(PREVIEW / name, ast / "tests" / name)
    run(["git", "apply", "--check", str(PREVIEW / "syntax.patch")], mirror, env)
    run(["git", "apply", str(PREVIEW / "syntax.patch")], mirror, env)
    run(["cargo", "test", "--offline", "--test", "syntax"], ast, env)


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--assemble", type=Path, metavar="NEW_DIRECTORY",
                     help="Keep a complete Universe package in a new directory")
    args = cli.parse_args()
    with tempfile.TemporaryDirectory(prefix="telos-error-check-") as name:
        temp = Path(name)
        package = args.assemble.resolve() if args.assemble else temp / "universe"
        assemble(package)
        inventory(package)
        channel = tomllib.loads((ROOT / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
        env = dict(os.environ, RUSTUP_TOOLCHAIN=channel, RUSTFLAGS="", RUSTC_WRAPPER="", CARGO_TARGET_DIR=str(temp / "target"),
                   TELOS_ERROR_PACKAGE=str(package))
        # A temporary mirror must not inherit Git worktree overrides.
        for key in ("GIT_DIR", "GIT_INDEX_FILE", "GIT_WORK_TREE", "GIT_COMMON_DIR"):
            env.pop(key, None)
        run(["cargo", "fmt", "--package", "telos-error-reference", "--", "--check"], RUST, env)
        run(["rustfmt", "--edition", "2024", "--check", str(PREVIEW / "syntax.rs")], ROOT, env)
        run(["cargo", "test", "--offline", "--locked", "--tests", "--", "--nocapture"], RUST, env)
        preview(temp, env)
        if args.assemble:
            print(f"Complete package written to {package}")
        print("Verified syntax and Rust reference behavior. Guest execution requires a compatible image.")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
