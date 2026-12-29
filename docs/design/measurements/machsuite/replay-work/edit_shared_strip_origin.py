from pathlib import Path
import subprocess
src=Path('one-border-weights-reuse.rs').read_text()
dst=Path('shared-strip-origin-reuse.rs')
line='    fn read_row('
assert src.count(line)==1
src=src.replace(line,'''    // A single-vector row needs only one arriving vector. Collect the
    // other uncached taps of the same input when all their displacements
    // fit the scaled unsigned offset of an AArch64 vector load.
    fn shared_origin(&self, reads: &[Option<(u32, i64)>]) -> Option<(i64, Vec<(usize,i64)>)> {
        if self.groups != 1 {
            return None;
        }
        let extra = reads.iter().zip(&self.starts).enumerate().filter_map(|(i,(read,start))| {
            let (key, delta) = (*read)?;
            (key == self.input && start.is_none()).then_some((i, delta))
        }).collect::<Vec<_>>();
        if extra.is_empty() {
            return None;
        }
        let arriving = self.center.checked_add(8)?;
        let first = extra.iter().map(|&(_,d)| d).fold(arriving, i64::min);
        for delta in std::iter::once(arriving).chain(extra.iter().map(|&(_,d)| d)) {
            let cells = delta.checked_sub(first)?;
            if cells % 8 != 0 || cells / 8 > 4095 {
                return None;
            }
        }
        Some((first, extra))
    }

'''+line)
line='        let above = strip.read_row(self, b, start, -1);'
assert src.count(line)==1
src=src.replace(line,'''        let shared = if cfg!(target_arch = "aarch64") {
            strip.shared_origin(&offsets).and_then(|(first, taps)| {
                let &(base, start) = self.packed.get(&strip.input)?;
                // Bias only the address calculation. The resulting vector
                // loads below stay inside the original checked packed span.
                let bias = first.wrapping_sub(start as i64).wrapping_mul(2);
                let base = b.ins().iadd_imm(base, bias);
                b.func.preserve_value_placement(base);
                Some((base, first, taps))
            })
        } else {
            None
        };
'''+line)
old='            vectors.extend(strip.read_row(self, b, row, 1));'
assert src.count(old)==1
src=src.replace(old,'''            let mut staged = Vec::new();
            if let Some((base, first, taps)) = &shared {
                let offset = b.ins().ishl_imm(row, 1);
                let origin = b.ins().iadd(*base, offset);
                b.func.preserve_value_placement(origin);
                let mut origins = BTreeMap::from([(strip.input, (origin, *first))]);
                let mut load = |delta| self.narrow(b, strip.input, Index::Offset(delta), row, false, &mut origins);
                vectors.push(load(strip.center + width));
                staged.extend(taps.iter().map(|&(index, delta)| (index, load(delta))));
            } else {
                vectors.extend(strip.read_row(self, b, row, 1));
            }''')
line='                if let Some(weights) = weights {'
assert src.count(line)==1
src=src.replace(line,'''                for &(index, value) in &staged {
                    loads[index] = Some(value);
                }
'''+line)
src+='''
#[test]
fn shared_strip_address_requires_aligned_same_input_displacements() {
    let reads = [-8, 0, 8, -1, 1, 40, -24].map(|offset| Some((5, offset)));
    let strip = Strip::plan(8, 5, 0, &reads).unwrap();
    assert_eq!(strip.shared_origin(&reads), Some((-24, vec![(5,40), (6,-24)])));
    for (other, expected) in [
        ((6, -81), Some((8, vec![(5, 40)]))),
        ((5, 41), None),
        ((5, 8 + 4095 * 8), Some((8, vec![(5, 40), (6, 8 + 4095 * 8)]))),
        ((5, 8 + 4096 * 8), None),
        ((5, i64::MIN), None),
    ] {
        let mut altered = reads;
        altered[6] = Some(other);
        let strip = Strip::plan(8, 5, 0, &altered).unwrap();
        assert_eq!(strip.shared_origin(&altered), expected);
    }
    let wide = [-16,0,16,48].map(|offset| Some((7,offset)));
    assert!(Strip::plan(16,7,0,&wide).unwrap().shared_origin(&wide).is_none());
}
'''
dst.write_text(src)
subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(dst)],check=True)
