#!/usr/bin/env python3
from pathlib import Path
from collections import Counter
import re, sys

root = Path(__file__).resolve().parents[1] / 'type'
files = [p for p in root.glob('*.md') if p.name != 'README.md']
ids, names = [], []
for f in files:
    s = f.read_text(encoding='utf-8')
    ids.extend(re.findall(r'@id\((T\d{4})\)', s))
    names.extend(re.findall(r'@name\(([^)]+)\)', s))
idset = set(ids)
errors = []

for label, values in [('ID', ids), ('name', names)]:
    for value, count in Counter(values).items():
        if count > 1:
            errors.append(f'duplicate {label}: {value} ({count})')

for name in names:
    if not re.fullmatch(r'[a-z][a-z0-9-]*(?:\.[a-z][a-z0-9-]*)+', name):
        errors.append(f'invalid semantic path: {name}')

for f in root.glob('*.md'):
    s = f.read_text(encoding='utf-8')
    for ref in set(re.findall(r'T\d{4}', s)):
        if ref not in idset:
            errors.append(f'{f.name}: dangling reference {ref}')
    if s.count('```') % 2:
        errors.append(f'{f.name}: unbalanced markdown code fences')

for f in files:
    s = f.read_text(encoding='utf-8')
    fids = re.findall(r'@id\((T\d{4})\)', s)
    nums = [int(x[1:]) for x in fids]
    if nums != sorted(nums):
        errors.append(f'{f.name}: law IDs are not ascending')
    m = re.search(r'\*\*Identifier range used here:\*\* `?(T\d{4})[–-](T\d{4})`?', s)
    if not m or (m.group(1), m.group(2)) != (fids[0], fids[-1]):
        errors.append(f'{f.name}: identifier range header does not match contained laws')


def expand_refs(text):
    refs = set(re.findall(r'T\d{4}', text))
    for a, b in re.findall(r'(T\d{4})[–-](T\d{4})', text):
        lo, hi = int(a[1:]), int(b[1:])
        refs |= {x for x in idset if lo <= int(x[1:]) <= hi}
    return refs

for f in files:
    current = []
    for lineno, line in enumerate(f.read_text(encoding='utf-8').splitlines(), 1):
        if line.startswith('## ') or line.startswith('### '):
            current = re.findall(r'T\d{4}', line)
        if line.startswith('**Depends on:**') and current:
            current_floor = min(int(x[1:]) for x in current)
            for dep in expand_refs(line):
                if dep in idset and int(dep[1:]) >= current_floor:
                    errors.append(
                        f'{f.name}:{lineno}: dependency {dep} is not lower than {current}'
                    )


# The registry is a formal-law view, not an alternate semantic authority. These
# assertions keep the high-risk structural rules aligned with their owning and
# companion specifications. They intentionally use stable normative markers,
# rather than attempting to parse the full prose grammar.
specs_root = root.parents[2]


def read_spec(relative):
    path = specs_root / relative
    if not path.is_file():
        errors.append(f'missing canonical specification: {relative}')
        return ''
    return path.read_text(encoding='utf-8')


def require_match(invariant, relative, pattern):
    if not re.search(pattern, read_spec(relative), re.MULTILINE | re.DOTALL):
        errors.append(
            f'cross-spec invariant {invariant!r} missing from {relative}: {pattern!r}'
        )


def require_absent(invariant, relative, pattern):
    if re.search(pattern, read_spec(relative), re.IGNORECASE):
        errors.append(
            f'cross-spec invariant {invariant!r} violated by {relative}: {pattern!r}'
        )


tuple_registry = 'lang/typing/type/type.tuple.md'
record_registry = 'lang/typing/type/type.record-row.md'
tuple_companion = 'lang/typing/tuple-and-record-typing.md'
structural_products = 'lang/reflection/structural.md'
arguments = 'lang/callables/arguments.md'
closures = 'lang/callables/closures.md'
kind_registry = 'lang/typing/type/type.kind.md'
domains = 'lang/typing/type-level-domains.md'
reflection_registry = 'lang/typing/type/type.reflection-pattern.md'
runtime_reflection = 'lang/reflection/runtime-typing.md'

