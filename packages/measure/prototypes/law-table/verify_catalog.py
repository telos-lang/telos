#!/usr/bin/env python3
"""Cross-check the prototype law table against live measure source.

The checker deliberately implements only the dimension-expression subset used
by ``src/standard/kinds``. It does not evaluate Telos or claim to validate the
compiler's static semantics.
"""

import ast
import re
from fractions import Fraction
from pathlib import Path
from tempfile import TemporaryDirectory


HERE = Path(__file__).resolve().parent
MEASURE = HERE.parents[1]
LAW_SOURCE = HERE / "src/laws.telos"
KINDS_SOURCE = MEASURE / "src/standard/kinds"

IDENTIFIER = r"[A-Za-z_]\w*"
TABLE_DECL = re.compile(rf"\btype\s+StandardLaws\s*=\s*\(")
LAW_ROW = re.compile(rf"\(\s*({IDENTIFIER})\s*,\s*({IDENTIFIER})\s*,\s*({IDENTIFIER})\s*\)")
DATA_DECL = re.compile(rf"\bdata\s+({IDENTIFIER})\s*\(")
CONST_DECL = re.compile(rf"\bconst\s+({IDENTIFIER})\s*=\s*([^\n]+)")
EXPOSE_DECL = re.compile(r"(?m)^\s*expose\s+(\.[A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*)\s*$")
EXPOSE_STATEMENT = re.compile(r"(?m)^\s*expose\b[^\n]*$")
RELEVANT_SOURCE = re.compile(
    rf"\bdata\s+{IDENTIFIER}\s*\(|\bimpl\s+(?:QuantityKind|PointKind|ProductKind|QuotientKind)\b"
)
DIMENSION_IMPL = re.compile(
    rf"\bimpl\s+(?:QuantityKind|PointKind)\s+for\s+({IDENTIFIER})\s*\{{"
    rf"(?:(?!\bimpl\b).)*?dimension\s*->\s*Dimension\s*=\s*([^\n]+)",
    re.DOTALL,
)
IMPL_HEADER = re.compile(
    rf"\bimpl\s+(ProductKind|QuotientKind)<({IDENTIFIER})>\s+for\s+({IDENTIFIER})\s*\{{([^}}]*)\}}",
    re.DOTALL,
)
OUTPUT_DECL = re.compile(rf"\btype\s+Output\s*=\s*({IDENTIFIER})\b")
METHOD_DECL = re.compile(
    rf"\b(productKind|quotientKind)\s*\(\s*_\s+{IDENTIFIER}\s*:\s*({IDENTIFIER})\s*\)\s*->\s*({IDENTIFIER})\b"
)

DimensionVector = dict[str, Fraction]


def fail(message):
    raise ValueError(message)


def strip_comments(source):
    return re.sub(r"//[^\n]*", "", source)


def table_body(source):
    source = strip_comments(source)
    matches = list(TABLE_DECL.finditer(source))
    if len(matches) != 1:
        fail(f"expected one StandardLaws declaration, found {len(matches)}")

    start = matches[0].end()
    depth = 1
    for end in range(start, len(source)):
        if source[end] == "(":
            depth += 1
        elif source[end] == ")":
            depth -= 1
            if depth == 0:
                return source[start:end]
    fail("unterminated StandardLaws tuple")


def parse_rows(source):
    """Parse a tuple body strictly; reject text that a permissive regex skips."""
    body = table_body(source)
    rows = []
    position = 0

    def skip_space(index):
        while index < len(body) and body[index].isspace():
            index += 1
        return index

    def expect(token, index):
        index = skip_space(index)
        if not body.startswith(token, index):
            preview = body[index:index + 24].replace("\n", " ")
            fail(f"expected {token!r} in StandardLaws near {preview!r}")
        return index + len(token)

    def identifier(index):
        index = skip_space(index)
        match = re.match(IDENTIFIER, body[index:])
        if match is None:
            preview = body[index:index + 24].replace("\n", " ")
            fail(f"expected kind name in StandardLaws near {preview!r}")
        return match.group(0), index + match.end()

    position = skip_space(position)
    while position < len(body):
        if rows:
            position = expect(",", position)
            position = skip_space(position)
            if position == len(body):  # Permit the normal trailing tuple comma.
                break

        position = expect("(", position)
        result, position = identifier(position)
        position = expect(",", position)
        left, position = identifier(position)
        position = expect(",", position)
        right, position = identifier(position)
        position = expect(")", position)
        rows.append((result, left, right))
        position = skip_space(position)

    if not rows:
        fail("StandardLaws must contain at least one row")
    return rows


