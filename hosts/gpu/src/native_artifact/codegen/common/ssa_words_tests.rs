//! SSA boundary transport must keep the home's actual alias classification.
use super::*;
use cranelift_codegen::ir::{AbiParam, AliasRegion, Function, Opcode};
use cranelift_frontend::FunctionBuilderContext;

#[test]
fn ssa_home_spills_and_reloads_keep_the_boundary_memory_region() {
    for flags in [
        MemFlags::new(),
        MemFlags::new()
            .with_alias_region(Some(AliasRegion::Table))
            .with_notrap(),
        MemFlags::new()
            .with_alias_region(Some(AliasRegion::Heap))
            .with_notrap(),
    ] {
        let mut function = Function::new();
        function.signature.params.push(AbiParam::new(types::I64));
        function.signature.returns.push(AbiParam::new(types::I64));
        let mut context = FunctionBuilderContext::new();
        {
            let mut b = FunctionBuilder::new(&mut function, &mut context);
            let entry = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            let locals = b.block_params(entry)[0];
            let variable = b.declare_var(types::I64);
            let initial = b.ins().iconst(types::I64, 41);
            b.def_var(variable, initial);
            let words = Words {
                variables: BTreeMap::from([(3, (Home::Variable(variable), flags))]),
                literal_write: Cell::new(false),
                tracked: RefCell::new(Vec::new()),
                promote_tracked: false,
                view_bounds: BTreeMap::new(),
                native_extent_slots: BTreeMap::new(),
                native_extent_values: RefCell::new(BTreeMap::new()),
            };
            let updated = b.ins().iadd_imm(initial, 1);
            words.write(&mut b, 3, updated);
            words.spill_all(&mut b, locals).unwrap();
            words
                .reload_live(&mut b, locals, &BTreeSet::from([3]))
                .unwrap();
            let value = words.read(&mut b, 3);
            b.ins().return_(&[value]);
            b.seal_all_blocks();
            b.finalize();
        }
        let operations = function
            .layout
            .blocks()
            .flat_map(|block| function.layout.block_insts(block))
            .filter(|&inst| {
                matches!(
                    function.dfg.insts[inst].opcode(),
                    Opcode::Load | Opcode::Store
                )
            })
            .map(|inst| function.dfg.insts[inst].memflags().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            operations,
            vec![flags, flags],
            "a spill in another region cannot invalidate the boundary's cached load"
        );
    }
}

#[test]
fn entry_literal_needs_no_merge_parameter_and_flags_unexpected_writes() {
    let mut function = Function::new();
    let mut context = FunctionBuilderContext::new();
    let mut builder = FunctionBuilder::new(&mut function, &mut context);
    let entry = builder.create_block();
    let alternative = builder.create_block();
    let merge = builder.create_block();
    builder.switch_to_block(entry);
    let literal = builder.ins().iconst(types::I64, 41);
    let condition =
        builder
            .ins()
            .icmp_imm(cranelift_codegen::ir::condcodes::IntCC::Equal, literal, 0);
    let words = Words {
        variables: BTreeMap::from([(0, (Home::Literal(literal), MemFlags::new()))]),
        literal_write: Cell::new(false),
        tracked: RefCell::new(Vec::new()),
        promote_tracked: false,
        view_bounds: BTreeMap::new(),
        native_extent_slots: BTreeMap::new(),
        native_extent_values: RefCell::new(BTreeMap::new()),
    };
    builder.ins().brif(condition, alternative, &[], merge, &[]);
    builder.switch_to_block(alternative);
    builder.ins().jump(merge, &[]);
    builder.switch_to_block(merge);

    assert_eq!(words.read(&mut builder, 0), literal);
    assert!(builder.block_params(merge).is_empty());
    assert!(!words.attempted_literal_write());
    let changed = builder.ins().iconst(types::I64, 42);
    words.write(&mut builder, 0, changed);
    assert!(words.attempted_literal_write());

    builder.ins().return_(&[]);
    builder.seal_all_blocks();
    builder.finalize();
}

