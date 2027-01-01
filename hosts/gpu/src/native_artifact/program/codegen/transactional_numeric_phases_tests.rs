use super::*;
use cranelift_codegen::ir::{InstBuilder, TrapCode, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

struct Fixture {
    function: Function,
    coverage: Coverage,
    parts: Vec<Part>,
    loops: Vec<LoopBound>,
    header: Block,
    body: Block,
    done: Block,
    baseline: Block,
    exit: Block,
}
fn fixture(nested: bool) -> Fixture {
    let mut function = Function::new();
    let mut context = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut function, &mut context);
    let entry = b.create_block();
    let header = b.create_block();
    let body = b.create_block();
    let done = b.create_block();
    let baseline = b.create_block();
    let exit = b.create_block();
    let cursor = b.declare_var(types::I64);
    b.switch_to_block(entry);
    let zero = b.ins().iconst(types::I64, 0);
    let limit = b.ins().iconst(types::I64, 3);
    let condition = b.ins().iconst(types::I8, 1);
    b.def_var(cursor, zero);
    b.ins().brif(condition, header, &[], baseline, &[]);
    b.switch_to_block(header);
    let at = b.use_var(cursor);
    let more = b.ins().icmp(
        cranelift_codegen::ir::condcodes::IntCC::UnsignedLessThan,
        at,
        limit,
    );
    b.ins().brif(more, body, &[], done, &[]);
    b.switch_to_block(body);
    let mut speculative = BTreeSet::from([header, body, done]);
    let mut loops = Vec::new();
    let outer_latch;
    if nested {
        let inner_header = b.create_block();
        let inner_body = b.create_block();
        let inner_done = b.create_block();
        speculative.extend([inner_header, inner_body, inner_done]);
        let inner_cursor = b.declare_var(types::I64);
        b.def_var(inner_cursor, zero);
        b.ins().jump(inner_header, &[]);
        b.switch_to_block(inner_header);
        let at = b.use_var(inner_cursor);
        let more = b.ins().icmp(
            cranelift_codegen::ir::condcodes::IntCC::UnsignedLessThan,
            at,
            limit,
        );
        b.ins().brif(more, inner_body, &[], inner_done, &[]);
        b.switch_to_block(inner_body);
        let next = b.ins().iadd_imm(at, 1);
        b.def_var(inner_cursor, next);
        b.ins().jump(inner_header, &[]);
        b.switch_to_block(inner_done);
        loops.push(LoopBound {
            header: inner_header,
            latches: BTreeSet::from([inner_body]),
            maximum: 3,
        });
        outer_latch = inner_done;
    } else {
        outer_latch = body;
    }
    let next = b.ins().iadd_imm(at, 1);
    b.def_var(cursor, next);
    b.ins().jump(header, &[]);
    loops.push(LoopBound {
        header,
        latches: BTreeSet::from([outer_latch]),
        maximum: 3,
    });
    b.switch_to_block(done);
    b.ins().jump(exit, &[]);
    b.switch_to_block(baseline);
    b.ins().jump(exit, &[]);
    b.switch_to_block(exit);
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    let blocks = speculative.iter().copied().chain([baseline]).collect();
    let coverage = Coverage {
        blocks,
        entries: BTreeSet::from([header, baseline]),
        exits: BTreeSet::from([exit]),
        paid_backedges: BTreeSet::new(),
    };
    let parts = vec![Part {
        name: "source-action".into(),
        speculative,
        baseline: BTreeSet::from([baseline]),
        auxiliary: BTreeSet::new(),
        static_limit: u64::MAX,
        compute_limit: u64::MAX,
        comparison_work: 0,
        comparison_limit: 0,
    }];
    Fixture {
        function,
        coverage,
        parts,
        loops,
        header,
        body,
        done,
        baseline,
        exit,
    }
}
fn check(f: &Fixture) -> Result<CertificateReport, &'static str> {
    certify(&f.function, &f.coverage, &f.parts, &f.loops)
}
#[test]
fn transactional_certificate_counts_both_epochs_and_loop_headers() {
    let f = fixture(false);
    let report = check(&f).unwrap();
    assert_eq!(report.blocks, 4);
    assert_eq!(report.loops, 1);
    assert_eq!(report.parts[0].static_instructions, 6);
    assert_eq!(report.parts[0].speculative_compute, 17);
    assert_eq!(report.parts[0].baseline_compute, 1);
    assert_eq!(report.parts[0].combined_compute, 18);
}
#[test]
fn transactional_certificate_multiplies_nested_loop_bounds() {
    let f = fixture(true);
    let report = check(&f).unwrap();
    assert_eq!(report.parts[0].static_instructions, 11);
    assert_eq!(report.parts[0].speculative_compute, 85);
    assert_eq!(report.parts[0].combined_compute, 86);
}
#[test]
fn transactional_certificate_rejects_missing_and_false_loop_annotations() {
    let mut f = fixture(false);
    f.loops.clear();
    assert!(check(&f).is_err());
    f.loops.push(LoopBound {
        header: f.header,
        latches: BTreeSet::from([f.done]),
        maximum: 3,
    });
    assert!(check(&f).is_err());
}
#[test]
fn transactional_certificate_rejects_overlapping_or_unowned_work() {
    let mut f = fixture(false);
    f.parts[0].auxiliary.insert(f.body);
    assert!(check(&f).is_err());
    f.parts[0].auxiliary.clear();
    f.parts[0].speculative.remove(&f.body);
    assert!(check(&f).is_err());
}
#[test]
fn transactional_certificate_rejects_a_loop_split_between_source_prices() {
    let mut f = fixture(false);
    f.parts[0].speculative.remove(&f.body);
    f.parts.push(Part {
        name: "future-source-action".into(),
        speculative: BTreeSet::from([f.body]),
        static_limit: u64::MAX,
        compute_limit: u64::MAX,
        ..Part::default()
    });
    assert!(check(&f).is_err());
}
#[test]
fn transactional_certificate_requires_the_exact_original_price() {
    let mut f = fixture(false);
    f.parts[0].static_limit = 6;
    f.parts[0].compute_limit = 18;
    assert!(check(&f).is_ok());
    f.parts[0].compute_limit = 17;
    assert!(check(&f).is_err());
    f.parts[0].compute_limit = 18;
    f.parts[0].static_limit = 5;
    assert!(check(&f).is_err());
    f.parts[0].static_limit = 6;
    f.parts[0].comparison_work = 1;
    assert!(check(&f).is_err());
}
#[test]
fn transactional_certificate_rejects_overflow_and_nested_overflow() {
    let mut f = fixture(false);
    f.loops[0].maximum = u64::MAX;
    assert!(check(&f).is_err());
    let mut f = fixture(true);
    for bound in &mut f.loops {
        bound.maximum = u64::MAX - 1;
    }
    assert!(check(&f).is_err());
}
#[test]
fn transactional_certificate_requires_complete_entry_and_exit_inventory() {
    let mut f = fixture(false);
    f.coverage.entries.remove(&f.baseline);
    assert!(check(&f).is_err());
    f.coverage.entries.insert(f.baseline);
    f.coverage.exits.remove(&f.exit);
    assert!(check(&f).is_err());
}
#[test]
fn transactional_certificate_rejects_forged_paid_backedges() {
    let mut f = fixture(false);
    f.coverage.paid_backedges.insert((f.done, f.header));
    assert!(check(&f).is_err());
    f.coverage.paid_backedges.clear();
    f.coverage.paid_backedges.insert((f.body, f.header));
    // An internal loop cannot simultaneously be declared already paid.
    assert!(check(&f).is_err());
}
#[test]
fn transactional_certificate_rejects_an_early_native_trap() {
    let mut f = fixture(false);
    let last = f.function.layout.last_inst(f.baseline).unwrap();
    f.function
        .dfg
        .replace(last)
        .trap(TrapCode::user(1).unwrap());
    assert!(check(&f).is_err());
}