def insert(table, key, output, row_index):
    previous = table.get(key)
    if previous is None:
        table[key] = (output, row_index)
        return
    old_output, old_row = previous
    if old_row == row_index:
        # A square law emits the same logical key twice from one source row.
        return
    if old_output != output:
        fail(f"conflicting {key}: {old_output} and {output}")
    fail(f"duplicate {key}: rows {old_row + 1} and {row_index + 1}")


def expand(rows):
    """Expand rows to directed product and quotient keys, rejecting collisions."""
    directions = {}
    seen_rows = set()
    for row_index, (result, left, right) in enumerate(rows):
        if (result, left, right) in seen_rows:
            fail(f"duplicate law row {row_index + 1}: {(result, left, right)}")
        seen_rows.add((result, left, right))
        insert(directions, ("ProductKind", left, right), result, row_index)
        insert(directions, ("ProductKind", right, left), result, row_index)
        insert(directions, ("QuotientKind", result, left), right, row_index)
        insert(directions, ("QuotientKind", result, right), left, row_index)
    return {key: value for key, (value, _row_index) in directions.items()}


def _clean(vector):
    return {axis: exponent for axis, exponent in vector.items() if exponent}


def _combine(left, right, sign=1):
    result = dict(left)
    for axis, exponent in right.items():
        result[axis] = result.get(axis, Fraction(0)) + sign * exponent
    return _clean(result)


def _scale(vector, exponent):
    return _clean({axis: power * exponent for axis, power in vector.items()})


def _integer_literal(node):
    if isinstance(node, ast.Constant) and isinstance(node.value, int):
        return node.value
    if (
        isinstance(node, ast.UnaryOp)
        and isinstance(node.op, ast.USub)
        and isinstance(node.operand, ast.Constant)
        and isinstance(node.operand.value, int)
    ):
        return -node.operand.value
    fail(f"dimension exponent must be an integer literal: {ast.unparse(node)}")


def evaluate_dimension(expression, constants, kind_definitions, owner, resolving=()):
    """Evaluate the currently used Dimension syntax without executing source."""
    try:
        tree = ast.parse(expression.strip(), mode="eval").body
    except SyntaxError as error:
        fail(f"cannot parse dimension of {owner}: {expression!r}: {error.msg}")

    resolving_constants = set()

    def resolve_kind(name):
        if name in resolving:
            fail(f"cyclic kind dimension alias: {' -> '.join((*resolving, name))}")
        definition = kind_definitions.get(name)
        if definition is None:
            fail(f"dimension of {owner} references unknown kind {name}")
        dimension_expression, local_constants = definition
        return evaluate_dimension(
            dimension_expression,
            local_constants,
            kind_definitions,
            name,
            (*resolving, name),
        )

    def resolve_constant(name):
        if name not in constants:
            fail(f"dimension of {owner} references unknown constant {name}")
        if name in resolving_constants:
            fail(f"cyclic dimension constant in {owner}: {name}")
        resolving_constants.add(name)
        value = visit(ast.parse(constants[name], mode="eval").body)
        resolving_constants.remove(name)
        return value

    def visit(node):
        if isinstance(node, ast.Name):
            return resolve_constant(node.id)

        if isinstance(node, ast.Attribute):
            if isinstance(node.value, ast.Name) and node.value.id == "Dimension" and node.attr == "one":
                return {}
            if (
                node.attr == "dimension"
                and isinstance(node.value, ast.Call)
                and isinstance(node.value.func, ast.Name)
                and not node.value.args
                and not node.value.keywords
            ):
                return resolve_kind(node.value.func.id)
            fail(f"unsupported dimension expression for {owner}: {ast.unparse(node)}")

        if isinstance(node, ast.Call):
            if (
                isinstance(node.func, ast.Attribute)
                and isinstance(node.func.value, ast.Name)
                and node.func.value.id == "Dimension"
                and node.func.attr == "base"
                and len(node.args) == 1
                and not node.keywords
                and isinstance(node.args[0], ast.Constant)
                and isinstance(node.args[0].value, str)
                and node.args[0].value
            ):
                return {node.args[0].value: Fraction(1)}
            fail(f"unsupported dimension constructor for {owner}: {ast.unparse(node)}")

        if isinstance(node, ast.BinOp):
            if isinstance(node.op, ast.Mult):
                return _combine(visit(node.left), visit(node.right))
            if isinstance(node.op, ast.Div):
                return _combine(visit(node.left), visit(node.right), -1)
            if isinstance(node.op, ast.Pow):
                return _scale(visit(node.left), Fraction(_integer_literal(node.right)))

        fail(f"unsupported dimension expression for {owner}: {ast.unparse(node)}")

    return visit(tree)


