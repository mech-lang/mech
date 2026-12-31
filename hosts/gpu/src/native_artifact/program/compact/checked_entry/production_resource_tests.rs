use super::{
    super::{BlockFacts, Call, selected_loop::Cycle},
    *,
};
use crate::native_artifact::CompactPortKind;

const MARK: u32 = PREFIX | 15;

struct Workload {
    dag: WorkDag,
    declarations: ModuleDeclarations,
    definitions: BTreeMap<FuncId, Result<FunctionFacts, Error>>,
    effects: BTreeMap<Operation, Effect>,
    copies: CopyBindings,
    sizes: BTreeMap<FuncId, u64>,
    loops: BTreeMap<u32, Loop>,
    materialized_collections: BTreeSet<u32>,
    outlines: BTreeMap<ActivationEdge, OutlineActivation>,
    wrapper: FuncId,
    entry: FuncId,
    helper: FuncId,
    writable: FuncId,
    unknown: FuncId,
}

fn block(instructions: u64, scope: Option<u32>, successors: &[usize]) -> BlockFacts {
    BlockFacts {
        instructions,
        scope,
        calls: Vec::new(),
        successors: successors.to_vec(),
    }
}

fn function(frame: u64, blocks: Vec<BlockFacts>, cycles: Vec<Cycle>) -> FunctionFacts {
    FunctionFacts {
        instructions: blocks.iter().map(|block| block.instructions).sum(),
        loop_headers: cycles.iter().map(|cycle| {
            (cycle.id, blocks.iter().rposition(|block| block.scope == Some(cycle.id)).unwrap())
        }).collect(),
        frame,
        blocks,
        cycles,
        unmodeled_effect: None,
        memory: BTreeMap::new(),
        production: Default::default(),
    }
}

fn writable(callee: FuncId, consume: bool, width: i64) -> Call {
    Call::from_literals(callee, u32::MAX, |arg| match arg {
        2 => Some(i64::from(consume)),
        4 | 5 => Some(width),
        _ => None,
    })
}

impl Workload {
    fn new() -> Self {
        let cc = CallConv::SystemV;
        let mut declarations = ModuleDeclarations::default();
        let normal = ir::Signature::new(cc);
        let wrapper = declarations.declare_anonymous_function(&normal).unwrap();
        let entry = declarations.declare_anonymous_function(&normal).unwrap();
        let helper = declarations.declare_anonymous_function(&normal).unwrap();
        let mut sig = ir::Signature::new(cc);
        sig.params = vec![ir::AbiParam::new(ir::types::I64); 7];
        sig.returns = vec![ir::AbiParam::new(ir::types::I64)];
        let writable_id = declarations
            .declare_function("mech_compact_writable", Linkage::Import, &sig)
            .unwrap()
            .0;
        let unknown = declarations
            .declare_function("unproved_helper", Linkage::Import, &sig)
            .unwrap()
            .0;

        let mut wrapper_block = block(12, None, &[]);
        wrapper_block
            .calls
            .push(Call::from_literals(entry, u32::MAX, |_| None));
        let mut helper_block = block(8, None, &[]);
        helper_block.calls.push(writable(writable_id, false, 2));
        // Reverse topological order after selected loop backedges are cut.
        let mut selected = vec![
            block(4, None, &[]),
            block(11, Some(1), &[0]),
            block(6, Some(1), &[0]),
            block(9, Some(4), &[2]),
            block(5, Some(3), &[3]),
            block(6, Some(2), &[4]),
            block(20, Some(2), &[4]),
            block(4, Some(2), &[5, 6]),
            block(7, Some(1), &[1, 7]),
            block(1, None, &[8]),
        ];
        selected[5]
            .calls
            .push(Call::from_literals(helper, MARK, |_| None));
        let cycles = [(1, None), (2, Some(1)), (3, Some(2)), (4, Some(1))]
            .map(|(id, parent)| Cycle {
                id,
                parent,
                header: ir::Block::from_u32(id * 2),
                latch: ir::Block::from_u32(id * 2 + 1),
                additional_latches: Vec::new(),
                segment: false,
                fixed_visits: None,
            })
            .to_vec();

        let definitions = BTreeMap::from([
            (wrapper, Ok(function(16, vec![wrapper_block], Vec::new()))),
            (entry, Ok(function(64, selected, cycles.clone()))),
            (helper, Ok(function(32, vec![helper_block], Vec::new()))),
        ]);
        let sizes = BTreeMap::from([(wrapper, 24), (entry, 128), (helper, 16)]);
        let mut dag = WorkDag::default();
        let length = dag.row_length(0, CompactPortKind::U8).unwrap();
        let nblocks = dag.with_constant(Op::FloorDivide, length, 8).unwrap();
        let one = dag.constant(1);
        // Budget the terminal visit for the block loop and the scan.
        let blocks = dag.binary(Op::Add, nblocks, one).unwrap();
        let scan = dag.binary(Op::Add, length, one).unwrap();
        let visits = [
            Visits::PerActivation(blocks),
            Visits::WholeCall(scan),
            Visits::PerActivation(dag.constant(3)),
            Visits::PerActivation(dag.constant(2)),
        ];
        let loops = cycles
            .iter()
            .zip(visits)
            .map(|(cycle, visits)| {
                (
                    cycle.id,
                    Loop {
                        parent: cycle.parent,
                        visits,
                    },
                )
            })
            .collect();
        let effects = BTreeMap::from([(
            Operation {
                scope: Some(2),
                marker: MARK,
                helper: Helper::Writable,
            },
            Effect {
                width: 2,
                consume: false,
                max_per_visit: 1,
                copied_bytes: length,
                initialized_bytes: None,
            },
        )]);
        Self {
            dag,
            declarations,
            definitions,
            effects,
            copies: BTreeMap::new(),
            sizes,
            loops,
            materialized_collections: BTreeSet::new(),
            outlines: BTreeMap::new(),
            wrapper,
            entry,
            helper,
            writable: writable_id,
            unknown,
        }
    }

