"""Add explicit advancing paired memory operations and use them in ordered maps."""
from pathlib import Path


def replace(path, old, new):
    p = Path(path)
    source = p.read_text()
    assert source.count(old) == 1, (path, old)
    p.write_text(source.replace(old, new))


meta = "vendor/cranelift-codegen-meta/src/shared/instructions.rs"
replace(meta, "    let pair_vector: &TypeVar = &LaneType::from(types::Float::F64).by(2).into();",
        "    let pair_vector: &TypeVar = &LaneType::from(types::Float::F64).by(2).into();\n"
        "    let pair_address: &TypeVar = &ValueType::from(LaneType::from(types::Int::I64)).into();")
replace(meta, '    ig.push(\n        Inst::new(\n            "store",',
        '''    ig.push(
        Inst::new(
            "load_f64x2_pair_advance",
            r#"
        Load two consecutive F64x2 vectors starting at ``p``, then return
        ``p + Offset`` with wrapping I64 addition. Only the two vectors are
        read. Both must permit the supplied memory flags.
        This instruction is currently used by the little-endian AArch64 backend.
        "#,
            &formats.load,
        )
        .operands_in(vec![
            Operand::new("MemFlags", &imm.memflags),
            Operand::new("p", pair_address),
            Operand::new("Offset", &imm.offset32).with_doc("Advance in bytes"),
        ])
        .operands_out(vec![
            Operand::new("lo", pair_vector),
            Operand::new("hi", pair_vector),
            Operand::new("next", pair_address),
        ])
        .can_load(),
    );

    ig.push(
        Inst::new(
            "store",''')
replace(meta, "    let iExt8 = &TypeVar::new(",
        '''    ig.push(
        Inst::new(
            "store_f64x2_pair_advance",
            r#"
        Store the two consecutive vectors starting at ``p``, then return
        ``p + Offset`` with wrapping I64 addition. The first vector is
        written at the lower address. Both must permit the supplied flags.
        This instruction is currently used by the little-endian AArch64 backend.
        "#,
            &formats.store_pair,
        )
        .operands_in(vec![
            Operand::new("MemFlags", &imm.memflags),
            Operand::new("lo", pair_vector),
            Operand::new("hi", pair_vector),
            Operand::new("p", pair_address),
            Operand::new("Offset", &imm.offset32).with_doc("Advance in bytes"),
        ])
        .operands_out(vec![Operand::new("next", pair_address)])
        .can_store(),
    );

    let iExt8 = &TypeVar::new(''')

base = "vendor/cranelift-codegen/src/"
replace(base + "prelude_lower.isle",
        ";; Construct a single-element `InstOutput` from a single register.",
        ''';; Construct a three-element `InstOutput`.
(decl output_triple (ValueRegs ValueRegs ValueRegs) InstOutput)
(extern constructor output_triple output_triple)

;; Construct a single-element `InstOutput` from a single register.''')
replace(base + "machinst/isle.rs",
        "        #[inline]\n        fn output_vec(",
        '''        #[inline]
        fn output_triple(&mut self, a: ValueRegs, b: ValueRegs, c: ValueRegs) -> InstOutput {
            smallvec::smallvec![a, b, c]
        }

        #[inline]
        fn output_vec(''')

a64 = base + "isa/aarch64/"
replace(a64 + "inst.isle", "       ;; Conversion: FP -> integer.",
        '''       ;; Load or store two vectors, then update the integer base.
       (FpuLoadP128PostIndexed
        (rt WritableReg)
        (rt2 WritableReg)
        (rn Reg)
        (next WritableReg)
        (offset SImm7Scaled)
        (flags MemFlags))

       (FpuStoreP128PostIndexed
        (rt Reg)
        (rt2 Reg)
        (rn Reg)
        (next WritableReg)
        (offset SImm7Scaled)
        (flags MemFlags))

       ;; Conversion: FP -> integer.''')
