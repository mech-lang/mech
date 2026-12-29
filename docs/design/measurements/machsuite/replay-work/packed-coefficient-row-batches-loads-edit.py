from pathlib import Path

path = Path('hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs')
source = path.read_text()

def edit(before,after):
    global source
    assert source.count(before)==1, before
    source=source.replace(before,after,1)

edit("""struct Bank<'a> {""","""fn invariant_word(
    b: &mut FunctionBuilder<'_>,
    pointers: &BTreeMap<u32, Value>,
    ty: cranelift_codegen::ir::Type,
    cell: Cell,
) -> Option<Value> {
    match cell {
        Cell::Literal(bits) => Some(b.ins().iconst(ty, bits)),
        Cell::Load(input, Index::Literal(at)) => {
            let (pointer, bytes) = offset(b, pointers[&input.get()], (at * 8) as i64);
            let value = b.ins().load(types::I64, MemFlags::new().with_readonly(), pointer, bytes);
            Some(b.ins().ireduce(ty, value))
        }
        _ => None,
    }
}

fn contiguous_coefficients(
    b: &mut FunctionBuilder<'_>,
    pointers: &BTreeMap<u32, Value>,
    cells: &[Cell],
    group: &[usize],
) -> Option<Value> {
    let [first, ..] = *group else {
        return None;
    };
    let Cell::Load(input, Index::Literal(start)) = cells[first] else {
        return None;
    };
    if group.len() != 8 || !group.iter().enumerate().all(|(lane, &index)| {
        cells[index] == Cell::Load(input, Index::Literal(start + lane as u64))
    }) {
        return None;
    }

    // The scan already admitted all eight source words to signed i16.
    // Narrowing the two independent groups therefore preserves the low bits.
    let flags = MemFlags::new().with_readonly();
    let endian = flags.with_endianness(cranelift_codegen::ir::Endianness::Little);
    let [low, high] = [0, 32].map(|delta| {
        let (base, disp) = offset(b, pointers[&input.get()], (start * 8) as i64 + delta);
        let (a, c) = b.ins().load_f64x2_pair(types::F64X2, flags, base, disp);
        let a = b.ins().bitcast(types::I64X2, endian, a);
        let c = b.ins().bitcast(types::I64X2, endian, c);
        b.ins().snarrow(a, c)
    });
    Some(b.ins().snarrow(low, high))
}

struct Bank<'a> {""")
begin = source.index("    let ty = window.lane.vector();\n    let words = window")
end = source.index("    let bank = Bank",begin)
source=source[:begin]+"""    let ty = window.lane.vector();
    let cells = &window.interior.cells;
    let mut invariants = vec![None; cells.len()];
    if window.lane == Lane::I16
        && module.isa().name() == "aarch64"
        && module.isa().flags().regalloc_algorithm()
            == cranelift_codegen::settings::RegallocAlgorithm::Backtracking
    {
        let coefficients = indexed_coefficients(&window.interior);
        for group in coefficients.chunks(8).filter(|group| group.len() > 1) {
            let vector = contiguous_coefficients(&mut b, &pointers, cells, group)
                .unwrap_or_else(|| {
                    let mut words = group.iter().map(|&index| {
                        invariant_word(&mut b, &pointers, ty.lane_type(), cells[index])
                            .expect("invariant coefficient")
                    }).collect::<Vec<_>>().into_iter();
                    let mut vector = b.ins().splat(ty, words.next().unwrap());
                    for (lane, word) in words.enumerate() {
                        vector = b.ins().insertlane(vector, word, (lane + 1) as u8);
                    }
                    vector
                });
            for (lane, &index) in group.iter().enumerate() {
                invariants[index] = Some(Invariant::Indexed { vector, lane: lane as u8 });
            }
        }
    }
    for (entry, &cell) in invariants.iter_mut().zip(cells) {
        if entry.is_none() {
            *entry = invariant_word(&mut b, &pointers, ty.lane_type(), cell)
                .map(|word| Invariant::Broadcast(b.ins().splat(ty, word)));
        }
    }
"""+source[end:]
path.write_text(source)
