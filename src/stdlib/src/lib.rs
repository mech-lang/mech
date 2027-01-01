#![cfg_attr(all(feature = "no_std", not(feature = "std")), no_std)]

#[cfg(feature = "no_std")]
extern crate alloc;

mod catalog;
#[cfg(feature = "native-sequence")]
mod native_sequence;
#[cfg(feature = "native-sequence")]
pub use native_sequence::{native_control_catalog, native_grid_catalog, native_sequence_catalog};

pub use catalog::*;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Standard modules implemented in Mech and linked by the source compiler.
#[cfg(feature = "source")]
pub const SOURCE_MODULES: &[(&str, &str)] = &[
    ("edge-index", include_str!("../source/edge-index.mec")),
    ("graph/edge-index", include_str!("../source/edge-index.mec")),
    ("graph", include_str!("../source/graph.mec")),
    ("graph/search", include_str!("../source/graph/search/a-star.mec")),
    (
        "graph/search/product",
        include_str!("../source/graph/search/product.mec"),
    ),
    (
        "graph/search/undirected-distances",
        include_str!("../source/graph/search/undirected-distances.mec"),
    ),
    ("number/limits", include_str!("../source/number-limits.mec")),
    ("reduce", include_str!("../source/reduce.mec")),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InstalledLibraryVersion {
    pub name: &'static str,
    pub version: &'static str,
}

pub const INSTALLED_LIBRARIES: &[InstalledLibraryVersion] = &[
    InstalledLibraryVersion {
        name: "standard library",
        version: VERSION,
    },
    #[cfg(feature = "mech-math")]
    InstalledLibraryVersion {
        name: "math",
        version: mech_math::VERSION,
    },
    #[cfg(feature = "mech-compare")]
    InstalledLibraryVersion {
        name: "compare",
        version: mech_compare::VERSION,
    },
    #[cfg(feature = "mech-logic")]
    InstalledLibraryVersion {
        name: "logic",
        version: mech_logic::VERSION,
    },
    #[cfg(feature = "mech-range")]
    InstalledLibraryVersion {
        name: "range",
        version: mech_range::VERSION,
    },
    #[cfg(feature = "mech-matrix")]
    InstalledLibraryVersion {
        name: "matrix",
        version: mech_matrix::VERSION,
    },
    #[cfg(feature = "mech-set")]
    InstalledLibraryVersion {
        name: "set",
        version: mech_set::VERSION,
    },
    #[cfg(feature = "mech-string")]
    InstalledLibraryVersion {
        name: "string",
        version: mech_string::VERSION,
    },
    #[cfg(feature = "mech-stats")]
    InstalledLibraryVersion {
        name: "stats",
        version: mech_stats::VERSION,
    },
    #[cfg(feature = "mech-combinatorics")]
    InstalledLibraryVersion {
        name: "combinatorics",
        version: mech_combinatorics::VERSION,
    },
];
