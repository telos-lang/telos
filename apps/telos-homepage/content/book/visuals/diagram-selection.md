# Selecting a diagram

The primary question is what relationship the reader must understand. The simplest adequate format wins.

| Reader's question | Recommended view |
|---|---|
| What are the members of this subsystem? | Organization map |
| What is the inheritance structure? | Hierarchy |
| How do classes correspond to metaclasses? | Parallel hierarchy |
| Which nominal, structural or conformance relations hold? | Relation graph |
| What belongs to a value's state and what is behavior? | Anatomy |
| Where do the resulting fields originate? | Composition |
| Why can these generic stages connect? | Pipeline |
| Which cases, routes or capabilities are supported? | Matrix |
| What executes in what order? | Sequence |
| What lifecycle transition is possible? | State machine |
| Which types are more general or specific? | Type lattice |
| Which positional or keyed coordinates are carried through? | Structural lanes |
| Which source coordinates correspond to target coordinates? | Coordinate map |
| Which members and contracts belong to a declaration or callable? | Declaration map |
| Why is a route selected or ambiguous? | Dispatch resolution |
| Where does delegated authority cross a boundary? | Authority boundary |
| Which premises establish a judgment? | Derivation |
| Which computations occur at which phase? | Evaluation phases |
| Which versions share storage? | Storage graph |
| What is the short local shape or folder tree? | ASCII |

For a complex chapter, use an overview plus a detail view: a Decorator family map followed by a sequence diagram for one logging recipe, or a class-tower overview followed by a class/metaclass correspondence view. Do not create a duplicate visual solely to repeat a nearby paragraph.

Further work: compiler-produced relationship graphs, unrestricted collision-aware routing, executable branch semantics where available, and automatic source identity extraction. Until supported, use accurate ASCII, Mermaid, explicit tables or a carefully reviewed static illustration.