    fn compose(&mut self) -> Result<SelectedWork, Error> {
        compose(
            self.wrapper,
            &self.definitions,
            &BTreeMap::new(),
            &self.declarations,
            &self.loops,
            &self.materialized_collections,
            &self.outlines,
            &self.effects,
            &BTreeMap::new(),
            &self.copies,
            &BTreeMap::new(),
            &self.sizes,
            CallConv::SystemV,
            &mut self.dag,
        )
    }

    fn function_mut(&mut self, id: FuncId) -> &mut FunctionFacts {
        self.definitions.get_mut(&id).unwrap().as_mut().unwrap()
    }

    fn usage(&self, result: &SelectedWork) -> crate::native_artifact::program::image::NativeCodeFootprint {
        result.calls.with_test_frames(&self.sizes, |id| self.definitions[&id].as_ref().unwrap().frame).unwrap()
    }

    fn encoded(&self, result: &SelectedWork) -> (u64, Vec<u8>) {
        self.dag
            .encode(result.dynamic, result.fixed, 1, false)
            .unwrap()
    }

    fn dynamic(&self, result: &SelectedWork, n: u64) -> u64 {
        let (_, records) = self.encoded(result);
        let word = |bytes: &[u8]| u64::from_le_bytes(bytes.try_into().unwrap());
        let mut values: Vec<u64> = Vec::new();
        for node in records[24..].chunks_exact(24) {
            let left = word(&node[8..16]);
            let right = word(&node[16..24]);
            let previous = |index| values[index as usize];
            let result = match word(&node[0..8]) {
                0 => left,
                1 => {
                    assert_eq!(left, 0);
                    n
                }
                2 => previous(left) + previous(right),
                3 => previous(left) * previous(right),
                5 => previous(left).max(previous(right)),
                6 => previous(left) / right,
                _ => panic!("unexpected operation"),
            };
            values.push(result);
        }
        values.pop().unwrap()
    }
}

#[test]
fn hand_counts_terminal_visits_branch_maxima_and_outlined_copies() {
    let mut test = Workload::new();
    let base = test.compose().unwrap();
    let usage = test.usage(&base);
    assert_eq!((base.fixed, usage.stack_bytes, usage.code_bytes), (17, 112, 168));
    for n in [0, 7, 8, 17, 33] {
        // Outer block: 7 + max(11, 6 + 2*9). Scan: 4 + max(6 + 8 + 512 + 2N, 20).
        // The scan's child costs 3*5 per scan visit with one whole-call budget.
        assert_eq!(
            test.dynamic(&base, n),
            31 * (1 + n / 8) + (n + 1) * (545 + 2 * n)
        );
    }

    test.function_mut(test.entry).blocks[4].instructions += 3;
    let increased_child = test.compose().unwrap();
    assert_eq!(
        test.dynamic(&increased_child, 17) - test.dynamic(&base, 17),
        9 * 18
    );

    let Visits::PerActivation(blocks) = test.loops[&1].visits else {
        panic!("block budget")
    };
    let one = test.dag.constant(1);
    let extra = test.dag.binary(Op::Add, blocks, one).unwrap();
    test.loops.get_mut(&1).unwrap().visits = Visits::PerActivation(extra);
    let extra_block = test.compose().unwrap();
    assert_eq!(
        test.dynamic(&extra_block, 17) - test.dynamic(&increased_child, 17),
        31
    );

    test.function_mut(test.wrapper).blocks[0].instructions += 9;
    let increased_fixed = test.compose().unwrap();
    let (fixed_old, dynamic_old) = test.encoded(&extra_block);
    let (fixed_new, dynamic_new) = test.encoded(&increased_fixed);
    assert_eq!(increased_fixed.fixed - extra_block.fixed, 9);
    assert_eq!(fixed_new - fixed_old, 9);
    assert_eq!(&dynamic_old[24..], &dynamic_new[24..]);
}

#[test]
fn pruned_collection_fallback_requires_its_selected_allocation() {
    let mut test = Workload::new();
    let entry = test.entry;
    let baseline = test.compose().unwrap();
    let source = 9;
    test.function_mut(entry).production.pruned_loops.insert(source);
    assert!(test.compose().is_err());

    test.materialized_collections.insert(source);
    let selected = test.compose().unwrap();
    assert_eq!(test.dynamic(&selected, 17), test.dynamic(&baseline, 17));
}

