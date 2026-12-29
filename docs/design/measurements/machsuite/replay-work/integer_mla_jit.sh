set -e
D=./mech/target/machsuite-compiler-v1/release/deps
rustfmt --edition 2024 integer_mla_jit.rs
rustc --edition=2024 -C opt-level=3 -L dependency="$D" --extern cranelift_codegen="$(echo $D/libcranelift_codegen-*.rlib)" --extern cranelift_frontend="$(echo $D/libcranelift_frontend-*.rlib)" --extern cranelift_jit="$(echo $D/libcranelift_jit-*.rlib)" --extern cranelift_module="$(echo $D/libcranelift_module-*.rlib)" integer_mla_jit.rs -o integer_mla_jit
./integer_mla_jit
