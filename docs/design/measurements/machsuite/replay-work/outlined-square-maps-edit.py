from pathlib import Path
root = Path("hosts/gpu/src/native_artifact/program/compact")

def edit(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new)

leaf = root / "linear_map_body.rs"
body = leaf.read_text()
body = edit(body, "//! Closed scalar maps use a synchronous numeric leaf.", "//! Closed numeric maps use synchronous compiled leaves.")
body = edit(body, """    region: &Region,
) -> Result<cranelift_module::FuncId, NativeCompileError>""", """    region: &Region,
    fold_squares: bool,
) -> Result<cranelift_module::FuncId, NativeCompileError>""")
body = edit(body, """    signature.params = vec![AbiParam::new(types::I64); 4];
    signature.returns.push(AbiParam::new(types::I64));""", """    signature.params = vec![AbiParam::new(types::I64); 4];
    signature.returns.push(AbiParam::new(types::I64)); // declined
    if fold_squares {
        signature.params.push(AbiParam::new(types::I64)); // output capacity
        signature.returns.extend([AbiParam::new(types::I8), AbiParam::new(types::F64)]);
    }""")
body = edit(body, """    let [source, count, packet, output] = b.block_params(entry)[..] else {
        unreachable!("fixed compact numeric leaf signature")
    };""", """    let [source, count, packet, output, ..] = b.block_params(entry)[..] else {
        unreachable!("fixed compact numeric leaf signature")
    };
    let capacity = fold_squares.then(|| b.block_params(entry)[4]);""")
body = edit(body, """    let bytes = b.ins().imul_imm(count, 8);
    emit_compact_map(""", """    let bytes = capacity.unwrap_or_else(|| b.ins().imul_imm(count, 8));
    let squares = fold_squares.then(|| MapSquares::declare(&mut b));
    emit_compact_map(""")
body = edit(body, """            squares: None,
        }),
        None, miss,""", """            squares,
        }),
        None, miss,""")
body = edit(body, """    b.ins().return_(&[complete]);
    b.switch_to_block(miss);
    let declined = b.ins().iconst(types::I64, 1);
    b.ins().return_(&[declined]);""", """    if let Some(squares) = squares {
        let valid = b.use_var(squares.valid);
        let sum = b.use_var(squares.sum);
        b.ins().return_(&[complete, valid, sum]);
    } else {
        b.ins().return_(&[complete]);
    }
    b.switch_to_block(miss);
    let declined = b.ins().iconst(types::I64, 1);
    if fold_squares {
        let invalid = b.ins().iconst(types::I8, 0);
        let sum = b.ins().f64const(0.0);
        b.ins().return_(&[declined, invalid, sum]);
    } else {
        b.ins().return_(&[declined]);
    }""")
body = edit(body, """    result: Value,
    miss: Block,""", """    result: Value,
    squares: Option<(Value, MapSquares)>,
    miss: Block,""")
body = edit(body, """    let body = define(module, plan, region)?;""", """    let body = define(module, plan, region, squares.is_some())?;""")
body = edit(body, """    let call = b.ins().call(body, &[source, count, packet, result]);
    let status = b.inst_results(call)[0];""", """    let mut args = vec![source, count, packet, result];
    args.extend(squares.map(|(bytes, _)| bytes));
    let call = b.ins().call(body, &args);
    let status = b.inst_results(call)[0];""")
body = edit(body, """    b.switch_to_block(done);
    Ok(())""", """    b.switch_to_block(done);
    if let Some((_, state)) = squares {
        let [_, valid, sum] = b.inst_results(call)[..] else {
            unreachable!("ordered square map returns validity and sum")
        };
        b.def_var(state.valid, valid);
        b.def_var(state.sum, sum);
    }
    Ok(())""")

collections = root / "collections.rs"
caller = collections.read_text()
caller = edit(caller, """        numeric_phase_reductions::{CompactMapInput, CompactMapOutput, MapSquares, emit_compact_map},""", """        numeric_phase_reductions::{
            CompactMapInput, CompactMapOutput, CompactMapWork, MapSquares, emit_compact_map,
        },""")
caller = edit(caller, """    squares: Option<MapSquares>,
    mask:""", """    squares: Option<MapSquares>,
    square_packet: Option<StackSlot>,
    mask:""")
caller = edit(caller, """                    squares: None,
                    mask,""", """                    squares: None,
                    square_packet: None,
                    mask,""")
caller = edit(caller, """                input, &views, &captures, result[0], failed,""", """                input, &views, &captures, result[0], None, failed,""")
caller = edit(caller, """        let work = emit_compact_map(
            b,
            region,
            plan,
            CompactMapInput::Range { first, count: columns },
            &views,
            &captures,
            Some(CompactMapOutput {
                data,
                bytes,
                write_back,
                deferred: false,
                current_rectangle,
                squares: rectangle.squares,
            }),
            rectangle.mask.as_ref(),
            failed,
        )?;""", """        let input = CompactMapInput::Range { first, count: columns };
        let work = if let Some((slot, squares)) = rectangle.square_packet.zip(rectangle.squares)
            && module.isa().name() == "aarch64"
        {
            linear_map_body::call(
                module, b, plan, region, slot, input, &views, &captures, data,
                Some((bytes, squares)), failed,
            )?;
            CompactMapWork { fold: None, selected: None, copied_back: None }
        } else {
            emit_compact_map(
                b,
                region,
                plan,
                input,
                &views,
                &captures,
                Some(CompactMapOutput {
                    data,
                    bytes,
                    write_back,
                    deferred: false,
                    current_rectangle,
                    squares: rectangle.squares,
                }),
                rectangle.mask.as_ref(),
                failed,
            )?
        };""")
caller = edit(caller, """                    let state = *rect.squares.get_or_insert_with(|| MapSquares::declare(b));
                    bound.insert(header, state);""", """                    let state = *rect.squares.get_or_insert_with(|| MapSquares::declare(b));
                    // A long ordered map benefits from a separate register
                    // allocation scope. Short maps stay inline to avoid the
                    // packet and call overhead relative to their cell work.
                    const MIN_OUTLINED_CELLS: u64 = 1024;
                    if cfg!(all(target_arch = "aarch64", target_endian = "little"))
                        && rows.saturating_mul(columns) >= MIN_OUTLINED_CELLS
                    {
                        rect.square_packet.get_or_insert_with(|| {
                            let bytes = linear_map_body::binding_words(region) * 8;
                            b.create_sized_stack_slot(StackSlotData::new(
                                StackSlotKind::ExplicitSlot, bytes as u32, 3,
                            ))
                        });
                    }
                    bound.insert(header, state);""")
leaf.write_text(body)
collections.write_text(caller)