#[test]
fn public_packet_edge_enters_the_source_root_scope() {
    let mut test = Workload::new();
    let wrapper = test.wrapper;
    let entry = test.entry;
    let baseline = test.compose().unwrap();
    test.function_mut(wrapper).blocks[0].calls[0] =
        Call::from_literals(entry, Role::AdapterCall.marker(0), |_| None);
    let marked = test.compose().unwrap();
    assert_eq!(test.dynamic(&baseline, 17), test.dynamic(&marked, 17));
    test.function_mut(wrapper).blocks[0].calls[0].source = MARK;
    assert!(test.compose().is_err());
}

#[test]
fn phase_budget_is_applied_once_per_certified_ancestor_activation() {
    let mut test = Workload::new();
    let baseline = test.compose().unwrap();
    let initial = test.dynamic(&baseline, 17);
    let visits = test.dag.constant(5);
    // The phase budget spans the inner scan but is shared by the outer activation.
    test.loops.get_mut(&3).unwrap().visits = Visits::PerAncestorActivation { scope: 1, visits };
    let selected = test.compose().unwrap();
    assert_eq!(test.dynamic(&selected, 17), initial - 18 * 3 * 5);
    assert_eq!(selected.fixed, baseline.fixed + 5 * 5);
    test.loops.get_mut(&3).unwrap().visits = Visits::PerAncestorActivation { scope: 4, visits };
    assert!(test.compose().is_err());
    // A whole-call parent cannot turn a once-per-activation charge into a visit charge.
    test.loops.get_mut(&3).unwrap().visits = Visits::PerAncestorActivation { scope: 2, visits };
    assert!(test.compose().is_err());

    let local = test.dag.constant(3);
    test.loops.get_mut(&2).unwrap().visits = Visits::PerActivation(local);
    let selected = test.compose().unwrap();
    test.loops.get_mut(&3).unwrap().visits = Visits::PerActivation(local);
    let uncorrelated = test.compose().unwrap();
    assert_eq!(test.dynamic(&selected, 17), test.dynamic(&uncorrelated, 17) - 3 * 5 * (3 * 3 - 5));
}

#[test]
fn materialized_collection_charges_actual_phase_sizes_once() {
    let mut test = Workload::new();
    let mut signature = ir::Signature::new(CallConv::SystemV);
    signature.params = vec![ir::AbiParam::new(ir::types::I64); 5];
    signature.returns = vec![ir::AbiParam::new(ir::types::I64); 2];
    let allocate = test.declarations
        .declare_function("mech_compact_allocate_backing", Linkage::Import, &signature)
        .unwrap().0;
    let marker = super::super::super::production_marks::allocation(44).unwrap().bits();
    let entry = test.entry;
    test.function_mut(entry).blocks[3].calls.push(Call::from_literals(allocate, marker, |arg| {
        match arg {
            2 | 3 => Some(4),
            4 => Some(1),
            _ => None,
        }
    }));
    let operation = Operation { scope: Some(4), marker, helper: Helper::AllocateBacking };
    let zero = test.dag.constant(0);
    test.effects.insert(operation, Effect {
        width: 4,
        consume: false,
        max_per_visit: 1,
        copied_bytes: zero,
        initialized_bytes: Some(Initialization::PerVisit(zero)),
    });
    let baseline = test.compose().unwrap();

    let initialized_bytes = 4 * (17 + 32);
    let bytes = test.dag.constant(initialized_bytes);
    test.effects.get_mut(&operation).unwrap().initialized_bytes = Some(Initialization::Phase {
        scope: 4,
        collection: 5,
        phases: 2,
        bytes,
    });
    let phased = test.compose().unwrap();
    for input in [0, 17, 47] {
        let total = |selected: &SelectedWork| selected.fixed + test.dynamic(selected, input);
        assert_eq!(total(&phased) - total(&baseline), initialized_bytes * (1 + input / 8));
    }

    for (scope, phases) in [(3, 2), (4, 3)] {
        test.effects.get_mut(&operation).unwrap().initialized_bytes = Some(Initialization::Phase {
            scope, collection: 5, phases, bytes,
        });
        assert!(test.compose().is_err());
    }
}

#[test]
fn one_source_loop_can_select_either_physical_body_once() {
    let mut test = Workload::new();
    let entry = test.entry;
    let blocks = vec![
        block(3, None, &[]),
        block(5, Some(1), &[0]),
        block(9, Some(2), &[0]),
        block(2, None, &[1, 2]),
    ];
    let cycles = [1, 2].map(|id| Cycle {
        id, parent: None, header: ir::Block::from_u32(id * 2),
        latch: ir::Block::from_u32(id * 2 + 1),
        additional_latches: Vec::new(),
        segment: false,
        fixed_visits: None,
    }).to_vec();
    let mut selected = function(64, blocks, cycles);
    selected.production.scope_origins.insert(2, 1);
    test.definitions.insert(entry, Ok(selected));
    test.effects.clear();
    let visits = test.dag.constant(3);
    test.loops = BTreeMap::from([(1, Loop { parent: None, visits: Visits::PerActivation(visits) })]);

    let alternate = test.compose().unwrap();
    assert_eq!(alternate.fixed, 12 + 2 + 3 + 9 * 3);
    assert_eq!(test.dynamic(&alternate, 17), 0);

    test.function_mut(entry).blocks[2].successors = vec![1];
    assert!(test.compose().is_err(), "two bodies may not execute in one source activation");

    test.function_mut(entry).cycles[1].segment = true;
    let grouped = test.compose().unwrap();
    assert_eq!(grouped.fixed, 12 + 2 + 3 + (9 + 5) * 3);
    assert_eq!(test.dynamic(&grouped, 17), 0);
}

