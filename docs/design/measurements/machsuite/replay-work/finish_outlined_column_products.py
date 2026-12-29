from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/column_product.rs")
source = path.read_text().replace("pub(super) fn ", "pub(in crate::native_artifact::program::compact) fn ")
test = """
#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
#[test]
fn outlined_column_dot_leaf_preserves_order_and_exact_bands() {
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::default_libcall_names;
    use std::hint::black_box;

    let mut module = JITModule::new(JITBuilder::with_flags(
        &[("opt_level", "speed"), ("preserve_frame_pointers", "true"), ("unwind_info", "true")],
        default_libcall_names(),
    ).unwrap());
    let id = declare(&mut module).unwrap();
    define(&mut module, id, &BTreeSet::new()).unwrap();
    module.finalize_definitions().unwrap();
    type Product = unsafe extern "C" fn(*const f64, *const f64, *mut u64, u64, u64);
    // SAFETY: this retained function has the private leaf's exact signature.
    let product: Product = unsafe { std::mem::transmute(module.get_finalized_function(id)) };
    const GUARD: u64 = 0xfedc_ba98_7654_3210;
    let pattern = [1e16, 1.0, -1e16, -0.0, 0.0, f64::from_bits(1), -0.75, 2.5, -3.125];
    for rows in [4, 8, 12, 28] {
        for inner in [0, 1, 2, 3, 7, 13, 16, 17, 64] {
            let left: Vec<_> = (0..rows * inner + 1)
                .map(|i| pattern[(i * 2 + inner) % pattern.len()])
                .collect();
            let right: Vec<_> = (0..inner + 1)
                .map(|i| pattern[(i * 5 + rows) % pattern.len()])
                .collect();
            let mut output = vec![GUARD; rows + 2];
            // SAFETY: every reached input and output lies in its allocation,
            // and an empty contraction may not dereference either null input.
            unsafe {
                let left = if inner == 0 { std::ptr::null() } else { left.as_ptr().add(1) };
                let right = if inner == 0 { std::ptr::null() } else { right.as_ptr().add(1) };
                product(left, right, output.as_mut_ptr().add(1), rows as u64, inner as u64);
            }
            for row in 0..rows {
                let mut sum = 0.0f64;
                for k in 0..inner {
                    let term = black_box(left[1 + row * inner + k] * right[1 + k]);
                    sum = black_box(sum + term);
                }
                assert_eq!(output[row + 1], sum.to_bits(), "{rows} rows, {inner} terms, row {row}");
            }
            assert_eq!((output[0], output[rows + 1]), (GUARD, GUARD));
        }
    }
}
"""
assert "outlined_column_dot_leaf_preserves_order" not in source
path.write_text(source + test)
