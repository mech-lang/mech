from pathlib import Path
from subprocess import run
p=Path('local-vector-immediates-paired.rs')
s=p.read_text()
i=s.index('                Word::Bits(bits) if local.is_some()')
j=s.index('                Word::FoldExternal(v)',i)
s=s[:i]+'''                Word::Bits(bits) => {
                    if ty == types::F64 {
                        b.ins().f64const(Ieee64::with_bits(bits))
                    } else if let Some(pool) = local.as_deref_mut()
                        && immediate_splat(bits)
                    {
                        *pool.entry(bits).or_insert_with(|| {
                            let value = b.ins().f64const(Ieee64::with_bits(bits));
                            let vector = b.ins().splat(ty, value);
                            // Share one exact immediate within the update.
                            // Hoisting it would keep the vector live across
                            // the backedge and scalar guard exits.
                            b.func.preserve_value_placement(vector);
                            vector
                        })
                    } else {
                        let value = b.ins().f64const(Ieee64::with_bits(bits));
                        b.ins().splat(ty, value)
                    }
                }
'''+s[j:]
p.write_text(s)
run(['rustfmt','--edition','2024','--config','skip_children=true',p],check=True)
p=Path('report_local_vector_immediates.py')
s=p.read_text().replace('Path("edit_local_vector_immediates.py"),','Path("edit_local_vector_immediates.py"), Path("refine_local_vector_immediates.py"),')
p.write_text(s)
