"""Fourth-arm extension for an isolated modular Aegis source snapshot.

The original source tree is never edited. This is a fixture-specific textual
extension with exact anchors, not a general Telos source transformation tool.
"""
import difflib
import re
from pathlib import Path


def replace_once(text: str, old: str, new: str) -> str:
    if text.count(old) != 1:
        raise ValueError(f"extension anchor drift: {old!r}")
    return text.replace(old, new)


def vector(text: str) -> str:
    for old, new in (
        ("ExpressionArtifact", "VectorKernelArtifact"),
        ("ExpressionText", "VectorKernelText"),
        ("Expression", "VectorKernelJob"),
        ("lowerVectorKernelJob", "lowerVector"),
    ):
        text = text.replace(old, new)
    return text


def duplicate(text: str, pattern: str) -> str:
    matches = list(re.finditer(pattern, text, re.MULTILINE))
    if len(matches) != 1:
        raise ValueError(f"extension block drift: {pattern}")
    match = matches[0]
    start = match.start()
    # A declaration's TelosDoc block belongs to the duplicated declaration,
    # not to the previous declaration. Include it when present.
    while start > 0:
        previous = text.rfind("\n", 0, start - 1) + 1
        if not text[previous:start].lstrip().startswith("///"):
            break
        start = previous
    original = text[start:match.end()]
    extension = vector(original)
    extension = (extension.replace("an expression", "a vector kernel")
                 .replace("expression", "vector kernel"))
    return replace_once(text, original, original + "\n\n" + extension)


def extend(source: Path) -> tuple[str, dict[str, dict[str, int]]]:
    """Extend every existing application baseline while retaining generic algorithms."""
    changes = {}
    patches = []
    for name in ("domain", "replication", "gateway", "broad_gateway"):
        path = source / f"{name}.telos"
        before = path.read_text()
        text = before
        if name == "domain":
            text = duplicate(text, r"^export class Expression \{[^}]*\}[^}]*\}")
            text = duplicate(text, r"^export class ExpressionArtifact \{[^}]*\}[^}]*\}")
            for alias, suffix in (("Job", "VectorKernelJob"), ("Artifact", "VectorKernelArtifact"), ("Correlated", "Pair<VectorKernelArtifact>")):
                pattern = rf"^export type {alias} = [^\n]+"
                original = re.search(pattern, text, re.MULTILINE)
                assert original is not None
                text = replace_once(text, original.group(), original.group() + " | " + suffix)
            text = duplicate(text, r"^  build\(_ job: Expression, on backend: String\) -> ExpressionArtifact \{[\s\S]*?^  \}")
        elif name == "replication":
            text = replace_once(text, "ModuleJob, ExpressionArtifact", "ModuleJob, VectorKernelJob, VectorKernelArtifact, ExpressionArtifact")
            text = duplicate(text, r"^  build\(_ job: Expression, on backend: String\) -> Pair<ExpressionArtifact> \{[\s\S]*?^  \}")
        elif name == "gateway":
            text = replace_once(text, "ModuleJob, ExpressionArtifact", "ModuleJob, VectorKernelJob, VectorKernelArtifact, ExpressionArtifact")
            text = duplicate(text, r"^export class ExpressionText \{[^}]*\}[^}]*\}")
            text = replace_once(text, "export type Request = ExpressionText | StatementText | ModuleManifest",
                                "export type Request = ExpressionText | StatementText | ModuleManifest | VectorKernelText")
            text = duplicate(text, r"^export fn lowerExpression\(_ request: ExpressionText\) -> Expression \{[\s\S]*?^\}")
            text = duplicate(text, r"^  build\(_ request: ExpressionText, on endpoint: String\) -> Pair<ExpressionArtifact> \{[\s\S]*?^  \}")
        else:
            text = replace_once(text, "ModuleJob, ExpressionArtifact", "ModuleJob, VectorKernelJob, VectorKernelArtifact, ExpressionArtifact")
            text = replace_once(text, "ModuleManifest, Ticket", "ModuleManifest, VectorKernelText, Ticket")
            text = replace_once(text, "lowerModule(_)","lowerModule(_), lowerVector(_)")
            text = duplicate(text, r"^  Self.lower\(_ request: ExpressionText\) -> Expression(?: \{[^\n]+\}|\n    = [^\n]+)")
            for line in (
                "  (request is ExpressionText and job is Expression) or",
                "  (request is ExpressionText and artifact is ExpressionArtifact) or",
                "  (key is ExpressionArtifact and result is ExpressionArtifact) or",
            ):
                if line in text:
                    text = replace_once(text, line, line + "\n" + vector(line))
                elif line.startswith("  (request is ExpressionText and job"):
                    # Expression-bodied predicate: preserve the leading
                    # equals sign, then insert the fourth disjunct.
                    body = line.strip()
                    anchor = "  = " + body
                    text = replace_once(text, anchor, anchor + "\n    " + vector(body))
                else:
                    raise ValueError(f"extension predicate anchor drift: {line!r}")
        if text == before:
            raise ValueError(f"no extension edits in {name}")
        path.write_text(text)
        patch = list(difflib.unified_diff(before.splitlines(True), text.splitlines(True),
                                         f"baseline/{name}.telos", f"extended/{name}.telos"))
        patches.extend(patch)
        changes[name + ".telos"] = {
            "added": sum(line.startswith("+") and not line.startswith("+++") for line in patch),
            "removed": sum(line.startswith("-") and not line.startswith("---") for line in patch),
        }
    return "".join(patches), changes
