from difflib import unified_diff
from pathlib import Path
import sys

path = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel/streamed_rows.rs")
before = (Path(sys.argv[1]) / path).read_text()
after = before


def replace(old, new):
    global after
    assert after.count(old) == 1, old[:100]
    after = after.replace(old, new)


replace(
    "const SOURCE_COLUMNS: usize = 3;",
    """const SOURCE_COLUMNS: usize = 3;
// Leave room for the rest of the execution and for smaller core caches.
const BAND_BYTES: u64 = super::super::super::APPLE_L1_DATA_BYTES / 4;""",
)
replace(
    "    origin: i64,\n    locations:",
    "    origin: i64,\n    band_rows: u64,\n    locations:",
)
replace(
    'if !cfg!(all(target_arch = "aarch64", target_endian = "little"))',
    'if !cfg!(all(target_os = "macos", target_arch = "aarch64", target_endian = "little"))',
)
replace(
    "        let cells = &window.interior.cells;",
    """        // Keep both wide source rows and the output rows of an active
        // band in the same working set. The source has two extra halo rows.
        let row_bytes = rows.stride.checked_mul(8)?;
        let rows_in_budget = (BAND_BYTES / row_bytes).checked_sub(SOURCE_ROWS as u64 - 1)?;
        let band_rows = (rows_in_budget / 2) & !1;
        let height = rows.valid.end - rows.valid.start;
        if band_rows < 2 || height <= band_rows {
            return None;
        }

        let cells = &window.interior.cells;""",
)
replace(
    """            origin,
            locations,""",
    """            origin,
            band_rows,
            locations,""",
)
replace(
    """        let stripe = |b: &mut FunctionBuilder<'_>, at| {
            self.stripe(b, bank, at, rows.stride, height, bound, miss);
        };
        chunks(b, start, width, LANES, stripe);
        if width % LANES != 0 {
            // The final stripe ends at the proved boundary. Overlap writes
            // the same bits into a result that has not been published.
            let last = b.ins().iadd_imm(start, (width - LANES) as i64);
            stripe(b, last);
        }
""",
    """        let band = |b: &mut FunctionBuilder<'_>, start, height| {
            let stripe = |b: &mut FunctionBuilder<'_>, at| {
                self.stripe(b, bank, at, rows.stride, height, bound, miss);
            };
            chunks(b, start, width, LANES, stripe);
            if width % LANES != 0 {
                // The final stripe ends at the proved boundary. Overlap
                // writes the same bits into the still-private result.
                let last = b.ins().iadd_imm(start, (width - LANES) as i64);
                stripe(b, last);
            }
        };
        let stride = rows.stride;
        let tail = chunks(b, start, height * stride, self.band_rows * stride, |b, start| {
            band(b, start, self.band_rows);
        });
        let remaining = height % self.band_rows;
        if remaining != 0 {
            band(b, tail, remaining);
        }
""",
)
start = after.index("        // Process two outputs per backedge")
stop = after.index("        let bad = b.ins().icmp", start)
after = after[:start]+"""        let mut finish = seed;
        if height >= 2 {
            // Process two outputs per backedge so incoming register banks
            // die before their replacements need to occupy the same banks.
            let body = b.create_block();
            let tail = b.create_block();
            let keep = Carry::parameters(b, body);
            finish = Carry::parameters(b, tail);
            let stop = b.ins().iadd_imm(output, ((height / 2 * 2) * pitch * 8) as i64);
            b.ins().jump(body, &seed.arguments());
            b.switch_to_block(body);
            let keep = self.step(b, bank, keep, bytes);
            let keep = self.step(b, bank, keep, bytes);
            let repeat = b.ins().icmp(IntCC::NotEqual, keep.output, stop);
            let args = keep.arguments();
            b.ins().brif(repeat, body, &args, tail, &args);
            b.switch_to_block(tail);
        }
        if height % 2 != 0 {
            finish = self.step(b, bank, finish, bytes);
        }
"""+after[stop:]

Path(sys.argv[2]).write_text(after)
sys.stdout.writelines(
    unified_diff(
        before.splitlines(True), after.splitlines(True), fromfile="a/" + str(path), tofile="b/" + str(path)
    )
)
