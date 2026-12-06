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
        cycle: None,
        frame,
        instructions,
        blocks: vec![BlockFacts {
            calls: calls
                .iter()
                .map(|&callee| Call {
                    callee,
                    source: u32::MAX,
                    nonzeroing_u8: false,
                    zero_capacity: false,
                    no_span: false,
                })
                .collect(),
            successors: vec![],
        }],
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
    assert_eq!((r.stack, r.work, r.code), (96, 25, 44));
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
    assert!(total(&defs).is_err());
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
        call.nonzeroing_u8 = true;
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
