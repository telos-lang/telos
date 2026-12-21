# Planning decisions

- D1: docs/spec/lang is authoritative. Historical plans, implementation map, generated artifacts and native tables are evidence only.
- D2: use existing route_kernel and world machinery; consolidate consumers rather than design a parallel reflection dispatch kernel.
- D3: public immutable data and transparent aliases in Telos; compiler-owned semantic derivation and opaque authority-bearing storage in compiler/VM. Use native or intrinsic only for operations requiring semantic identity, authority or runtime state; never duplicate language policy across source and Rust.
- D4: keep Method exact, Family live, frozen family captured inventory, descriptor observation separate. Erasure wrappers are ordinary Universe code, not new VM dispatch categories.
- D5: retain world guards and compatibility checking. Finality is not an interception bypass, constness not a surface/subtyping distinction.
- D6: migrate by vertically executable checkpoints; no permanent fallback to Dynamic, selector text, class ancestry or erased Function.
- D7: no implementation, tests or artifact rebuild during this planning pass. Record actual gate outcomes before making claims.
- D8: prefer source-owned telosdoc and narrow implementation comments; document native/primitive registration contract, identity and failure semantics. Do not hand-edit generated native surface tables.


## Pack descriptor representation — implementation refinement, pending review

The authoritative runtime-typing enum lists Tuple but has no representation for Pack, while structural reflection requires Pack's distinct nominal owner and independent lanes. Effective method reflection fails on real inherited signatures carrying Pack nodes. To avoid collapsing Pack to Tuple, dropping methods, or hiding unknown types, the implementation introduces `TypeDescriptor::Pack(shape: PackShapeDescriptor)`, with fixed `PackElementDescriptor::{Positional,Labeled}` entries and independent `PackTailDescriptor::{Closed,Unconstrained,Typed}` tails. Portable metadata and runtime overlay representations materialize through the same algebra; projection reverses it. The new case is an explicit public API refinement awaiting review, not a claim that the old enumerated algebra already ratified it. Captured type-pack expressions and optional entries remain fail-closed until their exact forms are specified.
