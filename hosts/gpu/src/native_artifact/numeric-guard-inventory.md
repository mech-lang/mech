# Numeric guard inventory

The paths below are relative to `hosts/gpu/src/native_artifact` at `b61861e727`. Each entry gives the original line number and matched decimal literals. Underscores are accepted inside the larger values. The search covers the cited sizes, adjacent masks, table extents, budgets and hash multiplier. It does not establish that every other expression in the compiler is generic.

`(?<![0-9_])(?:258|288|32_?768|32_?767|98_?304|16_?384|506_?832_?829|547|623|50_?000|10_?000|65_?538)(?![0-9_])`

A proof entry identifies where an old literal constrained a proof, lowering or runtime implementation. The updated code uses the source guard and representable field width, or passes the corresponding checked layout to the runtime. Tuning entries set finite resource limits. Test cases and comments have no effect on admission.

| Original file | Original lines and values | Class | Role |
|---|---|---|---|
| `compact_runtime/fixed_transform.rs` | 263 (288), 330 (288), 336 (288), 339 (288), 371 (288) | Harmless | Test inputs and assertions |
| `compact_runtime/gap_kernel.rs` | 143 (288), 246 (258), 274 (288) | Harmless | Test inputs and assertions |
| `compact_runtime/gap_kernel.rs` | 186 (288) | Tuning | Stack scratch capacity, now computed from the frame and offsets |
| `compact_runtime/indexed_history.rs` | 10 (32_768) | Proof | Source geometry, field widths, keys or table bounds |
| `compact_runtime/mod.rs` | 1492 (32768) | Harmless | Test inputs and assertions |
| `compact_runtime/sliding_history.rs` | 20 (32768), 21 (16384), 22 (98304), 402 (32767), 581 (32767) | Proof | Source geometry, field widths, keys or table bounds |
| `compact_runtime/sliding_match_groups.rs` | 6 (623), 8 (50_000), 15 (32767), 16 (258), 23 (258), 56 (288), 391 (32768), 516 (288), 529 (288) | Proof | Source geometry, field widths, keys or table bounds |
| `compiler/narrow_scalar_tests.rs` | 324 (32767), 325 (32768) | Harmless | Test inputs and assertions |
| `program/codegen/append_run_pairs_tests.rs` | 257 (547), 327 (258, 547), 435 (547), 474 (547) | Harmless | Test inputs and assertions |
| `program/codegen/cfg_cleanup/admitted_lengths/mod.rs` | 221 (32768) | Tuning | Unrelated analysis or work budget |
| `program/codegen/cfg_cleanup/admitted_spans/mod.rs` | 90 (32768) | Tuning | Unrelated analysis or work budget |
| `program/codegen/cfg_cleanup/admitted_spans/tests/window_tests.rs` | 274 (258), 302 (258) | Harmless | Test inputs and assertions |
| `program/codegen/cfg_cleanup/bounded_byte_histogram/tests.rs` | 277 (288) | Harmless | Test inputs and assertions |
| `program/codegen/cfg_cleanup/current_predicates/relations/complement_tests.rs` | 131 (32767), 132 (32768) | Harmless | Test inputs and assertions |
| `program/codegen/cfg_cleanup/indexed_addresses_tests.rs` | 160 (10000) | Harmless | Test inputs and assertions |
| `program/codegen/cfg_cleanup/packed_halfword_reads/tests.rs` | 182 (32767, 32768) | Harmless | Test inputs and assertions |
| `program/codegen/cfg_cleanup/reduction_rotation_tests.rs` | 156 (288) | Harmless | Test inputs and assertions |
| `program/codegen/cfg_cleanup/selected_increments/tests.rs` | 174 (258), 178 (258), 464 (258) | Harmless | Test inputs and assertions |
| `program/codegen/cfg_cleanup/selected_values_tests.rs` | 9 (258), 190 (258), 242 (258), 318 (258) | Harmless | Test inputs and assertions |
| `program/codegen/cfg_cleanup/shared_clamp/tests.rs` | 167 (258), 168 (258), 169 (258), 170 (258) | Harmless | Test inputs and assertions |
| `program/codegen/cfg_cleanup/tests.rs` | 162 (258), 320 (258), 370 (258), 412 (258), 450 (258), 454 (258), 459 (258), 477 (258), 653 (258), 656 (258) | Harmless | Test inputs and assertions |
| `program/codegen/join_map/tests.rs` | 178 (32767, 32768) | Harmless | Test inputs and assertions |
| `program/codegen/ordered_reduction/packed_item_tests.rs` | 104 (32768) | Harmless | Test inputs and assertions |
| `program/codegen/ordered_reduction/packed_tests.rs` | 221 (32767), 232 (32767) | Harmless | Test inputs and assertions |
| `program/codegen/producer_element_ranges/mod.rs` | 27 (16_384) | Tuning | Unrelated analysis or work budget |
| `program/codegen/string_map/tests.rs` | 121 (32767, 32768) | Harmless | Test inputs and assertions |
| `program/codegen/traversal_facts/tests.rs` | 389 (258), 640 (258), 751 (258), 793 (32767) | Harmless | Test inputs and assertions |
| `program/codegen/utf8_histogram/tests.rs` | 122 (258), 309 (16_384) | Harmless | Test inputs and assertions |
| `program/codegen/utf8_lookup_tests.rs` | 188 (10000) | Harmless | Test inputs and assertions |
| `program/codegen/wide_equal_mismatch/tests.rs` | 236 (288), 301 (288) | Harmless | Test inputs and assertions |
| `program/codegen/wide_equal_tests.rs` | 429 (288), 432 (288) | Harmless | Test inputs and assertions |
| `program/compact/checked_entry/nested_table/header_runs.rs` | 783 (288), 785 (288) | Harmless | Comment or version identifier |
| `program/compact/checked_entry/nested_table/header_runs.rs` | 20 (288) | Proof | Initialized extent, partition or loop endpoint |
| `program/compact/checked_entry/nested_table/level6_bucket_sort.rs` | 15 (288) | Proof | Initialized extent, partition or loop endpoint |
| `program/compact/checked_entry/nested_table/level6_epoch_distances.rs` | 3 (32768), 4 (32768), 5 (32768) | Harmless | Comment or version identifier |
| `program/compact/checked_entry/nested_table/level6_epoch_distances.rs` | 75 (32768), 383 (506832829) | Proof | Source geometry, field widths, keys or table bounds |
| `program/compact/checked_entry/nested_table/level6_fixed_trees.rs` | 303 (288) | Harmless | Comment or version identifier |
| `program/compact/checked_entry/nested_table/level6_indexed_links.rs` | 105 (32768), 109 (32768), 232 (32768) | Proof | Source geometry, field widths, keys or table bounds |
| `program/compact/checked_entry/nested_table/level6_indexed_matches.rs` | 127 (258) | Proof | Source geometry, field widths, keys or table bounds |
| `program/compact/checked_entry/nested_table/level6_medium_chain.rs` | 184 (65538), 193 (32767) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/level6_medium_packets.rs` | 216 (258), 251 (32767) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/level6_regular_blocks.rs` | 27 (258), 149 (32768) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/level6_short_candidate.rs` | 217 (258) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/level6_sliding_counts.rs` | 167 (258), 177 (258), 209 (288), 210 (32768) | Proof | Source geometry, field widths, keys or table bounds |
| `program/compact/checked_entry/nested_table/level6_sliding_epoch.rs` | 38 (506832829), 44 (506832829), 143 (16384) | Proof | Source geometry, field widths, keys or table bounds |
| `program/compact/checked_entry/nested_table/level6_sliding_history.rs` | 4 (32768) | Harmless | Comment or version identifier |
| `program/compact/checked_entry/nested_table/level6_sliding_history.rs` | 82 (258) | Proof | Source geometry, field widths, keys or table bounds |
| `program/compact/checked_entry/nested_table/level6_sliding_links.rs` | 99 (32768), 132 (32768), 271 (32768), 273 (32768) | Proof | Source geometry, field widths, keys or table bounds |
| `program/compact/checked_entry/nested_table/level6_sliding_phase.rs` | 10 (258) | Harmless | Comment or version identifier |
| `program/compact/checked_entry/nested_table/level6_sliding_phase.rs` | 11 (258, 258) | Proof | Source geometry, field widths, keys or table bounds |
| `program/compact/checked_entry/nested_table/level6_sliding_probe.rs` | 151 (258), 170 (258) | Proof | Source geometry, field widths, keys or table bounds |
| `program/compact/checked_entry/nested_table/level6_sliding_queries.rs` | 113 (258) | Proof | Source geometry, field widths, keys or table bounds |
| `program/compact/checked_entry/nested_table/level6_sliding_seek.rs` | 191 (258), 199 (258), 200 (258), 203 (258) | Proof | Source geometry, field widths, keys or table bounds |
| `program/compact/checked_entry/nested_table/level6_sliding_updates.rs` | 2 (32768, 32768) | Harmless | Comment or version identifier |
| `program/compact/checked_entry/nested_table/level6_sliding_updates.rs` | 77 (32768), 79 (98304), 80 (98304), 123 (32768), 124 (32767), 129 (32767), 191 (32768), 192 (32768), 195 (32767) | Proof | Source geometry, field widths, keys or table bounds |
| `program/compact/checked_entry/nested_table/level6_written_slots.rs` | 140 (288) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/match_blocks.rs` | 34 (32768), 438 (258) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/match_consumers.rs` | 548 (288) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/match_dense_continuation.rs` | 176 (258) | Harmless | Comment or version identifier |
| `program/compact/checked_entry/nested_table/match_dense_continuation.rs` | 179 (258), 181 (258) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/match_dense_interior.rs` | 362 (258) | Harmless | Comment or version identifier |
| `program/compact/checked_entry/nested_table/match_dense_interior.rs` | 364 (258), 367 (258), 517 (258), 521 (258) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/match_dense_limits.rs` | 67 (258), 139 (258), 140 (258), 176 (32768) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/match_lengths.rs` | 12 (258), 61 (32768), 123 (32768) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/match_packing.rs` | 89 (258), 94 (258) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/match_parser_pricing.rs` | 252 (258) | Harmless | Comment or version identifier |
| `program/compact/checked_entry/nested_table/match_parser_pricing.rs` | 137 (258) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/match_tokens.rs` | 24 (258) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/match_wide.rs` | 160 (258) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/parse_model.rs` | 102 (547) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/parse_passes.rs` | 207 (10_000), 411 (258), 412 (258), 454 (547) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/path_matches.rs` | 96 (258) | Harmless | Comment or version identifier |
| `program/compact/checked_entry/nested_table/relative_writers.rs` | 194 (288) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/scan_length.rs` | 287 (32_767) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/scan_payload_width.rs` | 227 (288) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/nested_table/scan_rebase.rs` | 454 (32768, 32768) | Proof | Source geometry, field widths, keys or table bounds |
| `program/compact/checked_entry/nested_table/scan_resources.rs` | 2987 (10000) | Harmless | Test inputs and assertions |
| `program/compact/checked_entry/nested_table/writer_regular.rs` | 57 (258), 103 (65538), 301 (258) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/checked_entry/production_reads.rs` | 1626 (258) | Harmless | Test inputs and assertions |
| `program/compact/emit.rs` | 292 (50_000, 623) | Proof | Guarded length, bit field, row capacity or loop limit |
| `program/compact/gap_proof_tests.rs` | 275 (288), 304 (547) | Harmless | Test inputs and assertions |
| `program/compact/indexed_epoch_kernel.rs` | 10 (506_832_829) | Proof | Source geometry, field widths, keys or table bounds |
| `program/compact/prepared_matches.rs` | 18 (16384) | Proof | Source geometry, field widths, keys or table bounds |
| `program/compact/price_emit.rs` | 337 (288) | Harmless | Comment or version identifier |
| `program/compact/price_emit.rs` | 378 (288) | Proof | Initialized extent, partition or loop endpoint |
| `program/compact/price_proof.rs` | 8 (547), 289 (288) | Proof | Initialized extent, partition or loop endpoint |
| `program/compact_invocation/production_work_tests.rs` | 47 (32_768), 72 (32_768) | Harmless | Test inputs and assertions |
| `program/compact_invocation/tests.rs` | 191 (32768), 215 (50_000) | Harmless | Test inputs and assertions |
| `program/image/binding_tests.rs` | 1523 (258, 258) | Harmless | Test inputs and assertions |
| `program/image/identity.rs` | 459 (258) | Harmless | Comment or version identifier |
| `program/prepare/borrowed_dictionary_values.rs` | 37 (16_384) | Tuning | Unrelated analysis or work budget |
| `program/prepare/borrowed_map_keys.rs` | 52 (16_384) | Tuning | Unrelated analysis or work budget |
| `program/prepare/borrowed_record_map.rs` | 40 (16_384) | Tuning | Unrelated analysis or work budget |
| `program/prepare/dictionary_seed_frames.rs` | 33 (16_384) | Tuning | Unrelated analysis or work budget |
| `program/prepare/fixed_key_loops.rs` | 39 (16_384) | Tuning | Unrelated analysis or work budget |
| `program/prepare/frozen_map/mod.rs` | 14 (16_384) | Tuning | Unrelated analysis or work budget |
| `program/prepare/generic_dictionary.rs` | 49 (16_384) | Tuning | Unrelated analysis or work budget |
| `program/prepare/matrix_map_keys/mod.rs` | 79 (16_384) | Tuning | Unrelated analysis or work budget |
| `program/prepare/numeric_maps.rs` | 14 (32768), 15 (16384) | Tuning | Unrelated analysis or work budget |
| `program/prepare/utf8_reads.rs` | 14 (16_384) | Tuning | Unrelated analysis or work budget |
| `program/runtime/collections/histogram/finish/allocation_tests.rs` | 68 (10_000, 10_000) | Harmless | Test inputs and assertions |
| `program/runtime/collections/string_span/boundary_tests.rs` | 70 (50_000) | Harmless | Test inputs and assertions |
| `program/runtime/composition_tests/captured_window_handoffs.rs` | 51 (258), 64 (258) | Harmless | Test inputs and assertions |
| `program/runtime/composition_tests/child_prepayment.rs` | 32 (258), 33 (258), 34 (258, 258), 35 (258), 155 (258, 258, 258, 258) | Harmless | Test inputs and assertions |
| `program/runtime/composition_tests/cold_intervals.rs` | 19 (32768), 101 (32768) | Harmless | Test inputs and assertions |
| `program/runtime/composition_tests/collection_lifetime.rs` | 63 (32768), 107 (32768) | Harmless | Test inputs and assertions |
| `program/runtime/composition_tests/collector_terminal.rs` | 42 (258, 258) | Harmless | Test inputs and assertions |
| `program/runtime/composition_tests/hybrid_intervals.rs` | 49 (32768), 54 (32768), 58 (32768), 126 (32768), 219 (32768) | Harmless | Test inputs and assertions |
| `program/runtime/composition_tests/ordered_reduction.rs` | 114 (258), 121 (258) | Harmless | Test inputs and assertions |
| `program/runtime/composition_tests/u16_arithmetic.rs` | 9 (32767, 32768) | Harmless | Test inputs and assertions |
| `program/runtime/composition_tests/word_collection_vectors.rs` | 185 (32767, 32768), 189 (32768) | Harmless | Test inputs and assertions |
| `program/runtime/composition_tests/word_collections.rs` | 50 (32767, 32768), 54 (32768), 316 (32768), 318 (32768) | Harmless | Test inputs and assertions |
| `program/runtime/invocation/joins/mapped/mod.rs` | 154 (16384) | Tuning | Unrelated analysis or work budget |
| `program/runtime/maps/binding/tests.rs` | 44 (10_000), 303 (10_000) | Harmless | Test inputs and assertions |
| `program/runtime/maps/closed_tests/mod.rs` | 1089 (16384) | Harmless | Test inputs and assertions |
| `program/runtime/maps/packed/tests/mod.rs` | 689 (16384) | Harmless | Test inputs and assertions |
| `program/runtime/session/observation_tests.rs` | 33 (16_384), 127 (16_384) | Harmless | Test inputs and assertions |
| `values/tests.rs` | 191 (16384) | Harmless | Test inputs and assertions |

## File renames

The checked entry directory keeps the same module boundaries.

| Previous stem | Current stem |
|---|---|
| `level6_actions` | `writer_action_coverage` |
| `level6_adaptive_cursor` | `adaptive_cursor` |
| `level6_alphabets` | `fixed_alphabets` |
| `level6_assign` | `ordinal_code_assignment` |
| `level6_attempts` | `bounded_attempts` |
| `level6_bit_groups` | `bit_mask_progress` |
| `level6_bucket_sort` | `partitioned_bucket_sort` |
| `level6_clipped_seek` | `clipped_seek` |
| `level6_direct_header` | `direct_header` |
| `level6_epoch_distances` | `epoch_distances` |
| `level6_extension_bounds` | `extension_bounds` |
| `level6_fixed_trees` | `fixed_tree_depths` |
| `level6_grid` | `sample_grid` |
| `level6_grid_interval` | `sample_interval` |
| `level6_history_fill` | `history_fill` |
| `level6_index` | `forward_index` |
| `level6_indexed_blocks` | `indexed_blocks` |
| `level6_indexed_count` | `indexed_observations` |
| `level6_indexed_cursor` | `indexed_cursor` |
| `level6_indexed_ending` | `indexed_suffix` |
| `level6_indexed_links` | `indexed_links` |
| `level6_indexed_matches` | `indexed_matches` |
| `level6_indexed_writer` | `indexed_writer` |
| `level6_key_slots` | `gathered_key_slots` |
| `level6_lazy_cursor` | `lazy_cursor` |
| `level6_lengths` | `initialized_lengths` |
| `level6_literal_pair` | `paired_literal_gap` |
| `level6_maps` | `halfword_maps` |
| `level6_match_phase` | `match_phase` |
| `level6_medium_blocks` | `phased_blocks` |
| `level6_medium_chain` | `ordinal_chain` |
| `level6_medium_packets` | `halfword_packets` |
| `level6_medium_slots` | `accumulated_slots` |
| `level6_predecessors` | `ordinal_predecessors` |
| `level6_progress` | `cursor_progress` |
| `level6_regular_blocks` | `regular_blocks` |
| `level6_scopes` | `writer_scope_coverage` |
| `level6_seek_ending` | `seek_suffix` |
| `level6_short_candidate` | `packed_candidate` |
| `level6_short_history` | `absolute_history` |
| `level6_short_step` | `lookahead_step` |
| `level6_short_window` | `absolute_window` |
| `level6_sliding_blocks` | `sliding_blocks` |
| `level6_sliding_counts` | `sliding_counts` |
| `level6_sliding_epoch` | `sliding_epoch` |
| `level6_sliding_history` | `sliding_history` |
| `level6_sliding_links` | `sliding_links` |
| `level6_sliding_phase` | `sliding_phase` |
| `level6_sliding_probe` | `sliding_probe` |
| `level6_sliding_queries` | `sliding_queries` |
| `level6_sliding_seek` | `sliding_seek` |
| `level6_sliding_tokens` | `sliding_tokens` |
| `level6_sliding_updates` | `sliding_updates` |
| `level6_suffix` | `suffix_comparisons` |
| `level6_tagged_attempts` | `tagged_attempts` |
| `level6_windows` | `borrowed_windows` |
| `level6_written_slots` | `written_slots` |

## Runtime follow-up

The earlier decimal search missed a scratch diagnostic in `compact_runtime/mod.rs` at the original lines 67, 327, 447, 452 and 567. It compared a row capacity to 1,500,513, a fixture setting that counted allocations and optionally poisoned initialized storage. The probe is now test-only and accepts a caller-supplied word count. The production heap and its ABI fingerprint both drop these diagnostic fields. Rebuild the runtime with the generated module. A previous heap fingerprint must fail validation against the new layout.

The old `compact_runtime/terminal_appends.rs` copy routine also branched on a packed width of five. The generic pair of overlapping end words covers all widths from four through eight, with identical little-endian bytes where they overlap. The existing exhaustive width and span tests cover the change.

## History and output proof follow-up

The decimal inventory alone missed several kinds of coupling. The checked definitions for the history worker now separate the packing format and the source algorithm.

* A live distance at probe initialization carries the source's positive short width. The extension starts at a full U32 prefix. The work bound uses the least proved width over every reachable probe, including the clipped tail. The same width bounds the token scratch, block count and writer. The record still has nine bits for a length or tally symbol, and an unsigned halfword for a distance. Those field widths constrain representability.
* The suffix read proof checks that its one-based offset fits the remaining span and that the backwards displacement covers all preceding bytes of the suffix. The short key mask must fit the U32 shared by grouped and scalar input lanes and agree across all fills. No particular byte mask is required.
* A caller may predict the wrong floor. The private native sampler borrows a complete tile. Its cutoff, short result, mark, cap, sum interval, seed, lookup and fallback are bound to the checked program. Its stack domain follows the U8 read. The two probe functions return the original miss and defer flags. The scoring coefficient and margin enter only the checked progress proof. The caller compares the live floor again before applying a prepared group.
* The output proof uses the largest proved header, the number of literal lanes per emitted word, the token width lower bound and the number of stored chunks. The pricing proof checks the actual arithmetic ceiling and retained mask bits. A missing term, inconsistent operand or checked overflow refuses the optimization.

The history pass still requires a proof of its loop structure, induction, row ownership, read coverage and packet semantics. An unsupported sampler cannot enable speculative match preparation. The source-independent history fill and the serial scan remain available when their own proofs hold.
