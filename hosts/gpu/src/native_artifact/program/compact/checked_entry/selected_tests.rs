use super::super::provenance::{self, LoopDomain};
use super::*;
use crate::native_artifact::{
    codegen::{backend, compilation_inputs::CompilationInputs},
    program::compact::{PreparedObject, profile_inputs::SelectedProfiles},
};
use cranelift_codegen::ir::{AbiParam, InstBuilder, SourceLoc, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

fn sites() -> LoopSites {
    LoopSites::new(
        3,
        1,
        4,
        LoopDomain::EmptySeededTail { constructor: 0 },
        BTreeSet::from([2]),
        BTreeSet::from([1, 2]),
        6,
    )
    .unwrap()
}
#[test]
fn full_kind_and_site_membership_control_extent_provenance() {
    let p = sites();
    for (bits, want) in [
        (1, Origin::None),
        (provenance::HEADER | 3, Origin::None),
        (provenance::LATCH | 3, Origin::None),
        (provenance::SEED, Origin::Seed),
        (provenance::SEED | 1, Origin::None),
        (provenance::PREFIX | 3, Origin::None),
        (provenance::PREFIX | 1, Origin::Prefix),
        (provenance::SPAN | 1, Origin::None),
        (provenance::SPAN | 2, Origin::Span),
    ] {
        assert_eq!(p.origin(bits, Origin::None), want);
    }
}

#[test]
fn missing_duplicate_misdirected_or_erased_cycle_markers_refuse() {
    let collection = LoopSites::new(
        3,
        1,
        4,
        LoopDomain::MaterializedCollection { typed_width: None },
        BTreeSet::new(),
        BTreeSet::from([2]),
        6,
    )
    .unwrap();
    let typed = LoopSites::new(
        3,
        1,
        4,
        LoopDomain::MaterializedCollection {
            typed_width: Some(8),
        },
        BTreeSet::new(),
        BTreeSet::from([2]),
        6,
    )
    .unwrap();
    for p in [sites(), collection, typed] {
        for case in 0..6 {
            let mut ctx = Context::new();
            ctx.func.signature.params.push(AbiParam::new(types::I64));
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut ctx.func, &mut frontend);
            let entry = b.create_block();
            let head = b.create_block();
            let latch = b.create_block();
            let nested = b.create_block();
            let exit = b.create_block();
            b.switch_to_block(entry);
            b.append_block_params_for_function_params(entry);
            let arg = b.block_params(entry)[0];
            let enter = b.ins().jump(head, &[]);
            if case == 2 {
                b.func.set_srcloc(enter, p.header(1).unwrap());
            }
            b.switch_to_block(head);
            let header = b.ins().brif(arg, latch, &[], exit, &[]);
            if case != 1 {
                b.func.set_srcloc(header, p.header(1).unwrap());
            }
            b.switch_to_block(latch);
            if case == 4 {
                b.ins().brif(arg, nested, &[], latch, &[]);
                b.switch_to_block(nested);
            }
            let back = b.ins().jump(head, &[]);
            if case != 5 {
                b.func.set_srcloc(
                    back,
                    if case == 3 {
                        SourceLoc::new(provenance::LATCH | 4)
                    } else {
                        p.latch(4, 1).unwrap()
                    },
                );
            }
            b.switch_to_block(exit);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
            let result = selected_loop::selected(&ctx.func, entry);
            let reason = match case {
                0 => {
                    assert_eq!(result.unwrap().cycles[0].id, p.iteration);
                    continue;
                }
                1 | 5 => "generated cycle lacks certified header or backedge",
                2 => "duplicated generated loop marker",
                3 => "generated cycle lacks certified header or backedge",
                4 => "additional CFG cycle outside certified backedges",
                _ => unreachable!(),
            };
            assert!(
                matches!(result, Err(Error::InvalidPlan { reason: r, .. }) if r == reason),
                "case {case}"
            );
        }
    }
}

