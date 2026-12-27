//! Execute resolved Draft 16 primitives on Mech's managed resident GPU path.
//! The device sees only IEEE words. All language conversions and effects stay
//! at their original evaluation boundaries in the engine.

use crate::{
    GPU_EXECUTION_PLAN_VERSION, GpuBindingAccess, GpuExecutionBindingRole, GpuExecutionPlan,
    GpuPhysicalOutputPlan, GpuPlanBinding, GpuPlanInitialValues, GpuPlanKernelKind, GpuPlanLayout,
    GpuPlanOutput, GpuPlanScalar, ResidentGpuSession, WORKGROUP_SIZE,
};
use mech_engine::draft16::{FloatOp, FloatOutput, FloatSlice, NumericBackend};
use std::{cell::RefCell, collections::VecDeque};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Kernel {
    op: FloatOp,
    wide: bool,
    elements: u32,
}

impl Kernel {
    fn plan(self, left: &[u32], right: &[u32]) -> GpuExecutionPlan {
        let op = match self.op {
            FloatOp::Add => 0,
            FloatOp::Sub => 1,
            FloatOp::Mul => 2,
            FloatOp::Div => 3,
        };
        let words = left.len() as u64;
        let binding = |slot: u32, name: &str, data: Option<&[u32]>| GpuPlanBinding {
            binding: slot,
            name: name.into(),
            slot,
            elements: words,
            scalar: GpuPlanScalar::U32,
            initial_values: data.map(|v| GpuPlanInitialValues::U32(v.to_vec())),
            role: if data.is_some() {
                GpuExecutionBindingRole::Input
            } else {
                GpuExecutionBindingRole::Output
            },
            access: if data.is_some() {
                GpuBindingAccess::Read
            } else {
                GpuBindingAccess::ReadWrite
            },
        };
        GpuExecutionPlan {
            version: GPU_EXECUTION_PLAN_VERSION,
            kernel_kind: GpuPlanKernelKind::Elementwise,
            wgsl: format!(
                "const OP = {op}u;\nconst WIDE = {};\nconst WORKGROUP = {WORKGROUP_SIZE}u;\n{}",
                self.wide,
                include_str!("draft16_gpu/float.wgsl")
            ),
            workgroup_size: WORKGROUP_SIZE,
            dispatch_elements: self.elements,
            bindings: vec![
                binding(0, "left", Some(left)),
                binding(1, "right", Some(right)),
                binding(2, "result", None),
            ],
            outputs: vec![GpuPlanOutput {
                name: "result".into(),
                slot: 2,
                physical_output: 0,
                elements: words,
                elements_per_instance: words,
                dimensions: vec![words],
                sample_dimensions: vec![words],
                physical_layout: GpuPlanLayout::RowMajor,
            }],
            physical_outputs: vec![GpuPhysicalOutputPlan {
                id: 0,
                slot: 2,
                binding: Some(2),
                sample_elements: words,
                aliases: vec!["result".into()],
            }],
            states: vec![],
            constraints: vec![],
        }
    }
}

/// A small working set for alternating typed primitives. Bound both the
/// count and the combined per-operand payload. A larger dispatch may keep
/// one session, as before, but cannot retain other sessions alongside it.
const MAX_SESSIONS: usize = 4;
const OPERAND_CACHE_BYTES: u64 = 1024 * 1024;

impl Kernel {
    fn operand_bytes(self) -> u64 {
        u64::from(self.elements) * if self.wide { 8 } else { 4 }
    }
}

/// Reuse requires an identical operation, width and shape, and a completed
/// readback of the previous dispatch. Each use uploads both current operands.
pub struct GpuBackend {
    adapter: wgpu::Adapter,
    work: std::cell::Cell<(usize, std::time::Duration, std::time::Duration)>,
    cached: RefCell<VecDeque<(Kernel, ResidentGpuSession)>>,
    #[cfg(test)]
    preparations: std::cell::Cell<usize>,
}

