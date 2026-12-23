#!/usr/bin/env python3
"""Check source module paths, local dependency acyclicity and grammar routes.

This is a structural source check, not a substitute for Telos name resolution,
trait evidence, type checking, dispatch selection, or runtime verification.
"""
from pathlib import Path
import re

PACKAGE = Path(__file__).resolve().parent.parent
SOURCE = PACKAGE / "src"
TESTS = PACKAGE / "tests"

def module_name(path, root):
    relative = path.relative_to(root)
    if relative.name == ".telos":
        return tuple(relative.parent.parts)
    return (*relative.parent.parts, relative.stem)

def inspect_modules(root):
    paths = [
        p for p in root.rglob("*")
        if p.is_file() and (p.name == ".telos" or p.suffix == ".telos")
    ]
    modules = {module_name(path, root): path for path in paths}
    assert len(modules) == len(paths), "duplicate source-module identity"
    graph = {name: set() for name in modules}

    for name, path in modules.items():
        text = path.read_text()
        for match in re.finditer(r"^(?:from|import)\s+(\.+)([\w.]+)", text, re.M):
            depth = len(match[1])
            # .telos owns its directory; ordinary files share their parent's
            # directory. A single dot selects from that containing directory.
            base = name if path.name == ".telos" else name[:-1]
            assert depth - 1 <= len(base), (path, match[0])
            base = base[:len(base) - depth + 1]
            target = (*base, *match[2].split("."))
            assert target in modules, f"{path}: missing relative module {target}"
            graph[name].add(target)

    visited = set()

    def visit(name, active):
        if name in active:
            raise AssertionError(f"local module cycle: {active + [name]}")
        if name in visited:
            return
        for dependency in sorted(graph[name]):
            visit(dependency, active + [name])
        visited.add(name)

    for name in sorted(graph):
        visit(name, [])

    return len(paths)

def inspect_routes():
    contract = (SOURCE / "grammar/context.telos").read_text()
    facade = (SOURCE / "parser.telos").read_text()
    witnesses = facade.split("impl GrammarContext for Parser {", 1)[1]
    declarations = set(re.findall(r"^  (\w+)\s*\(", contract, re.M))
    implementations = set(re.findall(r"^  (\w+)\s*\(", witnesses.split("\n}\n", 1)[0], re.M))
    assert declarations == implementations, (
        f"missing routes {declarations - implementations}; "
        f"unexpected routes {implementations - declarations}"
    )

    functions = {}
    calls = set()
    for path in (SOURCE / "grammar").glob("*.telos"):
        text = path.read_text()
        functions[path.stem.capitalize()] = set(
            re.findall(r"^export fn (\w+)", text, re.M)
        )
        calls.update(re.findall(r"\bsession\.(\w+)\(", text))

    assert calls <= declarations, f"undeclared grammar routes {calls - declarations}"
    for module, method in re.findall(r"=\s*(\w+)\.(\w+)\(self\b", witnesses):
        assert method in functions.get(module, ()), (module, method)
    return len(declarations)

def main():
    assert not (TESTS / "src").exists(), "obsolete tests/src layout"
    assert (TESTS / ".telos").is_file(), "missing test module root"
    assert "[[test]]" not in (PACKAGE / "Archon.toml").read_text(), "tests should be discovered automatically"
    cases = 0
    for path in sorted(TESTS.glob("*_test.telos")):
        source = path.read_text()
        registered = source.count("@test\n")
        assert registered > 0, f"no registered tests in {path}"
        cases += registered
    source_count = inspect_modules(SOURCE)
    test_count = inspect_modules(TESTS)
    routes = inspect_routes()
    print(f"{source_count} source modules; {test_count} test modules; {routes} grammar routes; {cases} cases")
    print("Local relative module paths, dependency graph and grammar route structure: PASS")

if __name__ == "__main__":
    main()
