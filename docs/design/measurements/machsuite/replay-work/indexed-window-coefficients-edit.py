from pathlib import Path


def edit(path, before, after):
    file = Path(path)
    source = file.read_text()
    if source.count(before) != 1:
        raise SystemExit(f"{path}: expected one edit anchor, found {source.count(before)}")
    file.write_text(source.replace(before, after, 1))


vendor = "vendor/cranelift-codegen/src/isa/aarch64"
edit(f"{vendor}/inst.isle", """       ;; 1-operand vector instruction that extends elements of the input""", """       ;; Signed halfword widening multiply by one indexed coefficient.
       (VecSmullElem
        (rd WritableReg)
        (rn Reg)
        (rm Reg)
        (idx u8)
        (high_half bool))

       ;; Signed halfword widening multiply-accumulate by element.
       (VecSmlalElem
        (rd WritableReg)
        (ri Reg)
        (rn Reg)
        (rm Reg)
        (idx u8)
        (high_half bool))

       ;; 1-operand vector instruction that extends elements of the input""")
edit(f"{vendor}/inst.isle", """;; Helper for emitting `MInst.VecRRNarrow` instructions.""", """(decl smull16_elem (Reg Reg u8 bool) Reg)
(rule (smull16_elem input coeff lane high)
      (let ((dst WritableReg (temp_writable_reg $I32X4))
            (_ Unit (emit (MInst.VecSmullElem dst input coeff lane high))))
        dst))

(decl smlal16_elem (Reg Reg Reg u8 bool) Reg)
(rule (smlal16_elem acc input coeff lane high)
      (let ((dst WritableReg (temp_writable_reg $I32X4))
            (_ Unit (emit (MInst.VecSmlalElem dst acc input coeff lane high))))
        dst))

;; Helper for emitting `MInst.VecRRNarrow` instructions.""")
edit(f"{vendor}/lower.isle", """(extern constructor single_mla_product single_mla_product)
""", """(extern constructor single_mla_product single_mla_product)

;; The halfword by-element encoding constrains the coefficient to V0–V15.
;; Retain the vector rule with the single-pass allocator.
(decl pure indexed_halfword_supported () bool)
(extern constructor indexed_halfword_supported indexed_halfword_supported)
(type IndexedHalfwordProduct
      (enum (Operands (data Value) (coeff Value) (lane u8) (high bool))))
(decl pure partial indexed_halfword_product (Value Value) IndexedHalfwordProduct)

(rule 3 (indexed_halfword_product
           (swiden_low _ data @ (value_type $I16X8))
           (swiden_low _ (splat _ (extractlane _ coeff @ (value_type $I16X8) (u8_from_uimm8 lane)))))
      (IndexedHalfwordProduct.Operands data coeff lane false))
(rule 2 (indexed_halfword_product
           (swiden_high _ data @ (value_type $I16X8))
           (swiden_high _ (splat _ (extractlane _ coeff @ (value_type $I16X8) (u8_from_uimm8 lane)))))
      (IndexedHalfwordProduct.Operands data coeff lane true))
(rule 1 (indexed_halfword_product
           (swiden_low _ (splat _ (extractlane _ coeff @ (value_type $I16X8) (u8_from_uimm8 lane))))
           (swiden_low _ data @ (value_type $I16X8)))
      (IndexedHalfwordProduct.Operands data coeff lane false))
(rule (indexed_halfword_product
         (swiden_high _ (splat _ (extractlane _ coeff @ (value_type $I16X8) (u8_from_uimm8 lane))))
         (swiden_high _ data @ (value_type $I16X8)))
      (IndexedHalfwordProduct.Operands data coeff lane true))

(rule iadd_smlal_elem_rhs 15
      (lower (has_type $I32X4 (iadd _ acc product @ (imul _ x y))))
      (if (indexed_halfword_supported))
      (if-let (IndexedHalfwordProduct.Operands data coeff lane high) (indexed_halfword_product x y))
      (if-let _ (single_mla_product product))
      (smlal16_elem acc data coeff lane high))
(rule iadd_smlal_elem_lhs 14
      (lower (has_type $I32X4 (iadd _ product @ (imul _ x y) acc)))
      (if (indexed_halfword_supported))
      (if-let (IndexedHalfwordProduct.Operands data coeff lane high) (indexed_halfword_product x y))
      (if-let _ (single_mla_product product))
      (smlal16_elem acc data coeff lane high))
""")
edit(f"{vendor}/lower.isle", """;; Special case for `i32x4.extmul_low_i16x8_s`.""", """(rule imul_smull_elem 6
      (lower (has_type $I32X4 (imul _ x y)))
      (if (indexed_halfword_supported))
      (if-let (IndexedHalfwordProduct.Operands data coeff lane high) (indexed_halfword_product x y))
      (smull16_elem data coeff lane high))

;; Special case for `i32x4.extmul_low_i16x8_s`.""")
edit(f"{vendor}/lower/isle/mod.rs", """    fn single_mla_product(&mut self, value: Value) -> Option<Unit> {""", """    fn indexed_halfword_supported(&mut self) -> bool {
        use crate::isa::TargetIsa;
        self.backend.flags().regalloc_algorithm() == crate::settings::RegallocAlgorithm::Backtracking
    }

    fn single_mla_product(&mut self, value: Value) -> Option<Unit> {""")