#[test]
fn transactional_certificate_ignores_detached_predecessor_but_prices_its_code() {
    use cranelift_codegen::cursor::{Cursor, FuncCursor};
    let mut f = fixture(false);
    let before = check(&f).unwrap();
    let detached = f.function.dfg.make_block();
    f.function.layout.append_block(detached);
    FuncCursor::new(&mut f.function)
        .at_bottom(detached)
        .ins()
        .jump(f.body, &[]);
    f.coverage.blocks.insert(detached);
    f.parts[0].speculative.insert(detached);
    let after = check(&f).unwrap();
    assert_eq!(
        after.parts[0].static_instructions,
        before.parts[0].static_instructions + 1
    );
    assert_eq!(
        after.parts[0].combined_compute,
        before.parts[0].combined_compute
    );
}

#[test]
fn transactional_certificate_rejects_an_irreducible_second_entry() {
    let mut f = fixture(false);
    // The second source entry now reaches the loop body without its header.
    let last = f.function.layout.last_inst(f.baseline).unwrap();
    f.function.dfg.replace(last).jump(f.body, &[]);
    assert!(check(&f).is_err());
}
#[test]
fn transactional_certificate_prices_an_already_paid_outer_traversal_once() {
    let mut f = fixture(false);
    f.loops.clear();
    f.coverage.paid_backedges.insert((f.body, f.header));
    let report = check(&f).unwrap();
    assert_eq!(report.paid_backedges, 1);
    assert_eq!(report.parts[0].combined_compute, 6);
}
#[test]
fn transactional_certificate_rejects_an_opaque_helper_call() {
    use cranelift_codegen::cursor::{Cursor, FuncCursor};
    use cranelift_codegen::ir::{ExtFuncData, ExternalName};
    let mut f = fixture(false);
    let signature = f.function.signature.clone();
    let signature = f.function.import_signature(signature);
    let helper = f.function.import_function(ExtFuncData {
        name: ExternalName::testcase("opaque_helper"),
        signature,
        colocated: false,
        patchable: false,
    });
    let last = f.function.layout.last_inst(f.baseline).unwrap();
    FuncCursor::new(&mut f.function)
        .at_inst(last)
        .ins()
        .call(helper, &[]);
    assert!(check(&f).is_err());
}

#[test]
fn transactional_certificate_rejects_a_debug_trap() {
    use cranelift_codegen::cursor::{Cursor, FuncCursor};
    let mut f = fixture(false);
    let last = f.function.layout.last_inst(f.baseline).unwrap();
    FuncCursor::new(&mut f.function)
        .at_inst(last)
        .ins()
        .debugtrap();
    assert!(check(&f).is_err());
}
