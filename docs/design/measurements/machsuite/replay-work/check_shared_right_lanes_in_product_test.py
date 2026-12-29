from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/codegen/numeric_product_rows.rs")
source = path.read_text()
scope = source.index("#[cfg(test)]\nmod tests {")
before, tests = source[:scope], source[scope:]
tests = tests.replace(
    "use cranelift_codegen::ir::{AbiParam, Function, Opcode};",
    "use cranelift_codegen::ir::{AbiParam, Function, InstructionData, Opcode};",
)
old = """                    assert!(args.iter().all(|&v| v == args[0]));
                    // The contiguous-column schedule holds pairs of terms
                    // from four rows, then shuffles them into independent
                    // accumulators. The other two schedules stride by pitch.
"""
new = """                    // The contiguous-column schedule shuffles four rows
                    // into independent accumulators. The other two schedules
                    // stride by pitch.
"""
assert tests.count(old) == 1
tests = tests.replace(old, new)
old = """                        assert_eq!(f.dfg.value_type(args[0]), types::F64X2);
                        assert_eq!(
"""
new = """                        let shared = if cfg!(all(target_arch = "aarch64", target_endian = "little")) {
                            let mut shared = None;
                            for (term, &right) in args.iter().enumerate() {
                                let splat = f.dfg.value_def(right).unwrap_inst();
                                assert_eq!(f.dfg.insts[splat].opcode(), Opcode::Splat);
                                let lane = f.dfg.inst_args(splat)[0];
                                let extract = f.dfg.value_def(lane).unwrap_inst();
                                let InstructionData::BinaryImm8 {
                                    opcode: Opcode::Extractlane,
                                    arg: packed,
                                    imm: lane,
                                } = f.dfg.insts[extract]
                                else {
                                    panic!("expected a lane of the shared RHS");
                                };
                                assert_eq!(lane, (term % 2) as u8);
                                assert_eq!(*shared.get_or_insert(packed), packed);
                            }
                            shared.unwrap()
                        } else {
                            assert!(args.iter().all(|&v| v == args[0]));
                            args[0]
                        };
                        assert_eq!(f.dfg.value_type(shared), types::F64X2);
                        let load = f.dfg.value_def(shared).unwrap_inst();
                        assert_eq!(f.dfg.insts[load].opcode(), Opcode::Load);
                        assert_eq!(
"""
assert tests.count(old) == 1
tests = tests.replace(old, new)
old = """                    // The first load is the shared RHS. Each successive LHS
"""
new = """                    assert!(args.iter().all(|&v| v == args[0]));
                    // The first load is the shared RHS. Each successive LHS
"""
assert tests.count(old) == 1
tests = tests.replace(old, new)
path.write_text(before + tests)