require_match('Tuple<> == Unit', tuple_registry, r'Tuple<>\s*≡\s*Unit\s*≡\s*\(\)')
require_match('Tuple<> == Unit', tuple_companion, r'Tuple<>\s*≡\s*Unit\s*≡\s*\(\)')
require_match(
    'negative Tuple indexing',
    tuple_registry,
    r'I\s*>=\s*0\s*->\s*I\s*\nI\s*<\s*0\s*->\s*N\s*\+\s*I',
)
require_match('negative Tuple indexing', tuple_companion, r'I\s*>=\s*0.*N\s*\+\s*I')
require_match('closed Tuple no width subtyping', tuple_registry, r'\(A, B\) </: \(A,\)')
require_match('closed Tuple no width subtyping', tuple_companion, r'does not apply implicit width subtyping to closed tuple')
require_match(
    'open Tuple remainder subtyping',
    tuple_registry,
    r'PositionalTupleRemainderSubtype.*LabeledTupleRemainderSubtype.*CompleteTupleRemainderIsLaneWise',
)
require_match('open Tuple remainder subtyping', tuple_companion, r'If the source positional lane is open, the target positional lane must also be open')
require_match('no Tuple optionality', tuple_registry, r'Fixed positional and\s+labeled entries are always required')
require_absent('no Tuple optionality', tuple_registry, r'\boptional(?:ity)?\b')
require_match('closed Record no implicit width subtyping', record_registry, r'\{ x: A, y: B \} </: \{ x: A \}')
require_match('closed Record no implicit width subtyping', tuple_companion, r'does not apply implicit width subtyping to closed tuple or record')
require_match('open Record width compatibility', record_registry, r'\{ x: A, y: B \} <: \{ x: A, \.\.\. \}')
require_match('open Record width compatibility', tuple_companion, r'Width subtyping is enabled by an explicit open remainder in the target')
require_match('Record optional presence', record_registry, r'OptionalTargetFieldCompatibility')
require_match('Record optional presence', tuple_companion, r'### 10\.3 Optional Record fields')
require_match('FieldKey domain', record_registry, r'Symbol \| String \| Int \| Bool')
require_match('FieldKey domain', structural_products, r'type FieldKey = Symbol \| String \| Int \| Bool')
require_match('Tuple-native rest capture', arguments, r'Closure \*rest -> positional Tuple')
require_match('Tuple-native rest capture', closures, r'Closure \*rest -> positional Tuple')
require_match('Tuple<> == Unit', arguments, r'Tuple<> == Unit')
require_match('Tuple<> == Unit', closures, r'Tuple<> == Unit')
require_match('variadic kind law uses the concrete lane domains', kind_registry, r'Concrete Telos variadic\s+lanes and their binder domains are defined in')
require_match(
    'pack binders capture pack values, not kinds',
    domains,
    r'(?s)`\*Ts` / `\*Ts: Type` \| `Type` \| `PositionalPack<Type>`.*`\*\*\*Es` \| `Type` \| `CompletePack<Type>`',
)
require_match('type-form classifier law', kind_registry, r'(?s)@id\(T0062\).*a ⦂ TypeForm<k> iff \(typeLevel\(a\) and kind\(a\) == k\)')
require_match('type-form classifier invariant', domains, r'\*\*DOM-TYPE-FORM\*\*')
require_absent('no Domain wrapper or eta rule', domains, r'\*\*DOM-ETA\*\*|intrinsic data Domain\b')
require_match('class objects denote their instances', 'lang/typing/type-values.md', r'class object is both a live dispatch object and a type-level value denoting\s+its instance family')
require_absent('no generic metaclass kind claim', 'lang/typing/type-values.md', r'Meta\(G\) <: TypeForm')
require_absent('no kinded pack domains in the kind registry', kind_registry, r'uses\s+`TypePack`')
require_match('runtime is right side must be TestOf', 'lang/typing/type-tests.md', r'TestOf<B>')
require_match('reflection conservatism law', reflection_registry, r'(?s)@id\(T1062\).*runtimeReflectionMustNotInventDefinitiveRelation')
require_match(
    'runtime reflection preserves conservative unknown outcomes',
    runtime_reflection,
    r'Reification fails closed for runtime forms that have no canonical\s+source-owned descriptor representation rather than fabricating an approximate',
)

if errors:
    print('REGISTRY VALIDATION: FAILED')
    for e in errors:
        print(f'- {e}')
    sys.exit(1)

print('REGISTRY VALIDATION: PASSED')
print(f'specification files: {len(files)}')
print(f'laws: {len(ids)}')
print(f'unique IDs: {len(set(ids))}')
print(f'unique semantic paths: {len(set(names))}')
print('dangling references: 0')
print('forward/self explicit dependencies: 0')
print('cross-spec canonical assertions: passed')