replace(a64 + "inst.isle", "(decl aarch64_loadp64 (PairAMode MemFlags) ValueRegs)",
        '''(decl aarch64_loadp128_advance (Reg i32 MemFlags) InstOutput)
(rule 1 (aarch64_loadp128_advance base step flags)
      (if-let offset (simm7_scaled_from_i64 step $I8X16))
      (let ((lo WritableReg (temp_writable_reg $F64X2))
            (hi WritableReg (temp_writable_reg $F64X2))
            (next WritableReg (temp_writable_reg $I64))
            (_ Unit (emit (MInst.FpuLoadP128PostIndexed lo hi base next offset flags))))
        (output_triple (value_reg lo) (value_reg hi) (value_reg next))))
(rule 0 (aarch64_loadp128_advance base step flags)
      (if-let zero (simm7_scaled_from_i64 0 $I8X16))
      (let ((lo WritableReg (temp_writable_reg $F64X2))
            (hi WritableReg (temp_writable_reg $F64X2))
            (_ Unit (emit (MInst.FpuLoadP128 lo hi (PairAMode.SignedOffset base zero) flags)))
            (next Reg (amode_add base step)))
        (output_triple (value_reg lo) (value_reg hi) (value_reg next))))
(decl aarch64_loadp64 (PairAMode MemFlags) ValueRegs)''')
replace(a64 + "inst.isle", "(decl aarch64_storep64 (PairAMode MemFlags Reg Reg) SideEffectNoResult)",
        '''(decl aarch64_storep128_advance (Reg Reg Reg i32 MemFlags) InstOutput)
(rule 1 (aarch64_storep128_advance lo hi base step flags)
      (if-let offset (simm7_scaled_from_i64 step $I8X16))
      (let ((next WritableReg (temp_writable_reg $I64))
            (_ Unit (emit (MInst.FpuStoreP128PostIndexed lo hi base next offset flags))))
        (output_reg next)))
(rule 0 (aarch64_storep128_advance lo hi base step flags)
      (if-let zero (simm7_scaled_from_i64 0 $I8X16))
      (let ((_ Unit (emit (MInst.FpuStoreP128 lo hi (PairAMode.SignedOffset base zero) flags))))
        (output_reg (amode_add base step))))
(decl aarch64_storep64 (PairAMode MemFlags Reg Reg) SideEffectNoResult)''')
replace(a64 + "lower.isle",
        "(rule load_i8_aarch64_uload8 (lower",
        '''(rule (lower (load_f64x2_pair_advance _ (little_or_native_endian flags) address (offset32 step)))
      (aarch64_loadp128_advance (put_in_reg address) step flags))

(rule load_i8_aarch64_uload8 (lower''')
replace(a64 + "lower.isle",
        "(rule store_i8_aarch64_store8 (lower",
        '''(rule (lower (store_f64x2_pair_advance _ (little_or_native_endian flags) lo hi address (offset32 step)))
      (aarch64_storep128_advance lo hi (put_in_reg address) step flags))

(rule store_i8_aarch64_store8 (lower''')
replace(a64 + "inst/mod.rs", "        Inst::FpuToInt { rd, rn, .. } => {\n            collector.reg_def(rd);",
        '''        Inst::FpuLoadP128PostIndexed { rt, rt2, rn, next, .. } => {
            collector.reg_use(rn);
            collector.reg_reuse_def(next, 0);
            collector.reg_def(rt);
            collector.reg_def(rt2);
        }
        Inst::FpuStoreP128PostIndexed { rt, rt2, rn, next, .. } => {
            collector.reg_use(rn);
            collector.reg_reuse_def(next, 0);
            collector.reg_use(rt);
            collector.reg_use(rt2);
        }
        Inst::FpuToInt { rd, rn, .. } => {
            collector.reg_def(rd);''')
replace(a64 + "inst/mod.rs", "            | &Inst::FpuLoadP128 { .. }\n            | &Inst::Store8",
        '''            | &Inst::FpuLoadP128 { .. }
            | &Inst::FpuLoadP128PostIndexed { .. }
            | &Inst::FpuStoreP128PostIndexed { .. }
            | &Inst::Store8''')
replace(a64 + "inst/mod.rs",
        '            &Inst::FpuStoreP128 {\n                rt, rt2, ref mem, ..\n            } => {\n                let rt = pretty_print_vreg_scalar(rt, ScalarSize::Size128);',
        '''            &Inst::FpuLoadP128PostIndexed { rt, rt2, rn, offset, .. } => {
                let rt = pretty_print_vreg_scalar(rt.to_reg(), ScalarSize::Size128);
                let rt2 = pretty_print_vreg_scalar(rt2.to_reg(), ScalarSize::Size128);
                let rn = pretty_print_ireg(rn, OperandSize::Size64);
                format!("ldp {rt}, {rt2}, [{rn}], {}", offset.pretty_print(8))
            }
            &Inst::FpuStoreP128PostIndexed { rt, rt2, rn, offset, .. } => {
                let rt = pretty_print_vreg_scalar(rt, ScalarSize::Size128);
                let rt2 = pretty_print_vreg_scalar(rt2, ScalarSize::Size128);
                let rn = pretty_print_ireg(rn, OperandSize::Size64);
                format!("stp {rt}, {rt2}, [{rn}], {}", offset.pretty_print(8))
            }
            &Inst::FpuStoreP128 {
                rt, rt2, ref mem, ..
            } => {
                let rt = pretty_print_vreg_scalar(rt, ScalarSize::Size128);''')