#[test]
fn retained_cyclic_helper_counts_physical_calls_to_a_shared_copy_body() {
    let inputs = CompilationInputs::capture([]);
    let profiles = SelectedProfiles::new();
    let (object, _) = backend::baseline_object(
        "resource_fixture",
        &[
            ("opt_level", "speed"),
            ("preserve_frame_pointers", "true"),
            ("unwind_info", "true"),
            ("is_pic", "true"),
        ],
        &inputs,
    )
    .unwrap();
    let mut module = PreparedObject::new(object, &inputs, &profiles);
    module.enable_checked_resources();
    let mut sig = module.make_signature();
    sig.params.push(AbiParam::new(types::I64));
    let root = module
        .declare_function("root", Linkage::Local, &sig)
        .unwrap();
    let cyclic = module
        .declare_function("bounded_loop", Linkage::Local, &sig)
        .unwrap();
    let leaf = module
        .declare_function("prefix_copy", Linkage::Local, &sig)
        .unwrap();
    let mut import = module.make_signature();
    import.params = vec![AbiParam::new(types::I64); 3];
    import.returns.push(AbiParam::new(types::I64));
    let copy = module
        .declare_function("memmove", Linkage::Import, &import)
        .unwrap();
    let proof = sites();
    let mut original = BTreeMap::new();
    for id in [leaf, cyclic, root] {
        let mut ctx = module.make_context();
        ctx.func.signature = sig.clone();
        let target = module.declare_func_in_func(
            if id == root {
                cyclic
            } else if id == cyclic {
                leaf
            } else {
                copy
            },
            &mut ctx.func,
        );
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut frontend);
        let entry = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let arg = b.block_params(entry)[0];
        if id == leaf {
            b.ins().call(target, &[arg, arg, arg]);
        } else if id == cyclic {
            let header = b.create_block();
            let latch = b.create_block();
            let exit = b.create_block();
            b.append_block_param(header, types::I64);
            b.ins().jump(header, &[arg.into()]);
            b.switch_to_block(header);
            let i = b.block_params(header)[0];
            let test = b.ins().brif(i, latch, &[], exit, &[]);
            b.func.set_srcloc(test, proof.header(1).unwrap());
            b.switch_to_block(latch);
            for _ in 0..2 {
                let call = b.ins().call(target, &[i]);
                b.func.set_srcloc(call, proof.operation(1).unwrap());
            }
            let next = b.ins().iadd_imm(i, -1);
            let jump = b.ins().jump(header, &[next.into()]);
            b.func.set_srcloc(jump, proof.latch(4, 1).unwrap());
            b.switch_to_block(exit);
        } else {
            b.ins().call(target, &[arg]);
        }
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        if id == cyclic || id == root {
            original.insert(id, ctx.func.clone());
        }
        module.define_function(id, &mut ctx).unwrap();
    }
    let mut report = serde_json::Value::Null;
    let r = module
        .resource_totals(root, &proof.mutations, Some(&proof), Some(&mut report))
        .unwrap();
    let functions = report["functions"].as_array().unwrap();
    assert_eq!(functions.len(), 3);
    let field = |name: &str, key: &str| {
        functions.iter().find(|f| f["name"] == name).unwrap()[key]
            .as_u64()
            .unwrap()
    };
    assert_eq!(report["retained_loop"]["function"], "bounded_loop");
    assert_eq!(r.prefixes, 2);
    assert_eq!(r.spans, 0);
    let sizes = module.resource_sizes(root).unwrap();
    // A retained body and an edge are independent evidence. Neither may
    // disappear between effect verification and measurement, even with a
    // subsequently altered diagnostic report.
    let mut missing = r.calls.clone();
    missing.bodies.remove(&leaf);
    assert!(matches!(
        module.machine_bodies(sizes.clone(), Some(missing)),
        Err(Error::StackMetadata {
            reason: "checked calls disagree with retained machine bodies",
        })
    ));
    let mut exchanged = r.calls.clone();
    let edge = exchanged.bodies.get_mut(&root).unwrap();
    *edge = Default::default();
    edge.invoke(leaf, 0);
    assert!(matches!(
        module.machine_bodies(sizes.clone(), Some(exchanged)),
        Err(Error::StackMetadata {
            reason: "direct machine call lacks a checked edge",
        })
    ));
    let usage = module
        .machine_bodies(sizes, Some(r.calls))
        .unwrap()
        .measure()
        .unwrap()
        .footprint;
    assert_eq!(
        usage.code_bytes,
        functions
            .iter()
            .map(|f| f["bytes"].as_u64().unwrap())
            .sum::<u64>()
    );
    assert_eq!(
        usage.stack_bytes,
        functions
            .iter()
            .map(|f| f["frame"].as_u64().unwrap())
            .sum::<u64>()
    );
    assert_eq!(
        r.work,
        field("root", "instructions")
            + field("bounded_loop", "instructions")
            + 2 * (field("prefix_copy", "instructions") + 512)
    );
    // The same published caller after real inlining has a generated cycle.
    // The current vendored inliner drops the certified callee instruction locations.
    let mut transformed = Context::for_function(original.remove(&root).unwrap());
    let chosen = BTreeMap::from([(cyclic, &original[&cyclic])]);
    assert!(
        transformed
            .inline(crate::native_artifact::program::compact::inlining::OnceCalled {
                bodies: &chosen,
                production: None,
            })
            .unwrap()
    );
    let copied = module.declare_anonymous_function(&sig).unwrap();
    module.define_function(copied, &mut transformed).unwrap();
    assert!(matches!(
        module.resource_totals(copied, &proof.mutations, Some(&proof), None),
        Err(Error::InvalidPlan {
            reason: "generated cycle lacks certified header or backedge",
            ..
        })
    ));
    let empty = LoopSites::new(
        3,
        1,
        4,
        LoopDomain::EmptySeededTail { constructor: 0 },
        BTreeSet::new(),
        BTreeSet::new(),
        6,
    )
    .unwrap();
    assert!(
        module
            .resource_totals(root, &empty.mutations, Some(&empty), None)
            .is_err()
    );
}

