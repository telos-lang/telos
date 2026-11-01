# semver

Semantic Versioning 2.0.0 values and version requirements in ordinary Telos.
The semantic representation uses persistent `data`; public operations declare
`const` and remain callable at runtime.

Implementation status: IMPLEMENTED / FOCUSED_TESTED. The package check and
seven-case runtime test target pass. The package binary and both cross-package
fixtures also check and run successfully with the refreshed tools. The
source-denied artifact regression passes, including loading and executing after
both source trees are removed.

## Versions

```telos
from semver.version import Version

const current = Version.of(1, 8, 4)
const candidate = Version.prerelease(1, 9, 0, tag: "rc", number: 2)
const next = current.nextMinor
const tagged = current.withBuild("linux.01")
```

`of` requires non-negative `Int` components. `withPrerelease` and `withBuild`
accept nonempty, dot-separated identifiers and replace the corresponding suffix.
Invalid factory arguments raise `ArgumentError`.

`parse` requires a complete SemVer version. It rejects whitespace, a leading
`v`, missing components, leading zeros in core numbers or numeric prerelease
identifiers, and non-ASCII identifier characters. Numeric components use `Int`
arithmetic without a fixed-width parsing limit. Evaluator resource budgets still
apply during static execution.

```telos
const parsed = Version.parse("1.8.4-alpha.2+f39ca1")
const valid = match parsed {
  Result::Ok(version) => version.precedes(Version.of(1, 8, 4))
  Result::Error(_) => false
}
```

Errors are exported from `semver.errors` as `VersionParseError` data. Positions
are zero-based UTF-8 byte offsets. Parsing uses `Result` matching throughout.

### Equality and precedence

`same` compares the complete version, including build metadata.
`comparePrecedence`, `precedes`, `succeeds`, and `samePrecedence` ignore build
metadata. Prereleases sort before their release; numeric identifiers sort before
text identifiers; text compares by ASCII bytes. After an equal prefix, a shorter
prerelease sequence sorts first.

`withoutPrerelease` and `withoutBuild` remove one suffix independently.
`nextMajor`, `nextMinor`, and `nextPatch` increment the named component, reset
less-significant components, and remove both suffixes.

## Requirements

```telos
from semver.requirement import Requirement

const supported = Requirement
  .atLeast(Version.of(1, 5, 0))
  .intersection(Requirement.before(Version.of(2, 0, 0)))

const accepted = supported.matches(Version.of(1, 8, 4))
```

Factories include `any`, `none`, `exactly`, `atLeast`, `greaterThan`, `atMost`,
and `before`. `exactly` means exact precedence, so build metadata does not affect
matching. `compatibleWith` supplies caret bounds:

| Input | Interval |
| --- | --- |
| `1.2.3` | `>=1.2.3 <2.0.0` |
| `0.2.3` | `>=0.2.3 <0.3.0` |
| `0.0.3` | `>=0.0.3 <0.0.4` |

`approximately` supplies tilde bounds: `1.2.3` becomes `>=1.2.3 <1.3.0`.
`union` and `intersection` operate on matching sets. `isEmpty` accounts for
both interval bounds and prerelease permissions, including intervals containing
no stable release.

### Prerelease selection

`any` and factories with stable operands admit stable versions only. A factory
with a prerelease operand also admits prereleases of that operand's exact
major/minor/patch core, subject to the bounds. `anyIncludingPrereleases` admits
every version. `includingPrereleases` expands the policies on a requirement's
retained intervals; `stableOnly` restricts them to stable versions.

Union combines permissions only where intervals overlap. Intersection intersects
permissions. For example, intersecting a prerelease-aware requirement with a
stable-only requirement excludes prereleases.

### Text syntax

Requirement text is the Telos requirement syntax, separate from strict SemVer:

```text
*                    any stable version
1.2.3  =1.2.3       exact precedence
>1.2.3  >=1.2.3     lower bound
<2.0.0  <=2.0.0     upper bound
^1.2.3  ~1.2.3      caret / tilde
1  1.*  1.x         any stable version within major 1
1.2  1.2.*          any stable version within minor 1.2
>=1.2.0 <2.0.0      conjunction
^1.2 || ^2          alternatives
```

`X` is also a wildcard. Wildcards must form a trailing suffix; `1.*.3` is
invalid. Complete versions may carry prerelease and build suffixes. Partial
versions may not. ASCII space, tab, CR, and LF separate comparators and may
surround the input or follow an operator. Empty input and empty alternatives
are errors. Commas, hyphen ranges, and parentheses are not supported.

Partial comparator bounds expand consistently: `>1.2` means `>=1.3.0`,
`<=1.2` means `<1.3.0`, and `<1.2` means `<1.2.0`. `^0` means `>=0.0.0 <1.0.0`;
`^0.0` means `>=0.0.0 <0.1.0`. `~1` spans major 1. Strict `>*` and `<*` match
nothing; the other operators on an all-wildcard version match any stable version.

Within one textual conjunction, any explicit prerelease operand opts its core
into prerelease matching across that conjunction. Thus
`>=1.2.3-rc.1 <1.2.3` can match `1.2.3-rc.2`. Alternatives keep their permissions
separate. This comparator-set rule differs from intersecting two already-formed
matching sets, and is applied only while lowering a textual conjunction.

`RequirementParseError::InvalidVersion(position, error)` gives the token's
absolute start and a `VersionParseError` relative to that token. Other requirement
error positions are absolute byte offsets. `Requirement.toString` is diagnostic
output with explicit prerelease policies; it is not a parseable serialization.

## Representation and static execution

Version suffixes, range unions, and explicit prerelease cores are persistent
recursive data. Requirements store sorted, disjoint precedence intervals. Union
splits overlaps before combining policies; adjacent equal-policy intervals
coalesce. Finite endpoints discard build metadata. Internal representation types
are not exported.

The parsers use immutable data cursors and local numeric accumulation. They use
the public `String.byte(at:)` and `String.byteSlice(_,_)` const operations, backed
by the existing deterministic Universe byte primitives. No SemVer compiler
intrinsic or runtime parser object is involved.

`tests/projects/static-consumer` is the cross-package const fixture used by the
source-denied artifact regression. Its standalone run prints `true` twice. The
source-denied test also verifies the two static results and the combined six-line
provider/consumer output.

`tests/projects/static-semantics` compares static results with runtime
recomputation for parsing, ordering, equality, bounds, prerelease policies,
caret ranges, and semantic emptiness. Its check passes, and its run prints 22
lines of `true`.

See [HANDOFF.md](HANDOFF.md) for commands, exact results, and the current gate.
