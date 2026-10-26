//! Single source of truth for compiler producer crates and their impact sets.

use serde::{Deserialize, Serialize};

/// Bitflags representing compiler stages impacted by changes in a crate.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct ProducerImpact(pub u8);

#[allow(dead_code)]
impl ProducerImpact {
    pub const NONE: Self = Self(0);
    pub const FRONTEND: Self = Self(1 << 0);
    pub const SEMANTIC: Self = Self(1 << 1);
    pub const LOWERING: Self = Self(1 << 2);
    pub const CONTAINER: Self = Self(1 << 3);
    pub const SHARED: Self = Self(Self::FRONTEND.0 | Self::SEMANTIC.0 | Self::LOWERING.0 | Self::CONTAINER.0);

    pub const fn contains(&self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    pub const fn intersects(&self, other: Self) -> bool {
        (self.0 & other.0) != 0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl std::ops::BitOr for ProducerImpact {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        self.union(rhs)
    }
}

/// A classified crate in the compiler producer closure.
pub struct ProducerCrateEntry {
    pub name: &'static str,
    pub impact: ProducerImpact,
}

/// Authoritative manifest of all production workspace crates in the compiler.
pub const PRODUCER_INPUTS: &[ProducerCrateEntry] = &[
    ProducerCrateEntry {
        name: "phalcom-ast",
        impact: ProducerImpact::FRONTEND,
    },
    ProducerCrateEntry {
        name: "phalcom-type-syntax",
        impact: ProducerImpact::FRONTEND,
    },
    ProducerCrateEntry {
        name: "phalcom-modules",
        impact: ProducerImpact::FRONTEND,
    },
    ProducerCrateEntry {
        name: "phalcom-semantic",
        impact: ProducerImpact::SEMANTIC,
    },
    ProducerCrateEntry {
        name: "phalcom-type-meta",
        impact: ProducerImpact::SEMANTIC,
    },
    ProducerCrateEntry {
        name: "phalcom-type-meta-derive",
        impact: ProducerImpact::SEMANTIC,
    },
    ProducerCrateEntry {
        name: "phalcom-native-decl",
        impact: ProducerImpact::SEMANTIC,
    },
    ProducerCrateEntry {
        name: "phalcom-native-meta",
        impact: ProducerImpact::SEMANTIC,
    },
    ProducerCrateEntry {
        name: "telos-doc",
        impact: ProducerImpact::SEMANTIC,
    },
    ProducerCrateEntry {
        name: "phalcom-native-surface",
        impact: ProducerImpact(ProducerImpact::SEMANTIC.0 | ProducerImpact::LOWERING.0),
    },
    ProducerCrateEntry {
        name: "phalcom-core",
        impact: ProducerImpact::LOWERING,
    },
    ProducerCrateEntry {
        name: "phalcom-native-macros",
        impact: ProducerImpact::LOWERING,
    },
    ProducerCrateEntry {
        name: "phalcom-compiler-artifact",
        impact: ProducerImpact::CONTAINER,
    },
    ProducerCrateEntry {
        name: "phalcom-common",
        impact: ProducerImpact::SHARED,
    },
    ProducerCrateEntry {
        name: "phalcom-diagnostics",
        impact: ProducerImpact::SHARED,
    },
    ProducerCrateEntry {
        name: "telos-observability",
        impact: ProducerImpact::SHARED,
    },
    ProducerCrateEntry {
        name: "telos-producer-fingerprint",
        impact: ProducerImpact::SHARED,
    },
];