impl GpuBackend {
    pub fn new() -> Result<Self, String> {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        }))
        .filter(|a| a.get_info().device_type != wgpu::DeviceType::Cpu)
        .ok_or("no hardware wgpu adapter is available")?;
        Ok(Self {
            adapter,
            cached: RefCell::default(),
            work: Default::default(),
            #[cfg(test)]
            preparations: std::cell::Cell::new(0),
        })
    }

    pub fn adapter_name(&self) -> String {
        let info = self.adapter.get_info();
        format!("{} ({:?})", info.name, info.backend)
    }

    fn dispatch(
        &self,
        key: Kernel,
        left: &[u32],
        right: &[u32],
        optimized: bool,
    ) -> Result<Vec<u32>, String> {
        if key.elements == 0 {
            return Ok(vec![]);
        }
        let bytes = std::mem::size_of_val(left) as u64;
        let limits = self.adapter.limits();
        if bytes > limits.max_buffer_size
            || bytes > u64::from(limits.max_storage_buffer_binding_size)
            || key.elements.div_ceil(WORKGROUP_SIZE) > limits.max_compute_workgroups_per_dimension
        {
            return Err("Draft 16 kernel exceeds GPU device limits".into());
        }
        // Take ownership during execution so no failed upload or dispatch
        // can leave a partially initialized session in the cache.
        let reusable = {
            let mut cache = self.cached.borrow_mut();
            if !optimized {
                cache.clear();
                None
            } else if let Some(index) = cache.iter().position(|(k, _)| *k == key) {
                cache.remove(index)
            } else {
                let mut total = bytes + cache.iter().map(|(k, _)| k.operand_bytes()).sum::<u64>();
                while cache.len() >= MAX_SESSIONS || total > OPERAND_CACHE_BYTES {
                    let Some((old, _)) = cache.pop_front() else {
                        break;
                    };
                    total -= old.operand_bytes();
                }
                None
            }
        };
        let mut session = if let Some((_, mut session)) = reusable {
            session
                .update_words("left", left)
                .map_err(|e| e.to_string())?;
            session
                .update_words("right", right)
                .map_err(|e| e.to_string())?;
            session
        } else {
            #[cfg(test)]
            self.preparations.set(self.preparations.get() + 1);
            pollster::block_on(ResidentGpuSession::prepare_on(
                &self.adapter,
                key.plan(left, right),
            ))
            .map_err(|e| e.to_string())?
        };
        let dispatch = session.dispatch_turns(1).map_err(|e| e.to_string())?;
        let start = std::time::Instant::now();
        let words = session
            .read_words()
            .map_err(|e| e.to_string())?
            .remove("result")
            .filter(|words| words.len() == left.len())
            .ok_or("invalid GPU result extent")?;
        let (n, d, r) = self.work.get();
        self.work.set((n + 1, d + dispatch, r + start.elapsed()));
        if optimized {
            self.cached.borrow_mut().push_back((key, session));
        }
        Ok(words)
    }
    fn binary<T: bytemuck::Pod + Default + PartialEq>(
        &self,
        op: FloatOp,
        left: &[T],
        right: &[T],
        finite: fn(T) -> bool,
        optimized: bool,
    ) -> Result<Vec<T>, String> {
        const {
            assert!(matches!(size_of::<T>(), 4 | 8));
        }
        if left.len() != right.len() {
            return Err("GPU shape mismatch".into());
        }
        // A device cache hit must respect this turn's host limits too.
        mech_engine::resident::admit_float_lanes::<T>(left.len())?;
        if left.iter().chain(right).any(|&v| !finite(v)) {
            return Err("non-finite floating input".into());
        }
        // Run the valid prefix so an earlier overflow remains the first
        // failure even when a later divisor is zero.
        let len = if op == FloatOp::Div {
            right
                .iter()
                .position(|&x| x == T::default())
                .unwrap_or(right.len())
        } else {
            right.len()
        };
        let key = Kernel {
            op,
            wide: size_of::<T>() == 8,
            elements: u32::try_from(len).map_err(|_| "GPU extent exceeds u32")?,
        };
        let words = self.dispatch(
            key,
            bytemuck::cast_slice(&left[..len]),
            bytemuck::cast_slice(&right[..len]),
            optimized,
        )?;
        // The device returns low words first. The u32 readback allocation
        // may lack f64 alignment so decode each lane without an aligned cast.
        let mut result = Vec::new();
        result
            .try_reserve_exact(len)
            .map_err(|_| "GPU result allocation failed")?;
        for bytes in bytemuck::cast_slice::<_, u8>(&words).chunks_exact(size_of::<T>()) {
            let value = bytemuck::pod_read_unaligned(bytes);
            if !finite(value) {
                return Err("floating overflow".into());
            }
            result.push(value);
        }
        if len != right.len() {
            return Err("division by zero".into());
        }
        Ok(result)
    }
}

impl NumericBackend for GpuBackend {
    fn device_work(&self) -> (usize, std::time::Duration, std::time::Duration) {
        self.work.get()
    }
    fn name(&self) -> &'static str {
        "gpu"
    }

    fn execute(
        &self,
        op: FloatOp,
        left: FloatSlice<'_>,
        right: FloatSlice<'_>,
        optimized: bool,
    ) -> Result<Option<FloatOutput>, String> {
        if cfg!(target_endian = "big") {
            return Ok(None);
        }
        Ok(Some(match (left, right) {
            (FloatSlice::F32(a), FloatSlice::F32(b)) => {
                FloatOutput::F32(self.binary(op, a, b, f32::is_finite, optimized)?)
            }
            (FloatSlice::F64(a), FloatSlice::F64(b)) => {
                FloatOutput::F64(self.binary(op, a, b, f64::is_finite, optimized)?)
            }
            _ => return Err("GPU operand widths must match after promotion".into()),
        }))
    }
}

#[cfg(test)]
mod tests;