#[test]
fn grouped_prefix_and_scalar_tail_share_one_ancestor_charge() {
    let mut test = Workload::new();
    let entry = test.entry;
    let blocks = vec![
        block(0, None, &[]),
        block(5, Some(2), &[0]),
        block(9, Some(3), &[0]),
        block(2, Some(2), &[1, 2]),
        block(7, Some(1), &[3]),
        block(3, None, &[4]),
    ];
    let cycles = [(1, None), (2, Some(1)), (3, Some(2))].map(|(id, parent)| Cycle {
        id,
        parent,
        header: ir::Block::from_u32(id * 2),
        latch: ir::Block::from_u32(id * 2 + 1),
        additional_latches: Vec::new(),
        segment: id == 3,
        fixed_visits: None,
    }).to_vec();
    let mut selected = function(64, blocks, cycles);
    selected.production.scope_origins.insert(3, 2);
    test.definitions.insert(entry, Ok(selected));
    test.effects.clear();
    let outer = test.dag.constant(4);
    let grouped = test.dag.constant(3);
    test.loops = BTreeMap::from([
        (1, Loop { parent: None, visits: Visits::PerActivation(outer) }),
        (2, Loop { parent: Some(1), visits: Visits::PerAncestorActivation { scope: 1, visits: grouped } }),
    ]);

    let budget = test.compose().unwrap();
    assert_eq!(budget.fixed + test.dynamic(&budget, 17), 12 + 3 + 4 * 7 + (2 + 5 + 9) * 3);

    test.loops.get_mut(&1).unwrap().visits = Visits::WholeCall(outer);
    test.loops.get_mut(&2).unwrap().visits = Visits::PerAncestorVisit { scope: 1, visits: grouped };
    let per_block = test.compose().unwrap();
    assert_eq!(per_block.fixed + test.dynamic(&per_block, 17), 12 + 3 + 4 * (7 + (2 + 5 + 9) * 3));

    test.loops.get_mut(&2).unwrap().visits = Visits::PerAncestorVisit { scope: 2, visits: grouped };
    assert!(test.compose().is_err());
}

#[test]
fn rejects_incomplete_loop_and_operation_certificates() {
    for case in 0..10 {
        let mut test = Workload::new();
        let entry = test.entry;
        let helper = test.helper;
        let writable_id = test.writable;
        let wrapper = test.wrapper;
        let unknown = test.unknown;
        match case {
            0 => {
                test.loops.remove(&3);
            }
            1 => test.loops.get_mut(&3).unwrap().parent = Some(1),
            2 => test.function_mut(helper).unmodeled_effect = Some((u32::MAX, ir::Opcode::Store)),
            3 => test.function_mut(helper).blocks[0].calls[0] = writable(unknown, false, 2),
            4 => test.function_mut(helper).blocks[0].calls[0] = writable(writable_id, false, 1),
            5 => test.function_mut(helper).blocks[0].calls[0] = writable(writable_id, true, 2),
            6 => test.function_mut(helper).blocks[0]
                .calls
                .push(writable(writable_id, false, 2)),
            7 => test.function_mut(entry).blocks[5].calls[0].source = 15,
            8 => test.function_mut(entry).blocks[5].calls.clear(),
            9 => test.function_mut(wrapper).blocks[0]
                .calls
                .push(Call::from_literals(entry, u32::MAX, |_| None)),
            _ => unreachable!(),
        }
        assert!(test.compose().is_err(), "accepted mutation {case}");
    }
}

#[test]
fn selected_branch_switches_with_copy_extent() {
    let mut test = Workload::new();
    let entry = test.entry;
    test.function_mut(entry).blocks[6].instructions = 540;
    let selected = test.compose().unwrap();
    for n in [0, 8, 17] {
        // The longer fixed branch wins at N=0. The copy branch wins at N=8.
        let scan = 4 + (526 + 2 * n).max(540) + 15;
        assert_eq!(test.dynamic(&selected, n), 31 * (1 + n / 8) + (n + 1) * scan);
    }
}