edit(f"{vendor}/inst/mod.rs", """use core::slice;
""", """use core::slice;
use regalloc2::{OperandConstraint, OperandKind, OperandPos};
""")
edit(f"{vendor}/inst/mod.rs", """        Inst::VecRRPairLong { rd, rn, .. } => {""", """        Inst::VecSmullElem { rd, rn, rm, .. } => {
            collector.reg_def(rd);
            collector.reg_use(rn);
            collector.add_operand(rm, OperandConstraint::Limit(16), OperandKind::Use, OperandPos::Early);
        }
        Inst::VecSmlalElem { rd, ri, rn, rm, .. } => {
            collector.reg_reuse_def(rd, 1);
            collector.reg_use(ri);
            collector.reg_use(rn);
            collector.add_operand(rm, OperandConstraint::Limit(16), OperandKind::Use, OperandPos::Early);
        }
        Inst::VecRRPairLong { rd, rn, .. } => {""")
edit(f"{vendor}/inst/mod.rs", """            &Inst::VecFmulElem {""", """            &Inst::VecSmullElem { rd, rn, rm, idx, high_half }
            | &Inst::VecSmlalElem { rd, rn, rm, idx, high_half, .. } => {
                let op = match (self, high_half) {
                    (Inst::VecSmullElem { .. }, false) => "smull",
                    (Inst::VecSmullElem { .. }, true) => "smull2",
                    (_, false) => "smlal",
                    (_, true) => "smlal2",
                };
                let size = if high_half { VectorSize::Size16x8 } else { VectorSize::Size16x4 };
                let output = pretty_print_vreg_vector(rd.to_reg(), VectorSize::Size32x4);
                let input = pretty_print_vreg_vector(rn, size);
                let coeff = pretty_print_vreg_element(rm, idx.into(), ScalarSize::Size16);
                if let Inst::VecSmlalElem { ri, .. } = self {
                    let acc = pretty_print_vreg_vector(*ri, VectorSize::Size32x4);
                    format!("{op} {output}, {acc}, {input}, {coeff}")
                } else {
                    format!("{op} {output}, {input}, {coeff}")
                }
            }
            &Inst::VecFmulElem {""")
edit(f"{vendor}/inst/emit.rs", """fn enc_vec_rrr_long(""", """fn enc_signed_long_elem(
    rd: Writable<Reg>,
    rn: Reg,
    rm: Reg,
    idx: u8,
    high_half: bool,
    accumulate: bool,
) -> u32 {
    assert!(idx < 8);
    let coefficient = machreg_to_vec(rm);
    assert!(coefficient < 16);
    let opcode = if accumulate { 0x0f40_2000 } else { 0x0f40_a000 };
    opcode
        | (u32::from(high_half) << 30)
        | (u32::from(idx & 3) << 20)
        | (u32::from(idx & 4) << 9)
        | (coefficient << 16)
        | (machreg_to_vec(rn) << 5)
        | machreg_to_vec(rd.to_reg())
}

fn enc_vec_rrr_long(""")
edit(f"{vendor}/inst/emit.rs", """            &Inst::VecRRPairLong { op, rd, rn } => {""", """            &Inst::VecSmullElem { rd, rn, rm, idx, high_half } => {
                sink.put4(enc_signed_long_elem(rd, rn, rm, idx, high_half, false));
            }
            &Inst::VecSmlalElem { rd, ri, rn, rm, idx, high_half } => {
                debug_assert_eq!(rd.to_reg(), ri);
                sink.put4(enc_signed_long_elem(rd, rn, rm, idx, high_half, true));
            }
            &Inst::VecRRPairLong { op, rd, rn } => {""")

