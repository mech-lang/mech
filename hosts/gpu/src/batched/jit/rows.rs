//! Stream scalar fixed-shape expressions over a contiguous row. The caller
//! chooses the changing input. The other input is broadcast (map) or updated
//! with the previous result (left fold). Predicates select the candidate.
use super::super::{
    ArtifactSource, BatchCompiler, FloatWidth, ProducerReference, ProgramArtifact, SchemaBody,
    SlotRole, aot,
};
use super::*;

impl crate::ComputeLowerer {
    /// Export `(src: *const f32, n: usize, seed: f32, dst: *mut f32) -> f32`.
    /// The caller provides n readable words and, for map, n writable words.
    /// Map permits exact in-place operation. Fold never dereferences dst.
    /// A failed arithmetic check returns NaN. Discard any mapped prefix.
    pub fn aot_scalar_row(
        &self,
        artifact: &ProgramArtifact,
        name: &str,
        varying: &str,
        fold: bool,
    ) -> Result<(Vec<u8>, Vec<String>), BatchedExecutionError> {
        if !name.starts_with("mech_")
            || !name.bytes().all(|v| v.is_ascii_alphanumeric() || v == b'_')
        {
            return Err(cranelift_error("invalid row symbol"));
        }
        // A boolean predicate is internal to a selection fold. It must
        // never be exposed as a numeric GPU publication. Use the scalar
        // lowering directly, with the tighter pure CPU row contract.
        let [out] = artifact.outputs() else {
            return Err(cranelift_error("expected one result"));
        };
        if artifact.inputs().len() != 2
            || artifact.inputs().iter().any(|input| {
                !matches!(
                    artifact.schemas().get(input.schema).map(|s| s.body()),
                    Some(SchemaBody::FloatingPoint(FloatWidth::W32))
                )
            })
            || !artifact.constraints().is_empty()
            || !artifact.requirements().is_empty()
            || artifact.slots().iter().any(|s| s.role == SlotRole::State)
            || !matches!(
                artifact.schemas().get(out.schema).map(|s| s.body()),
                Some(SchemaBody::FloatingPoint(FloatWidth::W32) | SchemaBody::Bool)
            )
        {
            return Err(cranelift_error(
                "expected two scalar f32 inputs and one pure result",
            ));
        }
        let source = match artifact.slots()[out.source.get() as usize].producer {
            ProducerReference::Output { source, .. } => source,
            _ => ArtifactSource::Slot(out.source),
        };
        let mut plan = BatchCompiler::new(artifact, 1);
        if let ArtifactSource::Slot(slot) = source {
            plan.published_slots.insert(slot);
        }
        plan.collect_slots();
        plan.collect_inputs();
        plan.lower_nodes();
        if !plan.diagnostics.is_empty() {
            return Err(cranelift_error(format!("{:?}", plan.diagnostics)));
        }
        if plan.inputs.len() != 2
            || plan.inputs.iter().filter(|(_, n, _)| n == varying).count() != 1
        {
            return Err(cranelift_error("expected a pure binary scalar expression"));
        }
        let output = plan.operand(source, 0).map_err(cranelift_error)?;
        let [a, b] = plan.inputs.as_slice() else {
            unreachable!()
        };
        let (item, other) = if a.1 == varying { (a, b) } else { (b, a) };
        let object = RowProgram {
            instructions: &plan.instructions,
            register_count: plan.register_count,
            output,
            item_register: plan.register_offsets[&item.0],
            other_register: plan.register_offsets[&other.0],
            fold,
            keep_if_true: false,
        }
        .emit_checked(name, &plan.internal_constraints)?;
        Ok((object, plan.inputs.into_iter().map(|(_, n, _)| n).collect()))
    }
}

pub(crate) struct RowProgram<'a> {
    pub instructions: &'a [mech_compute::ScalarInstruction],
    pub register_count: usize,
    pub output: ScalarOperand,
    pub item_register: usize,
    pub other_register: usize,
    pub fold: bool,
    pub keep_if_true: bool,
}
impl RowProgram<'_> {
    #[cfg(feature = "canonical-native-program")]
    pub(crate) fn emit(self, name: &str) -> Result<Vec<u8>, BatchedExecutionError> {
        self.emit_checked(name, &[])
    }

    fn emit_checked(
        self,
        name: &str,
        checks: &[super::super::BatchedConstraint],
    ) -> Result<Vec<u8>, BatchedExecutionError> {
        let Self {
            instructions,
            register_count,
            output,
            item_register,
            other_register,
            fold,
            keep_if_true,
        } = self;
        let object = aot::emit_native_object(name, |module| {
            let ptr = module.target_config().pointer_type();
            let mut ctx = module.make_context();
            let mut sig = module.make_signature();
            sig.params
                .extend([ptr, ptr, types::F32, ptr].map(AbiParam::new));
            sig.returns.push(AbiParam::new(types::F32));
            let id = module
                .declare_function(name, Linkage::Export, &sig)
                .map_err(cranelift_error)?;
            ctx.func.signature = sig;
            let mut fctx = FunctionBuilderContext::new();
            let mut f = FunctionBuilder::new(&mut ctx.func, &mut fctx);
            let entry = f.create_block();
            let test = f.create_block();
            let body = f.create_block();
            let exit = f.create_block();
            f.append_block_params_for_function_params(entry);
            f.append_block_param(test, ptr);
            f.append_block_param(test, types::F32);
            f.switch_to_block(entry);
            let args = f.block_params(entry).to_vec();
            let zero = f.ins().iconst(ptr, 0);
            f.ins().jump(test, &[zero.into(), args[2].into()]);
            f.switch_to_block(test);
            let i = f.block_params(test)[0];
            let previous = f.block_params(test)[1];
            let more = f.ins().icmp(IntCC::UnsignedLessThan, i, args[1]);
            f.ins().brif(more, body, &[], exit, &[]);
            f.switch_to_block(body);
            let functions = import_math(module, &mut f, aot::LIBM)?;
            let item = load_component(&mut f, args[0], i, 1, 0, ptr);
            let mut registers = vec![None; register_count];
            registers[item_register] = Some(NativeRegister::F32(item));
            registers[other_register] = Some(NativeRegister::F32(previous));
            for ins in instructions {
                registers[ins.output] = Some(lower_computation(
                    &mut f,
                    &ins.computation,
                    &registers,
                    functions,
                )?);
            }
            for check in checks {
                let valid = lower_predicate(&mut f, &check.predicate, &registers)?;
                let next = f.create_block();
                let fault = f.create_block();
                f.ins().brif(valid, next, &[], fault, &[]);
                f.switch_to_block(fault);
                let nan = f.ins().f32const(f32::NAN);
                f.ins().return_(&[nan]);
                f.switch_to_block(next);
            }
            let result = match lower_operand(&mut f, output, &registers)? {
                NativeRegister::F32(v) => v,
                NativeRegister::Bool(c) if fold && keep_if_true => {
                    f.ins().select(c, previous, item)
                }
                NativeRegister::Bool(c) if fold => f.ins().select(c, item, previous),
                _ => return Err(cranelift_error("map result must be numeric")),
            };
            if !fold {
                store_component(&mut f, args[3], i, 1, 0, ptr, result);
            }
            let next = f.ins().iadd_imm(i, 1);
            let carried = if fold { result } else { previous };
            f.ins().jump(test, &[next.into(), carried.into()]);
            f.switch_to_block(exit);
            f.ins().return_(&[previous]);
            f.seal_all_blocks();
            f.finalize();
            module
                .define_function(id, &mut ctx)
                .map_err(cranelift_error)?;
            Ok(())
        })?;
        Ok(object)
    }
}