#[test]
fn selected_copy_requires_the_current_rows_exact_extent_and_call_context() {
    let mut test = Workload::new();
    let mut sig = ir::Signature::new(CallConv::SystemV);
    sig.params = vec![ir::AbiParam::new(ir::types::I64); 3];
    sig.returns = vec![ir::AbiParam::new(ir::types::I64)];
    let copy = test
        .declarations
        .declare_function("memmove", Linkage::Import, &sig)
        .unwrap()
        .0;
    let helper = test.helper;
    let extent = test.dag.constant(8);
    test.effects.clear();
    let op = Operation { scope: Some(2), marker: MARK, helper: Helper::Memmove };
    test.effects.insert(
        op,
        Effect {
            width: 1,
            consume: false,
            max_per_visit: 1,
            copied_bytes: extent,
            initialized_bytes: None,
        },
    );
    let expected = [Operand::Parameter(0), Operand::Parameter(1), Operand::Constant(8)];
    let selected_args = |args: &[Operand; 3]| vec![(copy, args.iter().cloned().map(Some).collect())];
    test.function_mut(helper).blocks[0].calls[0] =
        Call::from_literals(copy, MARK, |arg| (arg == 2).then_some(8));
    test.function_mut(helper).production.calls.insert(MARK, selected_args(&expected));
    assert!(test.compose().is_err(), "constant size alone authorized the copy");
    test.copies.insert((helper, op), expected.clone());
    let selected = test.compose().unwrap();
    assert_eq!(test.dynamic(&selected, 8), 31 * 2 + 9 * 561);
    for (index, wrong) in [
        (0, Operand::Parameter(1)),
        (1, Operand::Parameter(0)),
        (2, Operand::Constant(9)),
    ] {
        let mut args = expected.clone();
        args[index] = wrong;
        test.function_mut(helper).production.calls.insert(MARK, selected_args(&args));
        assert!(test.compose().is_err());
    }
    test.function_mut(helper).production.calls.insert(MARK, selected_args(&expected));
    test.copies.remove(&(helper, op));
    test.copies.insert((test.entry, op), expected);
    assert!(test.compose().is_err(), "another body authorized the copy");
}

#[test]
fn retained_inline_reads_and_writes_require_proofs() {
    use cranelift_codegen::{
        Context,
        control::ControlPlane,
        ir::InstBuilder,
        settings::{self, Configurable},
    };
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    let mut flags = settings::builder();
    flags.set("preserve_frame_pointers", "true").unwrap();
    flags.set("unwind_info", "true").unwrap();
    let isa = cranelift_native::builder()
        .unwrap()
        .finish(settings::Flags::new(flags))
        .unwrap();
    let cc = isa.default_call_conv();
    let mut sig = ir::Signature::new(cc);
    sig.params.push(ir::AbiParam::new(ir::types::I64));
    sig.returns.push(ir::AbiParam::new(ir::types::I64));
    let mut declarations = ModuleDeclarations::default();
    let id = declarations.declare_anonymous_function(&sig).unwrap();
    for effect in 0..4 {
        let mut context = Context::new();
        context.func.signature = sig.clone();
        let mut builder = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
        let entry = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let arg = b.block_params(entry)[0];
        let value = match effect {
            1 => b.ins().load(ir::types::I64, ir::MemFlags::trusted(), arg, 0),
            2 => {
                b.ins().store(ir::MemFlags::trusted(), arg, arg, 0);
                arg
            }
            3 => {
                b.ins().prefetch_write(arg);
                arg
            }
            _ => arg,
        };
        b.ins().return_(&[value]);
        b.seal_all_blocks();
        b.finalize();
        let code_size = context
            .compile(isa.as_ref(), &mut ControlPlane::default())
            .unwrap()
            .code_info()
            .total_size;
        let facts = super::super::summarize(&context, id, &[]).unwrap();
        let sizes = BTreeMap::from([(id, u64::from(code_size))]);
        let definitions = BTreeMap::from([(id, Ok(facts))]);
        let mut dag = WorkDag::default();
        let selected = compose(
            id,
            &definitions,
            &BTreeMap::new(),
            &declarations,
            &BTreeMap::new(),
            &BTreeSet::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &sizes,
            cc,
            &mut dag,
        );
        if matches!(effect, 0 | 3) {
            assert_eq!(selected.unwrap().fixed, if effect == 3 { 2 } else { 1 });
        } else {
            assert!(matches!(
                selected,
                Err(Error::InvalidPlan {
                    reason: "selected production function has an unmatched inline effect",
                    ..
                })
            ));
        }
    }
}

