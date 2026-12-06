mod adapter;
mod admission;
pub(in crate::native_artifact) mod resources;
#[cfg(test)]
mod tests;

use super::PreparedObject;
use crate::native_artifact::{
    CompactContract, CompactPort, NativeCompileError, NativeCompileLimits,
    compact_runtime::invocation_abi, compiler::limit, identity::host_target_tag,
    program::compact_invocation::contract,
};
use cranelift_module::FuncId;
use mech_engine::native_artifact::NativeProgramArtifactPlan as Plan;

pub struct CheckedCompactObject {
    bytes: Vec<u8>,
    symbol: String,
    contract: Vec<u8>,
}
impl CheckedCompactObject {
    pub(in crate::native_artifact::program) fn new(
        bytes: Vec<u8>,
        symbol: String,
        contract: Vec<u8>,
    ) -> Self {
        Self {
            bytes,
            symbol,
            contract,
        }
    }
    pub fn object_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn module_symbol(&self) -> &str {
        &self.symbol
    }
    pub fn contract(&self) -> CompactContract<'_> {
        CompactContract::parse(&self.contract).expect("checked at emission")
    }
}
pub(super) fn invalid(reason: &'static str) -> NativeCompileError {
    NativeCompileError::InvalidPlan { node: None, reason }
}
pub(in crate::native_artifact::program) fn symbol(
    name: &str,
) -> Result<String, NativeCompileError> {
    if name.is_empty()
        || name.len() > 64
        || !name
            .bytes()
            .enumerate()
            .all(|(i, b)| b == b'_' || b.is_ascii_alphabetic() || (i > 0 && b.is_ascii_digit()))
    {
        return Err(invalid("invalid checked compact module name"));
    }
    Ok(format!("mech_compact_{name}_v1"))
}
pub(in crate::native_artifact::program) struct Root {
    pub function: FuncId,
    pub heap_abi: bool,
    pub ports: Vec<(u32, usize, usize)>,
    pub input_words: usize,
    pub output_words: usize,
}

pub(in crate::native_artifact::program) struct CheckedDefinition {
    pub symbol: String,
    limits: NativeCompileLimits,
    admission: admission::Admission,
    pub(super) flow: super::flow::Flow,
    pub root: Option<Root>,
}
impl CheckedDefinition {
    pub fn new(
        plan: &Plan,
        symbol: &str,
        limits: NativeCompileLimits,
    ) -> Result<Self, NativeCompileError> {
        let (admission, flow) = admission::derive(plan)?;
        Ok(Self {
            symbol: symbol.to_owned(),
            limits,
            admission,
            flow,
            root: None,
        })
    }
    pub fn finish(
        &mut self,
        m: &mut PreparedObject,
        plan: &Plan,
        observation: Option<&mut serde_json::Value>,
    ) -> Result<Vec<u8>, NativeCompileError> {
        let root = self
            .root
            .take()
            .ok_or_else(|| invalid("missing typed compact root"))?;
        let a = &mut self.admission;
        if root.ports.len() != a.inputs.len() || root.output_words as u64 != a.output.kind.words() {
            return Err(invalid("compact public and physical ports disagree"));
        }
        let mut next = 0;
        for ((port, input), &(value, off, width)) in
            a.inputs.iter_mut().zip(plan.inputs()).zip(&root.ports)
        {
            if value != input.value().get() || width as u64 != port.kind.words() || off != next {
                return Err(invalid(
                    "compact semantic input does not match physical packet",
                ));
            }
            port.word_offset = off as u64;
            next = next
                .checked_add(width)
                .ok_or_else(|| invalid("compact packet overflow"))?;
        }
        if next != root.input_words || root.heap_abi != !a.append_sites.is_empty() {
            return Err(invalid("unsupported selected root ABI"));
        }
        let entry = adapter::define(m, &root, &a.inputs)?;
        let r = m.resource_totals(entry, &a.append_sites, observation)?;
        limit("stack_bytes", r.stack, self.limits.max_stack_bytes)?;
        limit("code_bytes", r.code, self.limits.max_code_bytes)?;
        let target = host_target_tag().ok_or(NativeCompileError::UnsupportedHost)?;
        let mut bytes = Vec::new();
        bytes.extend(contract::MAGIC);
        bytes.extend(contract::VERSION.to_le_bytes());
        bytes.extend(target);
        bytes.extend(invocation_abi::fingerprint(target));
        let n = a.inputs.len() as u64;
        let overhead = contract::wrapper_work(n, a.uses_heap())
            .ok_or_else(|| invalid("wrapper work overflow"))?;
        let fixed = resources::add(r.work, overhead)?;
        for word in [
            contract::BASELINE,
            contract::WORK_POLICY,
            u64::from(a.uses_heap()),
            n,
            next as u64,
            a.output.kind.words(),
            r.stack,
            fixed,
            a.append_sites.len() as u64,
            r.code,
        ] {
            bytes.extend(word.to_le_bytes())
        }
        for &CompactPort {
            kind,
            word_offset,
            shape,
        } in a.inputs.iter().chain([&a.output])
        {
            let dims = shape.map_or([0; 5], |s| {
                [
                    s.row_min,
                    s.row_max,
                    s.column_min,
                    s.column_max,
                    s.equal_extents as u64,
                ]
            });
            for word in [kind as u64, word_offset].into_iter().chain(dims) {
                bytes.extend(word.to_le_bytes())
            }
        }
        CompactContract::parse(&bytes)
            .map_err(|_| invalid("inconsistent compiled compact contract"))?;
        let record = adapter::record(m, &bytes, &contract::digest(&bytes), entry)?;
        m.export_record(record, &self.symbol);
        Ok(bytes)
    }
}