kernel = "hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs"
edit(kernel, """struct Bank<'a> {""", """#[derive(Clone, Copy)]
enum Invariant {
    Broadcast(Value),
    Indexed { vector: Value, lane: u8 },
}

/// Only coefficients consumed exclusively by products with moving inputs
/// can stay packed through the complete window body.
fn indexed_coefficients(expression: &Expression) -> Vec<usize> {
    let mut eligible = vec![false; expression.cells.len()];
    let mut used_elsewhere = eligible.clone();
    used_elsewhere[expression.result] = true;
    let moving = |index: usize| matches!(expression.cells[index], Cell::Load(_, Index::Offset(_)));
    for &cell in &expression.cells {
        match cell {
            Cell::Mul(a, c) => match (moving(a), moving(c)) {
                (true, false) => eligible[c] = true,
                (false, true) => eligible[a] = true,
                _ => {
                    used_elsewhere[a] = true;
                    used_elsewhere[c] = true;
                }
            },
            Cell::Add(a, c) | Cell::Sub(a, c) => {
                used_elsewhere[a] = true;
                used_elsewhere[c] = true;
            }
            Cell::Load(..) | Cell::Literal(_) => {}
        }
    }
    eligible
        .into_iter()
        .zip(used_elsewhere)
        .zip(&expression.cells)
        .enumerate()
        .filter_map(|(index, ((eligible, other), cell))| {
            (eligible && !other && matches!(cell, Cell::Literal(_) | Cell::Load(_, Index::Literal(_))))
                .then_some(index)
        })
        .collect()
}

struct Bank<'a> {""")
edit(kernel, """    invariants: Vec<Option<Value>>,""", """    invariants: Vec<Option<Invariant>>,""")
edit(kernel, """                _ => self.invariants[i],""", """                _ => self.invariants[i].map(|value| match value {
                    Invariant::Broadcast(value) => value,
                    Invariant::Indexed { vector, lane } => {
                        let coefficient = b.ins().extractlane(vector, lane);
                        b.ins().splat(types::I16X8, coefficient)
                    }
                }),""")
edit(kernel, """    let invariants = window
        .interior
        .cells
        .iter()
        .map(|cell| {
            let ty = window.lane.vector();""", """    let ty = window.lane.vector();
    let words = window
        .interior
        .cells
        .iter()
        .map(|cell| {""")
edit(kernel, """            Some(b.ins().splat(ty, word))
        })
        .collect();
    let bank = Bank {""", """            Some(word)
        })
        .collect::<Vec<_>>();
    let mut invariants = vec![None; words.len()];
    if window.lane == Lane::I16 {
        let coefficients = indexed_coefficients(&window.interior);
        // Two or more packed coefficients amortize forming a vector.
        for group in coefficients.chunks(8).filter(|group| group.len() > 1) {
            let mut vector = b.ins().splat(ty, words[group[0]].expect("invariant coefficient"));
            for (lane, &index) in group.iter().enumerate().skip(1) {
                let word = words[index].expect("invariant coefficient");
                vector = b.ins().insertlane(vector, word, lane as u8);
            }
            for (lane, &index) in group.iter().enumerate() {
                invariants[index] = Some(Invariant::Indexed { vector, lane: lane as u8 });
            }
        }
    }
    for (invariant, word) in invariants.iter_mut().zip(words) {
        if let (None, Some(word)) = (*invariant, word) {
            *invariant = Some(Invariant::Broadcast(b.ins().splat(ty, word)));
        }
    }
    let bank = Bank {""")
