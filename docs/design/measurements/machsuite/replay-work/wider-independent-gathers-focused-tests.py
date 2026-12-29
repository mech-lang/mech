from pathlib import Path
import json,subprocess,sys
stem=sys.argv[1]
artifacts=[json.loads(line) for line in Path(stem+'-tests-build.jsonl').read_text().splitlines()]
assert artifacts[-1]['success']
[exe] = [item['executable'] for item in artifacts if item.get('target',{}).get('name') == 'mech_gpu' and item.get('executable')]
names=sorted({line.split()[1] for line in Path('float-empty-tests.log').read_text().splitlines() if line.startswith('test native_artifact::')})
assert len(names)==358
listed=subprocess.check_output([exe,'--list'],text=True).splitlines()
extra=[line.split(': test')[0] for line in listed if ('::rotated_offsets_respect_the_source_field_and_byte_stride:' in line or '::a_dying_projection_source_transfers_once_on_its_selected_edge:' in line or '::neighboring_reductions_only_share_matching_operations:' in line or '::widening_products_require_a_strict_input_bound_and_full_groups:' in line or '::grouped_selectors_must_share_a_checked_dense_ordinal:' in line or '::guarded_terms_cannot_depend_on_the_condition_or_an_earlier_sum:' in line or '::separate_long_bands_keep_independent_storage:' in line or '::packed_banks_fit_only_above_every_unfinished_row:' in line or '::packed_group_checks_all_lanes_before_publication:' in line or '::complete_prefix_requires_a_safe_bound_before_any_store:' in line or '::neighboring_selections_stay_inside_their_own_slices:' in line or '::unit_pairs_preserve_both_views_and_stop_before_an_incomplete_pair:' in line or '::adjacent_span_cycles_require_the_full_handoff_and_unchanged_owners:' in line or '::only_independent_terms_feed_ordered_carriers:' in line or '::unadjusted_counter_bits_require_an_invariant_mask_and_checked_floor:' in line or '::grouped_counters_only_share_rows_for_complete_aligned_spans:' in line or '::score_row_margin_covers_all_deltas_and_rejects_wide_steps:' in line or '::adjacent_rows_share_only_equal_locations_within_the_same_input:' in line or '::compact_range_clipping_requires_a_complete_grid_and_an_infallible_empty_arm:' in line or '::compound_edges_must_imply_every_reused_coordinate_bound:' in line or '::compact_fold_branches_require_a_pure_comparison_tree:' in line or '::compact_range_producers_must_round_trip_every_cursor_and_accumulator:' in line or '::packed_origins_are_local_to_each_input_and_cursor:' in line or '::integer_windows::fill::tests::' in line or '::gather_folds::tests::' in line or '::compact_indexed_folds_require_one_key_and_an_invariant_carrier:' in line) and ': test' in line]
assert len(extra)==31,extra
names=sorted(set(names+extra))
assert len(names)==389
additional=[l.split(': test')[0] for l in listed if ': test' in l and any(t in l for t in ('ordered_float_fold','gather_cycle','indexed_gather','affine_map_cells','numeric_map_dots','affine_map','numeric_product','ordered_rows::','four_contiguous','packed_division_respects_each_tail','owner','pointwise','inverse_transpose','projection','retain','_dot','::dots::','row_pairs','four_row','paired_term','rows_f64','row_fold','folds::'))]
assert len(additional)>=24 and any('four_independent_ordered_sums' in n for n in additional)
names=sorted(set(names+additional))
assert any(n.endswith('::packed_division_respects_each_tail_and_in_place_result') for n in names)
assert any('numeric_product_quartets_runtime_kernel' in n for n in names)
assert any('affine_map_cells_direct_dynamic_kernel' in n for n in names)
names=sorted(set(names+[l.split(': test')[0] for l in listed if any(v in l for v in ['::inactive_suffix::','::ranges::clipped::','::horizontal_loads_require_both_vectors_inside_the_packed_span:']) and ': test' in l]))
assert sum('::ranges::clipped::' in n for n in names)>=2
assert any("affine_map_cells_fold_published_rows" in n for n in names)
assert any("affine_map_cells_fold_regrouped_rows_in_physical_order" in n for n in names)
with Path(stem+'-tests.log').open('x') as log:
    subprocess.run([exe, '--exact', *names], stdout=log, stderr=subprocess.STDOUT, check=True)
print(Path(stem+'-tests.log').read_text().splitlines()[-2],flush=True)
