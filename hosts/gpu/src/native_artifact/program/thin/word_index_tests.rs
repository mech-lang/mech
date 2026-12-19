use super::*;
use cranelift_codegen::ir::AbiParam;
use cranelift_frontend::FunctionBuilderContext;
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};

#[test]
fn selection_depends_only_on_shared_inputs() {
    use Arg::Register as R;
    let mut steps = vec![
        Step::Call(Helper::Stdin, vec![]),
        Step::Call(Helper::Present, vec![R(0)]),
        Step::Call(Helper::Range, vec![Arg::Literal(10), Arg::Literal(22)]),
        Step::Counts {
            keys: R(1),
            probes: R(2),
        },
        Step::Alias(R(1)),
        Step::Counts {
            keys: R(2),
            probes: R(1),
        },
    ];
    assert_eq!(candidate(&steps), None);
    steps.push(Step::Counts {
        keys: R(4),
        probes: R(1),
    });
    assert_eq!(candidate(&steps), Some(1));
    steps.pop();
    steps.push(Step::Call(Helper::Unique, vec![R(4)]));
    assert_eq!(candidate(&steps), Some(1));
    steps.pop();
    steps.push(Step::Call(Helper::Unique, vec![R(2)]));
    assert_eq!(candidate(&steps), Some(2));
}

#[test]
#[cfg(target_endian = "little")]
fn generated_index_preserves_ordinals_and_multiplicities() {
    let mut module = JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
    let mut ctx = module.make_context();
    ctx.func.signature.params = vec![AbiParam::new(types::I64); 6];
    ctx.func.signature.returns.push(AbiParam::new(types::I64));
    let f = module
        .declare_function("checked_index", Linkage::Local, &ctx.func.signature)
        .unwrap();
    let mut fc = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [keys, nk, probes, np, unique, counts] =
        *<&[Value; 6]>::try_from(b.block_params(entry)).unwrap();
    let index = build(&mut b, keys, nk);
    let use_index = b.create_block();
    let done = b.create_block();
    b.ins().brif(index.cardinality, use_index, &[], done, &[]);
    b.switch_to_block(use_index);
    let mut data = cranelift_module::DataDescription::new();
    data.set_align(8);
    data.define(projection_table().into_boxed_slice());
    let id = module.declare_anonymous_data(false, false).unwrap();
    module.define_data(id, &data).unwrap();
    let global = module.declare_data_in_func(id, b.func);
    let table = b.ins().global_value(types::I64, global);
    distinct(&mut b, index, unique, table);
    lookup(&mut b, index, probes, np, counts);
    b.ins().jump(done, &[]);
    b.switch_to_block(done);
    b.ins().return_(&[index.cardinality]);
    b.seal_all_blocks();
    b.finalize();
    module.define_function(f, &mut ctx).unwrap();
    module.finalize_definitions().unwrap();
    type Entry =
        unsafe extern "C" fn(*const u64, usize, *const u64, usize, *mut u64, *mut u64) -> usize;
    // SAFETY: the compiled function has the matching six-argument signature.
    // Its code remains owned by 'module' until the end of the test.
    let run: Entry = unsafe { std::mem::transmute(module.get_finalized_function(f)) };
    let verify = |keys: &[u64], probes: &[u64], hit: bool| {
        let guard = 0x5555_aaaa_ffff_cccc;
        let mut distinct = vec![guard; WIDTH as usize + 1];
        let mut counts = vec![guard; probes.len() + 1];
        // SAFETY: the input slices and both disjoint output buffers outlive
        // this call. The extra word checks the output boundary.
        let size = unsafe {
            run(
                keys.as_ptr(),
                keys.len(),
                probes.as_ptr(),
                probes.len(),
                distinct.as_mut_ptr(),
                counts.as_mut_ptr(),
            )
        };
        if hit {
            let mut freq = std::collections::BTreeMap::<u64, u64>::new();
            for &key in keys {
                *freq.entry(key).or_default() += 1;
            }
            assert_eq!(size, freq.len());
            assert!(distinct[..size].iter().eq(freq.keys()));
            for (i, p) in probes.iter().enumerate() {
                assert_eq!(counts[i], freq.get(p).copied().unwrap_or(0));
            }
        } else {
            assert_eq!(size, 0);
            assert!(counts.iter().all(|&x| x == guard));
        }
        assert!(distinct[size..].iter().all(|&x| x == guard));
        assert_eq!(counts[probes.len()], guard);
    };
    verify(&[], &[], false);
    let width = WIDTH as u64;
    for base in [0u64, 1 << 32, 1 << 63, u64::MAX - width + 1] {
        let probes = [
            base.wrapping_sub(1),
            base,
            base + 1,
            base.wrapping_add(width),
            base + 3,
            base + 3,
            base + (width - 1),
            base,
        ];
        // Exercise every unroll tail, including a page miss at any lane.
        // A uniform batch can be added at once. A single differing bit in
        // any lane must force individual updates, even for repeated offsets.
        for lane in 0..8 {
            let mut keys = vec![base | 31; 256 + lane];
            keys[128 + lane] = base | 32;
            keys[240..248].fill(base | (width - 1));
            for count in 0..=probes.len() {
                verify(&keys, &probes[..count], true);
            }
            let all = [base | 31, base | 32, base | (width - 1), base, base | 31];
            verify(&keys, &all, true);
            keys[128 + lane] = base.wrapping_add(width);
            verify(&keys, &all, false);
        }
        // Occupancy uses all bits of the counter. Include a value with the
        // sign bit set and a later occupied group in the same table.
        let mut mixed = vec![base; 32768];
        mixed.extend([base | 1, base | 63, base | (width - 1)]);
        verify(&mixed, &probes, true);
        // Exercise every mask at an unaligned destination, including
        // zero and eight live lanes. Adjacent groups supply enough rows
        // for expansion. The remaining slots finish in the scalar path.
        for mask in 0..=u8::MAX {
            let mut keys = vec![base; 256];
            keys.extend(
                (32..64)
                    .filter(|j| j / 8 != 5 || mask & (1 << (j % 8)) != 0)
                    .map(|j| base | j),
            );
            keys.extend((64..96).map(|j| base | j));
            verify(&keys, &probes, true);
        }
        for n in [7, 8, 9, 31, 32, 33, 63, 64, 65] {
            let mut keys = vec![base; 256];
            keys.extend((1..n).map(|i| base | (width - i)));
            verify(&keys, &probes, true);
        }
        let full = (0..width).map(|key| base | key).collect::<Vec<_>>();
        verify(&full, &full, true);
        for length in [1, 255, 256, 257, 511, 2048, 2049, 65535, 65536] {
            let mut keys = (0..length)
                .map(|i| base + ((i * 37) % width))
                .collect::<Vec<_>>();
            let hit = (256..=65535).contains(&length);
            verify(&keys, &probes, hit);
            verify(&keys, &[], hit);
            keys.fill(base);
            verify(&keys, &probes, hit);
            *keys.last_mut().unwrap() = base.wrapping_add(width);
            verify(&keys, &probes, false);
        }
    }
}
