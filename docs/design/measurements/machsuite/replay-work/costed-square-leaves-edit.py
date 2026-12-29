from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/collections.rs")
text = path.read_text()
start = text.index("                // Use the existing builder/finish and lexical ancestry proof.")
end = text.index("\n            }\n        }\n        bound", start)
replacement = """                // Use the existing builder/finish and lexical ancestry proof.
                // Repeated visits reset the private sum at CollectionBegin.
                if !fold.covers_matrix(output.get(), rows, columns)
                    || immutable_before(
                        &facts, output, header as u32, plan.blocks()[header].iteration(),
                    ) != Ok(true)
                {
                    continue;
                }
                let traversal = CellProgram::derive(plan, region)
                    .map(|recipe| (recipe, rows, columns))
                    .or_else(|| {
                        // Regrouping changes the loop bounds but visits
                        // exactly the same contiguous row-major ordinals.
                        let (recipe, grid) = Grouping::derive(plan, region)?;
                        let cells = rows.checked_mul(columns)?;
                        (columns == grid.columns && cells % grid.width == 0)
                            .then_some((recipe, cells / grid.width, grid.width))
                    });
                let Some((recipe, map_rows, map_columns)) = traversal else { continue };
                if !matches!(recipe.paths.as_slice(), [path] if path.predicates.is_empty()) {
                    continue;
                }
                let state = *rect.squares.get_or_insert_with(|| MapSquares::declare(b));
                // Estimate a store and reload per binding word, plus a
                // fixed call and frame allowance. Count only full four-cell
                // groups in the proved traversal. Small or narrow maps keep
                // their existing inline allocation scope.
                let bindings = linear_map_body::binding_words(region);
                let call_overhead = 64 + 2 * bindings as u64;
                let packed_groups = map_rows.saturating_mul(map_columns / 4);
                if cfg!(all(target_arch = "aarch64", target_endian = "little"))
                    && packed_groups >= 2 * call_overhead
                {
                    rect.square_packet.get_or_insert_with(|| {
                        let bytes = bindings * 8;
                        b.create_sized_stack_slot(StackSlotData::new(
                            StackSlotKind::ExplicitSlot, bytes as u32, 3,
                        ))
                    });
                }
                bound.insert(header, state);"""
assert text[start:end].count("MIN_OUTLINED_CELLS") == 2
path.write_text(text[:start] + replacement + text[end:])
