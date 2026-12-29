from pathlib import Path

def edit(path, old, new):
    file = Path(path)
    source = file.read_text()
    if source.count(old) != 1:
        raise SystemExit(f"{path}: expected one matching section, found {source.count(old)}")
    file.write_text(source.replace(old, new, 1))

backend = "vendor/cranelift-codegen/src/isa/aarch64"
edit(f"{backend}/inst.isle", """       ;; Floating-point load, half-precision (16 bit).""", """       ;; Conditional quiet FPU comparison.
       (FpuCCmp
        (size ScalarSize)
        (rn Reg)
        (rm Reg)
        (nzcv NZCV)
        (cond Cond))

       ;; Floating-point load, half-precision (16 bit).""")
edit(f"{backend}/inst/emit.rs", """fn enc_fputoint(top16: u32, rd: Writable<Reg>, rn: Reg) -> u32 {""", """fn enc_fccmp(size: ScalarSize, rn: Reg, rm: Reg, nzcv: NZCV, cond: Cond) -> u32 {
    0b000_11110_00_1_00000_0000_01_00000_0_0000
        | (size.ftype() << 22)
        | (machreg_to_vec(rm) << 16)
        | (cond.bits() << 12)
        | (machreg_to_vec(rn) << 5)
        | nzcv.bits()
}

fn enc_fputoint(top16: u32, rd: Writable<Reg>, rn: Reg) -> u32 {""")
edit(f"{backend}/inst/emit.rs", """            &Inst::FpuToInt { op, rd, rn } => {""", """            &Inst::FpuCCmp {
                size,
                rn,
                rm,
                nzcv,
                cond,
            } => {
                sink.put4(enc_fccmp(size, rn, rm, nzcv, cond));
            }
            &Inst::FpuToInt { op, rd, rn } => {""")
edit(f"{backend}/inst/mod.rs", """        Inst::FpuCmp { rn, rm, .. } => {""", """        Inst::FpuCmp { rn, rm, .. } | Inst::FpuCCmp { rn, rm, .. } => {""")
edit(f"{backend}/inst/mod.rs", """            &Inst::FpuLoad16 { rd, ref mem, .. } => {""", """            &Inst::FpuCCmp {
                size,
                rn,
                rm,
                nzcv,
                cond,
            } => {
                let rn = pretty_print_vreg_scalar(rn, size);
                let rm = pretty_print_vreg_scalar(rm, size);
                let nzcv = nzcv.pretty_print(0);
                let cond = cond.pretty_print(0);
                format!("fccmp {rn}, {rm}, {nzcv}, {cond}")
            }
            &Inst::FpuLoad16 { rd, ref mem, .. } => {""")
