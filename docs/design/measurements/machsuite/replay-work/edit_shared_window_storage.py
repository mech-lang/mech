from pathlib import Path
import subprocess
root=Path('./mech')/'hosts/gpu/src/native_artifact/program/compact/integer_windows'
s=(root/'proof.rs').read_text()
name='shared-window-storage'
Path('before-'+name+'-proof.rs').write_text(s)
s=s.replace('const LOCAL_PACKED_BYTES: u64', 'pub(super) const LOCAL_PACKED_BYTES: u64')
s=s.replace('''        Some(Self {
            collection: cursor.collection(),
            first,
            count,
            packing: Packing::plan(count, &axes, packed_bytes, lane),''','''        let mut window = Self {
            collection: cursor.collection(),
            first,
            count,
            packing: Packing::plan(count, &axes, packed_bytes, lane),''')
s=s.replace('''            edge: edge_cell,
            magnitude,
        })
    }
}''','''            edge: edge_cell,
            magnitude,
        };
        window.place_complete_rows();
        Some(window)
    }

    // Complete rows can reuse the private tail even across disjoint bands.
    // The cold word path scans a different span, so it needs its own proof.
    // If it runs after a halfword miss, it overwrites the private scratch
    // before reading it. Neither attempt can expose a partial result.
    fn place_complete_rows(&mut self) {
        let Packing::Heap { bytes } = self.packing else {
            return;
        };
        if self.lane != Lane::I32 || self.axes.len() < 3 {
            return;
        }
        let Some(offset) = output_offset(self.count,&self.axes,bytes,self.lane) else {
            return;
        };
        let previous=self.packing;
        self.packing=Packing::Output {offset};
        // Re-derive under the proposed storage. FullRow::expanded includes
        // the new edge reads and the widest aligned end of every input.
        if self.halfword_sums().and_then(|sums| sums.full_row).is_none(){
            self.packing=previous;
        }
    }
}''')
assert s.count('window.place_complete_rows();')==1
s+='''
#[test]
fn separated_complete_rows_allow_only_disjoint_live_packed_bytes() {
    for width in [8u64,16,24,32,40,48] {
        for height in 4..20 {
            for depth in 3..12 {
                let plane=width*height;
                let count=plane*depth;
                let axes = [
                    Extent {stride:1,size:width,valid:1..width-1},
                    Extent {stride:width,size:height,valid:1..height-1},
                    Extent {stride:plane,size:depth,valid:1..depth-1},
                ];
                for lane in [Lane::I16,Lane::I32] {
                    let span=(count-2*width)*lane.bytes();
                    let mut limit=count*8;
                    for z in 1..depth-1 {
                        for y in 1..height-1 {
                            let at=z*plane+y*width;
                            let written=(at+width)*8;
                            let cursor=(at-plane-width)*lane.bytes();
                            limit=limit.min(count*8-written+cursor);
                        }
                    }
                    for used in [span,limit-1,limit,limit+1] {
                        let placement=output_offset(count,&axes,used,lane);
                        assert_eq!(placement, (used<=limit).then(||count*8-used));
                    }
                }
            }
        }
    }
}
'''
Path(name+'-proof.rs').write_text(s)
s=(root/'kernel.rs').read_text()
Path('before-'+name+'-kernel.rs').write_text(s)
orig='''        Some(offset) => Some(b.ins().iadd_imm(output, offset as i64)),
        None => scratch,'''
assert s.count(orig)==1
s=s.replace(orig,'''        Some(offset) => {
            let base = b.ins().iadd_imm(output, offset as i64);
            // Keep the private base outside the complete-row loop.
            if let Packing::Output { offset: wide } = window.packing
                && window.count * 8 - wide > super::proof::LOCAL_PACKED_BYTES
            {
                b.func.preserve_value_placement(base);
            }
            Some(base)
        }
        None => scratch,''')
Path(name+'-kernel.rs').write_text(s)
subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',name+'-kernel.rs',name+'-proof.rs'],check=True)