#[test]
fn direct_homes_require_a_single_definition_before_every_reachable_read() {
    for direct in [false, true] {
        for shape in [
            "dominating",
            "one-arm",
            "multiple-writes",
            "early-read",
            "unused",
            "unreachable-read",
        ] {
            let mut function = Function::new();
            function.signature.params.push(AbiParam::new(types::I64));
            function.signature.returns.push(AbiParam::new(types::I64));
            let mut context = FunctionBuilderContext::new();
            let words;
            {
                let mut b = FunctionBuilder::new(&mut function, &mut context);
                let entry = b.create_block();
                let yes = b.create_block();
                let merge = b.create_block();
                b.append_block_params_for_function_params(entry);
                b.switch_to_block(entry);
                let condition = b.block_params(entry)[0];
                let variable = b.declare_var(types::I64);
                let initial = b.ins().iconst(types::I64, 0);
                b.def_var(variable, initial);
                let mut homes = Words {
                    variables: BTreeMap::from([(0, (Home::Variable(variable), MemFlags::new()))]),
                    literal_write: Cell::new(false),
                    tracked: RefCell::new(Vec::new()),
                    promote_tracked: false,
                    view_bounds: BTreeMap::new(),
                    native_extent_slots: BTreeMap::new(),
                    native_extent_values: RefCell::new(BTreeMap::new()),
                };
                homes.track_direct_homes(&BTreeSet::from([0]), direct);
                if shape == "early-read" {
                    homes.read(&mut b, 0);
                }
                if shape != "one-arm" {
                    let value = b.ins().iconst(types::I64, 42);
                    homes.write(&mut b, 0, value);
                }
                if shape == "multiple-writes" {
                    let value = b.ins().iconst(types::I64, 43);
                    homes.write(&mut b, 0, value);
                }
                b.ins().brif(condition, yes, &[], merge, &[]);
                b.switch_to_block(yes);
                if shape == "one-arm" {
                    let value = b.ins().iconst(types::I64, 42);
                    homes.write(&mut b, 0, value);
                }
                b.ins().jump(merge, &[]);
                b.switch_to_block(merge);
                let result = if shape == "unused" || shape == "unreachable-read" {
                    initial
                } else {
                    homes.read(&mut b, 0)
                };
                b.ins().return_(&[result]);
                if shape == "unreachable-read" {
                    let orphan = b.create_block();
                    b.switch_to_block(orphan);
                    let result = homes.read(&mut b, 0);
                    b.ins().return_(&[result]);
                }
                b.seal_all_blocks();
                b.finalize();
                words = homes;
            }
            let proofs = words.prove_tracked_homes(&function);
            assert_eq!(proofs.len(), 1);
            assert_eq!(
                proofs[0].admitted,
                shape == "dominating",
                "{shape}, direct={direct}"
            );
            if proofs[0].admitted {
                cranelift_codegen::verify_function(&function, &cranelift_codegen::settings::Flags::new(cranelift_codegen::settings::builder())).unwrap();
                assert!(
                    function
                        .layout
                        .blocks()
                        .all(|block| block == function.layout.entry_block().unwrap()
                            || function.dfg.block_params(block).is_empty())
                );
            }
        }
    }
}

