//! Native owner namespace.

#[cfg(all(test, feature = "jit", target_arch = "aarch64"))]
mod byte_boolean_tests;
#[cfg(all(test, feature = "jit", target_arch = "aarch64"))]
mod ccmp_immediate_tests;
#[cfg(all(test, feature = "jit", target_arch = "aarch64"))]
mod narrow_pack_tests;
#[cfg(all(test, feature = "jit", target_arch = "aarch64"))]
mod shared_boolean_tests;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod ascii_map;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod borrowed;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod bound_shim;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod captured_numeric;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod cfg_cleanup;
pub(in crate::native_artifact) mod hooks;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod join_map;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod map_owner;
#[cfg(feature = "canonical-native-program")]
mod numeric_fuel_debits;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod packed_loop;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod packed_map;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod parallel;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod prefix;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod scalar_loop;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod string_map;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod tag_threading;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod tail;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod window;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod word_collections;

#[cfg(feature = "canonical-native-program")]
mod numeric_append_guards;
#[cfg(feature = "canonical-native-program")]
mod numeric_branches;
#[cfg(feature = "canonical-native-program")]
mod numeric_captured_reads;
#[cfg(feature = "canonical-native-program")]
mod numeric_fuel;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_outlined;
#[cfg(feature = "canonical-native-program")]
mod numeric_packet;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_read_packs;
#[cfg(feature = "canonical-native-program")]
mod numeric_retirement;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_segments;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_tree;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_words;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact::program) mod numeric_view_admission;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod ordinary_helpers;
#[cfg(feature = "canonical-native-program")]
mod private_liveness;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod readonly_numeric;
#[cfg(feature = "canonical-native-program")]
mod source_liveness;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod utf8_lookup;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod constant_fill;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_generator;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_map;
#[cfg(feature = "canonical-native-program")]
mod numeric_map_dots;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact::program) use numeric_map_dots::cells::runs::{PeriodicShape, RangeRuns, Repeated, bands};
#[cfg(feature = "canonical-native-program")]
pub(super) use numeric_map_dots::emit_ordered_square_fold;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact::program) use numeric_map_dots::row_selection::copy_rows as copy_diagonal_rows;
#[cfg(feature = "canonical-native-program")]
pub(super) mod numeric_phase_maps;
#[cfg(feature = "canonical-native-program")]
mod numeric_phase_row_prefix;
#[cfg(feature = "canonical-native-program")]
mod numeric_phase_magnitude;
#[cfg(feature = "canonical-native-program")]
mod projection_schedule;
#[cfg(feature = "canonical-native-program")]
pub(super) use projection_schedule::require_finite_bank;
#[cfg(feature = "canonical-native-program")]
mod numeric_paired_maps;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_phase_reductions;
#[cfg(feature = "canonical-native-program")]
mod numeric_phase_summary;
#[cfg(feature = "canonical-native-program")]
mod numeric_transaction;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod utf8_histogram;

#[cfg(feature = "canonical-native-program")]
mod traversal_facts;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_child_funding;
#[cfg(feature = "canonical-native-program")]
mod numeric_loop_prepayment;
#[cfg(feature = "canonical-native-program")]
mod numeric_loop_windows;
#[cfg(feature = "canonical-native-program")]
mod numeric_traversal;
#[cfg(feature = "canonical-native-program")]
mod ordered_reduction;
#[cfg(feature = "canonical-native-program")]
pub(super) mod ordered_rows;

#[cfg(feature = "canonical-native-program")]
mod fixed_keys;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod append_run;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod low_word;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_minimal;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_phase_bounds;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod wide_equal;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_compact;

#[cfg(all(test, feature = "jit"))]
mod prefetch_base_tests;

#[cfg(all(test, feature = "jit"))]
mod fp_spill_tests;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_binary;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact::program) mod numeric_broadcast_rows;
#[cfg(feature = "canonical-native-program")]
mod numeric_dot_core;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact::program) mod numeric_product;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact::program) mod numeric_sum;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_transpose;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact::program) mod numeric_pointwise;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_product_epilogues;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_product_packs;
#[cfg(feature = "canonical-native-program")]
mod numeric_reduction_producers;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod numeric_cell_prefix;

#[cfg(feature = "canonical-native-program")]
pub(super) mod numeric_schedule;
