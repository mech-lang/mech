use super::*;
use cranelift_codegen::ir::{AbiParam, InstBuilder, types};
use cranelift_codegen::{
    binemit::Reloc,
    control::ControlPlane,
    settings::{self, Configurable},
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

fn facts(frame: u64, instructions: u64, calls: &[FuncId]) -> FunctionFacts {
    FunctionFacts {
        unmodeled_effect: None,
        memory: BTreeMap::new(),
        production: Default::default(),
        loop_headers: BTreeMap::new(),
        cycles: Vec::new(),
        frame,
        instructions,
        blocks: vec![BlockFacts {
            instructions,
            scope: None,
            calls: calls
                .iter()
                .map(|&callee| Call::from_literals(callee, u32::MAX, |_| None))
                .collect(),
            successors: vec![],
        }],
    }
}

#[test]
fn indexed_effects_follow_the_linked_phase_alternative() {
    let first = FuncId::from_u32(1);
    let second = FuncId::from_u32(2);
    let phase = |marker| {
        let mut body = facts(8, 1, &[]);
        body.memory.insert(0, vec![MemoryFact {
            marker, phase_scope: Some(Some(7)), address: None, stored: None,
            shape: MemoryShape {
                opcode: Opcode::Uload16, value_type: types::I64, bytes: 2,
                offset: 0, flags: ir::MemFlags::new(),
            },
        }]);
        Ok(body)
    };
    let defs = BTreeMap::from([(first, phase(11)), (second, phase(12))]);
    for (retained, expected) in [(first, 11), (second, 12)] {
        let mut ledger = production_join::Ledger::default();
        let sizes = BTreeMap::from([(retained, 16)]);
        // Private worker queries are accounted for separately at launch.
        assert_eq!(retained_bodies(&defs, &sizes, &[retained]).count(), 0);
        for body in retained_bodies(&defs, &sizes, &[]) {
            ledger.indexed_reads(body, &BTreeMap::new()).unwrap();
        }
        assert_eq!(ledger.memory.len(), 1);
        assert!(ledger.memory.contains_key(&production::MemorySite { scope: Some(7), marker: expected }));
    }
}

#[test]
fn retained_generated_edges_compose_work_per_site_and_maximum_frame_path() {
    let mut decl = ModuleDeclarations::default();
    let sig = ir::Signature::new(CallConv::SystemV);
    let entry = decl.declare_anonymous_function(&sig).unwrap();
    let helper = decl.declare_anonymous_function(&sig).unwrap();
    let leaf = decl.declare_anonymous_function(&sig).unwrap();
    let mut defs = BTreeMap::from([
        (entry, Ok(facts(32, 5, &[helper, helper]))),
        (helper, Ok(facts(48, 7, &[leaf]))),
        (leaf, Ok(facts(16, 3, &[]))),
    ]);
    let sizes = BTreeMap::from([(entry, 24), (helper, 16), (leaf, 4)]);
    let total = |defs: &BTreeMap<FuncId, Result<FunctionFacts, Error>>| {
        compose(
            entry,
            defs,
            &decl,
            &BTreeSet::new(),
            None,
            &sizes,
            CallConv::SystemV,
            None,
        )
    };
    let r = total(&defs).unwrap();
    let usage = r.calls.with_test_frames(&sizes, |id| defs[&id].as_ref().unwrap().frame).unwrap();
    assert_eq!((usage.stack_bytes, r.work, usage.code_bytes), (96, 25, 44));
    defs.insert(leaf, Ok(facts(16, 2, &[entry])));
    assert!(total(&defs).is_err());
    defs.remove(&leaf);
    assert!(total(&defs).is_err());
    defs.insert(
        leaf,
        Err(Error::StackMetadata {
            reason: "missing finalized frame",
        }),
    );
    assert!(matches!(total(&defs), Err(Error::StackMetadata { .. })));
    defs.insert(leaf, Ok(facts(u64::MAX, 1, &[])));
    // Work still fits. Stack overflow is rejected by the same physical
    // calculation used to admit the retained object.
    let selected = total(&defs).unwrap();
    assert!(matches!(
        selected.calls.with_test_frames(&sizes, |id| defs[&id].as_ref().unwrap().frame),
        Err(Error::StackMetadata {
            reason: "generated call path overflows its stack bound",
        })
    ));
    defs.insert(leaf, Ok(facts(1, u64::MAX, &[])));
    assert!(total(&defs).is_err());
}
#[test]
fn import_provenance_and_path_copy_bound_survive_outlining() {
    let mut d = ModuleDeclarations::default();
    let cc = CallConv::SystemV;
    let normal = ir::Signature::new(cc);
    let mut mem = ir::Signature::new(cc);
    mem.params = vec![AbiParam::new(types::I64); 3];
    mem.returns = vec![AbiParam::new(types::I64)];
    let foreign = d
        .declare_function("memmove", Linkage::Import, &mem)
        .unwrap()
        .0;
    let unknown = d
        .declare_function("arbitrary", Linkage::Import, &mem)
        .unwrap()
        .0;
    let entry = d.declare_anonymous_function(&normal).unwrap();
    let helper = d.declare_anonymous_function(&normal).unwrap();
    let sizes = BTreeMap::from([(entry, 24), (helper, 8)]);
    let sites = BTreeSet::from([3]);
    let mut root = facts(32, 4, &[helper]);
    let child = facts(16, 2, &[foreign]);
    let run = |root, child| {
        compose(
            entry,
            &BTreeMap::from([(entry, Ok(root)), (helper, Ok(child))]),
            &d,
            &sites,
            None,
            &sizes,
            cc,
            None,
        )
    };
    assert!(run(root.clone(), child.clone()).is_err());
    root.blocks[0].calls[0].source = append_location(3).unwrap().bits();
    let ok = run(root.clone(), child.clone()).unwrap();
    assert_eq!((ok.work, ok.copies), (518, 1));
    assert!(run(root.clone(), facts(16, 2, &[unknown])).is_err());
    assert!(run(root.clone(), facts(16, 2, &[foreign, foreign])).is_err());
    let mut distinct = root.clone();
    distinct.blocks.push(root.blocks[0].clone());
    distinct.blocks.push(BlockFacts {
        instructions: 0,
        scope: None,
        calls: vec![],
        successors: vec![0, 1],
    });
    let ok = run(distinct, child).unwrap();
    assert_eq!((ok.copies, ok.work), (1, 1032));
}
#[test]
fn selected_clif_cycle_indirect_call_and_backend_libcall_fail_closed() {
    let mut flags = settings::builder();
    flags.set("preserve_frame_pointers", "true").unwrap();
    flags.set("unwind_info", "true").unwrap();
    let isa = cranelift_native::builder()
        .unwrap()
        .finish(settings::Flags::new(flags))
        .unwrap();
    for case in 0..3 {
        let mut context = Context::new();
        context.func.signature = ir::Signature::new(isa.default_call_conv());
        context
            .func
            .signature
            .params
            .push(AbiParam::new(types::I64));
        let mut builder = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
        let entry = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let arg = b.block_params(entry)[0];
        if case == 0 {
            let loop_block = b.create_block();
            let done = b.create_block();
            b.ins().jump(loop_block, &[]);
            b.switch_to_block(loop_block);
            b.ins().brif(arg, loop_block, &[], done, &[]);
            b.switch_to_block(done);
        }
        if case == 1 {
            let sig = b
                .func
                .import_signature(ir::Signature::new(isa.default_call_conv()));
            b.ins().call_indirect(sig, arg, &[]);
        }
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        context
            .compile(isa.as_ref(), &mut ControlPlane::default())
            .unwrap();
        let relocs = if case == 2 {
            vec![ModuleReloc {
                offset: 0,
                kind: Reloc::Abs8,
                name: ModuleRelocTarget::LibCall(ir::LibCall::Probestack),
                addend: 0,
            }]
        } else {
            vec![]
        };
        assert!(
            summarize(&context, FuncId::from_u32(0), &relocs).is_err(),
            "case {case}"
        );
    }
}

#[test]
fn only_admitted_copy_and_seed_sites_authorize_the_corresponding_imports() {
    use super::super::provenance::{HEADER, LATCH, LoopDomain, PREFIX, SEED, SPAN};
    let proof = LoopSites::new(
        5,
        1,
        6,
        LoopDomain::EmptySeededTail { constructor: 0 },
        BTreeSet::from([3]),
        BTreeSet::from([2, 3]),
        8,
    )
    .unwrap();
    let cc = CallConv::SystemV;
    let mut d = ModuleDeclarations::default();
    let signature = |n| {
        let mut sig = ir::Signature::new(cc);
        sig.params = vec![AbiParam::new(types::I64); n];
        sig.returns.push(AbiParam::new(types::I64));
        sig
    };
    let root = d
        .declare_anonymous_function(&ir::Signature::new(cc))
        .unwrap();
    let mem = d
        .declare_function("memmove", Linkage::Import, &signature(3))
        .unwrap()
        .0;
    let writable = d
        .declare_function("mech_compact_writable", Linkage::Import, &signature(7))
        .unwrap()
        .0;
    let allocate = d
        .declare_function("mech_compact_allocate", Linkage::Import, &signature(6))
        .unwrap()
        .0;
    for (target, source, zero, ok) in [
        (mem, 2, false, false),
        (mem, HEADER | 5, false, false),
        (mem, LATCH | 5, false, false),
        (mem, SEED, false, false),
        (mem, SPAN | 2, false, false),
        (mem, SPAN | 3, false, true),
        (mem, PREFIX | 2, false, true),
        (writable, SPAN | 3, false, false),
        (writable, PREFIX | 2, false, true),
        (allocate, SEED, false, false),
        (allocate, SEED, true, true),
    ] {
        let mut f = facts(16, 1, &[target]);
        let call = &mut f.blocks[0].calls[0];
        call.source = source;
        call.nonzeroing_width = Some(1);
        call.zero_capacity = zero;
        let r = compose(
            root,
            &BTreeMap::from([(root, Ok(f))]),
            &d,
            &proof.mutations,
            Some(&proof),
            &BTreeMap::from([(root, 8)]),
            cc,
            None,
        );
        assert_eq!(r.is_ok(), ok, "source={source:x} target={target:?}");
    }
}

#[test]
fn typed_builder_requires_exact_selected_helper_geometry() {
    use super::super::provenance::{LoopDomain, PREFIX};
    let cc = CallConv::SystemV;
    let mut decl = ModuleDeclarations::default();
    let root = decl
        .declare_anonymous_function(&ir::Signature::new(cc))
        .unwrap();
    let mut declare = |name, params, returns| {
        let mut signature = ir::Signature::new(cc);
        signature.params = vec![AbiParam::new(types::I64); params];
        signature.returns = vec![AbiParam::new(types::I64); returns];
        decl.declare_function(name, Linkage::Import, &signature)
            .unwrap()
            .0
    };
    let scalar = declare("mech_compact_writable_scalar", 8, 1);
    let backing = declare("mech_compact_writable_scalar_backing", 7, 2);
    let writable = declare("mech_compact_writable", 7, 1);
    let allocate = declare("mech_compact_allocate", 6, 1);
    let allocate_backing = declare("mech_compact_allocate_backing", 5, 2);
    let shortcut = declare("mech_compact_finish_byte_appends", 7, 1);
    let copy = declare("memmove", 3, 1);
    let unknown = declare("unexpected_copy_helper", 3, 1);
    let proof = LoopSites::new(
        5,
        1,
        6,
        LoopDomain::MaterializedCollection {
            typed_width: Some(4),
        },
        BTreeSet::new(),
        BTreeSet::from([3]),
        8,
    )
    .unwrap();
    let site = PREFIX | 3;
    let plain = &[None, None, Some(1), None, Some(4), Some(4), None];
    let packed = &[None, None, None, None, None, None, Some(9)];
    let direct = &[None, None, Some(4), Some(4), Some(0), None, None];
    for (target, source, args, count) in [
        (writable, site, plain, Some(1)),
        (
            writable,
            site,
            &[None, None, Some(0), None, Some(4), Some(4), None],
            None,
        ),
        (
            writable,
            site,
            &[None, None, Some(1), None, Some(2), Some(4), None],
            None,
        ),
        (
            writable,
            site,
            &[None, None, Some(1), None, Some(4), None, None],
            None,
        ),
        (writable, 3, plain, None),
        (scalar, site, packed, Some(1)),
        (
            scalar,
            site,
            &[None, None, None, None, None, None, Some(8)],
            None,
        ),
        (
            scalar,
            site,
            &[None, None, None, None, None, None, None],
            None,
        ),
        (backing, site, packed, Some(1)),
        (
            backing,
            site,
            &[None, None, None, None, None, None, Some(17)],
            None,
        ),
        (allocate, site, direct, Some(0)),
        (allocate_backing, site, direct, Some(0)),
        (
            allocate,
            site,
            &[None, None, Some(4), Some(4), Some(1), None, None],
            None,
        ),
        (
            allocate,
            site,
            &[None, None, Some(1), Some(1), Some(0), None, None],
            None,
        ),
        (
            allocate_backing,
            site,
            &[None, None, None, Some(4), Some(0), None, None],
            None,
        ),
        (allocate, 2, direct, None),
        (
            shortcut,
            site,
            &[None, None, None, None, None, None, Some(0)],
            None,
        ),
        (copy, site, &[None; 7], Some(1)),
        (unknown, site, &[None; 7], None),
    ] {
        let mut f = facts(16, 1, &[target]);
        f.cycles = vec![selected_loop::Cycle {
            id: 5,
            header: ir::Block::from_u32(1),
            latch: ir::Block::from_u32(2),
            additional_latches: Vec::new(),
            segment: false,
            fixed_visits: None,
            parent: None,
        }];
        f.blocks[0].calls[0] =
            Call::from_literals(target, source, |i| args.get(i).copied().flatten());
        let r = compose(
            root,
            &BTreeMap::from([(root, Ok(f))]),
            &decl,
            &proof.mutations,
            Some(&proof),
            &BTreeMap::from([(root, 8)]),
            cc,
            None,
        );
        assert_eq!(
            r.ok().map(|totals| (totals.prefixes, totals.spans)),
            count.map(|copies| (copies, 0)),
            "{target:?} {args:?} {source:x}"
        );
    }
}

#[test]
fn composition_uses_builder_context_for_each_physical_helper_call() {
    use crate::native_artifact::program::prepare::collection_progress::CollectionProgress;
    let make_cursor = |id, header, latch| CollectionProgress {
        iteration: id,
        initialize: 0,
        header,
        body: header + 1,
        latch,
        exit: latch + 1,
    };
    let proof = LoopSites::composition(
        &BTreeMap::from([
            (2, (make_cursor(2, 1, 3), None, 0)),
            (5, (make_cursor(5, 4, 6), None, 1)),
        ]),
        BTreeMap::from([(8, (0, 2)), (9, (1, 8))]),
        10,
    )
    .unwrap();
    let cc = CallConv::SystemV;
    let mut declarations = ModuleDeclarations::default();
    let internal = ir::Signature::new(cc);
    let mut copy_signature = ir::Signature::new(cc);
    copy_signature.params = vec![AbiParam::new(types::I64); 3];
    copy_signature.returns = vec![AbiParam::new(types::I64)];
    let copy = declarations
        .declare_function("memcpy", Linkage::Import, &copy_signature)
        .unwrap()
        .0;
    let mut writable_signature = ir::Signature::new(cc);
    writable_signature.params = vec![AbiParam::new(types::I64); 7];
    writable_signature.returns = vec![AbiParam::new(types::I64); 2];
    let writable = declarations
        .declare_function(
            "mech_compact_writable_scalar_backing",
            Linkage::Import,
            &writable_signature,
        )
        .unwrap()
        .0;
    let root = declarations.declare_anonymous_function(&internal).unwrap();
    let helper = declarations.declare_anonymous_function(&internal).unwrap();
    let mut entry = facts(32, 7, &[helper, helper, helper]);
    for (call, site) in entry.blocks[0].calls.iter_mut().zip([8, 8, 9]) {
        call.source = proof.operation(site).unwrap().bits();
    }
    entry.cycles = vec![
        selected_loop::Cycle {
            id: 2,
            header: ir::Block::from_u32(1),
            latch: ir::Block::from_u32(3),
            additional_latches: Vec::new(),
            segment: false,
            fixed_visits: None,
            parent: None,
        },
        selected_loop::Cycle {
            id: 5,
            header: ir::Block::from_u32(4),
            latch: ir::Block::from_u32(6),
            additional_latches: Vec::new(),
            segment: false,
            fixed_visits: None,
            parent: None,
        },
    ];
    let mut shared = facts(16, 2, &[copy]);
    let sizes = BTreeMap::from([(root, 64), (helper, 32)]);
    let collect = |entry: FunctionFacts, shared: FunctionFacts| {
        compose(
            root,
            &BTreeMap::from([(root, Ok(entry)), (helper, Ok(shared))]),
            &declarations,
            &proof.mutations,
            Some(&proof),
            &sizes,
            cc,
            None,
        )
    };
    let result = collect(entry.clone(), shared.clone()).unwrap();
    assert_eq!(result.builder_copies, BTreeMap::from([(0, 2), (1, 1)]));
    let usage = result.calls.with_test_frames(&sizes, |id| {
        if id == root { entry.frame } else { shared.frame }
    }).unwrap();
    assert_eq!(
        (result.work, usage.stack_bytes, usage.code_bytes),
        (7 + 3 * (2 + 512), 48, 96)
    );

    for (layout, valid) in [
        (Some(5), true),
        (Some(17), false),
        (Some(4), false),
        (None, false),
    ] {
        let mut mixed = entry.clone();
        mixed.blocks[0].calls[0] =
            Call::from_literals(writable, proof.operation(8).unwrap().bits(), |index| {
                (index == 6).then_some(layout).flatten()
            });
        let result = collect(mixed, shared.clone());
        if valid {
            assert_eq!(
                result.unwrap().builder_copies,
                BTreeMap::from([(0, 2), (1, 1)])
            );
        } else {
            assert!(
                matches!(
                    result,
                    Err(Error::InvalidPlan {
                        reason: "unsupported native import or missing append provenance",
                        ..
                    })
                ),
                "layout {layout:?}"
            );
        }
    }

    let mut missing = entry.clone();
    missing.cycles.pop();
    assert!(matches!(
        collect(missing, shared.clone()),
        Err(Error::InvalidPlan {
            reason: "selected collection is missing certified loop markers",
            ..
        })
    ));
    let mut wrong = entry.clone();
    wrong.cycles[1].parent = Some(2);
    assert!(matches!(
        collect(wrong, shared.clone()),
        Err(Error::InvalidPlan {
            reason: "selected collection loop differs from its source parent",
            ..
        })
    ));
    shared.cycles.push(entry.cycles.pop().unwrap());
    assert!(matches!(
        collect(entry, shared),
        Err(Error::InvalidPlan {
            reason: "checked collection cycles are split across physical functions",
            ..
        })
    ));
}

#[test]
fn fixed_work_charges_each_phase_child_visit_per_parent_activation() {
    let roots = [None, Some(1), Some(2), Some(3)];
    let cycles = [(1, None), (2, Some(1)), (3, Some(2))]
        .map(|(id, parent)| selected_loop::Cycle {
            id,
            header: ir::Block::from_u32(2 * id),
            latch: ir::Block::from_u32(2 * id + 1),
            additional_latches: Vec::new(),
            segment: false,
            fixed_visits: None,
            parent,
        });
    let f = FunctionFacts {
        unmodeled_effect: None,
        memory: BTreeMap::new(),
        production: Default::default(),
        loop_headers: BTreeMap::new(),
        cycles: cycles.to_vec(),
        frame: 0,
        instructions: 26,
        blocks: roots.into_iter().rev().enumerate().map(|(slot, scope)| BlockFacts {
            instructions: 0,
            scope,
            calls: Vec::new(),
            successors: (slot != 0).then(|| slot - 1).into_iter().collect(),
        }).collect(),
    };
    let mut bounds: BTreeMap<_, _> = cycles.iter().zip([2, 3, 4]).map(|(cycle, visits)| (
        cycle.id,
        FixedCycle {
            header: (2 * cycle.id) as usize,
            latch: (2 * cycle.id + 1) as usize,
            parent: cycle.parent,
            visits,
            aggregate_parent: None,
            phase_visits: (cycle.id == 3).then(|| vec![4, 2, 3]),
        },
    )).collect();
    assert_eq!(fixed_work(&f, &[11, 7, 5, 3], &bounds).unwrap(), 253);
    bounds.get_mut(&3).unwrap().phase_visits = Some(vec![4, 2]);
    assert!(fixed_work(&f, &[11, 7, 5, 3], &bounds).is_err());
    bounds.get_mut(&3).unwrap().aggregate_parent = Some(2);
    // The child now shares six visits across both phases of loop 1;
    // increasing the token loop's own visits only adds its direct work.
    assert_eq!(fixed_work(&f, &[11, 7, 5, 3], &bounds).unwrap(), 121);
    bounds.get_mut(&2).unwrap().visits = 4;
    assert_eq!(fixed_work(&f, &[11, 7, 5, 3], &bounds).unwrap(), 135);
    bounds.get_mut(&3).unwrap().aggregate_parent = Some(1);
    assert!(fixed_work(&f, &[11, 7, 5, 3], &bounds).is_err());
}