#[test]
fn selected_memory_shape_and_path_count_match_explicit_effect_identities() {
    use cranelift_codegen::{
        Context,
        control::ControlPlane,
        ir::{InstBuilder, MemFlags, Opcode, TrapCode, types},
        settings::{self, Configurable},
    };
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    let mut flags = settings::builder();
    flags.set("preserve_frame_pointers", "true").unwrap();
    flags.set("unwind_info", "true").unwrap();
    let isa = cranelift_native::builder()
        .unwrap()
        .finish(settings::Flags::new(flags))
        .unwrap();
    let cc = isa.default_call_conv();
    let mut sig = ir::Signature::new(cc);
    sig.params = vec![ir::AbiParam::new(types::I64); 2];
    sig.returns.push(ir::AbiParam::new(types::I64));
    let mut declarations = ModuleDeclarations::default();
    let entry = declarations.declare_anonymous_function(&sig).unwrap();
    let read = memory_location(3).unwrap();
    let write = memory_location(4).unwrap();
    assert!(memory_location(SITE_MASK + 1).is_err());
    let flags = MemFlags::new();
    let certificate = BTreeMap::from([
        (
            MemorySite {
                scope: None,
                marker: read.bits(),
            },
            MemoryEffect {
                shape: MemoryShape {
                    opcode: Opcode::Uload32,
                    value_type: types::I64,
                    bytes: 4,
                    offset: 4,
                    flags,
                },
                max_per_visit: 1,
            },
        ),
        (
            MemorySite {
                scope: None,
                marker: write.bits(),
            },
            MemoryEffect {
                shape: MemoryShape {
                    opcode: Opcode::Istore32,
                    value_type: types::I64,
                    bytes: 4,
                    offset: 8,
                    flags,
                },
                max_per_visit: 1,
            },
        ),
    ]);
    for case in 0..9 {
        let mut context = Context::new();
        context.func.signature = sig.clone();
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let start = b.create_block();
        b.switch_to_block(start);
        b.append_block_params_for_function_params(start);
        let input = b.block_params(start)[0];
        let output = b.block_params(start)[1];
        if case != 1 {
            b.set_srcloc(read);
        }
        let mut value = match case {
            2 => b.ins().uload16(types::I64, flags, input, 4),
            3 => b.ins().uload32(flags, input, 0),
            4 => b.ins().uload32(flags.with_can_move(), input, 4),
            _ => b.ins().uload32(flags, input, 4),
        };
        if case == 5 {
            let extra = b.ins().uload32(flags, output, 4);
            value = b.ins().iadd(value, extra);
        }
        b.set_srcloc(write);
        if case == 6 {
            b.ins().trapz(value, TrapCode::HEAP_OUT_OF_BOUNDS);
        }
        if case != 7 {
            b.ins().istore32(flags, value, output, 8);
        }
        if case == 8 {
            b.ins().istore32(flags, value, input, 8);
        }
        b.set_srcloc(ir::SourceLoc::default());
        b.ins().return_(&[value]);
        b.seal_all_blocks();
        b.finalize();
        let size = context
            .compile(isa.as_ref(), &mut ControlPlane::default())
            .unwrap()
            .code_info()
            .total_size;
        let facts = super::super::summarize(&context, entry, &[]).unwrap();
        let definitions = BTreeMap::from([(entry, Ok(facts))]);
        let sizes = BTreeMap::from([(entry, u64::from(size))]);
        let mut dag = WorkDag::default();
        let run = |dag: &mut _, memory: &_| {
            compose(
                entry,
                &definitions,
                &BTreeMap::new(),
                &declarations,
                &BTreeMap::new(),
                &BTreeSet::new(),
                &BTreeMap::new(),
                &BTreeMap::new(),
                memory,
                &BTreeMap::new(),
                &BTreeMap::new(),
                &sizes,
                cc,
                dag,
            )
        };
        let result = run(&mut dag, &certificate);
        if case == 0 {
            let selected = result.unwrap();
            assert_eq!(selected.fixed, 3);
            assert_eq!(dag.constant_value(selected.dynamic), Some(0));
            assert!(run(&mut dag, &BTreeMap::new()).is_err());
        } else {
            let reason = match case {
                1 | 6 => "selected production function has an unmatched inline effect",
                2..=4 => "selected production memory shape differs from source effect",
                5 | 8 => "selected effect count exceeds source visits",
                7 => "selected production facts omit source effects",
                _ => unreachable!(),
            };
            assert!(
                matches!(result, Err(Error::InvalidPlan { reason: actual, .. }) if actual == reason),
                "case {case}: {result:?}",
            );
        }
    }
}

#[test]
fn outlined_loop_requires_one_matching_lexical_activation() {
    let mut test = Workload::new();
    let baseline = test.compose().unwrap();
    let expected = test.dynamic(&baseline, 17);
    let enclosing = test.entry;
    let outline = test.declarations.declare_anonymous_function(
        &ir::Signature::new(CallConv::SystemV),
    ).unwrap();
    let marker = PREFIX | 77;
    let edge = ActivationEdge { caller: Some(2), marker };
    let main = test.function_mut(enclosing);
    let mut moved = main.cycles.remove(2);
    assert_eq!(moved.id, 3);
    moved.parent = None;
    main.loop_headers.remove(&3);
    main.blocks[4] = block(1, Some(2), &[3]);
    main.blocks[4].calls.push(Call::from_literals(outline, marker, |_| None));
    test.definitions.insert(outline, Ok(function(8, vec![block(5, Some(3), &[])], vec![moved])));
    test.sizes.insert(outline, 16);
    assert!(test.compose().is_err());

    test.outlines.insert(edge, OutlineActivation {
        scope: 3, parent: Some(2), roots: BTreeSet::from([3]), continues: false,
    });
    let selected = test.compose().unwrap();
    assert_eq!(test.dynamic(&selected, 17), expected + 18);
    assert_eq!(test.usage(&selected).code_bytes, test.usage(&baseline).code_bytes + 16);

    test.loops.get_mut(&3).unwrap().parent = Some(1);
    assert!(test.compose().is_err());
    test.loops.get_mut(&3).unwrap().parent = Some(2);
    test.function_mut(enclosing).blocks[4].calls.push(Call::from_literals(outline, marker, |_| None));
    assert!(matches!(test.compose(), Err(Error::InvalidPlan {
        reason: "outlined production scope is invoked more than once per source activation", ..
    })));
}