#[test]
fn ssa_f64_homes_preserve_raw_phi_copy_spill_reload_bits_and_integral_lanes() {
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Linkage, Module};
    let mut module =
        JITModule::new(JITBuilder::new(cranelift_module::default_libcall_names()).unwrap());
    let mut ctx = module.make_context();
    ctx.func
        .signature
        .params
        .extend([AbiParam::new(types::I64); 5]);
    ctx.func.signature.returns.push(AbiParam::new(types::I64));
    let id = module
        .declare_function("typed_word_phi_bits", Linkage::Local, &ctx.func.signature)
        .unwrap();
    let mut fb = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fb);
        let entry = b.create_block();
        let yes = b.create_block();
        let merge = b.create_block();
        let loop_ = b.create_block();
        let body = b.create_block();
        let done = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let args = b.block_params(entry).to_vec();
        let locals = args[0];
        let fp = b.declare_var(types::F64);
        let integer = b.declare_var(types::I64);
        let initial = b.ins().bitcast(types::F64, MemFlags::new(), args[1]);
        b.def_var(fp, initial);
        let zero = b.ins().iconst(types::I64, 0);
        b.def_var(integer, zero);
        let flags = MemFlags::new().with_notrap();
        let words = Words {
            variables: BTreeMap::from([
                (0, (Home::FloatVariable(fp), flags)),
                (1, (Home::Variable(integer), flags)),
            ]),
            literal_write: Cell::new(false),
            tracked: RefCell::new(Vec::new()),
            promote_tracked: false,
            view_bounds: BTreeMap::new(),
            native_extent_slots: BTreeMap::new(),
            native_extent_values: RefCell::new(BTreeMap::new()),
        };
        b.ins().brif(args[3], yes, &[], merge, &[]);
        b.switch_to_block(yes);
        words.write(&mut b, 0, args[2]);
        b.ins().jump(merge, &[]);
        b.switch_to_block(merge);
        b.ins().jump(loop_, &[]);
        b.switch_to_block(loop_);
        let n = words.read(&mut b, 1);
        let more = b.ins().icmp(
            cranelift_codegen::ir::condcodes::IntCC::UnsignedLessThan,
            n,
            args[4],
        );
        b.ins().brif(more, body, &[], done, &[]);
        b.switch_to_block(body);
        let bits = words.read(&mut b, 0);
        let mask = b.ins().iconst(types::I64, i64::MIN);
        let flipped = b.ins().bxor(bits, mask);
        words.write(&mut b, 0, flipped);
        let next = b.ins().iadd_imm(n, 1);
        words.write(&mut b, 1, next);
        b.ins().jump(loop_, &[]);
        b.switch_to_block(done);
        words.spill_all(&mut b, locals).unwrap();
        words
            .reload_live(&mut b, locals, &BTreeSet::from([0, 1]))
            .unwrap();
        let result = words.read(&mut b, 0);
        b.ins().return_(&[result]);
        b.seal_all_blocks();
        b.finalize();
    }
    let param_types = ctx
        .func
        .layout
        .blocks()
        .flat_map(|b| ctx.func.dfg.block_params(b).iter())
        .map(|&v| ctx.func.dfg.value_type(v))
        .collect::<Vec<_>>();
    assert!(
        param_types.contains(&types::F64) && param_types.contains(&types::I64),
        "mixed phi types: {param_types:?}"
    );
    for block in ctx.func.layout.blocks() {
        for inst in ctx.func.layout.block_insts(block) {
            match ctx.func.dfg.insts[inst].opcode() {
                Opcode::Load => assert_eq!(
                    ctx.func.dfg.value_type(ctx.func.dfg.inst_results(inst)[0]),
                    types::I64
                ),
                Opcode::Store => assert_eq!(
                    ctx.func.dfg.value_type(ctx.func.dfg.inst_args(inst)[0]),
                    types::I64
                ),
                _ => {}
            }
        }
    }
    module.define_function(id, &mut ctx).unwrap();
    module.finalize_definitions().unwrap();
    // SAFETY: the finalized module owns this five-word C entry throughout the test.
    let function: unsafe extern "C" fn(*mut u64, u64, u64, u64, u64) -> u64 =
        unsafe { std::mem::transmute(module.get_finalized_function(id)) };
    let patterns = [
        0,
        0x8000000000000000,
        1,
        0x8000000000000001,
        0x7fefffffffffffff,
        0x7ff0000000000000,
        0xfff0000000000000,
        0x7ff8123456789abc,
        0x7ff0123456789abc,
        0xffffffffffffffff,
    ];
    for &a in &patterns {
        for &c in &patterns {
            for choose in [0, 1] {
                for n in [0, 1, 2, 5] {
                    let expected =
                        (if choose == 0 { a } else { c }) ^ if n % 2 == 0 { 0 } else { 1 << 63 };
                    let mut local = [0xabcd, 0, 0, 0xdcba];
                    let actual = unsafe { function(local.as_mut_ptr().add(1), a, c, choose, n) };
                    assert_eq!(actual, expected);
                    assert_eq!(local, [0xabcd, expected, n, 0xdcba]);
                }
            }
        }
    }
}

#[test]
fn reassignment_of_any_view_lane_invalidates_its_bound() {
    use cranelift_codegen::ir::{InstructionData, ValueDef};
    let mut function = Function::new();
    let mut context = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut function, &mut context);
    let entry = b.create_block();
    b.switch_to_block(entry);
    let mut words = Words {
        variables: (0..12)
            .map(|slot| {
                let v = b.declare_var(types::I64);
                (slot, (Home::Variable(v), MemFlags::new()))
            })
            .collect(),
        literal_write: Cell::new(false),
        tracked: RefCell::new(Vec::new()),
        promote_tracked: false,
        view_bounds: BTreeMap::new(),
        native_extent_slots: BTreeMap::new(),
        native_extent_values: RefCell::new(BTreeMap::new()),
    };
    words.track_view_bound(&mut b, 0, 6);
    words.track_view_bound(&mut b, 6, 6);
    let first = words.view_bound(0).unwrap();
    let second = words.view_bound(6).unwrap();
    let e = b.ins().iconst(types::I64, 12);
    b.def_var(second, e);
    for slot in 0..6 {
        b.def_var(first, e);
        words.write(&mut b, slot, e);
        let cleared = b.use_var(first);
        let ValueDef::Result(inst, _) = b.func.dfg.value_def(cleared) else {
            panic!()
        };
        assert!(
            matches!(b.func.dfg.insts[inst], InstructionData::UnaryImm { opcode: Opcode::Iconst, imm, .. } if imm.bits() == 0)
        );
        assert_eq!(b.use_var(second), e);
    }
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
}
