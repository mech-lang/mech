//! Execute the generated span checks and count loops, including exact bounds.
use super::*;
use cranelift_codegen::ir::AbiParam;
use cranelift_frontend::FunctionBuilderContext;
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};

#[derive(Debug, PartialEq, Copy, Clone)]
#[repr(u64)]
enum Path {
    Empty,
    Contiguous,
    Bounded,
    Ordered,
    Fallback,
}

#[test]
fn native_sparse_counts_preserve_order_duplicates_and_full_width_bounds() {
    check_loop(false);
}

#[test]
fn native_covered_counts_preserve_duplicates_and_remainders() {
    check_loop(true);
}

fn check_loop(covered: bool) {
    let mut module = JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
    let mut ctx = module.make_context();
    ctx.func.signature.params = vec![AbiParam::new(types::I64); 6];
    ctx.func.signature.returns.push(AbiParam::new(types::I64));
    let id = module
        .declare_function("counts", Linkage::Local, &ctx.func.signature)
        .unwrap();
    let mut fc = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
    let entry = b.create_block();
    let empty = b.create_block();
    let count = b.create_block();
    let bounded = b.create_block();
    let fallback = b.create_block();
    let direct = b.create_block();
    let publish = b.create_block();
    b.append_block_params_for_function_params(entry);
    for _ in 0..3 {
        b.append_block_param(count, types::I64);
    }
    for _ in 0..2 {
        b.append_block_param(bounded, types::I64);
    }
    b.switch_to_block(entry);
    let [keys, nk, probes, np, out, scratch] =
        *<&[Value; 6]>::try_from(b.block_params(entry)).unwrap();
    select(&mut b, probes, np, nk, out, count, bounded, fallback, empty);
    b.switch_to_block(bounded);
    let base = b.block_params(bounded)[0];
    let width = b.block_params(bounded)[1];
    b.ins().brif(
        scratch,
        count,
        &[base.into(), width.into(), scratch.into()],
        fallback,
        &[],
    );
    b.switch_to_block(count);
    let [base, width, counters] = *<&[Value; 3]>::try_from(b.block_params(count)).unwrap();
    if covered {
        count_covered(&mut b, keys, nk, base, counters);
    } else {
        count_keys(&mut b, keys, nk, base, width, counters);
    }
    let is_direct = b.ins().icmp(IntCC::Equal, counters, out);
    b.ins().brif(is_direct, direct, &[], publish, &[]);
    b.switch_to_block(publish);
    gather(&mut b, probes, np, out, base, counters);
    let path = b.ins().iconst(types::I64, Path::Bounded as i64);
    b.ins().return_(&[path]);
    let ordered = b.create_block();
    b.switch_to_block(fallback);
    count_ordered(&mut b, keys, nk, probes, np, out, ordered);
    let path = b.ins().iconst(types::I64, Path::Fallback as i64);
    b.ins().return_(&[path]);
    for (block, path) in [
        (empty, Path::Empty),
        (direct, Path::Contiguous),
        (ordered, Path::Ordered),
    ] {
        b.switch_to_block(block);
        let path = b.ins().iconst(types::I64, path as i64);
        b.ins().return_(&[path]);
    }
    b.seal_all_blocks();
    b.finalize();
    module.define_function(id, &mut ctx).unwrap();
    module.finalize_definitions().unwrap();
    type Entry =
        unsafe extern "C" fn(*const u64, usize, *const u64, usize, *mut u64, *mut u64) -> u64;
    // SAFETY: the verified integer/pointer signature matches this 64-bit host;
    // the module outlives every call and all buffers have their reported lengths.
    let run: Entry = unsafe { std::mem::transmute(module.get_finalized_function(id)) };
    let check = |keys: &[u64], probes: &[u64], allow_scratch: bool, expected: Path| {
        if covered {
            assert!(keys.iter().all(|k| probes.contains(k)));
        }
        let mut out = vec![0; probes.len()];
        let mut scratch = if allow_scratch {
            vec![0; MAX_COUNTERS as usize]
        } else {
            Vec::new()
        };
        let ptr = if allow_scratch {
            scratch.as_mut_ptr()
        } else {
            std::ptr::null_mut()
        };
        let path = unsafe {
            run(
                keys.as_ptr(),
                keys.len(),
                probes.as_ptr(),
                probes.len(),
                out.as_mut_ptr(),
                ptr,
            )
        };
        assert_eq!(path, expected as u64);
        if expected == Path::Fallback {
            assert!(out.iter().all(|&n| n == 0));
        } else {
            let reference = probes
                .iter()
                .map(|v| keys.iter().filter(|k| *k == v).count() as u64)
                .collect::<Vec<_>>();
            assert_eq!(out, reference);
        }
    };
    let top = u64::MAX;
    for n in [2, 3, 4, 5, 31, 32, 33, 257, 1024] {
        let mut probes: Vec<_> = (0..n).map(|i| (i as u64) << 32).collect();
        probes[n - 1] = top;
        let mut keys: Vec<_> = probes.iter().copied().rev().chain([0, 0, top]).collect();
        if !covered {
            keys.extend([1, 2, top - 1, 1 << 63]);
        }
        check(&keys, &probes, true, Path::Ordered);
        probes.push(top);
        check(&keys, &probes, true, Path::Fallback);
        probes.pop();
        probes.swap(n - 2, n - 1);
        check(&keys, &probes, true, Path::Fallback);
    }
    check(&[1, 4, 4], &[1, 4], false, Path::Ordered);
    if covered {
        check(&[], &[], false, Path::Empty);
        for n in 1..=35 {
            let values = [top, top, top, top, top - 1, top - 2, top, top - 2];
            let keys = values.into_iter().cycle().take(n).collect::<Vec<_>>();
            check(&keys, &[top - 2, top - 1, top], false, Path::Contiguous);
            check(&keys, &[top, top - 2, top - 1, top], true, Path::Bounded);
        }
        check(&[0, top], &[0, top], true, Path::Ordered);
        check(&[1, 4, 4, 1], &[4, 1], false, Path::Fallback);
        return;
    }
    check(
        &[top, 12, top - 1, top],
        &[top - 1, top],
        false,
        Path::Contiguous,
    );
    check(
        &[top, 12, top - 1, top],
        &[top, top - 2, top],
        true,
        Path::Bounded,
    );
    check(
        &[4, 5, 5, 6, 6, 6, 1, 21],
        &[4, 5, 5, 7],
        true,
        Path::Bounded,
    );
    check(&[0, 15, 15, 16, top], &[15, 0], true, Path::Bounded);
    check(&[0, 15, 15, 16], &[15, 0], false, Path::Fallback);
    check(&[0, 15, 16], &[0, 16], true, Path::Ordered);
    check(&[0, top], &[top, 0], true, Path::Fallback);
    check(&[1], &[], true, Path::Empty);
    check(&[], &[0, 4], true, Path::Empty);

    let mut probes = vec![top; MAX_COUNTERS as usize / 8];
    probes[0] = top - MAX_COUNTERS as u64 + 1;
    check(&[0, top - 1, top, top], &probes, true, Path::Bounded);
    probes.push(top);
    probes[0] -= 1;
    check(&[0, top], &probes, true, Path::Fallback);
}