replace(a64 + "inst/emit.rs", "            &Inst::Mov { size, rd, rm } => {",
        '''            &Inst::FpuLoadP128PostIndexed { rt, rt2, rn, next, offset, flags } => {
                assert_eq!(rn, next.to_reg());
                if let Some(trap) = flags.trap_code() {
                    sink.add_trap(trap);
                }
                sink.put4(enc_ldst_vec_pair(0b10, 0b01, true, offset, rn, rt.to_reg(), rt2.to_reg()));
            }
            &Inst::FpuStoreP128PostIndexed { rt, rt2, rn, next, offset, flags } => {
                assert_eq!(rn, next.to_reg());
                if let Some(trap) = flags.trap_code() {
                    sink.add_trap(trap);
                }
                sink.put4(enc_ldst_vec_pair(0b10, 0b01, false, offset, rn, rt, rt2));
            }
            &Inst::Mov { size, rd, rm } => {''')
replace(a64 + "inst/emit_tests.rs", "    let mut insns = Vec::<(Inst, &str, &str)>::new();",
        '''    let mut insns = Vec::<(Inst, &str, &str)>::new();

    let pair_step = SImm7Scaled::maybe_from_i64(32, I8X16).unwrap();
    insns.push((
        Inst::FpuLoadP128PostIndexed {
            rt: writable_vreg(0),
            rt2: writable_vreg(1),
            rn: xreg(2),
            next: writable_xreg(2),
            offset: pair_step,
            flags: MemFlags::trusted(),
        },
        "4004C1AC",
        "ldp q0, q1, [x2], #32",
    ));
    insns.push((
        Inst::FpuStoreP128PostIndexed {
            rt: vreg(0),
            rt2: vreg(1),
            rn: xreg(3),
            next: writable_xreg(3),
            offset: pair_step,
            flags: MemFlags::trusted(),
        },
        "600481AC",
        "stp q0, q1, [x3], #32",
    ));''')

path = Path("hosts/gpu/src/native_artifact/program/codegen/numeric_map_dots/cells.rs")
source = path.read_text()
begin = source.index("    let bytes = b.ins().ishl_imm(count, 3);", source.index("fn square_prefix("))
end = source.index("    let first = evaluate(", begin)
source = source[:begin] + '''    let groups = b.ins().ushr_imm(count, 2);
    let group = b.create_block();
    let done = b.create_block();
    let remaining = b.append_block_param(group, types::I64);
    let sum = b.append_block_param(group, types::F64);
    let output_cursor = b.append_block_param(group, types::I64);
    let seed = b.use_var(squares.sum);
    let row_index = b.ins().imul(row, source_columns);
    let displacement = b.ins().ishl_imm(row_index, 3);
    let destination = b.ins().iadd(output, displacement);
    let mut initial = vec![groups.into(), seed.into(), destination.into()];
    let cursors = prepared
        .iter()
        .zip(row_reads)
        .map(|(source, scalar)| {
            if let Some(value) = scalar {
                let vector = b.ins().splat(types::F64X2, *value);
                (true, vector)
            } else {
                initial.push(source.row_base(b, row).into());
                (false, b.append_block_param(group, types::I64))
            }
        })
        .collect::<Vec<_>>();
    b.ins().brif(groups, group, &initial, done, &[]);
    b.switch_to_block(group);
    let flags = MemFlags::new();
    let mut advanced = Vec::<cranelift_codegen::ir::BlockArg>::with_capacity(cursors.len());
    let inputs = cursors
        .iter()
        .map(|&(broadcast, cursor)| {
            if broadcast {
                [cursor; 2]
            } else {
                let (first, second, next) =
                    b.ins().load_f64x2_pair_advance(types::F64X2, flags, cursor, 32);
                advanced.push(next.into());
                [first, second]
            }
        })
        .collect::<Vec<_>>();
''' + source[end:]
before = '''    let address = b.ins().iadd(destination, at);
    b.ins().store_f64x2_pair(flags, first, second, address, 0);
    let sum = super::paired_terms::add_pair(b, sum, first, first);
    let sum = super::paired_terms::add_pair(b, sum, second, second);
    b.def_var(squares.sum, sum);
    let next = b.ins().iadd_imm(at, 32);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, bytes);
    b.ins().brif(more, group, &[next.into(), sum.into()], done, &[]);'''
after = '''    // The admitted row covers both packs. The loads precede the store
    // even when the output aliases a former same-cell input.
    let output_cursor = b
        .ins()
        .store_f64x2_pair_advance(flags, first, second, output_cursor, 32);
    let sum = super::paired_terms::add_pair(b, sum, first, first);
    let sum = super::paired_terms::add_pair(b, sum, second, second);
    b.def_var(squares.sum, sum);
    let left = b.ins().iadd_imm(remaining, -1);
    let mut next = vec![left.into(), sum.into(), output_cursor.into()];
    next.extend(advanced);
    b.ins().brif(left, group, &next, done, &[]);'''
assert source.count(before) == 1
path.write_text(source.replace(before, after))
replace(path, '            assert!(ir.contains("load_f64x2_pair") && ir.contains("store_f64x2_pair"), "{ir}");',
        '''            assert!(
                ir.contains("load_f64x2_pair_advance") && ir.contains("store_f64x2_pair_advance"),
                "{ir}"
            );''')