#[test]
fn outlined_alternatives_share_one_source_scope_without_sequential_reentry() {
    let mut test = Workload::new();
    let enclosing = test.entry;
    let moved = {
        let main = test.function_mut(enclosing);
        let mut moved = main.cycles.remove(2);
        assert_eq!(moved.id, 3);
        moved.parent = None;
        main.loop_headers.remove(&3);
        main.blocks[4] = block(0, Some(2), &[3]);
        moved
    };
    let mut calls = Vec::new();
    for (position, marker, instructions) in [(5, PREFIX | 77, 5), (6, PREFIX | 78, 700)] {
        let id = test.declarations.declare_anonymous_function(&ir::Signature::new(CallConv::SystemV)).unwrap();
        test.definitions.insert(id, Ok(function(8, vec![block(instructions, Some(3), &[])], vec![moved.clone()])));
        test.sizes.insert(id, instructions);
        let call = Call::from_literals(id, marker, |_| None);
        test.function_mut(enclosing).blocks[position].calls.push(call);
        test.outlines.insert(ActivationEdge { caller: Some(2), marker }, OutlineActivation {
            scope: 3, parent: Some(2), roots: BTreeSet::from([3]), continues: false,
        });
        calls.push(call);
    }
    let selected = test.compose().unwrap();
    assert_eq!(test.dynamic(&selected, 17), 31 * 3 + 18 * (4 + 20 + 3 * 700));
    test.function_mut(enclosing).blocks[5].calls.push(calls[1]);
    assert!(matches!(test.compose(), Err(Error::InvalidPlan {
        reason: "outlined production scope is invoked more than once per source activation", ..
    })));
}

#[test]
fn outlined_tail_shares_the_current_selected_loop_budget() {
    let mut test = Workload::new();
    let baseline = test.compose().unwrap();
    let expected = test.dynamic(&baseline, 17);
    let enclosing = test.entry;
    let outline = test.declarations.declare_anonymous_function(
        &ir::Signature::new(CallConv::SystemV),
    ).unwrap();
    let marker = PREFIX | 77;
    let edge = ActivationEdge { caller: Some(2), marker };
    let main = test.function_mut(enclosing);
    let mut continued = main.cycles[2].clone();
    assert_eq!(continued.id, 3);
    continued.parent = None;
    main.blocks[5].calls.push(Call::from_literals(outline, marker, |_| None));
    test.definitions.insert(outline, Ok(function(8, vec![block(5, Some(3), &[])], vec![continued])));
    test.sizes.insert(outline, 16);
    test.outlines.insert(edge, OutlineActivation {
        scope: 3, parent: Some(2), roots: BTreeSet::from([3]), continues: false,
    });
    assert!(test.compose().is_err());

    test.outlines.get_mut(&edge).unwrap().continues = true;
    let selected = test.compose().unwrap();
    assert_eq!(test.dynamic(&selected, 17) - expected, 18 * 3 * 5);
    assert_eq!(test.usage(&selected).code_bytes, test.usage(&baseline).code_bytes + 16);

    test.function_mut(enclosing).blocks[5].calls.push(Call::from_literals(outline, marker, |_| None));
    assert!(matches!(test.compose(), Err(Error::InvalidPlan {
        reason: "outlined tail is selected more than once per source activation", ..
    })));
}

#[test]
fn a_resumed_outline_shares_the_dispatchers_source_visits() {
    let mut test = Workload::new();
    let entry = test.entry;
    let worker = test.helper;
    let marker = PREFIX | 79;
    let edge = ActivationEdge { caller: Some(3), marker };
    let source = test.function_mut(entry).cycles.clone();
    let mut local = source[2].clone();
    local.parent = Some(1);
    let mut worker_loop = local.clone();
    worker_loop.parent = None;
    let mut terminal = source[3].clone();
    terminal.parent = None;

    let mut dispatcher = block(5, Some(3), &[0]);
    dispatcher.calls.push(Call::from_literals(worker, marker, |_| None));
    test.definitions.insert(entry, Ok(function(8, vec![
        block(0, None, &[]), dispatcher, block(7, Some(1), &[1]), block(1, None, &[2]),
    ], vec![source[0].clone(), local])));
    test.definitions.insert(worker, Ok(function(8, vec![
        block(11, Some(4), &[]), block(13, Some(3), &[0]),
    ], vec![worker_loop, terminal])));
    test.loops.remove(&2);
    test.loops.get_mut(&3).unwrap().parent = Some(1);
    test.loops.get_mut(&4).unwrap().parent = Some(3);
    test.effects.clear();
    test.outlines.insert(edge, OutlineActivation {
        scope: 3, parent: Some(1), roots: BTreeSet::from([3, 4]), continues: true,
    });

    let selected = test.compose().unwrap();
    assert_eq!(selected.fixed, 13);
    let expected = 3 * (7 + 3 * (5 + 13 + 2 * 11));
    assert_eq!(test.dynamic(&selected, 17), expected);

    let len = test.dag.row_length(0, CompactPortKind::U8).unwrap();
    test.loops.get_mut(&3).unwrap().visits = Visits::WholeCall(len);
    let aggregate = test.compose().unwrap();
    assert_eq!(aggregate.fixed, 13);
    assert_eq!(test.dynamic(&aggregate, 17), 3 * 7 + 17 * (5 + 13 + 2 * 11));

    test.outlines.get_mut(&edge).unwrap().roots.remove(&4);
    assert!(test.compose().is_err(), "selected terminal peer must belong to the original phase");
    test.outlines.get_mut(&edge).unwrap().roots.insert(4);
    let block = &mut test.function_mut(entry).blocks[1];
    block.calls.push(block.calls[0]);
    assert!(test.compose().is_err(), "one selected dispatcher visit cannot resume twice");
}

