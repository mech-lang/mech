from pathlib import Path
from subprocess import run
p=Path('./mech/hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold')
for name,path in [('paired','paired.rs'),('origins','paired/origins.rs')]:
 s=(p/path).read_text()
 Path('before-local-vector-immediates-'+name+'.rs').write_text(s)
 if name=='paired':
  i=s.index('    fn evaluate(')
  j=s.index('        let from_bits',i)
  signature=s[i:j]
  t=signature.replace('    fn evaluate(', '    fn evaluate_with_literals(').replace('        ty: Type,','        ty: Type,\n        mut local: Option<&mut std::collections::BTreeMap<u64, Value>>,')
  s=s[:j]+'''        self.evaluate_with_literals(b, k, inputs, cells, ty, None)
    }

'''+t+s[j:]
  k=s.index('                Word::Bits(bits) => {',s.index('    fn evaluate_with_literals('))
  s=s[:k]+'''                Word::Bits(bits) if local.is_some() && immediate_splat(bits) => {
                    debug_assert_eq!(ty, types::F64X2);
                    *local.as_deref_mut().unwrap().entry(bits).or_insert_with(|| {
                        let scalar = b.ins().f64const(Ieee64::with_bits(bits));
                        let vector = b.ins().splat(ty, scalar);
                        // A single instruction can recreate this exact vector.
                        // Share it within the update without keeping it live
                        // across the loop backedge and scalar guard exits.
                        b.func.preserve_value_placement(vector);
                        vector
                    })
                }
'''+s[k:]
  k=s.index('pub(super) struct Plan')
  s=s[:k]+'''fn immediate_splat(bits: u64) -> bool {
    #[cfg(target_arch = "aarch64")]
    {
        use cranelift_codegen::isa::aarch64::inst::{ASIMDFPModImm, ScalarSize};
        ASIMDFPModImm::maybe_from_u64(bits, ScalarSize::Size64).is_some()
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let _ = bits;
        false
    }
}

'''+s[k:]
  s+='''
#[cfg(all(test, target_arch = "aarch64"))]
#[test]
fn local_splats_require_an_exact_vector_immediate() {
    for n in [0.125f64, -3.5, 31.0] {
        assert!(immediate_splat(n.to_bits()));
        assert!(!immediate_splat(n.to_bits() + 1));
    }
    for n in [-0.0f64, 0.0, 0.0625, 32.0, f64::NAN, f64::INFINITY] {
        assert!(!immediate_splat(n.to_bits()));
    }
}
'''
 else:
  i=s.index('        let mut carried = Vec::with_capacity(sums.len());')
  s=s[:i]+'''        // Two independent accumulator banks and two sets of origins
        // remain live here. Prefer local vector immediates to spilled
        // loop invariants only for the wider schedule.
        let mut local = (groups.len() > 1).then(BTreeMap::new);
'''+s[i:]
  s=s.replace('.evaluate(b, fold, inputs, cells, types::F64X2);','.evaluate_with_literals(b, fold, inputs, cells, types::F64X2, local.as_mut());')
 dst=Path('local-vector-immediates-'+name+'.rs')
 dst.write_text(s)
 run(['rustfmt','--edition','2024','--config','skip_children=true',dst],check=True)
