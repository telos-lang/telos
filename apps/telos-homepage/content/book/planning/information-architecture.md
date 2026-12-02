# Information architecture

Status: proposed.

## Reader journeys

| Reader | Entry | Progression |
|---|---|---|
| New Telos programmer | learn | idioms, style, simple case study |
| Experienced language user | philosophy | idioms, patterns, architecture |
| Library author | patterns/capabilities | structural, callable and collection patterns |
| Application architect | architecture | domain patterns, case studies |
| Framework/tooling author | advanced patterns | dispatch, mediation, reflection, static programming |

## Publication tree

The root directories are established as planning indexes. Leaf chapters are created incrementally rather than as empty placeholders.

- learn: setup, first program, packages/modules, expressions, values and objects, control flow, errors, testing.
- philosophy: semantic modeling, identity, information preservation, capabilities, phase selection, explicit authority.
- idioms: data, object lifecycle, matching, traits/protocols, generics, structural shapes, calls, iteration, errors, numerical and static programming.
- patterns: stable cross-linked catalogue grouped by domain, algebraic, structural, capabilities, behavioral, dispatch, mediation, reflection, static/numeric, collections, architecture and verification.
- style: naming, declaration organization, labels, formatting, docs, errors, abstraction and review.
- architecture: application boundaries, functional core, explicit dependencies, persistent state, authority and service composition.
- case-studies: integrated package-based tutorials.
- verification: example metadata, evidence and runner design.
- planning: editorial backlog, migration mapping and release roadmap.

## Chapter anatomy

Start with the reader's problem, then a concrete Telos solution. Explain its semantic guarantees and limitations, compare simpler or conventional approaches, present actual source or a labeled sketch, and end with trade-offs and links. For patterns include forces, applicability, consequences and related patterns. For tutorials use sequential steps and observable outcomes.

## Cross-linking

A concept has one primary instructional owner. Other chapters refer to it rather than reproducing its definition. Use relative links for in-repository sources; distinguish planned chapters from existing files. Keep pattern IDs stable when titles or locations change. Specification links must reference the current owner, not a compatibility index where a focused owner exists.

## Pattern-book refinement

Pattern categories contain named family directories; each README is a head chapter, and each distinctive variation is a separate recipe chapter. See [pattern-book plan](pattern-book.md) and [recipe standard](../patterns/recipe-standard.md). This refinement supersedes the earlier grouped chapter layout for patterns only.