#[test]
fn shared_continuation_uses_its_exact_call_context_and_one_code_body() {
    let cc = CallConv::SystemV;
    let mut declarations = ModuleDeclarations::default();
    let sig = ir::Signature::new(cc);
    let root = declarations.declare_anonymous_function(&sig).unwrap();
    let helper = declarations.declare_anonymous_function(&sig).unwrap();
    let first = super::super::super::production_marks::continuation(11).unwrap().bits();
    let second = super::super::super::production_marks::continuation(14).unwrap().bits();
    let mut caller = block(1, None, &[]);
    caller.calls = [first, second].into_iter().map(|marker| Call::from_literals(helper, marker, |_| None)).collect();
    let definitions = BTreeMap::from([(root, Ok(function(8, vec![caller], Vec::new())))]);
    let mut contexts = BTreeMap::from([
        ((helper, first), Ok(function(16, vec![block(7, None, &[])], Vec::new()))),
        ((helper, second), Ok(function(24, vec![block(11, None, &[])], Vec::new()))),
    ]);
    let sizes = BTreeMap::from([(root, 32), (helper, 64)]);
    let run = |contexts: &ContinuationBodies| {
        compose(
            root, &definitions, contexts, &declarations, &BTreeMap::new(), &BTreeSet::new(), &BTreeMap::new(),
            &BTreeMap::new(), &BTreeMap::new(), &BTreeMap::new(), &BTreeMap::new(), &sizes,
            cc, &mut WorkDag::default(),
        )
    };
    let selected = run(&contexts).unwrap();
    let usage = selected.calls.with_test_frames(&sizes, |id| {
        if id == root { definitions[&id].as_ref().unwrap().frame }
        else { contexts[&(id, second)].as_ref().unwrap().frame }
    }).unwrap();
    assert_eq!((selected.fixed, usage.stack_bytes, usage.code_bytes), (19, 32, 96));
    contexts.remove(&(helper, second));
    assert!(run(&contexts).is_err());
}

#[test]
fn outlined_call_requires_its_exact_private_packet_ranges() {
    use super::super::OutlinePackets;
    let input = ir::StackSlot::from_u32(0);
    let output = ir::StackSlot::from_u32(1);
    let packets = OutlinePackets {
        input, output, input_bytes: 32, output_bytes: 40, fixed_replay: None, history_fill: None,
        calls: BTreeMap::new(), descendants: BTreeSet::new(), resumes_source: false,
    };
    let slots = BTreeMap::from([(input, (48, 3)), (output, (48, 3))]);
    let args = [Operand::Parameter(0), Operand::LocalAddress(input, 0), Operand::LocalAddress(output, 0)].map(Some);
    assert!(packets.matches(&args, &slots));
    for (lane, wrong) in [Operand::Parameter(1), Operand::LocalAddress(output, 0), Operand::LocalAddress(output, 8)]
        .into_iter().enumerate()
    {
        let mut actual = args.clone();
        actual[lane] = Some(wrong);
        assert!(!packets.matches(&actual, &slots));
    }
    for bad in [(32, 3), (48, 2)] {
        let mut slots = slots.clone();
        slots.insert(output, bad);
        assert!(!packets.matches(&args, &slots));
    }
}

#[test]
fn mutually_exclusive_root_scopes_select_the_larger_whole_call_budget() {
    let mut test = Workload::new();
    let budget = test.dag.row_length(0, CompactPortKind::U8).unwrap();
    let main = test.entry;
    let mut cycles = test.function_mut(main).cycles[..2].to_vec();
    cycles[1].parent = None;
    let cfg = vec![
        block(2, None, &[]),
        block(5, Some(1), &[0]),
        block(7, Some(2), &[0]),
        block(1, None, &[1, 2]),
    ];
    test.definitions.insert(main, Ok(function(64, cfg, cycles)));
    test.effects.clear();
    test.loops.retain(|&id, _| id <= 2);
    for bound in test.loops.values_mut() {
        bound.parent = None;
        bound.visits = Visits::WholeCall(budget);
    }
    let selected = test.compose().unwrap();
    assert_eq!(selected.fixed, 15);
    assert_eq!(test.dynamic(&selected, 17), 7 * 17);
}
