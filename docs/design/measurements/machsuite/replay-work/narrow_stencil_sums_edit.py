from pathlib import Path

root = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows")
proof = root / "proof.rs"
kernel = root / "kernel.rs"
source = proof.read_text()
anchor = "impl Window {\n"
addition = """pub(super) struct HalfwordSums {
    pub magnitude: i64,
    pub additions: Vec<bool>,
}

impl HalfwordSums {
    fn prove(cells: &[Cell], admitted_magnitude: i64) -> Option<Self> {
        let mut terms: Vec<i64> = Vec::with_capacity(cells.len());
        for cell in cells {
            let count = match *cell {
                Cell::Load(..) | Cell::Literal(_) => 1,
                Cell::Add(a, b) if terms[a] != 0 && terms[b] != 0 => {
                    terms[a].saturating_add(terms[b])
                }
                _ => 0,
            };
            terms.push(count);
        }
        let longest = terms.iter().copied().max()?;
        if longest < 3 {
            return None;
        }
        // Bound every partial sum by the triangle inequality. A repeated
        // operand counts each time it is used. The original i32 proof
        // still covers the products and the rest of the expression.
        let magnitude = admitted_magnitude.min((i64::from(i16::MAX) - 1) / longest);
        if magnitude < 1
            || cells.iter().any(|cell| {
                matches!(*cell, Cell::Literal(word) if !(-magnitude..=magnitude).contains(&word))
            })
        {
            return None;
        }
        let additions = terms.into_iter().map(|count| count > 1).collect();
        Some(Self {
            magnitude,
            additions,
        })
    }
}

"""
window_method = """    pub(super) fn halfword_sums(&self) -> Option<HalfwordSums> {
        // Keep the same independently allocated scratch and the ordinary
        // packed schedule for values outside the tighter range. Rectangular
        // slabs have no cross-row vector carries.
        if !cfg!(all(target_arch = "aarch64", target_endian = "little"))
            || self.lane != Lane::I32
            || self.axes.len() < 3
            || self.axes[0].valid.end - self.axes[0].valid.start < 8
            || !matches!(self.packing, Packing::Stack { .. } | Packing::Heap { .. })
        {
            return None;
        }
        let cells = &self.interior.cells;
        if !cells.iter().all(|cell| match *cell {
            Cell::Load(value, Index::Offset(_)) => self
                .inputs
                .iter()
                .any(|input| input.value == value && input.packed_offset.is_some()),
            _ => true,
        }) {
            return None;
        }
        HalfwordSums::prove(cells, self.magnitude)
    }

"""
assert source.count(anchor) == 1
updated_proof = source.replace(anchor, addition + anchor + window_method)
updated_proof += """
#[test]
fn halfword_sums_count_repeated_inputs_and_leave_products_wide() {
    let cells = [
        Cell::Literal(1),
        Cell::Literal(-1),
        Cell::Add(0, 1),
        Cell::Add(2, 2),
        Cell::Mul(3, 0),
        Cell::Add(4, 1),
    ];
    let proof = HalfwordSums::prove(&cells, 30_000).unwrap();
    assert_eq!(proof.magnitude, 8_191);
    assert_eq!(proof.additions, [false, false, true, true, false, false]);
    assert_eq!(HalfwordSums::prove(&cells, 1_000).unwrap().magnitude, 1_000);
    let mut larger_literal = cells;
    larger_literal[0] = Cell::Literal(i16::MIN.into());
    assert!(HalfwordSums::prove(&larger_literal, 30_000).is_none());
    assert!(HalfwordSums::prove(&cells[..3], 30_000).is_none());
}
"""
source = kernel.read_text().replace(
    "Cell, Expression, Extent, Index, Lane, Packing, Window",
    "Cell, Expression, Extent, HalfwordSums, Index, Lane, Packing, Window",
    1,
)
source = source.replace("    pointers: BTreeMap<u32, Value>,",
                        "    pointers: &'a BTreeMap<u32, Value>,", 1)
source = source.replace("    expression: &'a Expression,",
                        "    expression: &'a Expression,\n    halfword_sums: Option<&'a HalfwordSums>,", 1)
source = source.replace("        let mut origins = BTreeMap::new();",
    """        let mut origins = BTreeMap::new();
        let mut narrow_values: Vec<Option<Value>> = Vec::new();
        if self.halfword_sums.is_some() {
            narrow_values.reserve(self.expression.cells.len());
        }""", 1)
source = source.replace("                results.push(values[index]);",
                        "                debug_assert!(self.halfword_sums.is_none());\n                results.push(values[index]);", 1)
anchor = "            let result = std::array::from_fn(|half| {"
assert source.count(anchor) == 1
source = source.replace(anchor, """            let loaded = if let Some(sums) = self.halfword_sums {
                let value = match *cell {
                    Cell::Add(a, c) if sums.additions[i] => Some(
                        b.ins().iadd(narrow_values[a].unwrap(), narrow_values[c].unwrap()),
                    ),
                    _ => loaded,
                };
                narrow_values.push(value);
                value
            } else {
                loaded
            };
""" + anchor)
source = source.replace("    // between rows. Every arithmetic node stays in the proved i32 domain.",
    """    // between rows. A proved addition subtree can stay narrow until its
    // first wide consumer. All other operations retain the i32 domain.""", 1)

begin = source.index("    let mut packed = BTreeMap::new();", source.index("fn define<M: Module>"))
finish = source.index("    b.switch_to_block(miss);", begin)
body = source[begin:finish].replace("window.magnitude,", "magnitude,").replace("window.lane", "lane")
body = body.replace("                &mut b,", "                b,").replace("b.ins().brif(bad, miss,", "b.ins().brif(bad, decline,")
body = body.replace("offset(&mut b,", "offset(b,").replace("bank.rows(&mut b,", "bank.rows(b,")
body = body.replace("        lane: lane,", "        lane,").replace("        expression: &window.interior,",
    "        expression: &window.interior,\n        halfword_sums,")
helper = """fn emit_window(
    b: &mut FunctionBuilder<'_>,
    window: &Window,
    output: Value,
    pointers: &BTreeMap<u32, Value>,
    scratch: Option<Value>,
    halfword_sums: Option<&HalfwordSums>,
    decline: Block,
) {
    let (lane, magnitude) = halfword_sums.map_or(
        (window.lane, window.magnitude),
        |sums| (Lane::I16, sums.magnitude),
    );
""" + body + "}\n\n"
source = source[:begin] + """    if let Some(sums) = window.halfword_sums() {
        let wide = b.create_block();
        b.set_cold_block(wide);
        // Failure reaches the original i32 packing before any output
        // cell has been written. The same scratch holds either layout.
        emit_window(&mut b, window, output, &pointers, scratch, Some(&sums), wide);
        b.switch_to_block(wide);
    }
    emit_window(&mut b, window, output, &pointers, scratch, None, miss);
""" + source[finish:]
at = source.index("#[test]\nfn adjacent_rows_share_only_equal_locations")
source = source[:at] + helper + source[at:]
source = source.replace("        pointers: BTreeMap::new(),", "        pointers: &BTreeMap::new(),", 1)
source = source.replace("        edge: Cell::Literal(0),", "        halfword_sums: None,\n        edge: Cell::Literal(0),", 1)
proof.write_text(updated_proof)
kernel.write_text(source)