#[test]
fn composition_rejects_duplicate_loop_markers_in_a_reachable_acyclic_helper() {
    use crate::native_artifact::program::prepare::collection_progress::CollectionProgress;

    let cursor = CollectionProgress {
        iteration: 0,
        initialize: 0,
        header: 1,
        body: 2,
        latch: 3,
        exit: 4,
    };
    let proof = LoopSites::composition(
        &BTreeMap::from([(0, (cursor, None, 0))]),
        BTreeMap::new(),
        5,
    )
    .unwrap();
    let header_mark = proof.header(1).unwrap();
    let latch_mark = proof.latch(3, 1).unwrap();
    let inputs = CompilationInputs::capture([]);
    let profiles = SelectedProfiles::new();
    let (object, _) = backend::baseline_object(
        "composition_marker_fixture",
        &[
            ("opt_level", "speed"),
            ("preserve_frame_pointers", "true"),
            ("unwind_info", "true"),
            ("is_pic", "true"),
        ],
        &inputs,
    )
    .unwrap();
    let mut module = PreparedObject::new(object, &inputs, &profiles);
    module.enable_checked_resources();
    let mut sig = module.make_signature();
    sig.params.push(AbiParam::new(types::I64));

    for extra in [None, Some(header_mark), Some(latch_mark)] {
        let helper = module.declare_anonymous_function(&sig).unwrap();
        let mut ctx = module.make_context();
        ctx.func.signature = sig.clone();
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut frontend);
        let entry = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let ret = b.ins().return_(&[]);
        if let Some(mark) = extra {
            b.func.set_srcloc(ret, mark);
        }
        b.seal_all_blocks();
        b.finalize();
        module.define_function(helper, &mut ctx).unwrap();

        let root = module.declare_anonymous_function(&sig).unwrap();
        let mut ctx = module.make_context();
        ctx.func.signature = sig.clone();
        let helper_ref = module.declare_func_in_func(helper, &mut ctx.func);
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut frontend);
        let entry = b.create_block();
        let header = b.create_block();
        let latch = b.create_block();
        let exit = b.create_block();
        b.append_block_param(header, types::I64);
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let count = b.block_params(entry)[0];
        b.ins().jump(header, &[count.into()]);
        b.switch_to_block(header);
        let remaining = b.block_params(header)[0];
        let branch = b.ins().brif(remaining, latch, &[], exit, &[]);
        b.func.set_srcloc(branch, header_mark);
        b.switch_to_block(latch);
        b.ins().call(helper_ref, &[remaining]);
        let next = b.ins().iadd_imm(remaining, -1);
        let jump = b.ins().jump(header, &[next.into()]);
        b.func.set_srcloc(jump, latch_mark);
        b.switch_to_block(exit);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        module.define_function(root, &mut ctx).unwrap();

        let result = module.resource_totals(root, &proof.mutations, Some(&proof), None);
        if extra.is_some() {
            assert!(
                matches!(
                    result,
                    Err(Error::InvalidPlan {
                        reason: "unexpected loop marker in an acyclic generated function",
                        ..
                    })
                ),
                "extra marker {extra:?} should be refused"
            );
        } else {
            result.unwrap();
        }
    }
}
