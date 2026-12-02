# Language and Universe reference

The book teaches how to design and implement software in Telos. This reference section connects the explanatory book with authoritative specifications and actual Universe declarations.

## Language model

- [Class tower](../../../../../docs/spec/lang/objects/class-tower.md): Object and Value strata, Data, and SumData.
- [Class model](../../../../../docs/spec/lang/objects/class-model.md): nominal identity, inheritance and metaclasses.
- [Product data](../../../../../docs/spec/lang/product/model.md): structural components and nominal value identity.
- [Traits](../../../../../docs/spec/lang/objects/traits.md) and [surfaces](../../../../../docs/spec/lang/dispatch/surfaces.md): evidence and structural compatibility.
- [Type forms](../../../../../docs/spec/lang/typing/type-level-domains.md), [subtyping](../../../../../docs/spec/lang/typing/type/type.subtype.md), and [static evaluation](../../../../../docs/spec/lang/typing/static-evaluation.md).
- [Typed callables](../../../../../docs/spec/lang/dispatch/typed-callables.md): live and frozen behavioral capabilities.

![Class and metaclass correspondence](../visuals/gallery/class-metaclass.diagram.svg)

### Union and intersection in the subtype order

![Union and intersection in the subtype order](../patterns/structural/structural-projection/diagrams/union-intersection-lattice.diagram.svg)

Selected algebraic relations for incomparable proper types A and B, with distinct displayed nodes. Union is their least upper bound, intersection their greatest lower bound. For some concrete choices nodes coincide; this is not the full type lattice.

## Universe

Use the website's Reference section to browse source declaration candidates by module and kind, then inspect the actual source and its member definitions. The semantic atlas connects selected types, classes, metaclasses, traits and protocols through explicitly sourced relationships.

This first inventory is lexical, not a compiler-generated API surface. A source declaration's presence does not prove public visibility, successful compilation, or conformance. The independent Telosdoc application remains the canonical renderer for compiler-generated API documentation bundles.

## Status and interpretation

The specification describes intended semantics; the source inventory describes observed declarations. Compiler support can lag the specification. The atlas distinguishes the two through provenance and does not manufacture missing conformance edges.
