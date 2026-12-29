from pathlib import Path

base = Path("vendor/cranelift-codegen/src/isa/aarch64")
meta = Path("vendor/cranelift-codegen-meta/src/shared/instructions.rs")
kernel = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs")

changes = {}


def replace(path, before, after):
    source = changes.get(path, path.read_text())
    assert source.count(before) == 1, (path, before)
    changes[path] = source.replace(before, after)


replace(meta, """    let iExt8 = &TypeVar::new(""", """    let i32x4: &TypeVar = &LaneType::from(types::Int::I32).by(4).into();
    ig.push(
        Inst::new(
            "store_widened_i32x4_pair",
            r#"
        Sign-extend eight I32 lanes to I64 and store them at p + Offset.
        The four lanes of lo precede the four lanes of hi. The whole span
        must support the supplied flags. This operation is used by AArch64.
        "#,
            &formats.store_pair,
        )
        .operands_in(vec![
            Operand::new("MemFlags", &imm.memflags),
            Operand::new("lo", i32x4),
            Operand::new("hi", i32x4),
            Operand::new("p", iAddr),
            Operand::new("Offset", &imm.offset32),
        ])
        .can_store(),
    );

    let iExt8 = &TypeVar::new(""")
replace(base / "inst.isle", "       ;; Conversion: FP -> integer.", """       ;; Sign-extend and store two I32x4 vectors, in lane order.
       (StoreWidenedI32x4Pair
        (lo Reg)
        (hi Reg)
        (rn Reg)
        (next WritableReg)
        (lo_sign WritableReg)
        (hi_sign WritableReg)
        (flags MemFlags))

       ;; Conversion: FP -> integer.""")
replace(base / "inst.isle", "(decl aarch64_storep64 (PairAMode", """(decl aarch64_store_widened_i32x4_pair (Reg Reg Reg MemFlags) SideEffectNoResult)
(rule (aarch64_store_widened_i32x4_pair lo hi base flags)
      (let ((next WritableReg (temp_writable_reg $I64))
            (lo_sign WritableReg (temp_writable_reg $I32X4))
            (hi_sign WritableReg (temp_writable_reg $I32X4)))
        (SideEffectNoResult.Inst
         (MInst.StoreWidenedI32x4Pair lo hi base next lo_sign hi_sign flags))))
(decl aarch64_storep64 (PairAMode""")
replace(base / "lower.isle", "(rule store_i8_aarch64_store8 (lower", """(rule (lower
       (store_widened_i32x4_pair (little_or_native_endian flags) lo hi address (offset32 offset)))
      (side_effect (aarch64_store_widened_i32x4_pair lo hi (amode_add address offset) flags)))

(rule store_i8_aarch64_store8 (lower""")
replace(base / "inst/mod.rs", """        Inst::FpuToInt { rd, rn, .. } => {""", """        Inst::StoreWidenedI32x4Pair {
            lo, hi, rn, next, lo_sign, hi_sign, ..
        } => {
            collector.reg_use(rn);
            collector.reg_reuse_def(next, 0);
            // ST2 reads an adjacent pair. Keep the results in distinct
            // caller-saved pairs and give their sign words the neighbors.
            collector.reg_fixed_use(lo, vreg(30));
            collector.reg_fixed_use(hi, vreg(28));
            collector.reg_fixed_def(lo_sign, vreg(31));
            collector.reg_fixed_def(hi_sign, vreg(29));
        }
        Inst::FpuToInt { rd, rn, .. } => {""")
replace(base / "inst/mod.rs", """            | &Inst::FpuLoadP128 { .. }
            | &Inst::Store8""", """            | &Inst::FpuLoadP128 { .. }
            | &Inst::StoreWidenedI32x4Pair { .. }
            | &Inst::Store8""")
