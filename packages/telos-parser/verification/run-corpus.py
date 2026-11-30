#!/usr/bin/env python3
"""Rust syntax classification and bounded Telos corpus smoke tests.

This compares syntax acceptance and token coverage, NOT normalized AST equality.
A generated consumer is isolated in a temporary directory and never changes the
normal package test target or the canonical Universe.
"""
import argparse
import json
import pathlib
import subprocess
import tempfile
import sys

HERE = pathlib.Path(__file__).resolve().parent
PACKAGE = HERE.parent
ROOT = PACKAGE.parent.parent

def quote(value):
    # Telos ordinary strings use the same five basic escape spellings.
    # Do not emit JSON's \u escapes: Telos string grammar does not accept them.
    return '"' + value.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n").replace("\r", "\\r").replace("\t", "\\t") + '"'

def classify(binary, paths):
    completed = subprocess.run([str(binary), *map(str, paths)], text=True,
                               capture_output=True, timeout=180, check=True)
    counts = {}
    for line in completed.stdout.splitlines():
        path, count = line.rsplit("\t", 1)
        counts[pathlib.Path(path)] = int(count)
    if set(counts) != set(paths):
        raise RuntimeError("reference classifier omitted or duplicated input paths")
    return counts

def generate_consumer(directory, paths, counts):
    manifest = """[package]
name = "telos-parser-corpus"
namespace = "parser_corpus"
version = "0.1.0"

[lib]

[dependencies]
telos-parser = { path = %s }
testkit = { path = %s }

[tests]
namespace = "parser_corpus_tests"
path = "tests"

[[test]]
name = "corpus"
entry = "parser_corpus_tests.main"
""" % (json.dumps(str(PACKAGE)), json.dumps(str(ROOT / "packages/testkit")))
    (directory / "Archon.toml").write_text(manifest)
    (directory / "src").mkdir()
    (directory / "src/.telos").write_text('@!documentation("Isolated parser corpus consumer.")\n')
    target = directory / "tests"
    target.mkdir(parents=True)
    (target / ".telos").write_text("expose .main\n")
    lines = [
        "from testkit import Suite, Harness",
        "from telos_parser import SourceDocument, TokenIndex, TokenKind, parseModule(_)",
        'let suite = Suite("telos-parser.corpus")',
    ]
    for path in paths:
        source = path.read_bytes().decode('utf-8')
        label = str(path.relative_to(ROOT))
        lines.extend([
            "suite.case(" + quote(label) + ") || {",
            "  let source = SourceDocument(" + quote(source) + ")",
            "  let output = parseModule(source)",
            "  let mut i = 0",
            "  let mut end = 0",
            "  while i < output.tokens.size {",
            "    let token = output.tokens.at(TokenIndex(i))",
            '    if token.span.start.value != end or not token.span.isValidFor(source.text) { throw Error("token coverage") }',
            "    end = token.span.end.value",
            "    i = i + 1",
            "  }",
            '  if end != source.text.byteCount { throw Error("lost source bytes") }',
            '  if not (output.tokens.at(TokenIndex(i - 1)).kind === TokenKind::Eof) { throw Error("missing EOF") }',
        ])
        if counts[path] == 0:
            lines.append('  if output.diagnostics.size != 0 { throw Error("reference accepted; self-hosted parser rejected: " + output.diagnostics.at(0).message) }')
        lines.append("}")
    lines.extend(["let harness = Harness()", "harness.register(suite)", "harness.run"])
    (target / "main.telos").write_text("\n".join(lines) + "\n")

def sources(directory):
    return sorted(p for p in directory.rglob("*") if p.is_file() and (p.suffix == ".telos" or p.name == ".telos"))

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--rlib", required=True, type=pathlib.Path)
    parser.add_argument("--corpus", choices=["fixtures", "self", "universe", "all"], default="all")
    parser.add_argument("--reference-only", action="store_true")
    parser.add_argument("--batch-size", type=int, default=8)
    parser.add_argument("--timeout", type=int, default=180)
    parser.add_argument("--limit", type=int)
    args = parser.parse_args()
    if args.batch_size < 1 or args.timeout < 1 or (args.limit is not None and args.limit < 1):
        parser.error("batch size, timeout and limit must be positive")
    paths = []
    if args.corpus in ("fixtures", "all"):
        paths += sources(HERE / "fixtures/reference")
    if args.corpus in ("self", "all"):
        paths += sources(PACKAGE / "src") + sources(PACKAGE / "tests")
    if args.corpus in ("universe", "all"):
        paths += sources(ROOT / "packages/universe/src")
    paths = list(dict.fromkeys(paths))
    if args.limit:
        paths = paths[:args.limit]
    with tempfile.TemporaryDirectory(prefix="telos-parser-corpus-") as tmp:
        temp = pathlib.Path(tmp)
        binary = temp / "classify"
        subprocess.run(["rustc", "--edition=2024", str(HERE / "classify-reference.rs"),
                        "-L", "dependency=" + str(ROOT / "target/debug/deps"),
                        "--extern", "telos_ast=" + str(args.rlib.resolve()), "-o", str(binary)], check=True)
        counts = classify(binary, paths)
        accepted = sum(n == 0 for n in counts.values())
        print(f"Reference corpus: {len(paths)} files; {accepted} accepted; {len(paths)-accepted} with diagnostics", flush=True)
        for path, count in counts.items():
            if count:
                print(f"REFERENCE-DIAGNOSTICS\t{count}\t{path.relative_to(ROOT)}")
        if args.reference_only:
            return 0
        failures = 0
        for i in range(0, len(paths), args.batch_size):
            directory = temp / f"batch-{i // args.batch_size}"
            directory.mkdir()
            batch = paths[i:i + args.batch_size]
            generate_consumer(directory, batch, counts)
            command = [str(ROOT / "target/debug/archon"), "test", "--toolchain", str(ROOT),
                       "--manifest-path", str(directory / "Archon.toml"), "--offline",
                       "--plain", "--test", "corpus"]
            print(f"Runtime batch {i // args.batch_size}: {len(batch)} files", flush=True)
            try:
                result = subprocess.run(command, text=True, stdout=subprocess.PIPE,
                                        stderr=subprocess.STDOUT, timeout=args.timeout)
            except subprocess.TimeoutExpired:
                print("BATCH-TIMEOUT", flush=True)
                failures += 1
                continue
            print(result.stdout, end="", flush=True)
            if "toolchain.selection.failed" in result.stdout:
                print("BLOCKED: toolchain validation failed before corpus execution", flush=True)
                return 2
            failures += result.returncode != 0
        print(f"Runtime batches failing: {failures}")
        return int(bool(failures))

if __name__ == "__main__":
    sys.exit(main())