def format_dimension(vector):
    if not vector:
        return "1"
    parts = []
    for axis, exponent in sorted(vector.items()):
        parts.append(axis if exponent == 1 else f"{axis}^{exponent}")
    return " * ".join(parts)


def exposed_kind_sources(source_root):
    """Return only sources reachable through the kinds module manifests.

    Unexposed helper files are harmless, but a file containing kind or kind-law
    declarations is likely an accidentally omitted module and must not silently
    disappear from the catalog check.
    """
    source_root = Path(source_root)
    root_manifest = source_root / ".telos"
    if not root_manifest.is_file():
        fail(f"missing kinds module manifest {root_manifest}")

    sources = {root_manifest}
    pending_manifests = [root_manifest]
    visited_manifests = set()

    while pending_manifests:
        manifest = pending_manifests.pop()
        if manifest in visited_manifests:
            continue
        visited_manifests.add(manifest)

        source = strip_comments(manifest.read_text())
        statements = EXPOSE_STATEMENT.findall(source)
        modules = EXPOSE_DECL.findall(source)
        if len(statements) != len(modules):
            fail(f"{manifest}: could not parse every expose declaration")

        if len(modules) != len(set(modules)):
            fail(f"{manifest}: duplicate expose declaration")

        module_root = manifest.parent
        for module in modules:
            parts = module[1:].split(".")
            relative = Path(*parts)
            file_module = module_root / relative.with_suffix(".telos")
            directory_module = module_root / relative / ".telos"
            candidates = [path for path in (file_module, directory_module) if path.is_file()]
            if len(candidates) != 1:
                if candidates:
                    fail(f"{manifest}: ambiguous source for exposed module {module}")
                fail(f"{manifest}: exposed module {module} has no source file")

            module_source = candidates[0]
            sources.add(module_source)
            if module_source.name == ".telos":
                pending_manifests.append(module_source)

    all_sources = set(source_root.rglob("*.telos"))
    for path in sorted(all_sources - sources):
        if RELEVANT_SOURCE.search(strip_comments(path.read_text())):
            fail(
                f"{path}: unexposed source defines a kind or kind conformance; "
                f"declare it with expose in {source_root / '.telos'} or its parent manifest"
            )

    module_sources = sorted(sources - {root_manifest})
    if not module_sources:
        fail(f"no exposed kind source modules under {source_root}")
    return sorted(sources)


def load_kind_dimensions(source_root=KINDS_SOURCE):
    definitions = {}
    kinds = set()
    files = exposed_kind_sources(source_root)

    for path in files:
        source = strip_comments(path.read_text())
        local_kinds = set(DATA_DECL.findall(source))
        kinds.update(local_kinds)
        constants = dict(CONST_DECL.findall(source))
        for kind, expression in DIMENSION_IMPL.findall(source):
            if kind not in local_kinds:
                fail(f"{path}: dimension implementation for undeclared standard kind {kind}")
            if kind in definitions:
                fail(f"{path}: duplicate dimension definition for standard kind {kind}")
            definitions[kind] = (expression.strip(), constants)

    dimensions = {}
    for kind, (expression, constants) in definitions.items():
        dimensions[kind] = evaluate_dimension(expression, constants, definitions, kind)
    missing = sorted(kinds - dimensions.keys())
    if missing:
        fail(f"standard kinds lack a QuantityKind/PointKind dimension: {missing}")
    return dimensions


def validate_dimensions(rows, dimensions):
    for row_index, (result, left, right) in enumerate(rows, start=1):
        unknown = sorted({result, left, right} - dimensions.keys())
        if unknown:
            fail(f"law row {row_index} references unknown or dimensionless-unimplemented kinds: {unknown}")
        expected = _combine(dimensions[left], dimensions[right])
        actual = dimensions[result]
        if actual != expected:
            fail(
                f"dimension mismatch in law row {row_index} ({result}, {left}, {right}): "
                f"{result} is {format_dimension(actual)}, operands multiply to {format_dimension(expected)}"
            )


