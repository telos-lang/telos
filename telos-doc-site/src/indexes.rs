//! Derived relationship indexes (docsite spec 04 §6).
//!
//! `superclass`, `subclasses`, `conformances`, `implementedBy` and `metaclass` are computed from
//! the relationship edges by this one function; no other path reads them. Sets are sorted and
//! deduplicated so the bundle is byte-stable.

use crate::doc_id::DocIds;
use phalcom_compiler_artifact::presentation::{PortableApiRelationship, PortableApiRelationshipKind, PortableApiTargetV1};
use std::collections::{BTreeMap, BTreeSet};

/// The relationship indexes of one bundle, keyed by symbol doc id.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Indexes {
    /// Direct superclass of a class.
    pub superclass: BTreeMap<String, String>,
    /// Direct subclasses of a class.
    pub subclasses: BTreeMap<String, BTreeSet<String>>,
    /// Traits a declaration conforms to.
    pub conformances: BTreeMap<String, BTreeSet<String>>,
    /// Declarations conforming to a trait.
    pub implemented_by: BTreeMap<String, BTreeSet<String>>,
    /// The metaclass doc id of a class.
    pub metaclass: BTreeMap<String, String>,
}

/// Computes [`Indexes`] from `relationships`, ignoring edges whose endpoints have no doc id.
pub fn derive_indexes(relationships: &[PortableApiRelationship], ids: &DocIds) -> Indexes {
    let mut indexes = Indexes::default();
    for relationship in relationships {
        let (Some(source), Some(target)) = (ids.of(&relationship.source), ids.of(&relationship.target)) else { continue };
        match (relationship.kind, &relationship.source, &relationship.target) {
            (PortableApiRelationshipKind::Inherits, PortableApiTargetV1::Declaration(_) | PortableApiTargetV1::Metaclass(_), PortableApiTargetV1::Declaration(_) | PortableApiTargetV1::Metaclass(_)) => {
                indexes.subclasses.entry(target.clone()).or_default().insert(source.clone());
                indexes.superclass.insert(source, target);
            }
            (PortableApiRelationshipKind::ConformsTo, PortableApiTargetV1::Declaration(_), PortableApiTargetV1::Declaration(_)) => {
                indexes.implemented_by.entry(target.clone()).or_default().insert(source.clone());
                indexes.conformances.entry(source).or_default().insert(target);
            }
            (PortableApiRelationshipKind::MetaclassOf, PortableApiTargetV1::Declaration(_), PortableApiTargetV1::Metaclass(_)) => {
                indexes.metaclass.insert(source, target);
            }
            _ => {}
        }
    }
    indexes
}

#[cfg(test)]
mod tests {
    use super::*;
    use phalcom_type_meta::identity::{StableDeclarationRef, StableModuleRef, StableProjectRef};

    fn decl(name: &str) -> PortableApiTargetV1 {
        PortableApiTargetV1::Declaration(StableDeclarationRef {
            module: StableModuleRef {
                project: StableProjectRef::Builtin {
                    namespace: "p".into(),
                    version: "1".into(),
                },
                path: Box::new(["m".into()]),
            },
            path: Box::new([name.into()]),
        })
    }

    fn edge(source: PortableApiTargetV1, target: PortableApiTargetV1, kind: PortableApiRelationshipKind) -> PortableApiRelationship {
        PortableApiRelationship { source, target, kind }
    }

    fn meta(name: &str) -> PortableApiTargetV1 {
        match decl(name) {
            PortableApiTargetV1::Declaration(d) => PortableApiTargetV1::Metaclass(d),
            _ => unreachable!(),
        }
    }

    #[test]
    fn indexes_are_derived_from_edges_and_independent_of_edge_order() {
        use PortableApiRelationshipKind as Kind;
        let ids = DocIds::new(None, &[]);
        let mut edges = vec![
            edge(decl("B"), decl("A"), Kind::Inherits),
            edge(decl("C"), decl("A"), Kind::Inherits),
            edge(decl("B"), decl("T"), Kind::ConformsTo),
            edge(decl("C"), decl("T"), Kind::ConformsTo),
            edge(decl("A"), meta("A"), Kind::MetaclassOf),
            edge(decl("A"), decl("A"), Kind::Contains),
        ];
        let forward = derive_indexes(&edges, &ids);
        edges.reverse();
        assert_eq!(forward, derive_indexes(&edges, &ids), "AT-DET-2: order independent");

        assert_eq!(forward.superclass["m.B"], "m.A");
        assert_eq!(forward.subclasses["m.A"].iter().collect::<Vec<_>>(), ["m.B", "m.C"]);
        assert_eq!(forward.conformances["m.B"].iter().collect::<Vec<_>>(), ["m.T"]);
        assert_eq!(forward.implemented_by["m.T"].iter().collect::<Vec<_>>(), ["m.B", "m.C"]);
        assert_eq!(forward.metaclass["m.A"], "m.A:class");
    }
}