replace(base / "inst/mod.rs", """            &Inst::FpuToInt { op, rd, rn } => {""", """            &Inst::StoreWidenedI32x4Pair {
                lo, hi, rn, lo_sign, hi_sign, ..
            } => {
                let lo = pretty_print_vreg_scalar(lo, ScalarSize::Size128);
                let hi = pretty_print_vreg_scalar(hi, ScalarSize::Size128);
                let lo_sign = pretty_print_vreg_scalar(lo_sign.to_reg(), ScalarSize::Size128);
                let hi_sign = pretty_print_vreg_scalar(hi_sign.to_reg(), ScalarSize::Size128);
                let rn = pretty_print_ireg(rn, OperandSize::Size64);
                format!(
                    "sshr.4s {lo_sign}, {lo}, #31 ; st2.4s {{ {lo}, {lo_sign} }}, [{rn}], #32 ; sshr.4s {hi_sign}, {hi}, #31 ; st2.4s {{ {hi}, {hi_sign} }}, [{rn}]"
                )
            }
            &Inst::FpuToInt { op, rd, rn } => {""")
replace(base / "inst/emit.rs", """            &Inst::Mov { size, rd, rm } => {""", """            &Inst::StoreWidenedI32x4Pair {
                lo,
                hi,
                rn,
                next,
                lo_sign,
                hi_sign,
                flags,
            } => {
                debug_assert_eq!(next.to_reg(), rn);
                let encode_base = machreg_to_gpr(rn) << 5;
                for (source, sign, store) in
                    [(lo, lo_sign, 0x4c9f_8800), (hi, hi_sign, 0x4c00_8800)]
                {
                    let source_enc = machreg_to_vec(source);
                    debug_assert_eq!(machreg_to_vec(sign.to_reg()), (source_enc + 1) % 32);
                    Inst::VecShiftImm {
                        op: VecShiftImmOp::Sshr,
                        rd: sign,
                        rn: source,
                        size: VectorSize::Size32x4,
                        imm: 31,
                    }
                    .emit(sink, emit_info, state);
                    if let Some(trap_code) = flags.trap_code() {
                        sink.add_trap(trap_code);
                    }
                    sink.put4(store | encode_base | source_enc);
                }
            }
            &Inst::Mov { size, rd, rm } => {""")
replace(base / "inst/emit_tests.rs", """    insns.push((Inst::Ret {}, "C0035FD6", "ret"));""", """    insns.push((
        Inst::StoreWidenedI32x4Pair {
            lo: vreg(30),
            hi: vreg(28),
            rn: xreg(3),
            next: writable_xreg(3),
            lo_sign: writable_vreg(31),
            hi_sign: writable_vreg(29),
            flags: MemFlags::trusted(),
        },
        "DF07214F7E889F4C9D07214F7C88004C",
        "sshr.4s q31, q30, #31 ; st2.4s { q30, q31 }, [x3], #32 ; sshr.4s q29, q28, #31 ; st2.4s { q28, q29 }, [x3]",
    ));
    insns.push((Inst::Ret {}, "C0035FD6", "ret"));""")
begin = """    fn store_pair(
        b: &mut FunctionBuilder<'_>,
        destination: Value,
        displacement: i32,
        value: Value,
    ) {
        let lo = b.ins().swiden_low(value);
        let hi = b.ins().swiden_high(value);
        let flags = MemFlags::new();
        let bits = flags.with_endianness(cranelift_codegen::ir::Endianness::Little);
        let lo = b.ins().bitcast(types::F64X2, bits, lo);
        let hi = b.ins().bitcast(types::F64X2, bits, hi);
        b.ins().store_f64x2_pair(flags, lo, hi, destination, displacement);
    }

"""
replace(kernel, begin, "")
replace(kernel, """                // Both result packs use this row's base with fixed offsets.
                let destination = address(b, self.output, row_at);
                for (pack, value) in outputs.into_iter().enumerate() {
                    Self::store_pair(b, destination, (pack * 32) as i32, value);
                }""", """                let destination = address(b, self.output, row_at);
                b.ins().store_widened_i32x4_pair(
                    MemFlags::new(),
                    outputs[0],
                    outputs[1],
                    destination,
                    0,
                );""")

for path, source in changes.items():
    path.write_text(source)