def load_existing_conformances(dimensions, source_root=KINDS_SOURCE):
    actual = {}
    paths = exposed_kind_sources(source_root)
    for path in paths:
        source = strip_comments(path.read_text())
        expected_impl_count = len(re.findall(r"\bimpl\s+(?:ProductKind|QuotientKind)\b", source))
        implementations = list(IMPL_HEADER.finditer(source))
        if len(implementations) != expected_impl_count:
            fail(f"{path}: could not parse every ProductKind/QuotientKind implementation")

        for implementation in implementations:
            trait, rhs, target, body = implementation.groups()
            output_match = OUTPUT_DECL.search(body)
            method_match = METHOD_DECL.search(body)
            if output_match is None or method_match is None:
                fail(f"{path}: incomplete {trait}<{rhs}> for {target} implementation")
            method_name, argument, method_output = method_match.groups()
            expected_method = "productKind" if trait == "ProductKind" else "quotientKind"
            if method_name != expected_method:
                fail(f"{path}: {trait}<{rhs}> for {target} has method {method_name}")
            output = output_match.group(1)
            if argument != rhs:
                fail(f"{path}: {trait}<{rhs}> for {target} takes {argument} instead of {rhs}")
            if method_output != output:
                fail(f"{path}: {trait}<{rhs}> for {target} returns {method_output}, but Output is {output}")
            key = (trait, target, rhs)
            if key in actual:
                fail(f"duplicate existing conformance {key}: {actual[key][1]} and {path}")
            for kind in (target, rhs, output):
                if kind not in dimensions:
                    fail(f"{path}: {trait} conformance references unknown kind {kind}")
            actual[key] = (output, path)

    return {key: value for key, (value, _path) in actual.items()}


def assert_rejected(label, operation, message=None):
    try:
        operation()
    except ValueError as error:
        if message is not None and message not in str(error):
            raise AssertionError(
                f"validator rejected {label} for the wrong reason: {error}"
            ) from error
        return
    raise AssertionError(f"validator accepted invalid input: {label}")


def check_rejections(source, rows, dimensions):
    assert_rejected("malformed table row", lambda: parse_rows(source.replace("(Area, Length, Length)", "(Area, Length)")))
    assert_rejected("duplicate law row", lambda: expand(rows + [rows[0]]))
    assert_rejected("duplicate unordered product key", lambda: expand(rows + [("Volume", "Area", "Length")]))
    assert_rejected("conflicting product key", lambda: expand(rows + [("Mass", "Density", "Length")]))
    assert_rejected("conflicting quotient key", lambda: expand(rows + [("Mass", "Density", "ElapsedTime")]))
    assert_rejected("dimension-false law", lambda: validate_dimensions([("Length", "Length", "Length")], dimensions))
    assert_rejected("unknown kind", lambda: validate_dimensions([("UnlistedKind", "Length", "Length")], dimensions))


def check_unexposed_sources_are_rejected():
    """Exercise orphan detection in an isolated tree without touching the package."""
    with TemporaryDirectory(prefix="measure-kind-catalog-") as temporary_directory:
        source_root = Path(temporary_directory) / "kinds"
        source_root.mkdir()
        (source_root / ".telos").write_text("expose .length\n")
        (source_root / "length.telos").write_text(
            'data Length()\n'
            'impl QuantityKind for Length {\n'
            '  dimension -> Dimension = Dimension.base("length")\n'
            '}\n'
        )
        (source_root / "helper.telos").write_text("const helper = 1\n")

        dimensions = load_kind_dimensions(source_root)
        if set(dimensions) != {"Length"}:
            raise AssertionError(f"exposed module selection included unexpected kinds: {dimensions}")

        orphan = source_root / "orphan.telos"
        orphan.write_text("data OrphanKind()\n")
        assert_rejected(
            "unexposed kind declaration",
            lambda: load_kind_dimensions(source_root),
            "unexposed source defines a kind or kind conformance",
        )

        orphan.write_text(
            "impl ProductKind<Length> for Length {\n"
            "  type Output = Length\n"
            "  productKind(_ rhs: Length) -> Length = self\n"
            "}\n"
        )
        assert_rejected(
            "unexposed kind-law conformance",
            lambda: load_existing_conformances(dimensions, source_root),
            "unexposed source defines a kind or kind conformance",
        )


def main():
    source = LAW_SOURCE.read_text()
    rows = parse_rows(source)
    dimensions = load_kind_dimensions()
    validate_dimensions(rows, dimensions)

    generated = expand(rows)
    actual = load_existing_conformances(dimensions)
    missing = {key: value for key, value in actual.items() if generated.get(key) != value}
    extra = {key: value for key, value in generated.items() if actual.get(key) != value}
    if missing or extra:
        fail(f"catalog differs from live conformances: missing={missing}, extra={extra}")

    check_rejections(source, rows, dimensions)
    check_unexposed_sources_are_rejected()
    print(
        f"{len(rows)} rows; {len(generated)} directions match live conformances; "
        f"dimensions match; malformed, duplicate, conflicting, unknown, and unexposed declarations rejected"
    )


if __name__ == "__main__":
    main()
