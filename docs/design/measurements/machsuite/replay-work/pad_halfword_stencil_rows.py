from pathlib import Path

folder = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows")
proof = folder / "proof.rs"
kernel = folder / "kernel.rs"

s = proof.read_text()
a = """pub(super) struct HalfwordSums {
    pub magnitude: i64,
    pub additions: Vec<bool>,
}"""
b = """pub(super) struct HalfwordSums {
    pub magnitude: i64,
    pub additions: Vec<bool>,
    pub padding: u64,
    pub output_offset: Option<u64>,
}"""
assert s.count(a) == 1
s = s.replace(a, b)
a = """        Some(Self {
            magnitude,
            additions,
        })"""
b = """        Some(Self {
            magnitude,
            additions,
            padding: 0,
            output_offset: None,
        })"""
assert s.count(a) == 1
s = s.replace(a, b)
a = """        // Keep the same independently allocated scratch and the ordinary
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
        let cells = &self.interior.cells;"""
b = """        // Rectangular slabs have no cross-row vector carries.
        if !cfg!(all(target_arch = "aarch64", target_endian = "little"))
            || self.lane != Lane::I32
            || self.axes.len() < 3
            || self.packing == Packing::None
        {
            return None;
        }
        let width = self.axes[0].valid.end - self.axes[0].valid.start;
        let cells = &self.interior.cells;"""
assert s.count(a) == 1
s = s.replace(a, b)
a = """        HalfwordSums::prove(cells, self.magnitude)
    }

    pub(in crate::native_artifact::program::compact) fn heap_scratch_bytes"""
b = """        let mut sums = HalfwordSums::prove(cells, self.magnitude)?;
        let padding = 8_u64.saturating_sub(width);
        let mut bytes = 0;
        for input in &self.inputs {
            if let Some(offset) = input.packed_offset {
                let span = input.scan.as_ref()?;
                let cells = span.end - span.start;
                // The word layout reserves four bytes per cell in this
                // bank. Include the halo of initialized halfwords within
                // that reservation. Only the short row can reach the halo.
                if padding > cells {
                    return None;
                }
                bytes = bytes.max(offset + ((cells + padding) * 2).next_multiple_of(16));
            }
        }
        sums.padding = padding;
        if matches!(self.packing, Packing::Output { .. }) {
            // Packed reads advance more slowly in the halfword layout.
            // Prove result separation again using the padded footprint.
            sums.output_offset = Some(output_offset(self.count, &self.axes, bytes, Lane::I16)?);
        }
        Some(sums)
    }

    pub(in crate::native_artifact::program::compact) fn heap_scratch_bytes"""
assert s.count(a) == 1
s = s.replace(a, b)
a = """#[test]
fn separate_long_bands_keep_independent_storage()"""
b = """#[test]
fn padded_halfwords_recompute_the_result_bank_offset() {
    let axes = [
        Extent { stride: 1, size: 8, valid: 1..7 },
        Extent { stride: 8, size: 7, valid: 1..6 },
        Extent { stride: 56, size: 5, valid: 1..4 },
    ];
    assert_eq!(output_offset(280, &axes, 1_056, Lane::I32), Some(1_184));
    assert_eq!(output_offset(280, &axes, 1_056, Lane::I16), None);
    assert_eq!(output_offset(280, &axes, 528, Lane::I16), Some(1_712));
}

#[test]
fn separate_long_bands_keep_independent_storage()"""
assert s.count(a) == 1
proof.write_text(s.replace(a, b))

s = kernel.read_text()
a = """        // Window::derive requires at least one full group per interior row.
        let lanes = self.lane.group();"""
b = """        if let Some(sums) = self.halfword_sums
            && sums.padding != 0
        {
            debug_assert!(batch.is_none() && count >= 4 && count + sums.padding == 8);
            // Allow the full vector to read initialized padding. Only
            // publish the cells inside the proved interior rectangle.
            let values = self.evaluate::<2>(b, start, false, None);
            let [low, high] = values[self.expression.result];
            self.store(b, start, low, false);
            let remainder = count - 4;
            if remainder != 0 {
                let tail = b.ins().iadd_imm(start, 4);
                if remainder >= 2 {
                    self.store(b, tail, high, true);
                }
                if remainder % 2 != 0 {
                    let lane = (remainder - 1) as u8;
                    let cell = b.ins().extractlane(high, lane);
                    let cell = b.ins().sextend(types::I64, cell);
                    let dest = address(b, self.output, tail);
                    b.ins().store(MemFlags::new(), cell, dest, i32::from(lane) * 8);
                }
            }
            return;
        }
        let lanes = self.lane.group();"""
assert s.count(a) == 1
s = s.replace(a, b)
a = """        // Failure reaches the original i32 packing before any output
        // cell has been written. The same scratch holds either layout.
        emit_window(
            &mut b,
            window,
            output,
            &pointers,
            scratch,
            Some(&sums),
            wide,
        );"""
b = """        // Failure reaches the original i32 packing before any output
        // cell has been written. The result may hold the alternative
        // layout at its own checked offset.
        let halfword_scratch = match sums.output_offset {
            Some(offset) => Some(b.ins().iadd_imm(output, offset as i64)),
            None => scratch,
        };
        emit_window(
            &mut b,
            window,
            output,
            &pointers,
            halfword_scratch,
            Some(&sums),
            wide,
        );"""
assert s.count(a) == 1
s = s.replace(a, b)
a = """            b.ins().brif(bad, decline, &[], next, &[]);
            b.switch_to_block(next);
        }
    }
    let invariants"""
b = """            b.ins().brif(bad, decline, &[], next, &[]);
            b.switch_to_block(next);
            if let Some(sums) = halfword_sums
                && let Some(destination) = destination
                && sums.padding != 0
            {
                let zero = b.ins().iconst(types::I16, 0);
                let cells = span.end - span.start;
                // Initialize padding without extending the immutable input loan.
                for lane in 0..sums.padding {
                    let offset = ((cells + lane) * 2) as i32;
                    b.ins().store(MemFlags::new(), zero, destination, offset);
                }
            }
        }
    }
    let invariants"""
assert s.count(a) == 1
kernel.write_text(s.replace(a, b))