edit(f"{backend}/inst/emit_tests.rs", """        "fcmp d23, d24",
    ));
""", """        "fcmp d23, d24",
    ));

    insns.push((
        Inst::FpuCCmp {
            size: ScalarSize::Size64,
            rn: vreg(1),
            rm: vreg(2),
            nzcv: NZCV::new(false, true, false, false),
            cond: Cond::Ne,
        },
        "2414621E",
        "fccmp d1, d2, #4, ne",
    ));

    insns.push((
        Inst::FpuCCmp {
            size: ScalarSize::Size32,
            rn: vreg(3),
            rm: vreg(4),
            nzcv: NZCV::new(false, false, false, false),
            cond: Cond::Eq,
        },
        "6004241E",
        "fccmp s3, s4, #0, eq",
    ));
""")
edit(f"{backend}/lower.isle", """;; A vector truth observed only by a branch needs no canonical scalar Boolean.""", """;; Keep both scalar predicates in NZCV when only the branch consumes them.
(type FloatComparisonPair (primitive FloatComparisonPair))
(decl pure partial fcmp_pair (Value) FloatComparisonPair)
(extern constructor fcmp_pair fcmp_pair)
(decl emit_fcmp_pair_branch (FloatComparisonPair MachLabel MachLabel) Unit)
(extern constructor emit_fcmp_pair_branch emit_fcmp_pair_branch)
(rule 3 (lower_branch (brif value _ _) (two_targets taken not_taken))
      (if-let pair (fcmp_pair value))
      (emit_fcmp_pair_branch pair taken not_taken))

;; A vector truth observed only by a branch needs no canonical scalar Boolean.""")
# Priorities at the shared brif pattern must be unique in ISLE.
edit(f"{backend}/lower.isle", """(rule 3 (lower_branch (brif value _ _) (two_targets taken not_taken))""", """(rule 5 (lower_branch (brif value _ _) (two_targets taken not_taken))""")
edit(f"{backend}/lower/isle/mod.rs", """#[derive(Clone, Copy)]
enum ConditionalImmediate""", """#[derive(Clone, Copy)]
struct FloatComparison {
    size: ScalarSize,
    cond: Cond,
    left: Value,
    right: Value,
}

#[derive(Clone, Copy)]
struct FloatComparisonPair {
    first: FloatComparison,
    second: FloatComparison,
    any: bool,
}

#[derive(Clone, Copy)]
enum ConditionalImmediate""")
edit(f"{backend}/lower/isle/mod.rs", """    fn emit_icmp_conjunction_branch(
""", """    fn fcmp_pair(&mut self, value: Value) -> Option<FloatComparisonPair> {
        let lower = &self.lower_ctx;
        let dfg = lower.dfg();
        let single_use_inst = |value| match lower.get_value_as_source_or_const(value).inst {
            InputSourceInst::UniqueUse(inst, 0) => Some(inst),
            _ => None,
        };
        let InstructionData::Binary {
            opcode: opcode @ (Opcode::Band | Opcode::Bor),
            args,
        } = dfg.insts[single_use_inst(value)?]
        else {
            return None;
        };
        let comparison = |value| {
            let InstructionData::FloatCompare {
                opcode: Opcode::Fcmp,
                cond: cond @ (FloatCC::Equal | FloatCC::NotEqual),
                args: [left, right],
            } = dfg.insts[single_use_inst(value)?]
            else {
                return None;
            };
            let size = match dfg.value_type(left) {
                F32 => ScalarSize::Size32,
                F64 => ScalarSize::Size64,
                _ => return None,
            };
            Some(FloatComparison {
                size,
                cond: lower_fp_condcode(cond),
                left,
                right,
            })
        };
        let [first, second] = args.map(comparison);
        Some(FloatComparisonPair {
            first: first?,
            second: second?,
            any: opcode == Opcode::Bor,
        })
    }

    fn emit_fcmp_pair_branch(
        &mut self,
        pair: FloatComparisonPair,
        taken: MachLabel,
        not_taken: MachLabel,
    ) {
        let FloatComparisonPair { first, second, any } = pair;
        let a = self.put_in_reg(first.left);
        let b = self.put_in_reg(first.right);
        let c = self.put_in_reg(second.left);
        let d = self.put_in_reg(second.right);
        let compare_when = if any { first.cond.invert() } else { first.cond };
        // A short-circuited OR needs the second predicate to read true.
        // A short-circuited AND needs it to read false. Only Z is tested.
        let z = (second.cond == Cond::Eq) == any;
        for inst in [
            MInst::FpuCmp {
                size: first.size,
                rn: a,
                rm: b,
            },
            MInst::FpuCCmp {
                size: second.size,
                rn: c,
                rm: d,
                nzcv: NZCV::new(false, z, false, false),
                cond: compare_when,
            },
            MInst::CondBr {
                taken: BranchTarget::Label(taken),
                not_taken: BranchTarget::Label(not_taken),
                kind: CondBrKind::Cond(second.cond),
            },
        ] {
            self.lower_ctx.emit(inst);
        }
    }

    fn emit_icmp_conjunction_branch(
""")
pair = "hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold/paired/origins.rs"
edit(pair, """        let [left, right] = self.guard.cells;""", """        use mech_engine::native_artifact::NativeScalarOp::{F64Eq, F64Ne};
        if !matches!(self.guard.test, F64Eq | F64Ne) {
            return None;
        }
        let [left, right] = self.guard.cells;""")
path = Path(pair)
source = path.read_text()
old_begin = source.index("            let check_other = b.create_block();")
old_end = source.index("\n        } else {\n            let [left, right] = self.guard.cells.map", old_begin)
path.write_text(source[:old_begin] + """            let [first, second] = check.fixed.map(|fixed| {
                let [left, right] = if check.cursor_first {
                    [neighbor, fixed]
                } else {
                    [fixed, neighbor]
                };
                f64_comparison(b, self.guard.test, left, right)
            });
            if self.guard.take_if_true {
                let both = b.ins().band(first, second);
                b.ins().brif(both, update, &[], mixed, &[]);
            } else {
                let any = b.ins().bor(first, second);
                b.ins().brif(any, mixed, &[], update, &[]);
            }""" + source[old_end:])
