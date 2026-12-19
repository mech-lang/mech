//! Prepare the certified striped index before its original epoch driver.
use super::{
    checked_entry::{invalid, nested_table::StripedIndexProof, resources::ResourceModule},
    indexed_epoch_kernel,
    layout::{ARRAY_OWNER, ARRAY_WORDS, Layout, LayoutKind, Type},
    prepared_matches::{Access, Use},
};
use crate::native_artifact::{
    NativeCompileError,
    codegen::common::ssa_words::Words,
    compact_runtime::{INDEX_INPUT_MAX, INDEX_INPUT_MIN},
    compiler::backend,
};
use cranelift_codegen::ir::{AbiParam, InstBuilder, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use cranelift_module::{FuncId, Linkage, Module};

pub(super) const IMPORT: &str = "mech_compact_prepare_striped_index_v2";

pub(super) struct PreparedIndex {
    pub proof: StripedIndexProof,
    pub kernels: [FuncId; 2],
    links: usize,
    input: usize,
    position: usize,
    stop: usize,
}

fn unsigned(ty: &Type, width: u8) -> bool {
    matches!(ty.kind, LayoutKind::Scalar { bytes, signed: false, float: false } if bytes == width)
}

fn row(ty: &Type, width: u8) -> bool {
    ty.words == ARRAY_WORDS
        && ty.owners == [ARRAY_OWNER]
        && ty.element().is_ok_and(|element| unsigned(element, width))
}

impl PreparedIndex {
    pub(super) fn define<M: ResourceModule>(
        module: &mut M,
        layout: &Layout,
        proof: StripedIndexProof,
    ) -> Result<Self, NativeCompileError> {
        let carrier = proof.carrier.get();
        let [heads, links, input, position, stop] = layout.ty(carrier).fields()? else {
            return Err(invalid("striped index changed the checked epoch frame"));
        };
        if !row(&heads.ty, 2)
            || !row(&links.ty, 2)
            || !row(&input.ty, 1)
            || !unsigned(&position.ty, 8)
            || !unsigned(&stop.ty, 8)
        {
            return Err(invalid("striped index changed the checked row types"));
        }
        let base = layout.slot(carrier);
        let seed = indexed_epoch_kernel::define(
            module,
            "mech_compact_index_seed_epoch",
            true,
            proof.factor,
        )?;
        let fill = indexed_epoch_kernel::define(
            module,
            "mech_compact_index_fill_epoch",
            false,
            proof.factor,
        )?;
        Ok(Self {
            proof,
            kernels: [seed, fill],
            links: base + links.offset,
            input: base + input.offset,
            position: base + position.offset,
            stop: base + stop.offset,
        })
    }

    pub(super) fn prepare<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        heap: Value,
    ) -> Result<Access, NativeCompileError> {
        let position = words.read(b, self.position);
        let stop = words.read(b, self.stop);
        let length = words.read(b, self.input + 1);
        let offset = b.ins().iadd_imm(length, -(INDEX_INPUT_MIN as i64));
        let eligible = b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            offset,
            (INDEX_INPUT_MAX - INDEX_INPUT_MIN) as i64,
        );
        let prepare = b.create_block();
        let continue_epoch = b.create_block();
        b.append_block_param(continue_epoch, types::I64);
        b.ins()
            .brif(eligible, prepare, &[], continue_epoch, &[position.into()]);
        b.switch_to_block(prepare);

        let [seed, fill] = self.kernels.map(|kernel| {
            let function = module.declare_func_in_func(kernel, b.func);
            b.ins().func_addr(types::I64, function)
        });
        let args = [
            heap,
            words.read(b, self.input),
            length,
            words.read(b, self.links),
            words.read(b, self.links + 1),
            words.read(b, self.links + ARRAY_OWNER),
            b.ins().iconst(types::I64, self.proof.window as i64),
            seed,
            fill,
        ];
        let mut signature = module.make_signature();
        signature.params.extend([AbiParam::new(types::I64); 9]);
        signature.returns.push(AbiParam::new(types::I64));
        let id = module
            .declare_function(IMPORT, Linkage::Import, &signature)
            .map_err(backend)?;
        let target = module.declare_func_in_func(id, b.func);
        let call = b.ins().call(target, &args);
        let status = b.inst_results(call)[0];
        let ready = b.ins().icmp_imm(IntCC::Equal, status, 1);
        // The original terminal visit returns the same links owner. A failed
        // launch starts the ordinary epoch at its original position.
        let start = b.ins().select(ready, stop, position);
        b.ins().jump(continue_epoch, &[start.into()]);
        b.switch_to_block(continue_epoch);
        words.write(b, self.position, b.block_params(continue_epoch)[0]);
        Ok(Access::call(
            self.proof.initialize,
            Use::StripedIndex,
            call,
            &args,
        ))
    }
}
