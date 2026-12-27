use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use mech_compute::{
    ComparisonOperation, ComputeKernel, ComputeProgram, FixedShape, FixedShapeConstraint,
    FixedShapeInputStorage, FixedShapeIr, FixedShapePublicationStorage, FixedShapeStateStorage,
    FixedShapeStoragePlan, LogicOperation, ScalarComputation, ScalarInstruction, ScalarOperand,
    ScalarPredicate, build_compute_region_interface, plan_compute_artifact,
    resolve_compute_slot_dimensions,
};
use mech_core::{
    CellSlotId, DimensionExpr, ExecutionTargetSet, FloatWidth, IntegrityConstraintId, NodeId,
    ResolvedSelectionMode, SchemaBody, SchemaId, ValueData, snapshot::SequenceView,
};
use mech_engine::{
    ArtifactSource, BindingDeclaration, ComputeRegionDeclaration, OperationReference,
    ProducerReference, ProgramArtifact, SlotRole,
};
use wide::{CmpEq, CmpGe, CmpGt, CmpLe, CmpLt, CmpNe, f32x4};

use super::{
    BinaryOperation, ElementwiseOperation, GpuAdmissionError, GpuDiagnostic, GpuDiagnosticCode,
    UnaryOperation, WORKGROUP_SIZE, display_operation, turn_required_nodes,
};

mod array_cpu;
pub use array_cpu::*;

#[cfg(feature = "jit")]
mod jit;
#[cfg(feature = "jit")]
pub use jit::*;
#[cfg(feature = "aot")]
pub(crate) mod aot;
#[cfg(feature = "aot")]
pub use aot::*;

const SIMD_LANES: usize = 4;
const FIXED_SHAPE_INTEGRITY_WORDS: usize = 2;
const MAX_STATIC_SELECTOR_ELEMENTS: usize = 65_536;
const MAX_STATIC_SELECTOR_SOURCE_STEPS: usize = 65_536;
const MAX_SCALAR_INSTRUCTIONS: u64 = 16_777_216;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScalarInstructionExpansion {
    pub existing: u64,
    pub selected_rows: u64,
    pub selected_columns: u64,
    pub instructions_per_element: u64,
    pub additional: u64,
    pub total: u64,
}

pub fn plan_scalar_instruction_expansion(
    existing: usize,
    selected_rows: usize,
    selected_columns: usize,
    instructions_per_element: usize,
) -> Result<ScalarInstructionExpansion, mech_core::MemoryPlanError> {
    let existing =
        u64::try_from(existing).map_err(|_| mech_core::MemoryPlanError::ArithmeticOverflow {
            field: "existing scalar instructions",
        })?;
    let selected_rows = u64::try_from(selected_rows).map_err(|_| {
        mech_core::MemoryPlanError::ArithmeticOverflow {
            field: "selected rows",
        }
    })?;
    let selected_columns = u64::try_from(selected_columns).map_err(|_| {
        mech_core::MemoryPlanError::ArithmeticOverflow {
            field: "selected columns",
        }
    })?;
    let instructions_per_element = u64::try_from(instructions_per_element).map_err(|_| {
        mech_core::MemoryPlanError::ArithmeticOverflow {
            field: "instructions per element",
        }
    })?;
    let additional = selected_rows
        .checked_mul(selected_columns)
        .and_then(|value| value.checked_mul(instructions_per_element))
        .ok_or(mech_core::MemoryPlanError::ArithmeticOverflow {
            field: "scalar instruction expansion",
        })?;
    let total =
        existing
            .checked_add(additional)
            .ok_or(mech_core::MemoryPlanError::ArithmeticOverflow {
                field: "scalar instruction total",
            })?;
    if total > MAX_SCALAR_INSTRUCTIONS {
        return Err(mech_core::MemoryPlanError::TargetLimitExceeded {
            violation: mech_core::MemoryBudgetViolation {
                owner: mech_core::MemoryObjectOwner::NodeScratch {
                    node: NodeId::new(0),
                    ordinal: 0,
                },
                dimension: mech_core::MemoryBudgetDimension::ScalarInstructions,
                required: total,
                limit: MAX_SCALAR_INSTRUCTIONS,
            },
        });
    }
    Ok(ScalarInstructionExpansion {
        existing,
        selected_rows,
        selected_columns,
        instructions_per_element,
        additional,
        total,
    })
}

fn sum_products_work(product_terms: usize) -> Result<usize, String> {
    product_terms
        .checked_add(1)
        .ok_or_else(|| "sum-products scalar instruction work overflow".to_owned())
}

fn evaluate_operand_simd(operand: ScalarOperand, registers: &[f32x4]) -> f32x4 {
    match operand {
        ScalarOperand::Register(register) => registers[register],
        ScalarOperand::Constant(value) => f32x4::splat(value),
    }
}

fn comparison_mask_simd(operation: ComparisonOperation, left: f32x4, right: f32x4) -> f32x4 {
    match operation {
        ComparisonOperation::Equal => left.cmp_eq(right),
        ComparisonOperation::NotEqual => left.cmp_ne(right),
        ComparisonOperation::Less => left.cmp_lt(right),
        ComparisonOperation::Greater => left.cmp_gt(right),
        ComparisonOperation::LessEqual => left.cmp_le(right),
        ComparisonOperation::GreaterEqual => left.cmp_ge(right),
    }
}

fn evaluate_scalar_computation_simd(computation: &ScalarComputation, registers: &[f32x4]) -> f32x4 {
    match computation {
        ScalarComputation::Copy(input) => evaluate_operand_simd(*input, registers),
        ScalarComputation::Negate(input) => -evaluate_operand_simd(*input, registers),
        ScalarComputation::Absolute(input) => evaluate_operand_simd(*input, registers).abs(),
        ScalarComputation::IsFinite(input) => evaluate_operand_simd(*input, registers)
            .is_finite()
            .blend(f32x4::ONE, f32x4::ZERO),
        ScalarComputation::Compare {
            operation,
            left,
            right,
        } => comparison_mask_simd(
            *operation,
            evaluate_operand_simd(*left, registers),
            evaluate_operand_simd(*right, registers),
        )
        .blend(f32x4::ONE, f32x4::ZERO),
        ScalarComputation::Logic { operation, inputs } => {
            let left = evaluate_operand_simd(inputs[0], registers).cmp_ne(f32x4::ZERO);
            let right = inputs
                .get(1)
                .map(|input| evaluate_operand_simd(*input, registers).cmp_ne(f32x4::ZERO));
            let mask = match operation {
                LogicOperation::And => left & right.unwrap(),
                LogicOperation::Or => left | right.unwrap(),
                LogicOperation::Xor => left ^ right.unwrap(),
                LogicOperation::Not => !left,
            };
            mask.blend(f32x4::ONE, f32x4::ZERO)
        }
        ScalarComputation::Elementwise { operation, inputs } => {
            let mut values = [f32x4::ZERO; 2];
            for (index, input) in inputs.iter().enumerate() {
                values[index] = evaluate_operand_simd(*input, registers);
            }
            match operation {
                ElementwiseOperation::Binary(operation) => match operation {
                    BinaryOperation::Add => values[0] + values[1],
                    BinaryOperation::Subtract => values[0] - values[1],
                    BinaryOperation::Multiply => values[0] * values[1],
                    BinaryOperation::Divide => values[0] / values[1],
                    BinaryOperation::Remainder => {
                        let left = values[0].to_array();
                        let right = values[1].to_array();
                        f32x4::from(core::array::from_fn(|lane| left[lane] % right[lane]))
                    }
                },
                ElementwiseOperation::Unary(operation) => match operation {
                    UnaryOperation::Sin => values[0].sin(),
                    UnaryOperation::Cos => values[0].cos(),
                    UnaryOperation::Sqrt => values[0].sqrt(),
                    UnaryOperation::Ceil => values[0].ceil(),
                },
                ElementwiseOperation::Atan2 => values[0].atan2(values[1]),
                ElementwiseOperation::Identity => values[0],
            }
        }
        ScalarComputation::SumProducts(terms) => {
            terms.iter().fold(f32x4::ZERO, |sum, (left, right)| {
                evaluate_operand_simd(*left, registers)
                    .mul_add(evaluate_operand_simd(*right, registers), sum)
            })
        }
    }
}

fn evaluate_predicate_simd_mask(predicate: &ScalarPredicate, registers: &[f32x4]) -> f32x4 {
    match predicate {
        ScalarPredicate::Value(value) => {
            evaluate_operand_simd(*value, registers).cmp_ne(f32x4::ZERO)
        }
        ScalarPredicate::IsFinite(value) => evaluate_operand_simd(*value, registers).is_finite(),
        ScalarPredicate::AbsoluteDifferenceWithin {
            left,
            right,
            tolerance,
        } => (evaluate_operand_simd(*left, registers) - evaluate_operand_simd(*right, registers))
            .abs()
            .cmp_le(evaluate_operand_simd(*tolerance, registers)),
        ScalarPredicate::Compare {
            operation,
            left,
            right,
        } => comparison_mask_simd(
            *operation,
            evaluate_operand_simd(*left, registers),
            evaluate_operand_simd(*right, registers),
        ),
        ScalarPredicate::All(inputs) => inputs.iter().fold(!f32x4::ZERO, |mask, input| {
            mask & evaluate_predicate_simd_mask(input, registers)
        }),
        ScalarPredicate::Logic { operation, inputs } => {
            let left = evaluate_predicate_simd_mask(&inputs[0], registers);
            let right = inputs
                .get(1)
                .map(|input| evaluate_predicate_simd_mask(input, registers));
            match operation {
                LogicOperation::And => left & right.unwrap(),
                LogicOperation::Or => left | right.unwrap(),
                LogicOperation::Xor => left ^ right.unwrap(),
                LogicOperation::Not => !left,
            }
        }
    }
}

fn scalar_operand_wgsl(operand: ScalarOperand) -> String {
    match operand {
        ScalarOperand::Register(register) => format!("r{register}"),
        ScalarOperand::Constant(value) => super::format_wgsl_f32(value),
    }
}

fn comparison_wgsl(operation: ComparisonOperation) -> &'static str {
    match operation {
        ComparisonOperation::Equal => "==",
        ComparisonOperation::NotEqual => "!=",
        ComparisonOperation::Less => "<",
        ComparisonOperation::Greater => ">",
        ComparisonOperation::LessEqual => "<=",
        ComparisonOperation::GreaterEqual => ">=",
    }
}

fn scalar_predicate_wgsl(predicate: &ScalarPredicate) -> String {
    match predicate {
        ScalarPredicate::Value(value) => format!("({} != 0.0)", scalar_operand_wgsl(*value)),
        ScalarPredicate::IsFinite(value) => {
            format!("(abs({}) <= 3.402823466e38)", scalar_operand_wgsl(*value))
        }
        ScalarPredicate::AbsoluteDifferenceWithin {
            left,
            right,
            tolerance,
        } => format!(
            "(abs(({}) - ({})) <= ({}))",
            scalar_operand_wgsl(*left),
            scalar_operand_wgsl(*right),
            scalar_operand_wgsl(*tolerance)
        ),
        ScalarPredicate::Compare {
            operation,
            left,
            right,
        } => format!(
            "(({}) {} ({}))",
            scalar_operand_wgsl(*left),
            comparison_wgsl(*operation),
            scalar_operand_wgsl(*right)
        ),
        ScalarPredicate::All(inputs) => format!(
            "({})",
            inputs
                .iter()
                .map(scalar_predicate_wgsl)
                .collect::<Vec<_>>()
                .join(" && ")
        ),
        ScalarPredicate::Logic { operation, inputs } => {
            let left = scalar_predicate_wgsl(&inputs[0]);
            match operation {
                LogicOperation::And => {
                    format!("({left} && {})", scalar_predicate_wgsl(&inputs[1]))
                }
                LogicOperation::Or => {
                    format!("({left} || {})", scalar_predicate_wgsl(&inputs[1]))
                }
                LogicOperation::Xor => {
                    format!("({left} != {})", scalar_predicate_wgsl(&inputs[1]))
                }
                LogicOperation::Not => format!("(!{left})"),
            }
        }
    }
}

fn scalar_computation_wgsl(computation: &ScalarComputation) -> String {
    match computation {
        ScalarComputation::Copy(input) => scalar_operand_wgsl(*input),
        ScalarComputation::Negate(input) => format!("-({})", scalar_operand_wgsl(*input)),
        ScalarComputation::Absolute(input) => format!("abs({})", scalar_operand_wgsl(*input)),
        ScalarComputation::IsFinite(input) => format!(
            "select(0.0, 1.0, abs({}) <= 3.402823466e38)",
            scalar_operand_wgsl(*input)
        ),
        ScalarComputation::Compare {
            operation,
            left,
            right,
        } => format!(
            "select(0.0, 1.0, ({}) {} ({}))",
            scalar_operand_wgsl(*left),
            comparison_wgsl(*operation),
            scalar_operand_wgsl(*right)
        ),
        ScalarComputation::Logic { operation, inputs } => {
            let left = format!("({} != 0.0)", scalar_operand_wgsl(inputs[0]));
            let condition = match operation {
                LogicOperation::And => {
                    format!("{left} && ({} != 0.0)", scalar_operand_wgsl(inputs[1]))
                }
                LogicOperation::Or => {
                    format!("{left} || ({} != 0.0)", scalar_operand_wgsl(inputs[1]))
                }
                LogicOperation::Xor => {
                    format!("{left} != ({} != 0.0)", scalar_operand_wgsl(inputs[1]))
                }
                LogicOperation::Not => format!("!{left}"),
            };
            format!("select(0.0, 1.0, {condition})")
        }
        ScalarComputation::Elementwise { operation, inputs } => {
            let inputs = inputs
                .iter()
                .map(|input| scalar_operand_wgsl(*input))
                .collect::<Vec<_>>();
            super::wgsl_elementwise_expression(*operation, &inputs)
        }
        ScalarComputation::SumProducts(terms) if terms.is_empty() => "0.0".to_owned(),
        ScalarComputation::SumProducts(terms) => terms
            .iter()
            .map(|(left, right)| {
                format!(
                    "({} * {})",
                    scalar_operand_wgsl(*left),
                    scalar_operand_wgsl(*right)
                )
            })
            .collect::<Vec<_>>()
            .join(" + "),
    }
}

fn collect_operand_register(operand: ScalarOperand, registers: &mut BTreeSet<usize>) {
    if let ScalarOperand::Register(register) = operand {
        registers.insert(register);
    }
}

fn compile_scalar_predicate(
    operand: ScalarOperand,
    producers: &BTreeMap<usize, &ScalarComputation>,
) -> ScalarPredicate {
    let ScalarOperand::Register(register) = operand else {
        return ScalarPredicate::Value(operand);
    };
    match producers.get(&register).copied() {
        Some(ScalarComputation::Copy(input)) => compile_scalar_predicate(*input, producers),
        Some(ScalarComputation::IsFinite(input)) => ScalarPredicate::IsFinite(*input),
        Some(ScalarComputation::Compare {
            operation,
            left,
            right,
        }) => compile_comparison_predicate(*operation, *left, *right, producers),
        Some(ScalarComputation::Logic { operation, inputs }) => {
            let inputs = inputs
                .iter()
                .map(|input| compile_scalar_predicate(*input, producers))
                .collect::<Vec<_>>();
            if *operation == LogicOperation::And {
                ScalarPredicate::All(flatten_all(inputs))
            } else {
                ScalarPredicate::Logic {
                    operation: *operation,
                    inputs,
                }
            }
        }
        _ => ScalarPredicate::Value(operand),
    }
}

fn flatten_all(inputs: Vec<ScalarPredicate>) -> Vec<ScalarPredicate> {
    inputs
        .into_iter()
        .flat_map(|input| match input {
            ScalarPredicate::All(nested) => nested,
            input => vec![input],
        })
        .collect()
}

fn compile_comparison_predicate(
    operation: ComparisonOperation,
    left: ScalarOperand,
    right: ScalarOperand,
    producers: &BTreeMap<usize, &ScalarComputation>,
) -> ScalarPredicate {
    if operation == ComparisonOperation::LessEqual
        && let ScalarOperand::Register(absolute_register) = left
        && let Some(ScalarComputation::Absolute(ScalarOperand::Register(difference_register))) =
            producers.get(&absolute_register).copied()
        && let Some(ScalarComputation::Elementwise {
            operation: ElementwiseOperation::Binary(BinaryOperation::Subtract),
            inputs,
        }) = producers.get(difference_register).copied()
        && inputs.len() == 2
    {
        return ScalarPredicate::AbsoluteDifferenceWithin {
            left: inputs[0],
            right: inputs[1],
            tolerance: right,
        };
    }
    ScalarPredicate::Compare {
        operation,
        left,
        right,
    }
}

fn prune_dead_instructions(
    instructions: Vec<ScalarInstruction>,
    states: &BTreeMap<CellSlotId, PendingState>,
    constraints: &[BatchedConstraint],
    publications: &[FixedShapePublicationStorage],
) -> Vec<ScalarInstruction> {
    let mut live = BTreeSet::new();
    for state in states.values() {
        if let Some(update) = &state.update {
            for source in update {
                collect_operand_register(*source, &mut live);
            }
        }
    }
    for constraint in constraints {
        constraint.predicate.collect_registers(&mut live);
    }
    for publication in publications {
        for source in &publication.value {
            collect_operand_register(*source, &mut live);
        }
    }

    let mut retained = Vec::with_capacity(instructions.len());
    for instruction in instructions.into_iter().rev() {
        if live.contains(&instruction.output) {
            instruction.computation.collect_registers(&mut live);
            retained.push(instruction);
        }
    }
    retained.reverse();
    retained
}

#[derive(Clone, Debug)]
struct BatchedInput {
    slot: CellSlotId,
    name: String,
    shape: FixedShape,
    binding: u32,
}

#[derive(Clone, Debug)]
struct BatchedState {
    /// Only recurrence state is loaded into the turn registers. Derived
    /// publications share transactional double buffering, not recurrence reads.
    recurrence: bool,
    slot: CellSlotId,
    shape: FixedShape,
    initializer: Vec<f32>,
    update: Vec<ScalarOperand>,
    read_binding: Option<u32>,
    write_binding: u32,
}

#[derive(Clone, Debug)]
struct BatchedConstraint {
    id: IntegrityConstraintId,
    name: Box<str>,
    predicate: ScalarPredicate,
}

/// A generic fixed-shape numeric artifact scalarized once and mapped over an
/// outer batch. Each GPU invocation executes one complete source program.
#[derive(Clone, Debug)]
pub struct FixedShapeKernel {
    instances: u32,
    compute: ComputeProgram,
    register_offsets: BTreeMap<CellSlotId, usize>,
    inputs: Vec<BatchedInput>,
    states: Vec<BatchedState>,
    constraints: Vec<BatchedConstraint>,
    concrete_cases: Box<[ConcreteGpuExecutionCase]>,
    wgsl: String,
}

/// One concrete operation specialization that completed GPU binding and
/// lowering. Cases appear only after the full batch compiler succeeds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConcreteGpuExecutionCase {
    pub node: NodeId,
    pub operation: OperationReference,
    pub input_schemas: Box<[SchemaId]>,
    pub output_schema: SchemaId,
    pub targets: ExecutionTargetSet,
}

/// One immutable browser/native storage binding for a fixed-shape input after
/// scalar or per-lane source values have been expanded to the physical batch.
#[derive(Clone, Debug, PartialEq)]
pub struct FixedShapeInputBuffer {
    pub slot: CellSlotId,
    pub name: String,
    pub binding: u32,
    pub elements: usize,
    pub initial_values: Vec<f32>,
}

/// Ping-pong storage metadata for one resident fixed-shape state. The physical
/// buffer is lane-contiguous, so one sampled lane can later be copied without
/// materializing the rest of the batch on the CPU.
#[derive(Clone, Debug, PartialEq)]
pub struct FixedShapeStateBuffer {
    pub slot: CellSlotId,
    /// Publication storage retains two physical buffers, but only recurrence
    /// state exposes the current buffer to the shader.
    pub read_binding: Option<u32>,
    pub write_binding: u32,
    pub elements_per_instance: usize,
    pub elements: usize,
    pub initial_values: Vec<f32>,
}

/// Optional two-word atomic fault buffer used by checked fixed-shape kernels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FixedShapeIntegrityBuffer {
    pub binding: u32,
    pub words: usize,
}

/// Bounded fault evidence for one rejected candidate. Sessions retain only the
/// latest record plus a total count, never an append-only transaction log.
#[derive(Clone, Debug, PartialEq)]
pub struct BatchedIntegrityFault {
    pub attempted_turn: u64,
    pub instance: u32,
    pub constraint: IntegrityConstraintId,
    pub constraint_name: Box<str>,
}

#[derive(Debug, Default)]
struct BatchedFaultRecorder {
    attempted_turns: u64,
    fault_count: u64,
    last_fault: Option<BatchedIntegrityFault>,
}

impl BatchedFaultRecorder {
    fn next_turn(&mut self) -> u64 {
        self.attempted_turns = self.attempted_turns.saturating_add(1);
        self.attempted_turns
    }

    fn record(&mut self, fault: BatchedIntegrityFault) -> BatchedExecutionError {
        self.fault_count = self.fault_count.saturating_add(1);
        self.last_fault = Some(fault.clone());
        BatchedExecutionError::Integrity(fault)
    }

    const fn attempted_turns(&self) -> u64 {
        self.attempted_turns
    }
}

#[derive(Debug)]
pub struct BatchedCpuSession {
    program: Arc<FixedShapeKernel>,
    inputs: BTreeMap<CellSlotId, Vec<f32>>,
    state: BTreeMap<CellSlotId, Vec<f32>>,
    next_state: BTreeMap<CellSlotId, Vec<f32>>,
    registers: Vec<f32>,
    faults: BatchedFaultRecorder,
}

#[derive(Debug)]
pub struct BatchedSimdCpuSession {
    program: Arc<FixedShapeKernel>,
    inputs: BTreeMap<CellSlotId, Vec<f32>>,
    state: BTreeMap<CellSlotId, Vec<f32>>,
    next_state: BTreeMap<CellSlotId, Vec<f32>>,
    registers: Vec<f32x4>,
    faults: BatchedFaultRecorder,
}

impl super::ComputeLowerer {
    /// Scalarizes generic fixed-shape f32 math and matrix operations, then maps
    /// the resulting kernel over `instances` independent program states.
    ///
    /// Prefer [`Self::compile_broadcast`] for source-driven activation. This
    /// count-taking entry point remains only for callers that have not moved
    /// their batch extent into actual input values yet.
    pub fn compile_batched(
        &self,
        artifact: &ProgramArtifact,
        instances: u32,
    ) -> Result<FixedShapeKernel, GpuAdmissionError> {
        BatchCompiler::new(artifact, instances).compile()
    }

    /// Compiles one fixed-shape source program and derives its outer broadcast
    /// extent from the supplied input arrays.
    ///
    /// Every required input contains either one source value (broadcast to all
    /// lanes) or one value per lane. Non-singleton extents must agree. The
    /// artifact remains one EKF-sized graph regardless of the number of lanes.
    /// Fixed-shape matrix components use Mech's column-major runtime order;
    /// artifact matrix constants are converted from canonical row-major order
    /// once during lowering, never in the steady-state turn loop.
    pub fn compile_broadcast(
        &self,
        artifact: &ProgramArtifact,
        inputs: &BTreeMap<String, Vec<f32>>,
    ) -> Result<FixedShapeKernel, GpuAdmissionError> {
        self.compile_broadcast_for_regions(artifact, artifact.compute_regions(), inputs)
    }

    /// Admits one named compute region and derives its outer extent from the
    /// region's activation arrays.
    fn compile_broadcast_for_regions(
        &self,
        artifact: &ProgramArtifact,
        regions: &[ComputeRegionDeclaration],
        inputs: &BTreeMap<String, Vec<f32>>,
    ) -> Result<FixedShapeKernel, GpuAdmissionError> {
        let plan = self.plan(artifact);
        let mut diagnostics = plan
            .violations
            .iter()
            .map(|violation| GpuDiagnostic {
                code: GpuDiagnosticCode::PlacementConstraintUnsatisfied,
                node: violation.node,
                operation: None,
                detail: format!("region `{}`: {}", violation.region, violation.reason),
            })
            .collect::<Vec<_>>();
        if regions.len() != 1 {
            diagnostics.push(GpuDiagnostic {
                code: GpuDiagnosticCode::PlacementConstraintUnsatisfied,
                node: None,
                operation: None,
                detail: format!(
                    "source-driven broadcast requires exactly one compute region, found {}",
                    regions.len()
                ),
            });
        }
        if !diagnostics.is_empty() {
            return Err(GpuAdmissionError { diagnostics });
        }
        let instances = infer_broadcast_instances(artifact, inputs)?;
        BatchCompiler::new(artifact, instances).compile()
    }
}

impl FixedShapeKernel {
    pub fn from_compute_program(program: &ComputeProgram) -> Result<Self, GpuAdmissionError> {
        let Some(storage) = program.fixed_shape_storage() else {
            return Err(fixed_shape_program_error(
                "fixed-shape program has no resident storage plan",
            ));
        };
        if !matches!(program.kernel(), ComputeKernel::FixedShape(_)) {
            return Err(fixed_shape_program_error(
                "resident fixed-shape storage requires a fixed-shape kernel",
            ));
        }
        let retained_slots = storage
            .states
            .iter()
            .map(|state| state.slot)
            .chain(
                storage
                    .publications
                    .iter()
                    .map(|publication| publication.slot),
            )
            .chain(storage.inputs.iter().map(|input| input.slot))
            .collect::<BTreeSet<_>>();
        if program
            .interface()
            .outputs
            .iter()
            .any(|output| !retained_slots.contains(&output.slot))
        {
            return Err(fixed_shape_program_error(
                "fixed-shape output has no publication storage",
            ));
        }
        if retained_slots.len()
            != storage.states.len() + storage.publications.len() + storage.inputs.len()
        {
            return Err(fixed_shape_program_error(
                "fixed-shape retained storage slots overlap",
            ));
        }

        let mut binding = 0_u32;
        let inputs = storage
            .inputs
            .iter()
            .map(|input| {
                let physical = BatchedInput {
                    slot: input.slot,
                    name: input.name.to_string(),
                    shape: input.shape,
                    binding,
                };
                binding += 1;
                physical
            })
            .collect::<Vec<_>>();
        let mut states = storage
            .states
            .iter()
            .map(|state| {
                let physical = BatchedState {
                    recurrence: true,
                    slot: state.slot,
                    shape: state.shape,
                    initializer: state.initializer.to_vec(),
                    update: state.update.to_vec(),
                    read_binding: Some(binding),
                    write_binding: binding + 1,
                };
                binding += 2;
                physical
            })
            .collect::<Vec<_>>();
        for publication in &storage.publications {
            if publication.value.len() != publication.shape.elements() {
                return Err(fixed_shape_program_error(
                    "publication extent differs from its value",
                ));
            }
            states.push(BatchedState {
                recurrence: false,
                slot: publication.slot,
                shape: publication.shape,
                initializer: vec![0.0; publication.shape.elements()],
                update: publication.value.to_vec(),
                read_binding: None,
                write_binding: binding,
            });
            binding += 1;
        }
        let constraints = storage
            .constraints
            .iter()
            .map(|constraint| BatchedConstraint {
                id: constraint.id,
                name: constraint.name.clone(),
                predicate: constraint.predicate.clone(),
            })
            .collect::<Vec<_>>();
        let ComputeKernel::FixedShape(ir) = program.kernel() else {
            unreachable!("kernel kind was checked above")
        };
        let wgsl = generate_wgsl(
            storage.instances,
            &storage.register_offsets,
            &ir.instructions,
            &inputs,
            &states,
            &constraints,
        );
        Ok(Self {
            instances: storage.instances,
            compute: program.clone(),
            register_offsets: storage.register_offsets.clone(),
            inputs,
            states,
            constraints,
            concrete_cases: Box::new([]),
            wgsl,
        })
    }

    pub fn compute_program(&self) -> &ComputeProgram {
        &self.compute
    }

    pub fn concrete_execution_cases(&self) -> &[ConcreteGpuExecutionCase] {
        &self.concrete_cases
    }

    fn fixed_ir(&self) -> &FixedShapeIr {
        let ComputeKernel::FixedShape(ir) = self.compute.kernel() else {
            unreachable!("fixed-shape batch contains an elementwise kernel")
        };
        ir
    }

    pub const fn instances(&self) -> u32 {
        self.instances
    }

    pub const fn workgroup_count(&self) -> u32 {
        self.instances.div_ceil(WORKGROUP_SIZE)
    }

    pub fn wgsl(&self) -> &str {
        &self.wgsl
    }

    pub fn inputs(&self) -> impl Iterator<Item = (&str, usize)> {
        self.inputs
            .iter()
            .map(|input| (input.name.as_str(), input.shape.elements()))
    }

    pub fn state_layout(&self) -> impl Iterator<Item = (CellSlotId, usize)> + '_ {
        self.states
            .iter()
            .map(|state| (state.slot, state.shape.elements()))
    }

    /// Materializes the backend-neutral physical input plan used by both the
    /// native wgpu session and the browser WebGPU bridge.
    pub fn physical_inputs(
        &self,
        provided: &BTreeMap<String, Vec<f32>>,
    ) -> Result<Vec<FixedShapeInputBuffer>, BatchedExecutionError> {
        self.inputs
            .iter()
            .map(|input| {
                let values = provided
                    .get(&input.name)
                    .ok_or_else(|| BatchedExecutionError::MissingInput(input.name.clone()))?;
                let initial_values = self.expand_input(input, values)?;
                Ok(FixedShapeInputBuffer {
                    slot: input.slot,
                    name: input.name.clone(),
                    binding: input.binding,
                    elements: initial_values.len(),
                    initial_values,
                })
            })
            .collect()
    }

    /// Materializes the initial ping-pong state plan without selecting a GPU
    /// API. Each instance owns one contiguous fixed-shape value.
    pub fn physical_states(&self) -> Vec<FixedShapeStateBuffer> {
        self.states
            .iter()
            .map(|state| {
                let elements_per_instance = state.shape.elements();
                let initial_values = state
                    .initializer
                    .iter()
                    .copied()
                    .cycle()
                    .take(elements_per_instance * self.instances as usize)
                    .collect::<Vec<_>>();
                FixedShapeStateBuffer {
                    slot: state.slot,
                    read_binding: state.read_binding,
                    write_binding: state.write_binding,
                    elements_per_instance,
                    elements: initial_values.len(),
                    initial_values,
                }
            })
            .collect()
    }

    pub fn integrity_buffer(&self) -> Option<FixedShapeIntegrityBuffer> {
        (!self.constraints.is_empty()).then_some(FixedShapeIntegrityBuffer {
            binding: shader_binding_count(&self.inputs, &self.states),
            words: FIXED_SHAPE_INTEGRITY_WORDS,
        })
    }

    pub fn integrity_constraints(&self) -> impl Iterator<Item = IntegrityConstraintId> + '_ {
        self.constraints.iter().map(|constraint| constraint.id)
    }

    pub fn named_integrity_constraints(
        &self,
    ) -> impl Iterator<Item = (IntegrityConstraintId, &str)> + '_ {
        self.constraints
            .iter()
            .map(|constraint| (constraint.id, constraint.name.as_ref()))
    }

    pub fn prepare_cpu(
        &self,
        inputs: &BTreeMap<String, Vec<f32>>,
    ) -> Result<BatchedCpuSession, BatchedExecutionError> {
        let inputs = self.expand_inputs(inputs)?;
        let state = self.initial_state();
        let next_state = state
            .iter()
            .map(|(slot, values)| (*slot, vec![0.0; values.len()]))
            .collect();
        Ok(BatchedCpuSession {
            program: Arc::new(self.clone()),
            inputs,
            state,
            next_state,
            registers: vec![0.0; self.fixed_ir().register_count],
            faults: BatchedFaultRecorder::default(),
        })
    }

    /// Prepares a four-lane `f32` CPU executor for the same scalarized region
    /// used by the scalar CPU and GPU backends.
    pub fn prepare_simd_cpu(
        &self,
        inputs: &BTreeMap<String, Vec<f32>>,
    ) -> Result<BatchedSimdCpuSession, BatchedExecutionError> {
        let inputs = self.expand_inputs(inputs)?;
        let state = self.initial_state();
        let next_state = state
            .iter()
            .map(|(slot, values)| (*slot, vec![0.0; values.len()]))
            .collect();
        Ok(BatchedSimdCpuSession {
            program: Arc::new(self.clone()),
            inputs,
            state,
            next_state,
            registers: vec![f32x4::ZERO; self.fixed_ir().register_count],
            faults: BatchedFaultRecorder::default(),
        })
    }

    pub const fn simd_lanes(&self) -> usize {
        SIMD_LANES
    }

    fn expand_inputs(
        &self,
        provided: &BTreeMap<String, Vec<f32>>,
    ) -> Result<BTreeMap<CellSlotId, Vec<f32>>, BatchedExecutionError> {
        self.inputs
            .iter()
            .map(|input| {
                let values = provided
                    .get(&input.name)
                    .ok_or_else(|| BatchedExecutionError::MissingInput(input.name.clone()))?;
                let expanded = self.expand_input(input, values)?;
                Ok((input.slot, expanded))
            })
            .collect()
    }

    fn expand_input(
        &self,
        input: &BatchedInput,
        values: &[f32],
    ) -> Result<Vec<f32>, BatchedExecutionError> {
        let elements = input.shape.elements();
        let batch_elements = elements * self.instances as usize;
        if values.len() == elements {
            Ok(values
                .iter()
                .copied()
                .cycle()
                .take(batch_elements)
                .collect())
        } else if values.len() == batch_elements {
            Ok(values.to_vec())
        } else {
            Err(BatchedExecutionError::InputLength {
                name: input.name.clone(),
                expected_single: elements,
                expected_batch: batch_elements,
                actual: values.len(),
            })
        }
    }

    fn initial_state(&self) -> BTreeMap<CellSlotId, Vec<f32>> {
        self.states
            .iter()
            .map(|state| {
                let values = state
                    .initializer
                    .iter()
                    .copied()
                    .cycle()
                    .take(state.shape.elements() * self.instances as usize)
                    .collect();
                (state.slot, values)
            })
            .collect()
    }

    fn failed_constraint(
        &self,
        registers: &[f32],
        attempted_turn: u64,
        instance: u32,
    ) -> Option<BatchedIntegrityFault> {
        self.constraints.iter().find_map(|constraint| {
            (!constraint.predicate.evaluate(registers)).then_some(BatchedIntegrityFault {
                attempted_turn,
                instance,
                constraint: constraint.id,
                constraint_name: constraint.name.clone(),
            })
        })
    }

    #[cfg(feature = "jit")]
    fn failed_packed_constraint(
        &self,
        packed: u64,
        attempted_turn: u64,
    ) -> Option<BatchedIntegrityFault> {
        let code = (packed & 0xff) as usize;
        (code != 0).then(|| {
            let constraint = &self.constraints[code - 1];
            BatchedIntegrityFault {
                attempted_turn,
                instance: (packed >> 8) as u32,
                constraint: constraint.id,
                constraint_name: constraint.name.clone(),
            }
        })
    }
}

impl BatchedCpuSession {
    pub fn update_inputs(
        &mut self,
        updates: &BTreeMap<String, Vec<f32>>,
    ) -> Result<(), BatchedExecutionError> {
        for (name, values) in updates {
            let input = self
                .program
                .inputs
                .iter()
                .find(|input| input.name == *name)
                .ok_or_else(|| BatchedExecutionError::MissingInput(name.clone()))?;
            self.inputs
                .insert(input.slot, self.program.expand_input(input, values)?);
        }
        Ok(())
    }

    pub fn dispatch_turns(&mut self, turns: u32) -> Result<(), BatchedExecutionError> {
        if turns == 0 {
            return Err(BatchedExecutionError::ZeroTurns);
        }
        for _ in 0..turns {
            let attempted_turn = self.faults.next_turn();
            for instance in 0..self.program.instances as usize {
                for input in &self.program.inputs {
                    let offset = self.program.register_offsets[&input.slot];
                    let elements = input.shape.elements();
                    let values = &self.inputs[&input.slot];
                    self.registers[offset..offset + elements]
                        .copy_from_slice(&values[instance * elements..(instance + 1) * elements]);
                }
                for state in self.program.states.iter().filter(|state| state.recurrence) {
                    let offset = self.program.register_offsets[&state.slot];
                    let elements = state.shape.elements();
                    let values = &self.state[&state.slot];
                    self.registers[offset..offset + elements]
                        .copy_from_slice(&values[instance * elements..(instance + 1) * elements]);
                }
                for instruction in &self.program.fixed_ir().instructions {
                    self.registers[instruction.output] =
                        instruction.computation.evaluate(&self.registers);
                }
                if let Some(fault) =
                    self.program
                        .failed_constraint(&self.registers, attempted_turn, instance as u32)
                {
                    return Err(self.faults.record(fault));
                }
                for state in &self.program.states {
                    let elements = state.shape.elements();
                    let destination = self.next_state.get_mut(&state.slot).unwrap();
                    for (component, source) in state.update.iter().enumerate() {
                        destination[instance * elements + component] =
                            source.evaluate(&self.registers);
                    }
                }
            }
            std::mem::swap(&mut self.state, &mut self.next_state);
        }
        Ok(())
    }

    pub fn state(&self) -> &BTreeMap<CellSlotId, Vec<f32>> {
        &self.state
    }

    /// Current supplied inputs, independent of committed turn results.
    pub fn input_values(&self) -> &BTreeMap<CellSlotId, Vec<f32>> {
        &self.inputs
    }

    pub const fn fault_count(&self) -> u64 {
        self.faults.fault_count
    }

    pub const fn attempted_turns(&self) -> u64 {
        self.faults.attempted_turns()
    }

    pub fn last_fault(&self) -> Option<&BatchedIntegrityFault> {
        self.faults.last_fault.as_ref()
    }
}

impl BatchedSimdCpuSession {
    pub fn update_inputs(
        &mut self,
        updates: &BTreeMap<String, Vec<f32>>,
    ) -> Result<(), BatchedExecutionError> {
        for (name, values) in updates {
            let input = self
                .program
                .inputs
                .iter()
                .find(|input| input.name == *name)
                .ok_or_else(|| BatchedExecutionError::MissingInput(name.clone()))?;
            self.inputs
                .insert(input.slot, self.program.expand_input(input, values)?);
        }
        Ok(())
    }

    pub fn dispatch_turns(&mut self, turns: u32) -> Result<(), BatchedExecutionError> {
        if turns == 0 {
            return Err(BatchedExecutionError::ZeroTurns);
        }
        let instances = self.program.instances as usize;
        for _ in 0..turns {
            let attempted_turn = self.faults.next_turn();
            for first_instance in (0..instances).step_by(SIMD_LANES) {
                for input in &self.program.inputs {
                    let offset = self.program.register_offsets[&input.slot];
                    let elements = input.shape.elements();
                    let values = &self.inputs[&input.slot];
                    for component in 0..elements {
                        self.registers[offset + component] =
                            gather_simd(values, first_instance, instances, elements, component);
                    }
                }
                for state in self.program.states.iter().filter(|state| state.recurrence) {
                    let offset = self.program.register_offsets[&state.slot];
                    let elements = state.shape.elements();
                    let values = &self.state[&state.slot];
                    for component in 0..elements {
                        self.registers[offset + component] =
                            gather_simd(values, first_instance, instances, elements, component);
                    }
                }
                for instruction in &self.program.fixed_ir().instructions {
                    self.registers[instruction.output] =
                        evaluate_scalar_computation_simd(&instruction.computation, &self.registers);
                }
                for constraint in &self.program.constraints {
                    let valid_mask =
                        evaluate_predicate_simd_mask(&constraint.predicate, &self.registers);
                    let active_lanes = (instances - first_instance).min(SIMD_LANES);
                    let active_mask = (1_u32 << active_lanes) - 1;
                    let failed_lanes = (!valid_mask).move_mask() as u32 & active_mask;
                    if failed_lanes != 0 {
                        let lane = failed_lanes.trailing_zeros() as usize;
                        return Err(self.faults.record(BatchedIntegrityFault {
                            attempted_turn,
                            instance: (first_instance + lane) as u32,
                            constraint: constraint.id,
                            constraint_name: constraint.name.clone(),
                        }));
                    }
                }
                for state in &self.program.states {
                    let elements = state.shape.elements();
                    let destination = self.next_state.get_mut(&state.slot).unwrap();
                    for (component, source) in state.update.iter().enumerate() {
                        let lanes = evaluate_operand_simd(*source, &self.registers).to_array();
                        for (lane, value) in lanes.into_iter().enumerate() {
                            let instance = first_instance + lane;
                            if instance < instances {
                                destination[instance * elements + component] = value;
                            }
                        }
                    }
                }
            }
            std::mem::swap(&mut self.state, &mut self.next_state);
        }
        Ok(())
    }

    pub fn state(&self) -> &BTreeMap<CellSlotId, Vec<f32>> {
        &self.state
    }

    /// Current supplied inputs, independent of committed turn results.
    pub fn input_values(&self) -> &BTreeMap<CellSlotId, Vec<f32>> {
        &self.inputs
    }

    pub const fn fault_count(&self) -> u64 {
        self.faults.fault_count
    }

    pub const fn attempted_turns(&self) -> u64 {
        self.faults.attempted_turns()
    }

    pub fn last_fault(&self) -> Option<&BatchedIntegrityFault> {
        self.faults.last_fault.as_ref()
    }
}

fn gather_simd(
    values: &[f32],
    first_instance: usize,
    instances: usize,
    elements: usize,
    component: usize,
) -> f32x4 {
    let mut lanes = [0.0; SIMD_LANES];
    for (lane, value) in lanes.iter_mut().enumerate() {
        let instance = first_instance + lane;
        if instance < instances {
            *value = values[instance * elements + component];
        }
    }
    f32x4::new(lanes)
}

#[derive(Clone, Debug, PartialEq)]
pub enum BatchedExecutionError {
    ZeroTurns,
    MissingInput(String),
    InputLength {
        name: String,
        expected_single: usize,
        expected_batch: usize,
        actual: usize,
    },
    IntegrityConfiguration(String),
    Integrity(BatchedIntegrityFault),
    Native(String),
}

impl std::fmt::Display for BatchedExecutionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for BatchedExecutionError {}

fn infer_broadcast_instances(
    artifact: &ProgramArtifact,
    inputs: &BTreeMap<String, Vec<f32>>,
) -> Result<u32, GpuAdmissionError> {
    let resolved_dimensions = resolve_compute_slot_dimensions(artifact);
    let required_slots = required_fixed_shape_input_slots(artifact);
    let slots = artifact
        .slots()
        .iter()
        .map(|slot| (slot.slot, slot.schema))
        .collect::<BTreeMap<_, _>>();
    let mut diagnostics = Vec::new();
    let mut batch = None::<usize>;

    for input in artifact
        .inputs()
        .iter()
        .filter(|input| required_slots.contains(&input.slot))
    {
        let source_name = mech_engine::decode_source_input_name(&input.name)
            .unwrap_or_else(|| input.name.clone());
        let Some(values) = inputs.get(&source_name) else {
            diagnostics.push(GpuDiagnostic {
                code: GpuDiagnosticCode::ShapeMismatch,
                node: None,
                operation: None,
                detail: format!(
                    "broadcast activation is missing required input `{}`",
                    input.name
                ),
            });
            continue;
        };
        let Some(schema) = slots.get(&input.slot) else {
            diagnostics.push(GpuDiagnostic {
                code: GpuDiagnosticCode::ArtifactMalformed,
                node: None,
                operation: None,
                detail: format!("input `{}` refers to an unknown slot", input.name),
            });
            continue;
        };
        let elements = match resolved_dimensions
            .get(&input.slot)
            .map(|dimensions| fixed_shape_with_dimensions(artifact, *schema, dimensions))
            .unwrap_or_else(|| fixed_shape(artifact, *schema))
        {
            Ok(shape) => shape.elements(),
            Err(detail) => {
                diagnostics.push(GpuDiagnostic {
                    code: GpuDiagnosticCode::SchemaUnsupported,
                    node: None,
                    operation: None,
                    detail: format!("input `{}`: {detail}", input.name),
                });
                continue;
            }
        };
        if elements == 0 {
            diagnostics.push(GpuDiagnostic {
                code: GpuDiagnosticCode::ShapeMismatch,
                node: None,
                operation: None,
                detail: format!("input `{}` has a zero-sized inner shape", input.name),
            });
            continue;
        }
        if values.is_empty() || values.len() % elements != 0 {
            diagnostics.push(GpuDiagnostic {
                code: GpuDiagnosticCode::ShapeMismatch,
                node: None,
                operation: None,
                detail: format!(
                    "input `{}` has {} element(s); one broadcast item requires {elements}",
                    input.name,
                    values.len()
                ),
            });
            continue;
        }
        let extent = values.len() / elements;
        if extent == 1 {
            continue;
        }
        match batch {
            None => batch = Some(extent),
            Some(expected) if expected == extent => {}
            Some(expected) => diagnostics.push(GpuDiagnostic {
                code: GpuDiagnosticCode::ShapeMismatch,
                node: None,
                operation: None,
                detail: format!(
                    "input `{}` has broadcast extent {extent}, expected 1 or {expected}",
                    input.name
                ),
            }),
        }
    }

    if !diagnostics.is_empty() {
        return Err(GpuAdmissionError { diagnostics });
    }
    let instances = batch.unwrap_or(1);
    u32::try_from(instances).map_err(|_| GpuAdmissionError {
        diagnostics: vec![GpuDiagnostic {
            code: GpuDiagnosticCode::ShapeMismatch,
            node: None,
            operation: None,
            detail: format!("broadcast extent {instances} exceeds the u32 executor limit"),
        }],
    })
}

fn required_fixed_shape_input_slots(artifact: &ProgramArtifact) -> BTreeSet<CellSlotId> {
    let required = turn_required_nodes(artifact);
    let mut slots = required
        .iter()
        .flat_map(|node| artifact.nodes()[node.get() as usize].input_bindings.clone())
        .filter_map(|binding| match artifact.bindings().get(binding as usize) {
            Some(BindingDeclaration::Input {
                source: ArtifactSource::Slot(slot),
                ..
            }) => Some(*slot),
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    let declared_inputs = artifact
        .inputs()
        .iter()
        .map(|input| input.slot)
        .collect::<BTreeSet<_>>();
    slots.extend(artifact.outputs().iter().filter_map(|output| {
        let slot = physical_publication_slot(artifact, output.source)?;
        declared_inputs.contains(&slot).then_some(slot)
    }));
    slots
}

fn physical_publication_slot(artifact: &ProgramArtifact, slot: CellSlotId) -> Option<CellSlotId> {
    match artifact.slots().get(slot.get() as usize)?.producer {
        ProducerReference::Output {
            source: ArtifactSource::Slot(source),
            ..
        } => physical_publication_slot(artifact, source),
        ProducerReference::Output {
            source: ArtifactSource::Constant(_),
            ..
        } => None,
        ProducerReference::Input(_) | ProducerReference::NodeOutput { .. } => Some(slot),
    }
}

struct PendingState {
    slot: CellSlotId,
    shape: FixedShape,
    initializer: Vec<f32>,
    update: Option<Vec<ScalarOperand>>,
}

struct BatchCompiler<'a> {
    activation: mech_compute::ComputeActivationValues<'a>,
    artifact: &'a ProgramArtifact,
    instances: u32,
    resolved_dimensions: BTreeMap<CellSlotId, Box<[u64]>>,
    published_slots: BTreeSet<CellSlotId>,
    shapes: BTreeMap<CellSlotId, FixedShape>,
    register_offsets: BTreeMap<CellSlotId, usize>,
    register_count: usize,
    instructions: Vec<ScalarInstruction>,
    scalar_instruction_work: u64,
    inputs: Vec<(CellSlotId, String, FixedShape)>,
    states: BTreeMap<CellSlotId, PendingState>,
    concrete_cases: Vec<ConcreteGpuExecutionCase>,
    internal_constraints: Vec<BatchedConstraint>,
    next_internal_constraint_id: Option<u32>,
    diagnostics: Vec<GpuDiagnostic>,
    static_selector_cache:
        RefCell<BTreeMap<(ArtifactSource, usize), Result<Option<Arc<[u64]>>, String>>>,
    static_range_endpoint_cache:
        RefCell<BTreeMap<ArtifactSource, Result<Option<ValueData>, String>>>,
    static_selector_source_steps_remaining: Cell<usize>,
}

fn matrix_solve_validity_predicate(
    denominator: ScalarOperand,
    finite_results: impl IntoIterator<Item = ScalarOperand>,
) -> ScalarPredicate {
    let finite_results = finite_results.into_iter();
    let mut predicates = Vec::with_capacity(finite_results.size_hint().0 + 2);
    predicates.push(ScalarPredicate::IsFinite(denominator));
    predicates.push(ScalarPredicate::Compare {
        operation: ComparisonOperation::NotEqual,
        left: denominator,
        right: ScalarOperand::Constant(0.0),
    });
    predicates.extend(finite_results.map(ScalarPredicate::IsFinite));
    ScalarPredicate::All(predicates)
}

fn linear_access_components(
    mode: ResolvedSelectionMode,
    source: FixedShape,
    result: FixedShape,
    selector: Vec<usize>,
) -> Result<Vec<usize>, String> {
    match mode {
        ResolvedSelectionMode::LinearScalar if selector.len() == 1 && result.elements() == 1 => {}
        ResolvedSelectionMode::LinearGather => {}
        ResolvedSelectionMode::LinearScalar => {
            return Err(format!(
                "scalar linear access requires one selector and one output, found {} and {}",
                selector.len(),
                result.elements(),
            ));
        }
        _ => return Err(format!("{mode:?} is not a linear access mode")),
    }
    if selector
        .iter()
        .any(|component| *component >= source.elements())
    {
        return Err(format!(
            "linear matrix selector exceeds {} source elements",
            source.elements(),
        ));
    }
    if result.elements() != selector.len() {
        return Err(format!(
            "linear matrix access selected {} elements but output contains {}",
            selector.len(),
            result.elements(),
        ));
    }
    Ok(selector)
}

fn matrix_selector_access_axes(
    mode: ResolvedSelectionMode,
    source: FixedShape,
    first: Vec<usize>,
    second: Option<Vec<usize>>,
) -> Result<(Vec<usize>, Vec<usize>), String> {
    match (mode, second) {
        (ResolvedSelectionMode::Rows, None) => Ok((first, (0..source.columns).collect())),
        (ResolvedSelectionMode::Columns, None) => Ok(((0..source.rows).collect(), first)),
        (ResolvedSelectionMode::Rectangle, Some(columns)) => Ok((first, columns)),
        (_, Some(_)) => Err(format!("{mode:?} does not declare a rectangle selection")),
        (_, None) => Err(format!("{mode:?} does not declare a single matrix axis")),
    }
}

impl<'a> BatchCompiler<'a> {
    fn new(artifact: &'a ProgramArtifact, instances: u32) -> Self {
        Self {
            artifact,
            activation: mech_compute::ComputeActivationValues::new(artifact),
            instances,
            resolved_dimensions: resolve_compute_slot_dimensions(artifact),
            published_slots: BTreeSet::new(),
            shapes: BTreeMap::new(),
            register_offsets: BTreeMap::new(),
            register_count: 0,
            instructions: Vec::new(),
            scalar_instruction_work: 0,
            inputs: Vec::new(),
            states: BTreeMap::new(),
            concrete_cases: Vec::new(),
            internal_constraints: Vec::new(),
            next_internal_constraint_id: artifact
                .constraints()
                .iter()
                .map(|constraint| constraint.constraint.get())
                .max()
                .map_or(Some(0), |id| id.checked_add(1)),
            diagnostics: Vec::new(),
            static_selector_cache: RefCell::new(BTreeMap::new()),
            static_range_endpoint_cache: RefCell::new(BTreeMap::new()),
            static_selector_source_steps_remaining: Cell::new(MAX_STATIC_SELECTOR_SOURCE_STEPS),
        }
    }

    fn compile(mut self) -> Result<FixedShapeKernel, GpuAdmissionError> {
        if self.instances == 0 {
            self.reject(
                None,
                None,
                "the outer batch must contain at least one instance",
            );
        }
        // The interface owner resolves aliases and recursively expands tuple
        // publications. Use its physical leaves before deciding which static
        // selectors may be erased, and retain that exact interface for storage.
        let interface =
            build_compute_region_interface(self.artifact, self.artifact.compute_regions().first())?;
        self.published_slots = interface.outputs.iter().map(|output| output.slot).collect();
        self.collect_slots();
        self.collect_inputs();
        self.lower_nodes();
        let missing_state_updates = self
            .states
            .values()
            .filter(|state| state.update.is_none())
            .map(|state| state.slot)
            .collect::<Vec<_>>();
        for slot in missing_state_updates {
            self.reject(
                None,
                None,
                format!("state slot {} has no whole-value update", slot.get()),
            );
        }
        if !self.diagnostics.is_empty() {
            return Err(GpuAdmissionError {
                diagnostics: self.diagnostics,
            });
        }

        let predicate_producers = self
            .instructions
            .iter()
            .map(|instruction| (instruction.output, &instruction.computation))
            .collect::<BTreeMap<_, _>>();
        let constraints = self
            .artifact
            .constraints()
            .iter()
            .map(|constraint| {
                let [predicate] = constraint.inputs.as_ref() else {
                    return Err(format!(
                        "integrity constraint {} must have one predicate input",
                        constraint.constraint.get()
                    ));
                };
                Ok(BatchedConstraint {
                    id: constraint.constraint,
                    name: constraint.name.clone().into_boxed_str(),
                    predicate: compile_scalar_predicate(
                        self.operand(*predicate, 0)?,
                        &predicate_producers,
                    ),
                })
            })
            .collect::<Result<Vec<_>, String>>();
        drop(predicate_producers);
        let constraints = match constraints {
            Ok(mut constraints) => {
                constraints.append(&mut self.internal_constraints);
                if constraints.len() < 256 {
                    constraints
                } else {
                    self.reject(
                        None,
                        None,
                        format!(
                            "checked batch kernels support at most 255 integrity constraints, found {}",
                            constraints.len()
                        ),
                    );
                    Vec::new()
                }
            }
            Err(detail) => {
                self.reject(None, None, detail);
                Vec::new()
            }
        };
        if !self.diagnostics.is_empty() {
            return Err(GpuAdmissionError {
                diagnostics: self.diagnostics,
            });
        }
        let mut published = BTreeSet::new();
        let input_slots = self
            .inputs
            .iter()
            .map(|(slot, _, _)| *slot)
            .collect::<BTreeSet<_>>();
        let publications = interface
            .outputs
            .iter()
            .filter(|output| {
                !self.states.contains_key(&output.slot)
                    && !input_slots.contains(&output.slot)
                    && published.insert(output.slot)
            })
            .map(|output| {
                let shape = self.shape(output.slot)?;
                let value = (0..shape.elements())
                    .map(|component| self.operand(ArtifactSource::Slot(output.slot), component))
                    .collect::<Result<Box<[_]>, _>>()?;
                Ok(FixedShapePublicationStorage {
                    slot: output.slot,
                    shape,
                    value,
                })
            })
            .collect::<Result<Box<[_]>, String>>()
            .map_err(fixed_shape_program_error)?;
        self.instructions = prune_dead_instructions(
            std::mem::take(&mut self.instructions),
            &self.states,
            &constraints,
            &publications,
        );

        let mut binding = 0_u32;
        let inputs = self
            .inputs
            .into_iter()
            .map(|(slot, name, shape)| {
                let input = BatchedInput {
                    slot,
                    name,
                    shape,
                    binding,
                };
                binding += 1;
                input
            })
            .collect::<Vec<_>>();
        let states = self
            .states
            .into_values()
            .map(|state| {
                let read_binding = binding;
                let write_binding = binding + 1;
                binding += 2;
                BatchedState {
                    recurrence: true,
                    slot: state.slot,
                    shape: state.shape,
                    initializer: state.initializer,
                    update: state.update.unwrap(),
                    read_binding: Some(read_binding),
                    write_binding,
                }
            })
            .collect::<Vec<_>>();
        let plan = plan_compute_artifact(self.artifact, self.artifact.compute_regions());
        let kernel = ComputeKernel::FixedShape(FixedShapeIr {
            register_count: self.register_count,
            instructions: self.instructions.into_boxed_slice(),
        });
        let storage = FixedShapeStoragePlan {
            instances: self.instances,
            register_offsets: self.register_offsets,
            publications,
            inputs: inputs
                .iter()
                .map(|input| FixedShapeInputStorage {
                    slot: input.slot,
                    name: input.name.clone().into_boxed_str(),
                    shape: input.shape,
                })
                .collect(),
            states: states
                .iter()
                .map(|state| FixedShapeStateStorage {
                    slot: state.slot,
                    shape: state.shape,
                    initializer: state.initializer.clone().into(),
                    update: state.update.clone().into_boxed_slice(),
                })
                .collect(),
            constraints: constraints
                .iter()
                .map(|constraint| FixedShapeConstraint {
                    id: constraint.id,
                    name: constraint.name.clone(),
                    predicate: constraint.predicate.clone(),
                })
                .collect(),
        };
        let program =
            ComputeProgram::new(interface, plan, kernel).with_fixed_shape_storage(storage);
        let mut kernel = FixedShapeKernel::from_compute_program(&program)?;
        kernel.concrete_cases = self.concrete_cases.into_boxed_slice();
        Ok(kernel)
    }

    fn collect_slots(&mut self) {
        let required_nodes = turn_required_nodes(self.artifact);
        let mut required_slots = required_nodes
            .iter()
            .flat_map(|node| {
                let node = &self.artifact.nodes()[node.get() as usize];
                node.input_bindings
                    .clone()
                    .filter_map(
                        |binding| match self.artifact.bindings().get(binding as usize) {
                            Some(BindingDeclaration::Input {
                                source: ArtifactSource::Slot(slot),
                                ..
                            }) => Some(*slot),
                            _ => None,
                        },
                    )
                    .chain(node.output_bindings.clone().filter_map(|binding| {
                        match self.artifact.bindings().get(binding as usize) {
                            Some(BindingDeclaration::Output { target, .. }) => Some(*target),
                            _ => None,
                        }
                    }))
            })
            .collect::<BTreeSet<_>>();
        required_slots.extend(required_fixed_shape_input_slots(self.artifact));
        for slot in self.artifact.slots() {
            // Public outputs have dedicated publication slots. Batched
            // kernels operate on the underlying numeric graph and persistent
            // state, so the output aliases are not registers of their own.
            if slot.role == SlotRole::Output {
                continue;
            }
            // The semantic artifact can retain selector temporaries whose
            // constant result was folded directly into a later access node.
            // They are not part of the executable turn graph and may use
            // selector-only schemas (for example a matrix of indices), so do
            // not allocate numeric registers or reject them as data slots.
            if !required_slots.contains(&slot.slot) {
                continue;
            }
            if let ProducerReference::NodeOutput { node, .. } = slot.producer {
                if self.artifact.nodes()[node.get() as usize]
                    .as_operation()
                    .is_some_and(|producer| {
                        producer.operation.module_path.as_ref() == ["core"]
                            && producer.operation.operation_name == "composite-pack"
                    })
                {
                    continue;
                }
            }
            if self.static_selector_slot(slot.slot) && !self.published_slot(slot.slot) {
                continue;
            }
            let shape = match self
                .resolved_dimensions
                .get(&slot.slot)
                .map(|dimensions| {
                    fixed_shape_with_dimensions(self.artifact, slot.schema, dimensions)
                })
                .unwrap_or_else(|| fixed_shape(self.artifact, slot.schema))
            {
                Ok(shape) => shape,
                Err(detail) => {
                    self.reject(None, None, format!("slot {}: {detail}", slot.slot.get()));
                    continue;
                }
            };
            self.shapes.insert(slot.slot, shape);
            self.register_offsets.insert(slot.slot, self.register_count);
            self.register_count += shape.elements();
            if slot.role == SlotRole::State {
                match initializer_values(&mut self.activation, slot.initializer, shape) {
                    Ok(initializer) => {
                        self.states.insert(
                            slot.slot,
                            PendingState {
                                slot: slot.slot,
                                shape,
                                initializer,
                                update: None,
                            },
                        );
                    }
                    Err(detail) => self.reject(None, None, detail),
                }
            }
        }
    }

    fn collect_inputs(&mut self) {
        let required_slots = required_fixed_shape_input_slots(self.artifact);
        for input in self.artifact.inputs() {
            if required_slots.contains(&input.slot)
                && let Some(shape) = self.shapes.get(&input.slot).copied()
            {
                let name = mech_engine::decode_source_input_name(&input.name)
                    .unwrap_or_else(|| input.name.clone());
                self.inputs.push((input.slot, name, shape));
            }
        }
    }

    fn lower_nodes(&mut self) {
        let required = turn_required_nodes(self.artifact);
        for node in self.artifact.nodes() {
            if !required.contains(&node.node) {
                continue;
            }
            let Some(node) = node.as_operation() else {
                self.reject(
                    Some(node.node),
                    None,
                    "Typed match control requires resident execution".to_owned(),
                );
                continue;
            };
            let operation = display_operation(&node.operation);
            if operation == "core/composite-pack" {
                continue;
            }
            let inputs = node
                .input_bindings
                .clone()
                .filter_map(
                    |binding| match self.artifact.bindings().get(binding as usize) {
                        Some(BindingDeclaration::Input { source, .. }) => Some(*source),
                        _ => None,
                    },
                )
                .collect::<Vec<_>>();
            let outputs = node
                .output_bindings
                .clone()
                .filter_map(
                    |binding| match self.artifact.bindings().get(binding as usize) {
                        Some(BindingDeclaration::Output { target, .. }) => Some(*target),
                        _ => None,
                    },
                )
                .collect::<Vec<_>>();
            if !outputs.is_empty()
                && outputs
                    .iter()
                    .all(|output| self.static_selector_slot(*output))
            {
                let published_outputs = outputs
                    .iter()
                    .copied()
                    .filter(|output| self.published_slot(*output))
                    .collect::<Vec<_>>();
                for output in published_outputs {
                    if let Err(detail) = self.lower_published_static_selector(output) {
                        self.reject(
                            Some(node.node),
                            Some(display_operation(&node.operation)),
                            detail,
                        );
                    }
                }
                continue;
            }
            if outputs.iter().any(|slot| self.states.contains_key(slot)) {
                match self.lower_state(&operation, &inputs, &outputs) {
                    Ok(output) => match self.concrete_execution_case(&node, &inputs, output) {
                        Ok(case) => self.concrete_cases.push(case),
                        Err(detail) => self.reject(
                            Some(node.node),
                            Some(display_operation(&node.operation)),
                            detail,
                        ),
                    },
                    Err(detail) => self.reject(
                        Some(node.node),
                        Some(display_operation(&node.operation)),
                        detail,
                    ),
                }
                continue;
            }
            if outputs.len() != 1 {
                self.reject(
                    Some(node.node),
                    Some(display_operation(&node.operation)),
                    format!("expected one output, found {}", outputs.len()),
                );
                continue;
            }
            let output = outputs[0];
            let result = if matches!(
                operation.as_str(),
                "access/scalar" | "access/range" | "access/rows" | "access/columns"
            ) {
                self.lower_access(output, &inputs, &node.operation)
            } else if operation == "matrix/horzcat" {
                self.lower_concatenate(output, &inputs, true)
            } else if operation == "matrix/vertcat" {
                self.lower_concatenate(output, &inputs, false)
            } else if operation == "matrix/transpose" {
                self.lower_transpose(output, &inputs)
            } else if matches!(operation.as_str(), "matrix/multiply" | "matrix/matmul") {
                self.lower_matmul(output, &inputs)
            } else if operation == "matrix/solve" {
                self.lower_solve(output, &inputs)
            } else if operation == "matrix/dot" {
                self.lower_dot(output, &inputs)
            } else if operation == "math/neg" {
                self.lower_negate(output, &inputs)
            } else if operation == "math/abs" {
                self.lower_absolute(output, &inputs)
            } else if operation == "core/require-finite" {
                self.lower_finite(output, &inputs)
            } else if operation == "convert/kind" {
                self.lower_copy(output, &inputs)
            } else if let Some(comparison) = comparison_operation(&operation) {
                self.lower_compare(output, &inputs, comparison)
            } else if let Some(logic) = logic_operation(&operation) {
                self.lower_logic(output, &inputs, logic)
            } else if let Some(mech_compute::ElementwiseLowering::Apply(elementwise)) =
                mech_compute::elementwise_lowering(&node.operation)
            {
                self.lower_elementwise(output, &inputs, elementwise)
            } else {
                Err(format!(
                    "generic fixed-shape lowering does not support {operation}"
                ))
            };
            match result {
                Ok(()) => match self.concrete_execution_case(&node, &inputs, output) {
                    Ok(case) => self.concrete_cases.push(case),
                    Err(detail) => self.reject(
                        Some(node.node),
                        Some(display_operation(&node.operation)),
                        detail,
                    ),
                },
                Err(detail) => self.reject(
                    Some(node.node),
                    Some(display_operation(&node.operation)),
                    detail,
                ),
            }
        }
    }

    fn concrete_execution_case(
        &self,
        node: &mech_engine::OperationNodeView<'_>,
        inputs: &[ArtifactSource],
        output: CellSlotId,
    ) -> Result<ConcreteGpuExecutionCase, String> {
        let input_schemas = inputs
            .iter()
            .map(|source| match source {
                ArtifactSource::Constant(constant) => self
                    .artifact
                    .constants()
                    .get(*constant)
                    .map(mech_core::Value::schema)
                    .ok_or_else(|| format!("constant {} does not exist", constant.get())),
                ArtifactSource::Slot(slot) => self
                    .artifact
                    .slots()
                    .get(slot.get() as usize)
                    .map(|slot| slot.schema)
                    .ok_or_else(|| format!("slot {} does not exist", slot.get())),
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_boxed_slice();
        let output_schema = self
            .artifact
            .slots()
            .get(output.get() as usize)
            .map(|slot| slot.schema)
            .ok_or_else(|| format!("output slot {} does not exist", output.get()))?;
        Ok(ConcreteGpuExecutionCase {
            node: node.node,
            operation: node.operation.clone(),
            input_schemas,
            output_schema,
            targets: ExecutionTargetSet::GPU_BATCH,
        })
    }

    fn lower_state(
        &mut self,
        name: &str,
        inputs: &[ArtifactSource],
        outputs: &[CellSlotId],
    ) -> Result<CellSlotId, String> {
        if name != "core/assign" || inputs.len() != 1 || outputs.len() != 1 {
            return Err("batch state requires one whole-value Assign".to_owned());
        }
        let target = outputs[0];
        let shape = self.states[&target].shape;
        let update = (0..shape.elements())
            .map(|component| self.operand(inputs[0], component))
            .collect::<Result<Vec<_>, _>>()?;
        self.states.get_mut(&target).unwrap().update = Some(update);
        Ok(target)
    }

    fn lower_elementwise(
        &mut self,
        output: CellSlotId,
        inputs: &[ArtifactSource],
        operation: ElementwiseOperation,
    ) -> Result<(), String> {
        if inputs.len() != operation.arity() {
            return Err(format!(
                "expected {} inputs, found {}",
                operation.arity(),
                inputs.len()
            ));
        }
        let shape = self.shape(output)?;
        let input_shapes = inputs
            .iter()
            .map(|source| {
                let input = self.source_shape(*source)?;
                if (input.rows != shape.rows && input.rows != 1)
                    || (input.columns != shape.columns && input.columns != 1)
                {
                    return Err(format!(
                        "input shape {input:?} cannot broadcast to {shape:?}"
                    ));
                }
                Ok(input)
            })
            .collect::<Result<Vec<_>, String>>()?;
        self.reserve_scalar_instructions(shape.elements(), 1, 1)?;
        for component in 0..shape.elements() {
            let operands = inputs
                .iter()
                .zip(&input_shapes)
                .map(|(source, input)| {
                    // Fixed-shape registers use column-major order. Project
                    // each logical axis before converting back to an offset.
                    let row = if input.rows == 1 {
                        0
                    } else {
                        component % shape.rows
                    };
                    let column = if input.columns == 1 {
                        0
                    } else {
                        component / shape.rows
                    };
                    self.operand(*source, input.index(row, column))
                })
                .collect::<Result<Vec<_>, String>>()?;
            self.emit(
                output,
                component,
                ScalarComputation::Elementwise {
                    operation,
                    inputs: operands,
                },
            );
        }
        Ok(())
    }

    fn lower_access(
        &mut self,
        output: CellSlotId,
        inputs: &[ArtifactSource],
        operation: &OperationReference,
    ) -> Result<(), String> {
        if inputs.len() != 2 && inputs.len() != 3 {
            return Err(format!(
                "fixed matrix access requires a source and one or two static selectors, found {} inputs",
                inputs.len()
            ));
        }
        let result = self.shape(output)?;
        let operation_name = display_operation(operation);
        let mode = operation
            .resolved_selection_mode(inputs.len() - 1)
            .ok_or_else(|| format!("{operation_name} has no canonical selection mode"))?;
        if inputs.len() == 2
            && mode == ResolvedSelectionMode::LinearScalar
            && let Some(members) = self.composite_pack_inputs(inputs[0])?
        {
            let selected = self.constant_indices(inputs[1], members.len(), "composite")?;
            let [selected] = selected.as_slice() else {
                return Err("composite access requires exactly one static selector".to_owned());
            };
            let source = members[*selected];
            let source_shape = self.source_shape(source)?;
            if source_shape != result {
                return Err(format!(
                    "composite member shape {source_shape:?} does not match access result {result:?}"
                ));
            }
            self.reserve_scalar_instructions(result.elements(), 1, 1)?;
            for component in 0..result.elements() {
                self.emit(
                    output,
                    component,
                    ScalarComputation::Copy(self.operand(source, component)?),
                );
            }
            return Ok(());
        }
        let source = self.source_shape(inputs[0])?;
        if inputs.len() == 2
            && matches!(
                mode,
                ResolvedSelectionMode::LinearScalar | ResolvedSelectionMode::LinearGather
            )
        {
            let selector = linear_access_components(
                mode,
                source,
                result,
                self.constant_matrix_indices(inputs[1], source.elements(), "linear")?,
            )?;
            self.reserve_scalar_instructions(selector.len(), 1, 1)?;
            for (canonical_output, source_component) in selector.into_iter().enumerate() {
                let result_row = canonical_output / result.columns;
                let result_column = canonical_output % result.columns;
                self.emit(
                    output,
                    result.index(result_row, result_column),
                    ScalarComputation::Copy(self.operand(inputs[0], source_component)?),
                );
            }
            return Ok(());
        }
        let (rows, columns) = if inputs.len() == 3 {
            matrix_selector_access_axes(
                mode,
                source,
                self.constant_matrix_indices(inputs[1], source.rows, "row")?,
                Some(self.constant_matrix_indices(inputs[2], source.columns, "column")?),
            )?
        } else {
            let upper = match mode {
                ResolvedSelectionMode::Rows => source.rows,
                ResolvedSelectionMode::Columns => source.columns,
                _ => return Err(format!("{operation_name} does not declare a matrix axis")),
            };
            let selector = self.constant_matrix_indices(inputs[1], upper, "matrix")?;
            matrix_selector_access_axes(mode, source, selector, None)?
        };
        if result.rows != rows.len() || result.columns != columns.len() {
            return Err(format!(
                "matrix access selected {}x{} elements but output is {}x{}",
                rows.len(),
                columns.len(),
                result.rows,
                result.columns
            ));
        }
        self.reserve_scalar_instructions(rows.len(), columns.len(), 1)?;
        for (result_column, source_column) in columns.into_iter().enumerate() {
            for (result_row, source_row) in rows.iter().copied().enumerate() {
                self.emit(
                    output,
                    result.index(result_row, result_column),
                    ScalarComputation::Copy(
                        self.operand(inputs[0], source.index(source_row, source_column))?,
                    ),
                );
            }
        }
        Ok(())
    }

    fn composite_pack_inputs(
        &self,
        source: ArtifactSource,
    ) -> Result<Option<Vec<ArtifactSource>>, String> {
        let ArtifactSource::Slot(slot) = source else {
            return Ok(None);
        };
        let declaration = self
            .artifact
            .slots()
            .get(slot.get() as usize)
            .ok_or_else(|| format!("slot {} does not exist", slot.get()))?;
        let ProducerReference::NodeOutput { node, .. } = declaration.producer else {
            return Ok(None);
        };
        let producer = self
            .artifact
            .nodes()
            .get(node.get() as usize)
            .and_then(mech_engine::NodeDeclaration::as_operation)
            .ok_or_else(|| format!("slot {} has no operation producer", slot.get()))?;
        if display_operation(&producer.operation) != "core/composite-pack" {
            return Ok(None);
        }
        producer
            .input_bindings
            .clone()
            .map(
                |binding| match self.artifact.bindings().get(binding as usize) {
                    Some(BindingDeclaration::Input { source, .. }) => Ok(*source),
                    _ => Err(format!(
                        "composite producer node {} has an invalid input binding",
                        node.get()
                    )),
                },
            )
            .collect::<Result<Vec<_>, _>>()
            .map(Some)
    }

    fn lower_copy(&mut self, output: CellSlotId, inputs: &[ArtifactSource]) -> Result<(), String> {
        let [input] = inputs else {
            return Err(format!(
                "fixed-shape conversion requires one input, found {}",
                inputs.len()
            ));
        };
        let source = self.source_shape(*input)?;
        let result = self.shape(output)?;
        if source != result {
            return Err(format!(
                "fixed-shape conversion cannot change shape from {source:?} to {result:?}"
            ));
        }
        self.reserve_scalar_instructions(result.elements(), 1, 1)?;
        for component in 0..result.elements() {
            self.emit(
                output,
                component,
                ScalarComputation::Copy(self.operand(*input, component)?),
            );
        }
        Ok(())
    }

    // Preserve the checked intermediate even when its only downstream use
    // could turn infinity into a finite value. Constraint operands also keep
    // those registers live during instruction pruning.
    fn lower_finite(
        &mut self,
        output: CellSlotId,
        inputs: &[ArtifactSource],
    ) -> Result<(), String> {
        self.lower_copy(output, inputs)?;
        let count = self.shape(output)?.elements();
        if count == 0 {
            return Ok(());
        }
        let checks = (0..count)
            .map(|index| {
                self.operand(inputs[0], index)
                    .map(ScalarPredicate::IsFinite)
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.add_internal_constraint("nonfinite arithmetic result", ScalarPredicate::All(checks))
    }

    fn lower_negate(
        &mut self,
        output: CellSlotId,
        inputs: &[ArtifactSource],
    ) -> Result<(), String> {
        if inputs.len() != 1 {
            return Err("negate requires one input".to_owned());
        }
        let shape = self.shape(output)?;
        self.reserve_scalar_instructions(shape.elements(), 1, 1)?;
        for component in 0..shape.elements() {
            let input = self.operand(inputs[0], component)?;
            self.emit(output, component, ScalarComputation::Negate(input));
        }
        Ok(())
    }

    fn lower_absolute(
        &mut self,
        output: CellSlotId,
        inputs: &[ArtifactSource],
    ) -> Result<(), String> {
        if inputs.len() != 1 || self.shape(output)?.elements() != 1 {
            return Err("absolute value requires one scalar input and output".to_owned());
        }
        self.reserve_scalar_instructions(1, 1, 1)?;
        self.emit(
            output,
            0,
            ScalarComputation::Absolute(self.operand(inputs[0], 0)?),
        );
        Ok(())
    }

    fn lower_compare(
        &mut self,
        output: CellSlotId,
        inputs: &[ArtifactSource],
        operation: ComparisonOperation,
    ) -> Result<(), String> {
        if inputs.len() != 2 || self.shape(output)?.elements() != 1 {
            return Err("comparison requires two scalar inputs and one scalar output".to_owned());
        }
        self.reserve_scalar_instructions(1, 1, 1)?;
        let right = self.operand(inputs[1], 0)?;
        if operation == ComparisonOperation::LessEqual
            && matches!(right, ScalarOperand::Constant(value) if value == f32::MAX)
            && let Some(value) = self.absolute_value_input(inputs[0])
        {
            self.emit(
                output,
                0,
                ScalarComputation::IsFinite(self.operand(value, 0)?),
            );
            return Ok(());
        }
        self.emit(
            output,
            0,
            ScalarComputation::Compare {
                operation,
                left: self.operand(inputs[0], 0)?,
                right,
            },
        );
        Ok(())
    }

    fn absolute_value_input(&self, source: ArtifactSource) -> Option<ArtifactSource> {
        let ArtifactSource::Slot(slot) = source else {
            return None;
        };
        let slot = self
            .artifact
            .slots()
            .iter()
            .find(|declaration| declaration.slot == slot)?;
        let ProducerReference::NodeOutput { node, .. } = slot.producer else {
            return None;
        };
        let node = self
            .artifact
            .nodes()
            .get(node.get() as usize)?
            .as_operation()?;
        if display_operation(&node.operation) != "math/abs" {
            return None;
        }
        node.input_bindings.clone().find_map(|binding| {
            match self.artifact.bindings().get(binding as usize) {
                Some(BindingDeclaration::Input { source, .. }) => Some(*source),
                _ => None,
            }
        })
    }

    fn lower_logic(
        &mut self,
        output: CellSlotId,
        inputs: &[ArtifactSource],
        operation: LogicOperation,
    ) -> Result<(), String> {
        let expected = usize::from(operation != LogicOperation::Not) + 1;
        if inputs.len() != expected || self.shape(output)?.elements() != 1 {
            return Err(format!(
                "logic operation requires {expected} scalar input(s) and one scalar output"
            ));
        }
        let inputs = inputs
            .iter()
            .map(|source| self.operand(*source, 0))
            .collect::<Result<Vec<_>, _>>()?;
        self.reserve_scalar_instructions(1, 1, 1)?;
        self.emit(output, 0, ScalarComputation::Logic { operation, inputs });
        Ok(())
    }

    fn lower_dot(&mut self, output: CellSlotId, inputs: &[ArtifactSource]) -> Result<(), String> {
        if inputs.len() != 2 || self.shape(output)?.elements() != 1 {
            return Err("dot requires two inputs and a scalar output".to_owned());
        }
        let left = self.source_shape(inputs[0])?;
        let right = self.source_shape(inputs[1])?;
        if left.elements() != right.elements() {
            return Err("dot input element counts differ".to_owned());
        }
        self.reserve_scalar_instructions(1, 1, sum_products_work(left.elements())?)?;
        let terms = (0..left.elements())
            .map(|component| {
                Ok((
                    self.operand(inputs[0], component)?,
                    self.operand(inputs[1], component)?,
                ))
            })
            .collect::<Result<Vec<_>, String>>()?;
        self.emit(output, 0, ScalarComputation::SumProducts(terms));
        Ok(())
    }

    fn lower_matmul(
        &mut self,
        output: CellSlotId,
        inputs: &[ArtifactSource],
    ) -> Result<(), String> {
        if inputs.len() != 2 {
            return Err("matrix multiplication requires two inputs".to_owned());
        }
        let left = self.source_shape(inputs[0])?;
        let right = self.source_shape(inputs[1])?;
        let result = self.shape(output)?;
        if left.columns != right.rows || result.rows != left.rows || result.columns != right.columns
        {
            return Err(format!(
                "invalid matrix product {}x{} ** {}x{} -> {}x{}",
                left.rows, left.columns, right.rows, right.columns, result.rows, result.columns
            ));
        }
        self.reserve_scalar_instructions(
            result.rows,
            result.columns,
            sum_products_work(left.columns)?,
        )?;
        for column in 0..result.columns {
            for row in 0..result.rows {
                let terms = (0..left.columns)
                    .map(|inner| {
                        Ok((
                            self.operand(inputs[0], left.index(row, inner))?,
                            self.operand(inputs[1], right.index(inner, column))?,
                        ))
                    })
                    .collect::<Result<Vec<_>, String>>()?;
                self.emit(
                    output,
                    result.index(row, column),
                    ScalarComputation::SumProducts(terms),
                );
            }
        }
        Ok(())
    }

    fn lower_solve(&mut self, output: CellSlotId, inputs: &[ArtifactSource]) -> Result<(), String> {
        if inputs.len() != 2 {
            return Err(
                "matrix solve requires a coefficient matrix and right-hand side".to_owned(),
            );
        }
        let coefficients = self.source_shape(inputs[0])?;
        let rhs = self.source_shape(inputs[1])?;
        let result = self.shape(output)?;
        if coefficients.rows != coefficients.columns
            || rhs.rows != coefficients.rows
            || result != rhs
        {
            return Err(format!(
                "invalid matrix solve {}x{} \\ {}x{} -> {}x{}",
                coefficients.rows,
                coefficients.columns,
                rhs.rows,
                rhs.columns,
                result.rows,
                result.columns
            ));
        }

        let instructions_per_column = match coefficients.rows {
            1 => coefficients.rows,
            2 => 8,
            rows => {
                return Err(format!(
                    "fixed-shape matrix solve currently supports 1x1 and 2x2 coefficient matrices, found {rows}x{rows}"
                ));
            }
        };
        let fixed_instructions = usize::from(coefficients.rows == 2) * 3;
        let solve_instructions = rhs
            .columns
            .checked_mul(instructions_per_column)
            .and_then(|instructions| instructions.checked_add(fixed_instructions))
            .ok_or_else(|| "matrix solve instruction count overflow".to_owned())?;
        self.reserve_scalar_instructions(solve_instructions, 1, 1)?;
        match coefficients.rows {
            1 => {
                let denominator = self.operand(inputs[0], 0)?;
                let mut finite_results = Vec::with_capacity(rhs.elements());
                for component in 0..rhs.elements() {
                    let numerator = self.operand(inputs[1], component)?;
                    self.emit(
                        output,
                        component,
                        ScalarComputation::Elementwise {
                            operation: ElementwiseOperation::Binary(BinaryOperation::Divide),
                            inputs: vec![numerator, denominator],
                        },
                    );
                    finite_results.push(ScalarOperand::Register(
                        self.register_offsets[&output] + component,
                    ));
                }
                self.emit_solve_constraint(denominator, finite_results)?;
            }
            2 => {
                // A fixed 2x2 solve is scalarized once at compile time. The
                // resulting arithmetic is shared by CPU SIMD and WebGPU, so
                // ordinary Mech `A \\ b` source does not need to spell out an
                // inverse or depend on an accelerator-specific EKF primitive.
                let a00 = self.operand(inputs[0], coefficients.index(0, 0))?;
                let a01 = self.operand(inputs[0], coefficients.index(0, 1))?;
                let a10 = self.operand(inputs[0], coefficients.index(1, 0))?;
                let a11 = self.operand(inputs[0], coefficients.index(1, 1))?;
                let diagonal = self.emit_temporary_binary(BinaryOperation::Multiply, a00, a11);
                let off_diagonal = self.emit_temporary_binary(BinaryOperation::Multiply, a01, a10);
                let determinant =
                    self.emit_temporary_binary(BinaryOperation::Subtract, diagonal, off_diagonal);
                let mut finite_results = Vec::with_capacity(rhs.elements());

                for column in 0..rhs.columns {
                    let b0 = self.operand(inputs[1], rhs.index(0, column))?;
                    let b1 = self.operand(inputs[1], rhs.index(1, column))?;
                    let numerator0_diagonal =
                        self.emit_temporary_binary(BinaryOperation::Multiply, a11, b0);
                    let numerator0_off_diagonal =
                        self.emit_temporary_binary(BinaryOperation::Multiply, a01, b1);
                    let numerator0 = self.emit_temporary_binary(
                        BinaryOperation::Subtract,
                        numerator0_diagonal,
                        numerator0_off_diagonal,
                    );
                    let numerator1_diagonal =
                        self.emit_temporary_binary(BinaryOperation::Multiply, a00, b1);
                    let numerator1_off_diagonal =
                        self.emit_temporary_binary(BinaryOperation::Multiply, a10, b0);
                    let numerator1 = self.emit_temporary_binary(
                        BinaryOperation::Subtract,
                        numerator1_diagonal,
                        numerator1_off_diagonal,
                    );
                    self.emit(
                        output,
                        result.index(0, column),
                        ScalarComputation::Elementwise {
                            operation: ElementwiseOperation::Binary(BinaryOperation::Divide),
                            inputs: vec![numerator0, determinant],
                        },
                    );
                    finite_results.push(ScalarOperand::Register(
                        self.register_offsets[&output] + result.index(0, column),
                    ));
                    self.emit(
                        output,
                        result.index(1, column),
                        ScalarComputation::Elementwise {
                            operation: ElementwiseOperation::Binary(BinaryOperation::Divide),
                            inputs: vec![numerator1, determinant],
                        },
                    );
                    finite_results.push(ScalarOperand::Register(
                        self.register_offsets[&output] + result.index(1, column),
                    ));
                }
                self.emit_solve_constraint(determinant, finite_results)?;
            }
            _ => unreachable!("supported solve dimensions were admitted above"),
        }
        Ok(())
    }

    fn emit_solve_constraint(
        &mut self,
        denominator: ScalarOperand,
        finite_results: Vec<ScalarOperand>,
    ) -> Result<(), String> {
        self.add_internal_constraint(
            "matrix solve requires a finite nonsingular coefficient matrix",
            matrix_solve_validity_predicate(denominator, finite_results),
        )
    }

    fn add_internal_constraint(
        &mut self,
        name: &str,
        predicate: ScalarPredicate,
    ) -> Result<(), String> {
        let id = self
            .next_internal_constraint_id
            .ok_or_else(|| "GPU integrity-constraint identifiers are exhausted".to_owned())?;
        self.next_internal_constraint_id = id.checked_add(1);
        self.internal_constraints.push(BatchedConstraint {
            id: IntegrityConstraintId::new(id),
            name: name.into(),
            predicate,
        });
        Ok(())
    }

    fn lower_transpose(
        &mut self,
        output: CellSlotId,
        inputs: &[ArtifactSource],
    ) -> Result<(), String> {
        if inputs.len() != 1 {
            return Err("transpose requires one input".to_owned());
        }
        let input = self.source_shape(inputs[0])?;
        let result = self.shape(output)?;
        if result.rows != input.columns || result.columns != input.rows {
            return Err("transpose output shape is inconsistent".to_owned());
        }
        self.reserve_scalar_instructions(result.rows, result.columns, 1)?;
        for column in 0..result.columns {
            for row in 0..result.rows {
                let source = self.operand(inputs[0], input.index(column, row))?;
                self.emit(
                    output,
                    result.index(row, column),
                    ScalarComputation::Copy(source),
                );
            }
        }
        Ok(())
    }

    fn lower_concatenate(
        &mut self,
        output: CellSlotId,
        inputs: &[ArtifactSource],
        horizontal: bool,
    ) -> Result<(), String> {
        let result = self.shape(output)?;
        let mut row_offset = 0usize;
        let mut column_offset = 0usize;
        for source in inputs {
            let shape = self.source_shape(*source)?;
            if horizontal && shape.rows != result.rows {
                return Err("horizontal concatenation row count differs".to_owned());
            }
            if !horizontal && shape.columns != result.columns {
                return Err("vertical concatenation column count differs".to_owned());
            }
            if horizontal {
                column_offset = column_offset
                    .checked_add(shape.columns)
                    .ok_or_else(|| "concatenation column count overflow".to_owned())?;
            } else {
                row_offset = row_offset
                    .checked_add(shape.rows)
                    .ok_or_else(|| "concatenation row count overflow".to_owned())?;
            }
        }
        if (horizontal && column_offset != result.columns)
            || (!horizontal && row_offset != result.rows)
        {
            return Err("concatenation inputs do not fill the output shape".to_owned());
        }
        self.reserve_scalar_instructions(result.rows, result.columns, 1)?;

        row_offset = 0;
        column_offset = 0;
        for source in inputs {
            let shape = self.source_shape(*source)?;
            for column in 0..shape.columns {
                for row in 0..shape.rows {
                    let destination = result.index(row + row_offset, column + column_offset);
                    let operand = self.operand(*source, shape.index(row, column))?;
                    self.emit(output, destination, ScalarComputation::Copy(operand));
                }
            }
            if horizontal {
                column_offset += shape.columns;
            } else {
                row_offset += shape.rows;
            }
        }
        Ok(())
    }

    fn reserve_scalar_instructions(
        &mut self,
        selected_rows: usize,
        selected_columns: usize,
        instructions_per_element: usize,
    ) -> Result<ScalarInstructionExpansion, String> {
        let expansion = plan_scalar_instruction_expansion(
            usize::try_from(self.scalar_instruction_work)
                .map_err(|_| "scalar instruction work does not fit usize".to_owned())?,
            selected_rows,
            selected_columns,
            instructions_per_element,
        )
        .map_err(|error| format!("scalar instruction expansion rejected: {error:?}"))?;
        self.scalar_instruction_work = expansion.total;
        let additional = selected_rows
            .checked_mul(selected_columns)
            .ok_or_else(|| "emitted scalar instruction count overflow".to_owned())?;
        self.instructions
            .try_reserve_exact(additional)
            .map_err(|_| "unable to reserve scalar instruction expansion".to_owned())?;
        Ok(expansion)
    }

    fn emit(&mut self, slot: CellSlotId, component: usize, computation: ScalarComputation) {
        debug_assert!(self.instructions.len() < MAX_SCALAR_INSTRUCTIONS as usize);
        self.instructions.push(ScalarInstruction {
            output: self.register_offsets[&slot] + component,
            computation,
        });
    }

    fn emit_temporary_binary(
        &mut self,
        operation: BinaryOperation,
        left: ScalarOperand,
        right: ScalarOperand,
    ) -> ScalarOperand {
        debug_assert!(self.instructions.len() < MAX_SCALAR_INSTRUCTIONS as usize);
        let output = self.register_count;
        self.register_count += 1;
        self.instructions.push(ScalarInstruction {
            output,
            computation: ScalarComputation::Elementwise {
                operation: ElementwiseOperation::Binary(operation),
                inputs: vec![left, right],
            },
        });
        ScalarOperand::Register(output)
    }

    fn operand(&self, source: ArtifactSource, component: usize) -> Result<ScalarOperand, String> {
        match source {
            ArtifactSource::Slot(slot) => {
                let shape = self.shape(slot)?;
                if component >= shape.elements() {
                    return Err(format!(
                        "slot {} component {component} is out of bounds",
                        slot.get()
                    ));
                }
                Ok(ScalarOperand::Register(
                    self.register_offsets[&slot] + component,
                ))
            }
            ArtifactSource::Constant(constant) => {
                let values = artifact_constant_values(self.artifact, constant)?;
                values
                    .get(component)
                    .copied()
                    .map(ScalarOperand::Constant)
                    .ok_or_else(|| format!("constant component {component} is out of bounds"))
            }
        }
    }

    fn constant_matrix_indices(
        &self,
        source: ArtifactSource,
        upper: usize,
        role: &str,
    ) -> Result<Vec<usize>, String> {
        // Selector cardinality is independent of the indexed axis: repeated
        // positions can legitimately produce more outputs than `upper`.
        // Bound planning by the target-wide static-selector limit instead.
        if let ArtifactSource::Constant(id) = source {
            let value = self
                .artifact
                .constants()
                .get(id)
                .ok_or_else(|| format!("constant {} does not exist", id.get()))?;
            let schema = self
                .artifact
                .schemas()
                .get(value.schema())
                .ok_or_else(|| format!("constant {} has no schema", id.get()))?;
            let count = match value.data() {
                ValueData::Matrix(matrix) => matrix.elements().len(),
                _ => 1,
            };
            if count > MAX_STATIC_SELECTOR_ELEMENTS {
                return Err(format!(
                    "static selector cardinality {count} exceeds the GPU planning limit {MAX_STATIC_SELECTOR_ELEMENTS}"
                ));
            }
            let mut indices = Vec::with_capacity(count);
            mech_core::visit_canonical_positional_indices(
                schema.body(),
                value.data(),
                upper,
                |index| {
                    indices.push(index);
                    Ok::<(), core::convert::Infallible>(())
                },
            )
            .map_err(|error| format!("invalid static matrix {role} selector: {error:?}"))?;
            return Ok(indices);
        }
        self.constant_indices(source, upper, role)
    }

    fn constant_indices(
        &self,
        source: ArtifactSource,
        upper: usize,
        role: &str,
    ) -> Result<Vec<usize>, String> {
        let Some(one_based) = self.static_selector_indices(source, MAX_STATIC_SELECTOR_ELEMENTS)?
        else {
            return Err(format!(
                "matrix {role} selector must be compile-time constant"
            ));
        };
        one_based
            .iter()
            .copied()
            .map(|index| {
                let zero_based = index
                    .checked_sub(1)
                    .ok_or_else(|| format!("matrix {role} index must be at least 1"))?;
                let index = usize::try_from(zero_based)
                    .map_err(|_| format!("matrix {role} index does not fit usize"))?;
                if index >= upper {
                    return Err(format!(
                        "matrix {role} index {} is outside 1..={upper}",
                        index + 1
                    ));
                }
                Ok(index)
            })
            .collect()
    }

    fn static_selector_indices(
        &self,
        source: ArtifactSource,
        maximum_elements: usize,
    ) -> Result<Option<Arc<[u64]>>, String> {
        let key = (source, maximum_elements);
        if let Some(cached) = self.static_selector_cache.borrow().get(&key) {
            return cached.clone();
        }
        let resolved = self.static_numeric_source(source, maximum_elements);
        self.static_selector_cache
            .borrow_mut()
            .insert(key, resolved.clone());
        resolved
    }

    fn charge_static_selector_source_step(&self, role: &str) -> Result<(), String> {
        let remaining = self.static_selector_source_steps_remaining.get();
        let Some(remaining) = remaining.checked_sub(1) else {
            return Err(format!(
                "static {role} traversal exceeds the compilation-wide planning limit {MAX_STATIC_SELECTOR_SOURCE_STEPS}"
            ));
        };
        self.static_selector_source_steps_remaining.set(remaining);
        Ok(())
    }

    fn cache_static_selector_sources(
        &self,
        sources: &[ArtifactSource],
        maximum_elements: usize,
        resolved: &Result<Option<Arc<[u64]>>, String>,
    ) {
        let mut cache = self.static_selector_cache.borrow_mut();
        for source in sources {
            cache.insert((*source, maximum_elements), resolved.clone());
        }
    }

    fn static_numeric_source(
        &self,
        source: ArtifactSource,
        maximum_elements: usize,
    ) -> Result<Option<Arc<[u64]>>, String> {
        let mut source = source;
        let mut traversed = Vec::new();
        loop {
            let cached = self
                .static_selector_cache
                .borrow()
                .get(&(source, maximum_elements))
                .cloned();
            if let Some(cached) = cached {
                self.cache_static_selector_sources(&traversed, maximum_elements, &cached);
                return cached;
            }
            match source {
                ArtifactSource::Constant(constant) => {
                    let value = self
                        .artifact
                        .constants()
                        .get(constant)
                        .ok_or_else(|| format!("constant {} does not exist", constant.get()))?;
                    let resolved = static_numeric_indices(value.data(), maximum_elements)
                        .map(|indices| Some(Arc::from(indices)));
                    self.cache_static_selector_sources(&traversed, maximum_elements, &resolved);
                    return resolved;
                }
                ArtifactSource::Slot(slot) => {
                    self.charge_static_selector_source_step("selector source")?;
                    traversed.push(source);
                    let Some(declaration) = self.artifact.slots().get(slot.get() as usize) else {
                        return Err(format!("selector slot {} does not exist", slot.get()));
                    };
                    let ProducerReference::NodeOutput { node, .. } = declaration.producer else {
                        let resolved = Ok(None);
                        self.cache_static_selector_sources(&traversed, maximum_elements, &resolved);
                        return resolved;
                    };
                    let Some(node) = self.artifact.nodes().get(node.get() as usize) else {
                        return Err(format!(
                            "selector producer node {} does not exist",
                            node.get()
                        ));
                    };
                    let Some(node) = node.as_operation() else {
                        return Ok(None);
                    };
                    let inputs = node
                        .input_bindings
                        .clone()
                        .filter_map(|binding| {
                            match self.artifact.bindings().get(binding as usize) {
                                Some(BindingDeclaration::Input { source, .. }) => Some(*source),
                                _ => None,
                            }
                        })
                        .collect::<Vec<_>>();
                    match display_operation(&node.operation).as_str() {
                        "access/index" | "convert/kind" => {
                            let [input] = inputs.as_slice() else {
                                return Err("static index conversion must have exactly one input"
                                    .to_owned());
                            };
                            source = *input;
                        }
                        operation @ ("access/selector-range-exclusive"
                        | "access/selector-range-inclusive"
                        | "access/selector-range-exclusive-increment"
                        | "access/selector-range-inclusive-increment") => {
                            let resolved = self.static_relative_range(
                                operation,
                                &inputs,
                                declaration.schema,
                                maximum_elements,
                            );
                            self.cache_static_selector_sources(
                                &traversed,
                                maximum_elements,
                                &resolved,
                            );
                            return resolved;
                        }
                        operation @ ("range/exclusive"
                        | "range/exclusive-increment"
                        | "range/inclusive"
                        | "range/inclusive-increment") => {
                            let (inclusive, incremented, expected) = match operation {
                                "range/exclusive" => (false, false, 2),
                                "range/exclusive-increment" => (false, true, 3),
                                "range/inclusive" => (true, false, 2),
                                "range/inclusive-increment" => (true, true, 3),
                                _ => unreachable!(),
                            };
                            if inputs.len() != expected {
                                return Err(format!(
                                    "static {operation} must have {expected} inputs"
                                ));
                            }
                            let mut endpoints = Vec::with_capacity(expected);
                            for source in inputs {
                                let Some(endpoint) = self.static_range_endpoint(source)? else {
                                    return Ok(None);
                                };
                                endpoints.push(endpoint);
                            }
                            let mut indices = Vec::new();
                            mech_core::visit_canonical_value_range(
                                &endpoints,
                                inclusive,
                                incremented,
                                maximum_elements.min(MAX_STATIC_SELECTOR_ELEMENTS),
                                |value| {
                                    indices.push(mech_core::canonical_positional_ordinal(&value)?);
                                    Ok::<(), mech_core::CanonicalSelectorError>(())
                                },
                            )
                            .map_err(|error| format!("invalid static {operation}: {error:?}"))?;
                            let resolved = Ok(Some(Arc::from(indices)));
                            self.cache_static_selector_sources(
                                &traversed,
                                maximum_elements,
                                &resolved,
                            );
                            return resolved;
                        }
                        _ => {
                            let resolved = Ok(None);
                            self.cache_static_selector_sources(
                                &traversed,
                                maximum_elements,
                                &resolved,
                            );
                            return resolved;
                        }
                    }
                }
            }
        }
    }

    fn static_relative_range(
        &self,
        operation: &str,
        inputs: &[ArtifactSource],
        output_schema: mech_core::SchemaId,
        maximum_elements: usize,
    ) -> Result<Option<Arc<[u64]>>, String> {
        let (inclusive, incremented) = match operation {
            "access/selector-range-inclusive" => (true, false),
            "access/selector-range-exclusive" => (false, false),
            "access/selector-range-inclusive-increment" => (true, true),
            "access/selector-range-exclusive-increment" => (false, true),
            _ => return Err(format!("unknown static selector operation {operation}")),
        };
        if inputs.len() != if incremented { 5 } else { 4 } {
            return Err(format!("static {operation} has incorrect arity"));
        }
        let Some(ValueData::U64(axis)) = self.static_range_endpoint(inputs[1])? else {
            return Ok(None);
        };
        let (schema, dimensions) = match inputs[0] {
            ArtifactSource::Constant(id) => {
                let value = self
                    .artifact
                    .constants()
                    .get(id)
                    .ok_or("unknown selector base constant")?;
                (value.schema(), None)
            }
            ArtifactSource::Slot(slot) => {
                let schema = self
                    .artifact
                    .slots()
                    .get(slot.get() as usize)
                    .ok_or("unknown selector base slot")?
                    .schema;
                (schema, self.resolved_dimensions.get(&slot))
            }
        };
        if !self.artifact.schemas().get(schema).is_some_and(
            |s| matches!(s.body(), SchemaBody::Matrix { dimensions, .. } if dimensions.len() == 2),
        ) {
            return Err("relative selector base must be a matrix".into());
        }
        let shape = dimensions
            .map(|d| fixed_shape_with_dimensions(self.artifact, schema, d))
            .unwrap_or_else(|| fixed_shape(self.artifact, schema))?;
        let upper = match axis {
            0 => shape
                .rows
                .checked_mul(shape.columns)
                .ok_or("matrix extent overflow")?,
            1 => shape.rows,
            2 => shape.columns,
            _ => return Err(format!("unknown matrix selector axis {axis}")),
        };
        let mut ordinals = Vec::with_capacity(inputs.len() - 2);
        for &source in &inputs[2..] {
            let Some(value) = self.static_range_endpoint(source)? else {
                return Ok(None);
            };
            ordinals.push(
                mech_core::selector::signed_positional_ordinal(&value)
                    .map_err(|e| format!("invalid static selector: {e:?}"))?,
            );
        }
        let first = ordinals[0];
        let last = ordinals[ordinals.len() - 1];
        if first > 0 && last > 0 {
            // The ordinary positive range is typed numeric arithmetic. The
            // frontend retains that factory for statically positive endpoints.
            return Ok(None);
        }
        let step = incremented.then(|| ordinals[1]);
        let range =
            mech_core::selector::canonical_selector_range(upper, first, step, last, inclusive)
                .map_err(|e| format!("invalid static {operation}: {e:?}"))?;
        if range.len() > maximum_elements.min(MAX_STATIC_SELECTOR_ELEMENTS) {
            return Err(format!(
                "static selector cardinality {} exceeds the GPU planning limit",
                range.len()
            ));
        }
        let output = self
            .artifact
            .schemas()
            .get(output_schema)
            .ok_or("unknown selector output schema")?;
        if !matches!(output.body(), SchemaBody::Matrix { element, dimensions }
            if element.as_ref() == &SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64)
                && dimensions.len() == 2 && dimensions[0] == DimensionExpr::Constant(1))
            || mech_core::shape_for_resolved_extents(output, &[1, range.len() as u64]).is_err()
        {
            return Err("static selector range differs from its declared shape".into());
        }
        Ok(Some(range.one_based_positions().collect()))
    }

    fn static_range_endpoint(&self, source: ArtifactSource) -> Result<Option<ValueData>, String> {
        if let Some(cached) = self.static_range_endpoint_cache.borrow().get(&source) {
            return cached.clone();
        }
        let resolved = self.resolve_static_range_endpoint(source);
        self.static_range_endpoint_cache
            .borrow_mut()
            .insert(source, resolved.clone());
        resolved
    }

    fn resolve_static_range_endpoint(
        &self,
        source: ArtifactSource,
    ) -> Result<Option<ValueData>, String> {
        let mut source = source;
        let mut converted_to_index = false;
        let mut traversed = Vec::new();
        loop {
            let cached = self
                .static_range_endpoint_cache
                .borrow()
                .get(&source)
                .cloned();
            if let Some(cached) = cached {
                let resolved = if converted_to_index {
                    match cached? {
                        Some(value) => canonical_static_range_endpoint(&value, true),
                        None => Ok(None),
                    }
                } else {
                    cached
                };
                let mut cache = self.static_range_endpoint_cache.borrow_mut();
                for source in traversed {
                    cache.insert(source, resolved.clone());
                }
                return resolved;
            }
            match source {
                ArtifactSource::Constant(constant) => {
                    let value = self
                        .artifact
                        .constants()
                        .get(constant)
                        .ok_or_else(|| format!("constant {} does not exist", constant.get()))?;
                    let resolved =
                        canonical_static_range_endpoint(value.data(), converted_to_index);
                    let mut cache = self.static_range_endpoint_cache.borrow_mut();
                    for source in traversed {
                        cache.insert(source, resolved.clone());
                    }
                    return resolved;
                }
                ArtifactSource::Slot(slot) => {
                    self.charge_static_selector_source_step("range endpoint")?;
                    traversed.push(source);
                    let Some(declaration) = self.artifact.slots().get(slot.get() as usize) else {
                        return Err(format!("range endpoint slot {} does not exist", slot.get()));
                    };
                    let ProducerReference::NodeOutput { node, .. } = declaration.producer else {
                        return Ok(None);
                    };
                    let Some(node) = self.artifact.nodes().get(node.get() as usize) else {
                        return Err(format!(
                            "range endpoint producer node {} does not exist",
                            node.get()
                        ));
                    };
                    let Some(node) = node.as_operation() else {
                        return Ok(None);
                    };
                    if !matches!(
                        display_operation(&node.operation).as_str(),
                        "access/index" | "convert/kind"
                    ) {
                        return Ok(None);
                    }
                    let inputs = node
                        .input_bindings
                        .clone()
                        .filter_map(|binding| {
                            match self.artifact.bindings().get(binding as usize) {
                                Some(BindingDeclaration::Input { source, .. }) => Some(*source),
                                _ => None,
                            }
                        })
                        .collect::<Vec<_>>();
                    let [input] = inputs.as_slice() else {
                        return Err(
                            "static index conversion must have exactly one input".to_owned()
                        );
                    };
                    converted_to_index = true;
                    source = *input;
                }
            }
        }
    }

    fn static_selector_slot(&self, slot: CellSlotId) -> bool {
        if !self
            .static_selector_indices(ArtifactSource::Slot(slot), MAX_STATIC_SELECTOR_ELEMENTS)
            .is_ok_and(|indices| indices.is_some())
        {
            return false;
        }
        let Some(declaration) = self.artifact.slots().get(slot.get() as usize) else {
            return false;
        };
        let ProducerReference::NodeOutput { node, .. } = declaration.producer else {
            return false;
        };
        let Some(producer) = self.artifact.nodes().get(node.get() as usize) else {
            return false;
        };
        let Some(producer) = producer.as_operation() else {
            return false;
        };
        if matches!(
            display_operation(&producer.operation).as_str(),
            "access/index" | "convert/kind"
        ) {
            return true;
        }
        let consumers = self
            .artifact
            .bindings()
            .iter()
            .filter_map(|binding| match binding {
                BindingDeclaration::Input {
                    node,
                    port_ordinal,
                    source: ArtifactSource::Slot(source),
                    ..
                } if *source == slot => Some((*node, *port_ordinal)),
                _ => None,
            })
            .collect::<Vec<_>>();
        !consumers.is_empty()
            && consumers.iter().all(|(consumer, port_ordinal)| {
                self.artifact
                    .nodes()
                    .get(consumer.get() as usize)
                    .and_then(mech_engine::NodeDeclaration::as_operation)
                    .is_some_and(|node| {
                        (*port_ordinal > 0 && node.operation.module_path.as_ref() == ["access"])
                            || display_operation(&node.operation) == "convert/kind"
                            // A pack carrying a published leaf is structural,
                            // not an arithmetic consumer. That leaf is retained
                            // and materialized rather than selector-only erased.
                            || (display_operation(&node.operation) == "core/composite-pack"
                                && self.published_slot(slot))
                    })
            })
    }

    fn published_slot(&self, slot: CellSlotId) -> bool {
        self.published_slots.contains(&slot)
    }

    fn lower_published_static_selector(&mut self, slot: CellSlotId) -> Result<(), String> {
        let declaration = self
            .artifact
            .slots()
            .get(slot.get() as usize)
            .ok_or_else(|| format!("published selector slot {} does not exist", slot.get()))?;
        let ProducerReference::NodeOutput { node, .. } = declaration.producer else {
            return Err("published static selector has no operation producer".to_owned());
        };
        let producer = self
            .artifact
            .nodes()
            .get(node.get() as usize)
            .and_then(mech_engine::NodeDeclaration::as_operation)
            .ok_or_else(|| "published static selector producer does not exist".to_owned())?;
        let operation = display_operation(&producer.operation);
        let values = if matches!(
            operation.as_str(),
            "range/exclusive"
                | "range/exclusive-increment"
                | "range/inclusive"
                | "range/inclusive-increment"
        ) {
            let (inclusive, incremented, expected) = match operation.as_str() {
                "range/exclusive" => (false, false, 2),
                "range/exclusive-increment" => (false, true, 3),
                "range/inclusive" => (true, false, 2),
                "range/inclusive-increment" => (true, true, 3),
                _ => unreachable!(),
            };
            let inputs = producer
                .input_bindings
                .clone()
                .filter_map(
                    |binding| match self.artifact.bindings().get(binding as usize) {
                        Some(BindingDeclaration::Input { source, .. }) => Some(*source),
                        _ => None,
                    },
                )
                .collect::<Vec<_>>();
            if inputs.len() != expected {
                return Err(format!(
                    "published static {operation} must have {expected} inputs"
                ));
            }
            let mut endpoints = Vec::with_capacity(expected);
            for source in inputs {
                let Some(endpoint) = self.static_range_endpoint(source)? else {
                    return Err(format!("published static {operation} has a live endpoint"));
                };
                endpoints.push(endpoint);
            }
            let mut values = Vec::new();
            mech_core::visit_canonical_value_range(
                &endpoints,
                inclusive,
                incremented,
                MAX_STATIC_SELECTOR_ELEMENTS,
                |value| {
                    let value = match value {
                        ValueData::F32(value) => value.to_f32(),
                        ValueData::F64(value) => value.to_f64() as f32,
                        value => mech_core::canonical_positional_ordinal(&value)? as f32,
                    };
                    values.push(value);
                    Ok::<(), mech_core::CanonicalSelectorError>(())
                },
            )
            .map_err(|error| format!("invalid published static {operation}: {error:?}"))?;
            values
        } else {
            self.static_selector_indices(ArtifactSource::Slot(slot), MAX_STATIC_SELECTOR_ELEMENTS)?
                .ok_or_else(|| "published selector is not compile-time constant".to_owned())?
                .iter()
                .map(|value| *value as f32)
                .collect::<Vec<_>>()
        };
        let shape = self.shape(slot)?;
        if values.len() != shape.elements() {
            return Err(format!(
                "published static selector has {} values but shape {shape:?} contains {}",
                values.len(),
                shape.elements()
            ));
        }
        self.reserve_scalar_instructions(values.len(), 1, 1)?;
        for (component, value) in values.into_iter().enumerate() {
            self.emit(
                slot,
                component,
                ScalarComputation::Copy(ScalarOperand::Constant(value)),
            );
        }
        Ok(())
    }

    fn source_shape(&self, source: ArtifactSource) -> Result<FixedShape, String> {
        match source {
            ArtifactSource::Slot(slot) => self.shape(slot),
            ArtifactSource::Constant(constant) => {
                let value = self
                    .artifact
                    .constants()
                    .get(constant)
                    .ok_or_else(|| format!("constant {} does not exist", constant.get()))?;
                match value.data() {
                    ValueData::F32(_) => Ok(FixedShape::scalar()),
                    ValueData::Matrix(_) => fixed_shape(self.artifact, value.schema()),
                    _ => Err("only f32 constants are admitted".to_owned()),
                }
            }
        }
    }

    fn shape(&self, slot: CellSlotId) -> Result<FixedShape, String> {
        self.shapes
            .get(&slot)
            .copied()
            .ok_or_else(|| format!("slot {} has no fixed f32 shape", slot.get()))
    }

    fn reject(
        &mut self,
        node: Option<NodeId>,
        operation: Option<String>,
        detail: impl Into<String>,
    ) {
        self.diagnostics.push(GpuDiagnostic {
            code: GpuDiagnosticCode::OperationUnsupported,
            node,
            operation,
            detail: detail.into(),
        });
    }
}

fn fixed_shape_program_error(detail: impl Into<String>) -> GpuAdmissionError {
    GpuAdmissionError {
        diagnostics: vec![GpuDiagnostic {
            code: GpuDiagnosticCode::OperationUnsupported,
            node: None,
            operation: None,
            detail: detail.into(),
        }],
    }
}

fn comparison_operation(name: &str) -> Option<ComparisonOperation> {
    match name {
        "compare/eq" => Some(ComparisonOperation::Equal),
        "compare/neq" => Some(ComparisonOperation::NotEqual),
        "compare/lte" => Some(ComparisonOperation::LessEqual),
        "compare/lt" => Some(ComparisonOperation::Less),
        "compare/gte" => Some(ComparisonOperation::GreaterEqual),
        "compare/gt" => Some(ComparisonOperation::Greater),
        _ => None,
    }
}

fn logic_operation(name: &str) -> Option<LogicOperation> {
    match name {
        "logic/and" => Some(LogicOperation::And),
        "logic/or" => Some(LogicOperation::Or),
        "logic/xor" => Some(LogicOperation::Xor),
        "logic/not" => Some(LogicOperation::Not),
        _ => None,
    }
}

fn fixed_shape(
    artifact: &ProgramArtifact,
    schema_id: mech_core::SchemaId,
) -> Result<FixedShape, String> {
    let schema = artifact
        .schemas()
        .get(schema_id)
        .ok_or_else(|| "schema does not exist".to_owned())?;
    let dimensions = match schema.body() {
        SchemaBody::FloatingPoint(FloatWidth::W32) | SchemaBody::Bool => Box::new([]),
        SchemaBody::Matrix {
            element,
            dimensions,
        } if matches!(element.as_ref(), SchemaBody::FloatingPoint(FloatWidth::W32)) => dimensions
            .iter()
            .map(|dimension| match dimension {
                DimensionExpr::Constant(value) => Ok(*value),
                _ => Err("matrix dimension is not compile-time constant".to_owned()),
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_boxed_slice(),
        body => {
            return Err(format!(
                "schema {body:?} is not fixed-shape f32 numeric data"
            ));
        }
    };
    fixed_shape_with_dimensions(artifact, schema_id, &dimensions)
}

fn fixed_shape_with_dimensions(
    artifact: &ProgramArtifact,
    schema: mech_core::SchemaId,
    dimensions: &[u64],
) -> Result<FixedShape, String> {
    let schema = artifact
        .schemas()
        .get(schema)
        .ok_or_else(|| "schema does not exist".to_owned())?;
    match schema.body() {
        SchemaBody::FloatingPoint(FloatWidth::W32) | SchemaBody::Bool if dimensions.is_empty() => {
            Ok(FixedShape::scalar())
        }
        SchemaBody::Matrix { element, .. }
            if matches!(element.as_ref(), SchemaBody::FloatingPoint(FloatWidth::W32)) =>
        {
            let dimensions = dimensions
                .iter()
                .map(|dimension| {
                    usize::try_from(*dimension)
                        .map_err(|_| "matrix dimension does not fit usize".to_owned())
                })
                .collect::<Result<Vec<_>, _>>()?;
            if dimensions.is_empty() || dimensions.len() > 2 {
                return Err("only scalar, vector, and matrix shapes are admitted".to_owned());
            }
            Ok(FixedShape {
                rows: dimensions[0],
                columns: dimensions.get(1).copied().unwrap_or(1),
            })
        }
        body => Err(format!(
            "schema {body:?} is not fixed-shape f32 numeric data"
        )),
    }
}

fn static_numeric_indices(data: &ValueData, maximum_elements: usize) -> Result<Vec<u64>, String> {
    match data {
        ValueData::Matrix(matrix) => {
            let elements = matrix.elements();
            if elements.len() > maximum_elements || elements.len() > MAX_STATIC_SELECTOR_ELEMENTS {
                return Err(format!(
                    "static selector cardinality {} exceeds the GPU planning limit {}",
                    elements.len(),
                    maximum_elements.min(MAX_STATIC_SELECTOR_ELEMENTS),
                ));
            }
            // This cache is also used to publish numeric values and follow
            // conversions to Index. It has no indexed matrix or axis extent.
            let mut indices = Vec::with_capacity(elements.len());
            for index in 0..elements.len() {
                let ordinal = mech_core::canonical_positional_ordinal_at(elements, index)
                    .map_err(|error| format!("invalid static selector: {error:?}"))?;
                indices.push(ordinal);
            }
            Ok(indices)
        }
        value => {
            if maximum_elements == 0 {
                return Err("static selector cardinality exceeds the GPU planning limit".to_owned());
            }
            mech_core::canonical_positional_ordinal(value)
                .map(|value| vec![value])
                .map_err(|error| format!("invalid static selector: {error:?}"))
        }
    }
}

fn canonical_static_range_endpoint(
    value: &ValueData,
    converted_to_index: bool,
) -> Result<Option<ValueData>, String> {
    let value = match value {
        value @ (ValueData::Index(_)
        | ValueData::U8(_)
        | ValueData::U16(_)
        | ValueData::U32(_)
        | ValueData::U64(_)
        | ValueData::U128(_)
        | ValueData::I8(_)
        | ValueData::I16(_)
        | ValueData::I32(_)
        | ValueData::I64(_)
        | ValueData::I128(_)
        | ValueData::F32(_)
        | ValueData::F64(_)) => value,
        _ => return Ok(None),
    };
    if converted_to_index {
        let ordinal = mech_core::canonical_positional_ordinal(value)
            .map_err(|error| format!("invalid static access/index conversion: {error:?}"))?;
        return Ok(Some(ValueData::Index(ordinal)));
    }
    Ok(Some(value.clone()))
}

fn artifact_constant_values(
    artifact: &ProgramArtifact,
    constant: mech_core::ConstantId,
) -> Result<Vec<f32>, String> {
    let value = artifact
        .constants()
        .get(constant)
        .ok_or_else(|| format!("constant {} does not exist", constant.get()))?;
    match value.data() {
        ValueData::F32(value) => Ok(vec![value.to_f32()]),
        ValueData::Matrix(matrix) => match matrix.elements() {
            SequenceView::F32(values) => {
                let shape = fixed_shape(artifact, value.schema())?;
                // ProgramArtifact snapshots are canonical row-major values;
                // the fixed-matrix register program follows Mech's
                // column-major runtime matrix contract.
                let row_major = values
                    .iter()
                    .map(|value| value.to_f32())
                    .collect::<Vec<_>>();
                let mut column_major = vec![0.0; row_major.len()];
                for row in 0..shape.rows {
                    for column in 0..shape.columns {
                        column_major[shape.index(row, column)] =
                            row_major[row * shape.columns + column];
                    }
                }
                Ok(column_major)
            }
            _ => Err("matrix constant is not f32".to_owned()),
        },
        _ => Err("constant is not f32 numeric data".to_owned()),
    }
}

fn initializer_values(
    activation: &mut mech_compute::ComputeActivationValues<'_>,
    initializer: Option<mech_engine::InitializerReference>,
    shape: FixedShape,
) -> Result<Vec<f32>, String> {
    let row_major = activation.initializer(initializer)?;
    if row_major.len() != shape.elements() {
        return Err(format!(
            "state initializer has {} elements, expected {}",
            row_major.len(),
            shape.elements()
        ));
    }
    let mut column_major = vec![0.0; row_major.len()];
    for row in 0..shape.rows {
        for column in 0..shape.columns {
            column_major[shape.index(row, column)] = row_major[row * shape.columns + column];
        }
    }
    Ok(column_major)
}

fn generate_wgsl(
    instances: u32,
    register_offsets: &BTreeMap<CellSlotId, usize>,
    instructions: &[ScalarInstruction],
    inputs: &[BatchedInput],
    states: &[BatchedState],
    constraints: &[BatchedConstraint],
) -> String {
    let mut shader = String::from("// Generic fixed-shape Mech batch kernel.\n");
    for input in inputs {
        shader.push_str(&format!(
            "@group(0) @binding({}) var<storage, read> input_{}: array<f32>;\n",
            input.binding,
            input.slot.get()
        ));
    }
    for state in states {
        if let Some(read_binding) = state.read_binding {
            shader.push_str(&format!(
                "@group(0) @binding({read_binding}) var<storage, read> state_read_{}: array<f32>;\n",
                state.slot.get()
            ));
        }
        shader.push_str(&format!(
            "@group(0) @binding({}) var<storage, read_write> state_write_{}: array<f32>;\n",
            state.write_binding,
            state.slot.get()
        ));
    }
    if !constraints.is_empty() {
        let binding = shader_binding_count(inputs, states);
        shader.push_str(&format!(
            "@group(0) @binding({binding}) var<storage, read_write> integrity_fault: array<atomic<u32>>;\n\n\
             fn record_integrity_fault(code: u32, instance: u32) {{\n\
               atomicAdd(&integrity_fault[0], 1u);\n\
               atomicMin(&integrity_fault[1], (instance << 8u) | code);\n\
             }}\n"
        ));
    }
    shader.push_str(&format!(
        "\n@compute @workgroup_size({WORKGROUP_SIZE})\nfn main(@builtin(global_invocation_id) gid: vec3<u32>) {{\n  let index = gid.x;\n  if (index >= {instances}u) {{ return; }}\n"
    ));
    for input in inputs {
        let offset = register_offsets[&input.slot];
        for component in 0..input.shape.elements() {
            shader.push_str(&format!(
                "  let r{} = input_{}[index * {}u + {}u];\n",
                offset + component,
                input.slot.get(),
                input.shape.elements(),
                component
            ));
        }
    }
    for state in states.iter().filter(|state| state.recurrence) {
        let offset = register_offsets[&state.slot];
        for component in 0..state.shape.elements() {
            shader.push_str(&format!(
                "  let r{} = state_read_{}[index * {}u + {}u];\n",
                offset + component,
                state.slot.get(),
                state.shape.elements(),
                component
            ));
        }
    }
    for instruction in instructions {
        shader.push_str(&format!(
            "  let r{} = {};\n",
            instruction.output,
            scalar_computation_wgsl(&instruction.computation)
        ));
    }
    if !constraints.is_empty() {
        shader.push_str("  var integrity_code = 0u;\n");
        for (index, constraint) in constraints.iter().enumerate() {
            let code = index + 1;
            shader.push_str(&format!(
                "  if (integrity_code == 0u && !{}) {{ integrity_code = {code}u; }}\n",
                scalar_predicate_wgsl(&constraint.predicate)
            ));
        }
        shader.push_str(
            "  if (integrity_code != 0u) { record_integrity_fault(integrity_code, index); }\n",
        );
    }
    for state in states {
        for (component, source) in state.update.iter().enumerate() {
            shader.push_str(&format!(
                "  state_write_{}[index * {}u + {}u] = {};\n",
                state.slot.get(),
                state.shape.elements(),
                component,
                scalar_operand_wgsl(*source)
            ));
        }
    }
    shader.push_str("}\n");
    shader
}

/// Physical ownership includes both halves of every ping-pong allocation.
/// Shader visibility includes only the halves used by the compute entry point.
fn shader_binding_count(inputs: &[BatchedInput], states: &[BatchedState]) -> u32 {
    inputs.len() as u32
        + states
            .iter()
            .map(|state| 1 + u32::from(state.read_binding.is_some()))
            .sum::<u32>()
}

#[cfg(test)]
mod axis_tests {
    use super::*;
    use mech_engine::{
        ExecutableNodeBody, OutputDeclaration, ProgramArtifactDraft, SlotDeclaration,
    };

    fn compile_fixed_source(source: &str) -> ProgramArtifact {
        mech_runtime::RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_native_plan_catalog())
            .build_compiler()
            .unwrap()
            .compile_source_artifact(source)
            .unwrap()
            .into_artifact()
    }

    fn typed_selector(kind: &str, value: u8) -> String {
        match kind {
            "f32" => format!("{value}.9<f32>"),
            "f64" => format!("{value}.9"),
            _ => format!("{value}<{kind}>"),
        }
    }

    #[test]
    fn scalar_instruction_expansion_is_admitted_before_cartesian_emission() {
        let exact =
            plan_scalar_instruction_expansion(MAX_SCALAR_INSTRUCTIONS as usize - 6, 2, 3, 1)
                .unwrap();
        assert_eq!(exact.additional, 6);
        assert_eq!(exact.total, MAX_SCALAR_INSTRUCTIONS);
        assert!(matches!(
            plan_scalar_instruction_expansion(
                MAX_SCALAR_INSTRUCTIONS as usize - 5,
                2,
                3,
                1,
            ),
            Err(mech_core::MemoryPlanError::TargetLimitExceeded {
                violation: mech_core::MemoryBudgetViolation {
                    dimension: mech_core::MemoryBudgetDimension::ScalarInstructions,
                    required,
                    limit: MAX_SCALAR_INSTRUCTIONS,
                    ..
                },
            }) if required == MAX_SCALAR_INSTRUCTIONS + 1
        ));
        assert!(matches!(
            plan_scalar_instruction_expansion(0, usize::MAX, usize::MAX, usize::MAX),
            Err(mech_core::MemoryPlanError::ArithmeticOverflow {
                field: "scalar instruction expansion",
            })
        ));
        assert_eq!(
            plan_scalar_instruction_expansion(0, 1_024, 1_024, 16)
                .unwrap()
                .total,
            MAX_SCALAR_INSTRUCTIONS
        );
        assert!(matches!(
            plan_scalar_instruction_expansion(0, 1_024, 1_024, 17),
            Err(mech_core::MemoryPlanError::TargetLimitExceeded { .. })
        ));
        assert_eq!(sum_products_work(0), Ok(1));
        assert_eq!(
            scalar_computation_wgsl(&ScalarComputation::SumProducts(Vec::new())),
            "0.0"
        );
        assert_eq!(sum_products_work(16), Ok(17));
        assert!(sum_products_work(usize::MAX).is_err());
        assert!(matches!(
            plan_scalar_instruction_expansion(
                MAX_SCALAR_INSTRUCTIONS as usize,
                1,
                1,
                sum_products_work(0).unwrap(),
            ),
            Err(mech_core::MemoryPlanError::TargetLimitExceeded { .. })
        ));
    }

    #[test]
    fn legacy_matrix_multiply_artifacts_remain_gpu_lowerable() {
        let artifact = compile_fixed_source(
            "matrix := [1f32 2f32; 3f32 4f32]\nproduct := matrix/matmul(matrix, matrix)\nproduct\n",
        );
        let mut nodes = artifact.nodes().to_vec();
        let operation = nodes
            .iter_mut()
            .find_map(|node| match &mut node.body {
                ExecutableNodeBody::Operation(operation)
                    if operation.operation.module_path.as_ref() == ["matrix"]
                        && operation.operation.operation_name == "matmul" =>
                {
                    Some(operation)
                }
                _ => None,
            })
            .expect("matrix product node must exist");
        operation.operation.operation_name = "multiply".to_owned();
        let legacy = ProgramArtifactDraft {
            schemas: artifact.schemas().clone(),
            constants: artifact.constants().clone(),
            contracts: artifact.contracts().clone(),
            requirements: artifact.requirements().clone(),
            inputs: artifact.inputs().into(),
            slots: artifact.slots().into(),
            nodes: nodes.into_boxed_slice(),
            bindings: artifact.bindings().into(),
            outputs: artifact.outputs().into(),
            constraints: artifact.constraints().into(),
            compute_regions: artifact.compute_regions().into(),
        }
        .finalize()
        .unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(
            &mech_engine::encode_program_artifact_bytecode_v1(&legacy).unwrap(),
        )
        .unwrap();

        let inputs = BTreeMap::new();
        let expected = [7.0, 15.0, 10.0, 22.0].repeat(3);
        let mut expected_interface = None;
        for (label, artifact) in [
            ("canonical matmul", &artifact),
            ("legacy multiply", &legacy),
            ("decoded legacy multiply", &decoded),
        ] {
            let kernel = crate::ComputeLowerer.compile_batched(artifact, 3).unwrap();
            let interface = kernel.compute_program().interface();
            assert_eq!(interface.outputs.len(), 1, "{label}");
            let output = &interface.outputs[0];
            assert_eq!(output.dimensions.as_ref(), [2, 2], "{label}");
            if let Some(expected_interface) = &expected_interface {
                assert_eq!(interface, expected_interface, "{label}");
            } else {
                expected_interface = Some(interface.clone());
            }
            let mut scalar = kernel.prepare_cpu(&inputs).unwrap();
            scalar.dispatch_turns(1).unwrap();
            assert_eq!(scalar.state()[&output.slot], expected, "{label} scalar");
            let mut simd = kernel.prepare_simd_cpu(&inputs).unwrap();
            simd.dispatch_turns(1).unwrap();
            assert_eq!(simd.state()[&output.slot], expected, "{label} SIMD");

            #[cfg(feature = "native")]
            match kernel.prepare_resident(&inputs) {
                Ok(mut gpu) => {
                    eprintln!("{label} actual WebGPU adapter: {}", gpu.adapter());
                    gpu.dispatch_turns(1).unwrap();
                    let (_, values) = gpu.read_published_state().unwrap();
                    assert_eq!(values[&output.slot], expected, "{label} WebGPU");
                }
                Err(BatchedExecutionError::Native(message))
                    if message == "GPU adapter unavailable" =>
                {
                    assert!(
                        std::env::var("MECH_REQUIRE_GPU").as_deref() != Ok("1"),
                        "{label}: required actual WebGPU adapter unavailable"
                    );
                    eprintln!("SKIP {label} WebGPU execution: adapter unavailable");
                }
                Err(error) => panic!("{label} WebGPU preparation failed: {error}"),
            }
        }
    }

    #[test]
    fn directly_published_inputs_define_fixed_shape_batch_storage() {
        let artifact = compile_fixed_source("value := signal<f32>\nvalue\n");
        let inputs = BTreeMap::from([("signal".to_owned(), vec![1.0, 2.0, 3.0])]);
        let kernel = crate::ComputeLowerer.compile_batched(&artifact, 3).unwrap();

        assert_eq!(kernel.instances(), 3);
        assert_eq!(kernel.inputs().collect::<Vec<_>>(), vec![("signal", 1)]);
        let program = kernel.compute_program();
        let output = &program.interface().outputs[0];
        assert_eq!(output.name.as_ref(), "result");
        assert_eq!(
            output.slot,
            program.interface().input_named("signal").unwrap().slot
        );
        assert!(
            program
                .fixed_shape_storage()
                .unwrap()
                .publications
                .is_empty()
        );
        assert!(kernel.physical_states().is_empty());
        let mut session = kernel.prepare_cpu(&inputs).unwrap();
        assert_eq!(session.attempted_turns(), 0);
        assert_eq!(session.input_values()[&output.slot], [1.0, 2.0, 3.0]);
        session.dispatch_turns(1).unwrap();
        assert!(session.state().is_empty());
        assert_eq!(session.input_values()[&output.slot], [1.0, 2.0, 3.0]);
    }

    #[test]
    fn published_static_selector_remains_materialized() {
        for (range, operation_name, expected) in [
            ("1f32..=2f32", "range/inclusive", [1.0, 2.0]),
            ("1f32..3f32", "range/exclusive", [1.0, 2.0]),
            ("1f32..2f32..=3f32", "range/inclusive-increment", [1.0, 3.0]),
            ("1f32..2f32..4f32", "range/exclusive-increment", [1.0, 3.0]),
        ] {
            let source_artifact = compile_fixed_source(&format!(
                "selector := {range}\nvalues := [10f32; 20f32; 30f32]\nselected := values[selector]\nselected\n",
            ));
            let selector = source_artifact
                .nodes()
                .iter()
                .find_map(|node| {
                    let operation = node.as_operation()?;
                    (display_operation(&operation.operation) == operation_name)
                        .then(|| operation.output_bindings.clone())
                })
                .and_then(|bindings| {
                    bindings.into_iter().find_map(|binding| {
                        let BindingDeclaration::Output { target, .. } =
                            source_artifact.bindings().get(binding as usize)?
                        else {
                            return None;
                        };
                        Some(*target)
                    })
                })
                .expect("the range producer must have an output slot");
            let selector_schema = source_artifact.slots()[selector.get() as usize].schema;
            let mut outputs = source_artifact.outputs().to_vec();
            let output_id = mech_core::OutputId(outputs.len() as u32);
            let mut slots = source_artifact.slots().to_vec();
            let output_slot = CellSlotId(slots.len() as u32);
            slots.push(SlotDeclaration {
                slot: output_slot,
                schema: selector_schema,
                role: SlotRole::Output,
                producer: ProducerReference::Output {
                    output: output_id,
                    source: ArtifactSource::Slot(selector),
                },
                initializer: None,
            });
            outputs.push(OutputDeclaration {
                output: output_id,
                name: "selector".to_owned(),
                interactive_binding: None,
                source: output_slot,
                schema: selector_schema,
            });
            let artifact = ProgramArtifactDraft {
                schemas: source_artifact.schemas().clone(),
                constants: source_artifact.constants().clone(),
                contracts: source_artifact.contracts().clone(),
                requirements: source_artifact.requirements().clone(),
                inputs: source_artifact.inputs().into(),
                slots: slots.into_boxed_slice(),
                nodes: source_artifact.nodes().into(),
                bindings: source_artifact.bindings().into(),
                outputs: outputs.into_boxed_slice(),
                constraints: source_artifact.constraints().into(),
                compute_regions: source_artifact.compute_regions().into(),
            }
            .finalize()
            .unwrap();
            assert!(artifact.outputs().iter().any(|output| {
                physical_publication_slot(&artifact, output.source) == Some(selector)
            }));

            let decoded = mech_engine::decode_program_artifact_bytecode_v1(
                &mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap(),
            )
            .unwrap();
            for artifact in [&artifact, &decoded] {
                let selected = physical_publication_slot(artifact, artifact.outputs()[0].source)
                    .expect("selected publication must retain its physical slot");
                let kernel = crate::ComputeLowerer.compile_batched(artifact, 2).unwrap();
                let storage = kernel.compute_program().fixed_shape_storage().unwrap();
                assert!(storage.publications.iter().any(|publication| {
                    publication.slot == selector && publication.shape.elements() == 2
                }));
                let mut session = kernel.prepare_cpu(&BTreeMap::new()).unwrap();
                session.dispatch_turns(1).unwrap();
                assert_eq!(session.state()[&selector], expected.repeat(2), "{range}");
                let selected_values = expected.map(|index| index * 10.0).repeat(2);
                assert_eq!(session.state()[&selected], selected_values, "{range}");
            }
        }
    }

    #[test]
    fn tuple_published_static_selectors_share_the_interface_publication_contract() {
        for (range, operation_name, expected) in [
            ("1f32..=2f32", "range/inclusive", [1.0, 2.0]),
            ("1f32..3f32", "range/exclusive", [1.0, 2.0]),
            ("1f32..2f32..=3f32", "range/inclusive-increment", [1.0, 3.0]),
            ("1f32..2f32..4f32", "range/exclusive-increment", [1.0, 3.0]),
        ] {
            for (publication, positions, publishes_input) in [
                ("(selected, selector)", 2, false),
                ("((selected, selector), (selector, extra))", 4, true),
                ("(selector, (selected, selector))", 3, false),
            ] {
                let artifact = compile_fixed_source(&format!(
                    "extra := sample<f32>\nselector := {range}\nvalues := [10f32; 20f32; 30f32]\nselected := values[selector]\n{publication}\n"
                ));
                assert!(
                    artifact
                        .nodes()
                        .iter()
                        .any(
                            |node| node
                                .as_operation()
                                .is_some_and(|node| display_operation(&node.operation)
                                    == "core/composite-pack")
                        )
                );
                let selector = artifact
                    .nodes()
                    .iter()
                    .find_map(|node| {
                        let node = node.as_operation()?;
                        if display_operation(&node.operation) != operation_name {
                            return None;
                        }
                        node.output_bindings.clone().find_map(|binding| {
                            match artifact.bindings().get(binding as usize)? {
                                BindingDeclaration::Output { target, .. } => Some(*target),
                                _ => None,
                            }
                        })
                    })
                    .expect("source must retain the range producer");
                let decoded = mech_engine::decode_program_artifact_bytecode_v1(
                    &mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap(),
                )
                .unwrap();
                for artifact in [&artifact, &decoded] {
                    let interface = build_compute_region_interface(artifact, None).unwrap();
                    assert_eq!(interface.outputs.len(), positions, "{publication}");
                    let selected = interface
                        .outputs
                        .iter()
                        .find(|output| output.slot != selector && !output.dimensions.is_empty())
                        .expect("selected matrix must have a physical publication")
                        .slot;
                    for output in &interface.outputs {
                        if output.slot == selector {
                            assert_eq!(output.dimensions.as_ref(), [1, 2]);
                        } else if output.slot == selected {
                            assert_eq!(output.dimensions.as_ref(), [2, 1]);
                        }
                    }
                    let kernel = crate::ComputeLowerer.compile_batched(artifact, 2).unwrap();
                    assert_eq!(kernel.compute_program().interface(), &interface);
                    let storage = kernel.compute_program().fixed_shape_storage().unwrap();
                    assert_eq!(storage.publications.len(), 2);
                    assert_eq!(
                        storage
                            .publications
                            .iter()
                            .filter(|value| value.slot == selector)
                            .count(),
                        1
                    );
                    assert!(
                        storage
                            .publications
                            .iter()
                            .any(|value| value.slot == selector
                                && value.shape
                                    == FixedShape {
                                        rows: 1,
                                        columns: 2
                                    })
                    );
                    assert!(
                        storage
                            .publications
                            .iter()
                            .any(|value| value.slot == selected
                                && value.shape
                                    == FixedShape {
                                        rows: 2,
                                        columns: 1
                                    })
                    );
                    let inputs = BTreeMap::from([("sample".to_owned(), vec![7.0, 11.0])]);
                    let mut session = kernel.prepare_cpu(&inputs).unwrap();
                    session.dispatch_turns(1).unwrap();
                    assert_eq!(
                        session.state()[&selector],
                        expected.repeat(2),
                        "{publication}: {range}"
                    );
                    assert_eq!(
                        session.state()[&selected],
                        expected.map(|index| index * 10.0).repeat(2),
                        "{publication}: {range}"
                    );
                    if publishes_input {
                        let input = interface
                            .inputs
                            .iter()
                            .find(|input| input.name.as_ref() == "sample")
                            .unwrap();
                        assert!(
                            interface
                                .outputs
                                .iter()
                                .any(|output| output.slot == input.slot)
                        );
                        assert!(!session.state().contains_key(&input.slot));
                        assert_eq!(session.input_values()[&input.slot], [7.0, 11.0]);
                    }
                }
            }
        }
    }

    #[test]
    fn declared_access_axis_disambiguates_square_matrix_selection() {
        let square = FixedShape {
            rows: 3,
            columns: 3,
        };
        let selector = vec![2, 0, 1];
        assert_eq!(
            matrix_selector_access_axes(
                ResolvedSelectionMode::Rows,
                square,
                selector.clone(),
                None,
            ),
            Ok((selector.clone(), vec![0, 1, 2]))
        );
        assert_eq!(
            matrix_selector_access_axes(
                ResolvedSelectionMode::Columns,
                square,
                selector.clone(),
                None,
            ),
            Ok((vec![0, 1, 2], selector.clone()))
        );
        assert!(
            matrix_selector_access_axes(
                ResolvedSelectionMode::LinearGather,
                square,
                selector,
                None,
            )
            .is_err()
        );
    }

    #[test]
    fn rectangular_linear_selection_uses_cardinality_and_preserves_duplicates() {
        let source = FixedShape {
            rows: 2,
            columns: 3,
        };
        assert_eq!(
            linear_access_components(
                ResolvedSelectionMode::LinearScalar,
                source,
                FixedShape::scalar(),
                vec![5],
            ),
            Ok(vec![5]),
        );
        let result = FixedShape {
            rows: 1,
            columns: 3,
        };
        assert_eq!(
            linear_access_components(
                ResolvedSelectionMode::LinearGather,
                source,
                result,
                vec![5, 0, 5],
            ),
            Ok(vec![5, 0, 5]),
        );
        assert!(
            linear_access_components(
                ResolvedSelectionMode::LinearGather,
                source,
                result,
                vec![6, 0, 5],
            )
            .is_err()
        );
        assert!(
            linear_access_components(
                ResolvedSelectionMode::LinearScalar,
                source,
                result,
                vec![5, 0, 5],
            )
            .is_err()
        );
    }

    #[test]
    fn rectangular_axis_and_rectangle_modes_preserve_selector_order() {
        let source = FixedShape {
            rows: 2,
            columns: 3,
        };
        assert_eq!(
            matrix_selector_access_axes(ResolvedSelectionMode::Rows, source, vec![1, 0, 1], None,),
            Ok((vec![1, 0, 1], vec![0, 1, 2])),
        );
        assert_eq!(
            matrix_selector_access_axes(
                ResolvedSelectionMode::Columns,
                source,
                vec![2, 0, 2],
                None,
            ),
            Ok((vec![0, 1], vec![2, 0, 2])),
        );
        assert_eq!(
            matrix_selector_access_axes(
                ResolvedSelectionMode::Rectangle,
                source,
                vec![1, 0, 1],
                Some(vec![2, 0, 2]),
            ),
            Ok((vec![1, 0, 1], vec![2, 0, 2])),
        );
        assert!(
            matrix_selector_access_axes(
                ResolvedSelectionMode::Rows,
                source,
                vec![1],
                Some(vec![2]),
            )
            .is_err(),
        );
    }

    #[test]
    fn static_float_selectors_use_source_truncation_semantics() {
        for value in [
            ValueData::Index(1),
            ValueData::U8(1),
            ValueData::U16(1),
            ValueData::U32(1),
            ValueData::U64(1),
            ValueData::U128(1),
            ValueData::I8(1),
            ValueData::I16(1),
            ValueData::I32(1),
            ValueData::I64(1),
            ValueData::I128(1),
        ] {
            assert_eq!(
                static_numeric_indices(&value, MAX_STATIC_SELECTOR_ELEMENTS),
                Ok(vec![1]),
                "{value:?}",
            );
        }
        assert_eq!(
            static_numeric_indices(
                &ValueData::F64(mech_core::snapshot::F64Bits::from_f64(2.75,)),
                MAX_STATIC_SELECTOR_ELEMENTS
            ),
            Ok(vec![2]),
        );
        assert_eq!(
            static_numeric_indices(
                &ValueData::F32(mech_core::snapshot::F32Bits::from_f32(1.99,)),
                MAX_STATIC_SELECTOR_ELEMENTS
            ),
            Ok(vec![1]),
        );
        assert!(
            static_numeric_indices(
                &ValueData::F64(mech_core::snapshot::F64Bits::from_f64(f64::INFINITY,)),
                MAX_STATIC_SELECTOR_ELEMENTS
            )
            .is_err()
        );
        assert!(
            static_numeric_indices(
                &ValueData::F64(mech_core::snapshot::F64Bits::from_f64(-1.0,)),
                MAX_STATIC_SELECTOR_ELEMENTS
            )
            .is_err()
        );
        assert!(
            static_numeric_indices(
                &ValueData::F64(mech_core::snapshot::F64Bits::from_f64(0.5,)),
                MAX_STATIC_SELECTOR_ELEMENTS
            )
            .is_err()
        );
        assert!(
            static_numeric_indices(
                &ValueData::F64(mech_core::snapshot::F64Bits::from_f64(
                    f64::from(u32::MAX) + 1.0,
                )),
                MAX_STATIC_SELECTOR_ELEMENTS
            )
            .is_err()
        );
    }

    #[test]
    fn static_range_endpoints_preserve_declared_index_conversion() {
        let fractional = ValueData::F64(mech_core::snapshot::F64Bits::from_f64(1.9));
        let raw = canonical_static_range_endpoint(&fractional, false)
            .unwrap()
            .unwrap();
        assert!(matches!(raw, ValueData::F64(value) if value.to_f64() == 1.9));
        let converted = canonical_static_range_endpoint(&fractional, true)
            .unwrap()
            .unwrap();
        assert!(matches!(converted, ValueData::Index(1)));
        assert!(
            canonical_static_range_endpoint(
                &ValueData::F64(mech_core::snapshot::F64Bits::from_f64(-1.0)),
                true,
            )
            .is_err()
        );
    }

    #[test]
    fn batched_relative_constants_use_the_consuming_matrix_extent() {
        let negative = mech_core::snapshot::F64Bits::from_f64(-1.0);
        let unbound = mech_core::snapshot::MatrixValue::from_f64_elements(Box::new([negative]));
        assert!(static_numeric_indices(&ValueData::Matrix(unbound), 1).is_err());
        let mut compiler = mech_runtime::RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_native_plan_catalog())
            .build_compiler()
            .unwrap();
        let source = "~result := 0f32\na := [1f32 2f32]\nb := [3f32 4f32 5f32]\nresult = a[-1] + b[-1]\nresult";
        let artifact = compiler
            .compile_source_artifact(source)
            .unwrap()
            .into_artifact();
        let kernel = crate::ComputeLowerer.compile_batched(&artifact, 1).unwrap();
        let mut session = kernel.prepare_cpu(&BTreeMap::new()).unwrap();
        session.dispatch_turns(1).unwrap();
        assert!(session.state().values().any(|v| v.as_slice() == [7.0]));
    }

    #[test]
    fn batched_relative_ranges_preserve_direction_and_increment() {
        let mut compiler = mech_runtime::RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_native_plan_catalog())
            .build_compiler()
            .unwrap();
        for selector in ["-1..=-3", "-1..-4", "-1..-1..=-3", "-1..-1..-4"] {
            let source = format!(
                "~picked := [0f32;0f32;0f32]\na := [1f32 2f32 3f32 4f32]\npicked = a[{selector}]\npicked"
            );
            let artifact = compiler
                .compile_source_artifact(&source)
                .unwrap()
                .into_artifact();
            let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
            let artifact = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
            let kernel = crate::ComputeLowerer.compile_batched(&artifact, 1).unwrap();
            let mut session = kernel.prepare_cpu(&BTreeMap::new()).unwrap();
            session.dispatch_turns(1).unwrap();
            assert!(
                session
                    .state()
                    .values()
                    .any(|v| v.as_slice() == [4.0, 3.0, 2.0]),
                "{selector}"
            );
        }
    }

    #[test]
    fn range_produced_gpu_selectors_use_bounded_source_typed_semantics() {
        let mut compiler = mech_runtime::RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_native_plan_catalog())
            .build_compiler()
            .unwrap();
        for selector in [
            "1<u64>..3<u64>",
            "1<u64>..1<u64>..3<u64>",
            "1<u64>..=2<u64>",
            "1<u64>..1<u64>..=2<u64>",
        ] {
            let source = format!(
                "~result := [0f32; 0f32]\nmatrix := [7f32 9f32]\nselector := {selector}\nresult = matrix[selector]\nresult"
            );
            let artifact = compiler
                .compile_source_artifact(&source)
                .unwrap_or_else(|error| panic!("{selector} did not compile: {error:?}"))
                .into_artifact();
            let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact)
                .unwrap_or_else(|error| panic!("{selector} did not encode: {error:?}"));
            let artifact = mech_engine::decode_program_artifact_bytecode_v1(&bytes)
                .unwrap_or_else(|error| panic!("{selector} did not decode: {error:?}"));
            let kernel = crate::ComputeLowerer
                .compile_batched(&artifact, 1)
                .unwrap_or_else(|error| panic!("{selector} did not lower: {error:?}"));
            let mut session = kernel.prepare_cpu(&BTreeMap::new()).unwrap();
            session.dispatch_turns(1).unwrap();
            assert!(
                session
                    .state()
                    .values()
                    .any(|values| values.as_slice() == [7.0, 9.0]),
                "{selector} did not preserve the canonical selector values"
            );
        }

        let fractional = "~result := [0f32]\nmatrix := [7f32 9f32]\nselector := 1.9..=2.1\nresult = matrix[selector]\nresult";
        let artifact = compiler
            .compile_source_artifact(fractional)
            .unwrap()
            .into_artifact();
        crate::ComputeLowerer.compile_batched(&artifact, 1).unwrap();
    }

    #[test]
    fn generated_selector_family_survives_bytecode_and_gpu_static_lowering() {
        let mut compiler = mech_runtime::RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_native_plan_catalog())
            .build_compiler()
            .unwrap();
        for kind in [
            "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128", "f32", "f64",
        ] {
            let first = typed_selector(kind, 1);
            let second = typed_selector(kind, 2);
            let fourth = typed_selector(kind, 4);
            let cases = [
                (
                    format!(
                        "~result := 0f32\nmatrix := [1f32 2f32; 3f32 4f32]\nselector := {first}\nresult = matrix[selector]\nresult"
                    ),
                    ResolvedSelectionMode::LinearScalar,
                    vec![1.0],
                ),
                (
                    format!(
                        "~result := [0f32; 0f32; 0f32]\nmatrix := [1f32 2f32; 3f32 4f32]\nselectors := [{fourth} {first} {fourth}]\nresult = matrix[selectors]\nresult"
                    ),
                    ResolvedSelectionMode::LinearGather,
                    vec![4.0, 1.0, 4.0],
                ),
                (
                    format!(
                        "~result := [0f32 0f32]\nmatrix := [1f32 2f32; 3f32 4f32]\nselector := {second}\nresult = matrix[selector,:]\nresult"
                    ),
                    ResolvedSelectionMode::Rows,
                    vec![3.0, 4.0],
                ),
                (
                    format!(
                        "~result := [0f32; 0f32]\nmatrix := [1f32 2f32; 3f32 4f32]\nselector := {second}\nresult = matrix[:,selector]\nresult"
                    ),
                    ResolvedSelectionMode::Columns,
                    vec![2.0, 4.0],
                ),
                (
                    format!(
                        "~result := 0f32\nmatrix := [1f32 2f32; 3f32 4f32]\nrow := {second}\ncolumn := {first}\nresult = matrix[row,column]\nresult"
                    ),
                    ResolvedSelectionMode::Rectangle,
                    vec![3.0],
                ),
            ];
            for (source, expected_mode, expected) in cases {
                let artifact = compiler
                    .compile_source_artifact(&source)
                    .unwrap_or_else(|error| panic!("{kind} GPU source did not compile: {error:?}"))
                    .into_artifact();
                let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact)
                    .unwrap_or_else(|error| {
                        panic!("{kind} GPU artifact did not encode: {error:?}")
                    });
                let artifact = mech_engine::decode_program_artifact_bytecode_v1(&bytes)
                    .unwrap_or_else(|error| {
                        panic!("{kind} GPU artifact did not decode: {error:?}")
                    });
                let kernel = crate::ComputeLowerer
                    .compile_batched(&artifact, 1)
                    .unwrap_or_else(|error| {
                        panic!("{kind} GPU lowering failed for {source:?}: {error:?}")
                    });
                let access = kernel
                    .concrete_execution_cases()
                    .iter()
                    .find(|case| case.operation.module_path.as_ref() == ["access"])
                    .unwrap_or_else(|| panic!("{kind} produced no GPU access witness: {source:?}"));
                assert_eq!(
                    access.operation.resolved_selection_mode(
                        usize::from(expected_mode == ResolvedSelectionMode::Rectangle) + 1
                    ),
                    Some(expected_mode),
                    "{kind}: {source}",
                );
                let mut session = kernel.prepare_cpu(&BTreeMap::new()).unwrap();
                session.dispatch_turns(1).unwrap();
                let actual =
                    session.state().values().next().unwrap_or_else(|| {
                        panic!("{kind} produced no GPU-backed state: {source:?}")
                    });
                assert_eq!(actual, &expected, "{kind}: {source}");
            }

            for source in [
                format!(
                    "~matrix := [1f32 2f32; 3f32 4f32]\nselector := {first}\nmatrix[selector] = 9f32\nmatrix"
                ),
                format!(
                    "~matrix := [1f32 2f32; 3f32 4f32]\nselector := {second}\nmatrix[selector,:] = [9f32 10f32]\nmatrix"
                ),
                format!(
                    "~matrix := [1f32 2f32; 3f32 4f32]\nselector := {second}\nmatrix[:,selector] = [9f32; 10f32]\nmatrix"
                ),
                format!(
                    "~matrix := [1f32 2f32; 3f32 4f32]\nrow := {second}\ncolumn := {first}\nmatrix[row,column] = 9f32\nmatrix"
                ),
            ] {
                let artifact = compiler
                    .compile_source_artifact(&source)
                    .unwrap_or_else(|error| {
                        panic!("{kind} GPU-unavailable source did not compile: {error:?}")
                    })
                    .into_artifact();
                let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact)
                    .unwrap_or_else(|error| panic!("{kind} assignment did not encode: {error:?}"));
                let artifact = mech_engine::decode_program_artifact_bytecode_v1(&bytes)
                    .unwrap_or_else(|error| panic!("{kind} assignment did not decode: {error:?}"));
                let error = crate::ComputeLowerer
                    .compile_batched(&artifact, 1)
                    .unwrap_err();
                assert!(
                    error.diagnostics().iter().all(
                        |diagnostic| diagnostic.code == GpuDiagnosticCode::OperationUnsupported
                    ),
                    "{kind} assignment must fail at GPU target admission: {error:?}",
                );
                assert!(
                    error.diagnostics().iter().any(|diagnostic| {
                        diagnostic
                            .operation
                            .as_deref()
                            .is_some_and(|operation| operation.starts_with("core/assign"))
                    }),
                    "{kind} assignment must name the unavailable target operation: {error:?}",
                );
            }
        }
    }

    #[test]
    fn gpu_matrix_solve_rejects_singular_inputs_without_publishing() {
        let source = "GPU matrix solve\n\
                      ===============================================================================\n\n\
                      @worker := compute://worker/kernel{:write(input/coefficients), :write(input/rhs), :write(turn)}\n\
                      @worker/input/coefficients <- [4f32 1f32; 2f32 3f32]\n\
                      @worker/input/rhs <- [1f32; 2f32]\n\
                      @worker/turn <- 1\n\n\
                      portable singular solve @compute\n\
                      -------------------------------------------------------------------------------\n\
                      coefficients := [4f32 1f32; 2f32 3f32]\n\
                      rhs := [1f32; 2f32]\n\
                      ~result := [7f32; 8f32]\n\
                      result = coefficients \\ rhs\n\
                      result\n";
        let document = mech_runtime::SourceDocument::parse_resolved(
            "test://gpu-singular-solve",
            mech_syntax::document::Revision(0),
            Arc::<str>::from(source),
            mech_syntax::document::ParseConfig::default(),
        )
        .unwrap();
        let planning_inputs = BTreeMap::from([
            (
                "source-coefficients".to_owned(),
                mech_runtime::RuntimeHostInputValue::F32Matrix {
                    rows: 2,
                    columns: 2,
                    values: vec![4.0, 2.0, 1.0, 3.0],
                },
            ),
            (
                "source-rhs".to_owned(),
                mech_runtime::RuntimeHostInputValue::F32Matrix {
                    rows: 2,
                    columns: 1,
                    values: vec![1.0, 2.0],
                },
            ),
        ]);
        let values = planning_inputs
            .iter()
            .map(|(name, value)| (name.clone(), value.clone().into_value().unwrap()))
            .collect::<BTreeMap<_, _>>();
        let schemas = values
            .iter()
            .map(|(name, value)| {
                (
                    name.clone(),
                    mech_core::ValueCell::from_snapshot(value.clone())
                        .unwrap()
                        .closed_schema_body()
                        .unwrap(),
                )
            })
            .collect();
        let external = BTreeSet::from(["coefficients".to_owned(), "rhs".to_owned()]);
        let prepared = mech_engine::CanonicalSourceFrontend
            .prepare_mixed_document_with_planning_contract(
                &document.document(),
                mech_stdlib::source_native_plan_catalog(),
                schemas,
                BTreeMap::new(),
                &external,
                &BTreeSet::new(),
                &BTreeSet::new(),
            )
            .unwrap();
        let constants = prepared
            .compute
            .program()
            .inputs
            .iter()
            .enumerate()
            .filter(|(_, input)| !external.contains(&input.name))
            .map(|(ordinal, input)| (ordinal as u32, values[&input.name].clone()))
            .collect::<Vec<_>>();
        let artifact = prepared
            .compute
            .bind_input_constants(&constants)
            .unwrap()
            .compile_artifact()
            .unwrap();
        let activation_inputs = BTreeMap::from([
            ("coefficients".to_owned(), vec![1.0, 2.0, 2.0, 4.0]),
            ("rhs".to_owned(), vec![1.0, 2.0]),
        ]);
        let kernel = crate::ComputeLowerer
            .compile_broadcast(&artifact, &activation_inputs)
            .unwrap();
        let mut session = kernel.prepare_cpu(&activation_inputs).unwrap();
        let before = session.state().clone();
        let error = session.dispatch_turns(1).unwrap_err();
        assert!(
            matches!(error, BatchedExecutionError::Integrity(_)),
            "singular solve returned {error:?}"
        );
        assert_eq!(session.state(), &before);
        assert!(
            session
                .last_fault()
                .is_some_and(|fault| fault.constraint_name.contains("nonsingular"))
        );
        assert!(before.values().any(|values| values == &[7.0, 8.0]));
    }

    #[test]
    fn gpu_matrix_solve_guard_rejects_zero_and_nonfinite_results() {
        let valid = |denominator, result| {
            matrix_solve_validity_predicate(
                ScalarOperand::Constant(denominator),
                [ScalarOperand::Constant(result)],
            )
            .evaluate(&[])
        };
        assert!(valid(2.0, 3.0));
        assert!(!valid(0.0, 3.0));
        assert!(!valid(f32::NAN, 3.0));
        assert!(!valid(f32::INFINITY, 3.0));
        assert!(!valid(2.0, f32::INFINITY));
        assert!(!valid(2.0, f32::NAN));
    }
}

#[cfg(feature = "native")]
mod native {
    use std::{
        collections::{BTreeMap, BTreeSet},
        rc::Rc,
        sync::mpsc,
        time::{Duration, Instant},
    };

    use mech_core::{
        CellSlotId, DeviceSubmissionHold, IntegrityConstraintId, MemoryObjectId,
        PreparedDeviceSubmission,
    };
    use wgpu::util::DeviceExt;

    use super::{
        BatchedExecutionError, BatchedFaultRecorder, BatchedIntegrityFault, FixedShapeKernel,
    };
    use crate::{
        GpuBindingAccess, GpuExecutionBindingRole, GpuPlanConstraint, GpuPlanInitialValues,
    };

    const GPU_FAULT_WORDS: usize = 2;

    struct BufferMapCleanup<'a>(&'a wgpu::Buffer);

    impl Drop for BufferMapCleanup<'_> {
        fn drop(&mut self) {
            self.0.unmap();
        }
    }

    pub struct BatchedResidentGpuSession {
        adapter: String,
        pipeline: wgpu::ComputePipeline,
        bind_groups: [wgpu::BindGroup; 2],
        _registered_buffers: Vec<Rc<crate::RegisteredDeviceBuffer>>,
        input_buffers: BTreeMap<CellSlotId, Rc<crate::RegisteredDeviceBuffer>>,
        output_buffers: [BTreeMap<CellSlotId, Rc<crate::RegisteredDeviceBuffer>>; 2],
        output_elements: BTreeMap<CellSlotId, usize>,
        output_elements_per_instance: BTreeMap<CellSlotId, usize>,
        output_readbacks: BTreeMap<CellSlotId, crate::RegisteredDeviceBuffer>,
        constraints: Box<[GpuPlanConstraint]>,
        integrity_fault: Option<Rc<crate::RegisteredDeviceBuffer>>,
        integrity_readback: Option<crate::RegisteredDeviceBuffer>,
        workgroups: u32,
        next_group: usize,
        last_output_group: Option<usize>,
        faults: BatchedFaultRecorder,
        memory_plan: crate::PlannedGpuExecution,
        input_objects: BTreeMap<CellSlotId, MemoryObjectId>,
        input_submissions: BTreeMap<CellSlotId, PreparedDeviceSubmission>,
        dispatch_submission: PreparedDeviceSubmission,
        checked_dispatch_submission: PreparedDeviceSubmission,
        readback_submission: PreparedDeviceSubmission,
        submission_tracker: crate::DeviceSubmissionTracker,
        queued_uploads: Vec<(MemoryObjectId, DeviceSubmissionHold)>,
        managed_memory: crate::ManagedGpuMemory,
        queue: wgpu::Queue,
        device: wgpu::Device,
    }

    #[derive(Clone, Debug)]
    pub struct BatchedDispatchProfile {
        pub adapter: String,
        pub turns: u32,
        pub dispatch: Duration,
        pub readback: Duration,
        pub state: BTreeMap<CellSlotId, Vec<f32>>,
    }

    impl FixedShapeKernel {
        pub fn prepare_resident(
            &self,
            inputs: &BTreeMap<String, Vec<f32>>,
        ) -> Result<BatchedResidentGpuSession, BatchedExecutionError> {
            pollster::block_on(self.prepare_resident_async(inputs))
        }

        async fn prepare_resident_async(
            &self,
            inputs: &BTreeMap<String, Vec<f32>>,
        ) -> Result<BatchedResidentGpuSession, BatchedExecutionError> {
            let execution_plan = crate::GpuExecutionPlan::build(
                crate::GpuKernelPlanSource::FixedShape(self),
                inputs,
            )
            .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
            let instance = wgpu::Instance::default();
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: None,
                    force_fallback_adapter: false,
                })
                .await
                .ok_or_else(|| {
                    BatchedExecutionError::Native("GPU adapter unavailable".to_owned())
                })?;
            let adapter_info = adapter.get_info();
            let adapter_name = format!("{} ({:?})", adapter_info.name, adapter_info.backend);
            let required_storage_buffers = execution_plan.bindings.len() as u32;
            let limits = adapter.limits();
            let planned_execution = crate::PlannedGpuExecution::from_execution(
                execution_plan,
                crate::gpu_memory_limits(&limits),
            )
            .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
            let execution_plan = &planned_execution.execution;
            if required_storage_buffers > limits.max_storage_buffers_per_shader_stage {
                return Err(BatchedExecutionError::Native(format!(
                    "kernel requires {required_storage_buffers} storage buffers; adapter supports {}",
                    limits.max_storage_buffers_per_shader_stage
                )));
            }
            let workgroup_count = execution_plan
                .dispatch_elements
                .div_ceil(execution_plan.workgroup_size);
            if workgroup_count > limits.max_compute_workgroups_per_dimension {
                return Err(BatchedExecutionError::Native(format!(
                    "kernel requires {} workgroups; adapter supports {}",
                    workgroup_count, limits.max_compute_workgroups_per_dimension
                )));
            }
            let required_limits = wgpu::Limits {
                max_storage_buffers_per_shader_stage: required_storage_buffers,
                max_compute_workgroups_per_dimension: workgroup_count,
                ..wgpu::Limits::downlevel_defaults()
            };
            let (device, queue) = adapter
                .request_device(
                    &wgpu::DeviceDescriptor {
                        label: Some("Mech fixed-shape batch device"),
                        required_features: wgpu::Features::empty(),
                        required_limits,
                    },
                    None,
                )
                .await
                .map_err(|error| BatchedExecutionError::Native(error.to_string()))?;
            let mut managed_memory = planned_execution
                .managed_memory()
                .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;

            let mut input_buffers = BTreeMap::new();
            let mut input_objects = BTreeMap::new();
            let mut registered_buffers =
                Vec::with_capacity(planned_execution.device_objects().len());
            for binding in execution_plan
                .bindings
                .iter()
                .filter(|binding| binding.role == GpuExecutionBindingRole::Input)
            {
                let planned_bytes = binding.elements.checked_mul(4).ok_or_else(|| {
                    BatchedExecutionError::Native("GPU input byte count overflow".to_owned())
                })?;
                planned_execution
                    .assert_binding_bytes(binding.binding, planned_bytes)
                    .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
                let Some(GpuPlanInitialValues::F32(values)) = &binding.initial_values else {
                    return Err(BatchedExecutionError::Native(format!(
                        "GPU input `{}` has no f32 initializer",
                        binding.name
                    )));
                };
                let slot = CellSlotId::new(binding.slot);
                let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(&binding.name),
                    contents: bytemuck::cast_slice(values),
                    usage: wgpu::BufferUsages::STORAGE
                        | wgpu::BufferUsages::COPY_DST
                        | wgpu::BufferUsages::COPY_SRC,
                });
                let object = planned_execution
                    .binding_object(binding.binding)
                    .ok_or_else(|| {
                        BatchedExecutionError::Native(format!(
                            "GPU input binding {} has no planned object",
                            binding.binding
                        ))
                    })?;
                let buffer = Rc::new(
                    managed_memory
                        .register_device_buffer(object, buffer, planned_bytes)
                        .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?,
                );
                registered_buffers.push(buffer.clone());
                input_objects.insert(slot, object);
                input_buffers.insert(slot, buffer);
            }

            let mut state_buffers = BTreeMap::new();
            for state in &execution_plan.states {
                let slot = CellSlotId::new(state.slot);
                let state_bytes = state.elements.checked_mul(4).ok_or_else(|| {
                    BatchedExecutionError::Native("GPU state byte count overflow".to_owned())
                })?;
                if planned_execution.state_bytes(slot) != Some(state_bytes) {
                    return Err(BatchedExecutionError::Native(
                        "GPU state backing differs from the admitted memory plan".to_owned(),
                    ));
                }
                let initial = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Mech fixed-shape initial state"),
                    contents: bytemuck::cast_slice(&state.initial_values),
                    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
                });
                let alternate = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Mech fixed-shape alternate state"),
                    size: state.elements * std::mem::size_of::<f32>() as u64,
                    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
                    mapped_at_creation: false,
                });
                let [current, next] = planned_execution.state_objects(slot).ok_or_else(|| {
                    BatchedExecutionError::Native(format!(
                        "GPU state slot {} has no planned double buffer",
                        slot.get()
                    ))
                })?;
                let initial = Rc::new(
                    managed_memory
                        .register_device_buffer(current, initial, state_bytes)
                        .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?,
                );
                let alternate = Rc::new(
                    managed_memory
                        .register_device_buffer(next, alternate, 0)
                        .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?,
                );
                registered_buffers.push(initial.clone());
                registered_buffers.push(alternate.clone());
                state_buffers.insert(slot, [initial, alternate]);
            }

            let integrity_binding = execution_plan
                .bindings
                .iter()
                .find(|binding| binding.role == GpuExecutionBindingRole::IntegrityFault);
            if let Some(binding) = integrity_binding {
                let planned_bytes = binding.elements.checked_mul(4).ok_or_else(|| {
                    BatchedExecutionError::Native("GPU integrity byte count overflow".to_owned())
                })?;
                planned_execution
                    .assert_binding_bytes(binding.binding, planned_bytes)
                    .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
            }
            let integrity_fault = if let Some(binding) = integrity_binding {
                let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Mech integrity-constraint fault"),
                    size: binding.elements * std::mem::size_of::<u32>() as u64,
                    usage: wgpu::BufferUsages::STORAGE
                        | wgpu::BufferUsages::COPY_SRC
                        | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                let object = planned_execution
                    .binding_object(binding.binding)
                    .ok_or_else(|| {
                        BatchedExecutionError::Native(format!(
                            "GPU integrity binding {} has no planned object",
                            binding.binding
                        ))
                    })?;
                let buffer = Rc::new(
                    managed_memory
                        .register_device_buffer(object, buffer, 0)
                        .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?,
                );
                registered_buffers.push(buffer.clone());
                Some(buffer)
            } else {
                None
            };
            let integrity_readback = if let Some(binding) = integrity_binding {
                let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Mech integrity-constraint readback"),
                    size: binding.elements * std::mem::size_of::<u32>() as u64,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                });
                let [device_stage, _] =
                    planned_execution
                        .integrity_readback_objects()
                        .ok_or_else(|| {
                            BatchedExecutionError::Native(
                                "integrity readback has no planned transfer objects".to_owned(),
                            )
                        })?;
                Some(
                    managed_memory
                        .register_device_buffer(device_stage, buffer, 0)
                        .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?,
                )
            } else {
                None
            };

            let layout_entries = execution_plan
                .bindings
                .iter()
                .map(|binding| wgpu::BindGroupLayoutEntry {
                    binding: binding.binding,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage {
                            read_only: binding.access == GpuBindingAccess::Read,
                        },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                })
                .collect::<Vec<_>>();
            let bind_group_layout =
                device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("Mech fixed-shape batch bindings"),
                    entries: &layout_entries,
                });
            let bind_groups = [0, 1].map(|group| {
                let entries = execution_plan
                    .bindings
                    .iter()
                    .map(|binding| {
                        let resource = match binding.role {
                            GpuExecutionBindingRole::Input => input_buffers
                                [&CellSlotId::new(binding.slot)]
                                .buffer()
                                .as_entire_binding(),
                            GpuExecutionBindingRole::StateRead => state_buffers
                                [&CellSlotId::new(binding.slot)][group]
                                .buffer()
                                .as_entire_binding(),
                            GpuExecutionBindingRole::StateWrite => state_buffers
                                [&CellSlotId::new(binding.slot)][1 - group]
                                .buffer()
                                .as_entire_binding(),
                            GpuExecutionBindingRole::IntegrityFault => integrity_fault
                                .as_ref()
                                .expect("integrity plan has a fault buffer")
                                .buffer()
                                .as_entire_binding(),
                            GpuExecutionBindingRole::Output => {
                                unreachable!("fixed-shape outputs alias resident state buffers")
                            }
                        };
                        wgpu::BindGroupEntry {
                            binding: binding.binding,
                            resource,
                        }
                    })
                    .collect::<Vec<_>>();
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("Mech fixed-shape batch bind group"),
                    layout: &bind_group_layout,
                    entries: &entries,
                })
            });
            let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Scalarized Mech fixed-shape batch"),
                source: wgpu::ShaderSource::Wgsl(execution_plan.wgsl.clone().into()),
            });
            let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Mech fixed-shape batch pipeline layout"),
                bind_group_layouts: &[&bind_group_layout],
                push_constant_ranges: &[],
            });
            let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("Mech fixed-shape batch pipeline"),
                layout: Some(&pipeline_layout),
                module: &shader,
                entry_point: "main",
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            });

            let output_buffers = [0, 1].map(|group| {
                execution_plan
                    .physical_outputs
                    .iter()
                    .map(|output| {
                        let slot = CellSlotId::new(output.slot);
                        let buffer = if output.binding.is_some() {
                            // The shared physical plan aliases directly published
                            // inputs, which remain readable without a turn.
                            input_buffers[&slot].clone()
                        } else {
                            state_buffers[&slot][1 - group].clone()
                        };
                        (slot, buffer)
                    })
                    .collect()
            });
            let output_elements = execution_plan
                .outputs
                .iter()
                .map(|output| (CellSlotId::new(output.slot), output.elements as usize))
                .collect();
            let output_elements_per_instance = execution_plan
                .outputs
                .iter()
                .map(|output| {
                    (
                        CellSlotId::new(output.slot),
                        output.elements_per_instance as usize,
                    )
                })
                .collect();
            let mut output_readbacks = BTreeMap::new();
            for output in &execution_plan.physical_outputs {
                let slot = CellSlotId::new(output.slot);
                if output_readbacks.contains_key(&slot) {
                    continue;
                }
                let capacity = planned_execution.readback_bytes(slot).ok_or_else(|| {
                    BatchedExecutionError::Native(format!(
                        "GPU output slot {} has no planned readback capacity",
                        slot.get()
                    ))
                })?;
                let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Mech fixed-shape batch readback"),
                    size: capacity,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                });
                let object = planned_execution
                    .readback_device_object(slot)
                    .ok_or_else(|| {
                        BatchedExecutionError::Native(format!(
                            "GPU output slot {} has no planned readback object",
                            slot.get()
                        ))
                    })?;
                let buffer = managed_memory
                    .register_device_buffer(object, buffer, 0)
                    .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
                output_readbacks.insert(slot, buffer);
            }
            let mut queued_uploads = Vec::new();
            queued_uploads
                .try_reserve_exact(input_objects.len())
                .map_err(|_| {
                    BatchedExecutionError::Native(
                        "GPU upload hold reservation was not available".to_owned(),
                    )
                })?;
            let submission_capacity = input_objects.len().checked_add(2).ok_or_else(|| {
                BatchedExecutionError::Native("GPU submission capacity overflowed".to_owned())
            })?;
            let submission_tracker = crate::DeviceSubmissionTracker::new(submission_capacity)
                .map_err(BatchedExecutionError::Native)?;
            submission_tracker.observe_device_loss(&device);
            let input_submissions =
                input_objects
                    .iter()
                    .map(|(slot, object)| {
                        Ok((
                            *slot,
                            managed_memory.prepare_submission(&[*object], &[]).map_err(
                                |failure| BatchedExecutionError::Native(failure.to_string()),
                            )?,
                        ))
                    })
                    .collect::<Result<BTreeMap<_, _>, BatchedExecutionError>>()?;
            let dispatch_submission = managed_memory
                .prepare_submission(planned_execution.device_objects(), &[])
                .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
            let checked_dispatch_submission = managed_memory
                .prepare_submission(
                    planned_execution.device_objects(),
                    planned_execution.transfer_objects(),
                )
                .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
            let readback_submission = managed_memory
                .prepare_submission(
                    planned_execution.device_objects(),
                    planned_execution.transfer_objects(),
                )
                .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
            Ok(BatchedResidentGpuSession {
                adapter: adapter_name,
                pipeline,
                bind_groups,
                _registered_buffers: registered_buffers,
                input_buffers,
                output_buffers,
                output_elements,
                output_elements_per_instance,
                output_readbacks,
                constraints: execution_plan.constraints.clone().into_boxed_slice(),
                integrity_fault,
                integrity_readback,
                workgroups: workgroup_count,
                next_group: 0,
                last_output_group: None,
                faults: BatchedFaultRecorder::default(),
                memory_plan: planned_execution,
                input_objects,
                input_submissions,
                dispatch_submission,
                checked_dispatch_submission,
                readback_submission,
                submission_tracker,
                queued_uploads,
                managed_memory,
                queue,
                device,
            })
        }
    }

    impl BatchedResidentGpuSession {
        pub fn adapter(&self) -> &str {
            &self.adapter
        }

        pub fn update_inputs(
            &mut self,
            program: &FixedShapeKernel,
            updates: &BTreeMap<String, Vec<f32>>,
        ) -> Result<(), BatchedExecutionError> {
            for (name, values) in updates {
                let input = program
                    .inputs
                    .iter()
                    .find(|input| input.name == *name)
                    .ok_or_else(|| BatchedExecutionError::MissingInput(name.clone()))?;
                let values = program.expand_input(input, values)?;
                let object = *self.input_objects.get(&input.slot).ok_or_else(|| {
                    BatchedExecutionError::Native(format!(
                        "GPU input slot {} has no managed allocation object",
                        input.slot.get()
                    ))
                })?;
                if self
                    .queued_uploads
                    .iter()
                    .any(|(pending, _)| *pending == object)
                {
                    return Err(BatchedExecutionError::Native(format!(
                        "GPU input `{name}` already has an unpublished upload"
                    )));
                }
                let next_batch_holds =
                    self.queued_uploads.len().checked_add(2).ok_or_else(|| {
                        BatchedExecutionError::Native("GPU upload hold count overflowed".to_owned())
                    })?;
                self.submission_tracker
                    .preflight_batch(next_batch_holds)
                    .map_err(BatchedExecutionError::Native)?;
                let hold = self
                    .managed_memory
                    .begin_prepared_submission(self.input_submissions.get(&input.slot).ok_or_else(
                        || {
                            BatchedExecutionError::Native(format!(
                                "GPU input slot {} has no prepared submission authority",
                                input.slot.get()
                            ))
                        },
                    )?)
                    .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
                self.queue.write_buffer(
                    self.input_buffers[&input.slot].buffer(),
                    0,
                    bytemuck::cast_slice(&values),
                );
                self.queued_uploads.push((object, hold));
            }
            Ok(())
        }

        pub fn dispatch_turns(&mut self, turns: u32) -> Result<Duration, BatchedExecutionError> {
            if turns == 0 {
                return Err(BatchedExecutionError::ZeroTurns);
            }
            if !self.constraints.is_empty() {
                return self.dispatch_checked_turns(turns);
            }
            let started = Instant::now();
            let dispatch_hold = self
                .managed_memory
                .begin_prepared_submission(&self.dispatch_submission)
                .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Mech fixed-shape batch command encoder"),
                });
            let mut next_group = self.next_group;
            let mut last_output_group = self.last_output_group;
            let mut written_state_groups = [false; 2];
            {
                let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: Some("Mech fixed-shape batch compute pass"),
                    timestamp_writes: None,
                });
                pass.set_pipeline(&self.pipeline);
                for _ in 0..turns {
                    let group = next_group;
                    written_state_groups[group] = true;
                    pass.set_bind_group(0, &self.bind_groups[group], &[]);
                    pass.dispatch_workgroups(self.workgroups, 1, 1);
                    last_output_group = Some(group);
                    next_group = 1 - group;
                }
            }
            let mut uploaded_objects = Vec::new();
            uploaded_objects
                .try_reserve_exact(self.queued_uploads.len())
                .map_err(|_| {
                    BatchedExecutionError::Native(
                        "GPU upload publication reservation was not available".to_owned(),
                    )
                })?;
            let upload_holds = self.queued_uploads.drain(..).map(|(object, hold)| {
                uploaded_objects.push(object);
                hold
            });
            let unsubmitted = self
                .submission_tracker
                .reserve_batch(core::iter::once(dispatch_hold).chain(upload_holds))
                .map_err(BatchedExecutionError::Native)?;
            let submission = self.queue.submit(Some(encoder.finish()));
            unsubmitted.record_submitted(submission);
            crate::settle_submissions(
                &self.device,
                &mut self.submission_tracker,
                &self.managed_memory,
            )
            .map_err(|error| BatchedExecutionError::Native(error.to_string()))?;
            self.record_completed_writes(&uploaded_objects, written_state_groups)?;
            self.last_output_group = last_output_group;
            self.next_group = next_group;
            Ok(started.elapsed())
        }

        fn record_completed_input_uploads(
            &mut self,
            uploaded_objects: &[MemoryObjectId],
        ) -> Result<(), BatchedExecutionError> {
            for object in uploaded_objects {
                let bytes = self
                    .memory_plan
                    .memory
                    .allocations
                    .iter()
                    .find(|allocation| allocation.id == *object)
                    .map(|allocation| allocation.capacity_bytes)
                    .ok_or_else(|| {
                        BatchedExecutionError::Native(
                            "completed GPU upload has no planned allocation".to_owned(),
                        )
                    })?;
                self.managed_memory
                    .record_device_write(*object, bytes)
                    .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
            }
            Ok(())
        }

        fn record_completed_writes(
            &mut self,
            uploaded_objects: &[MemoryObjectId],
            written_state_groups: [bool; 2],
        ) -> Result<(), BatchedExecutionError> {
            self.record_completed_input_uploads(uploaded_objects)?;
            for (object, bytes) in self.memory_plan.writable_device_objects().iter().copied() {
                self.managed_memory
                    .record_device_write(object, bytes)
                    .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
            }
            for (group, written) in written_state_groups.into_iter().enumerate() {
                if !written {
                    continue;
                }
                for (object, bytes) in self
                    .memory_plan
                    .writable_state_objects(group)
                    .expect("fixed-shape bind-group index is validated")
                    .iter()
                    .copied()
                {
                    self.managed_memory
                        .record_device_write(object, bytes)
                        .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
                }
            }
            Ok(())
        }

        fn dispatch_checked_turns(
            &mut self,
            turns: u32,
        ) -> Result<Duration, BatchedExecutionError> {
            let started = Instant::now();
            for _ in 0..turns {
                let attempted_turn = self.faults.next_turn();
                let dispatch_hold = self
                    .managed_memory
                    .begin_prepared_submission(&self.checked_dispatch_submission)
                    .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
                let fault_buffer = self
                    .integrity_fault
                    .as_ref()
                    .expect("checked GPU session has a fault buffer");
                let cleared_fault = [0_u32, u32::MAX];
                self.queue.write_buffer(
                    fault_buffer.buffer(),
                    0,
                    bytemuck::cast_slice(&cleared_fault),
                );
                let group = self.next_group;
                let mut encoder =
                    self.device
                        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                            label: Some("Mech checked fixed-shape batch turn"),
                        });
                {
                    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                        label: Some("Mech checked fixed-shape batch compute pass"),
                        timestamp_writes: None,
                    });
                    pass.set_pipeline(&self.pipeline);
                    pass.set_bind_group(0, &self.bind_groups[group], &[]);
                    pass.dispatch_workgroups(self.workgroups, 1, 1);
                }
                encoder.copy_buffer_to_buffer(
                    fault_buffer.buffer(),
                    0,
                    self.integrity_readback
                        .as_ref()
                        .expect("checked GPU session has a fault readback")
                        .buffer(),
                    0,
                    (GPU_FAULT_WORDS * std::mem::size_of::<u32>()) as u64,
                );
                let mut uploaded_objects = Vec::new();
                uploaded_objects
                    .try_reserve_exact(self.queued_uploads.len())
                    .map_err(|_| {
                        BatchedExecutionError::Native(
                            "GPU upload publication reservation was not available".to_owned(),
                        )
                    })?;
                let upload_holds = self.queued_uploads.drain(..).map(|(object, hold)| {
                    uploaded_objects.push(object);
                    hold
                });
                let unsubmitted = self
                    .submission_tracker
                    .reserve_batch(core::iter::once(dispatch_hold).chain(upload_holds))
                    .map_err(BatchedExecutionError::Native)?;
                let submission = self.queue.submit(Some(encoder.finish()));
                unsubmitted.record_submitted(submission);
                // The submission owns the host transfer interval until the
                // mapped integrity result has been copied. Settle even when
                // readback fails so accepted GPU work cannot strand its hold.
                let readback_result = self.read_integrity_fault();
                let completion_result = crate::settle_submissions(
                    &self.device,
                    &mut self.submission_tracker,
                    &self.managed_memory,
                )
                .map_err(|error| BatchedExecutionError::Native(error.to_string()));
                let words = readback_result?;
                completion_result?;
                self.record_completed_writes(&uploaded_objects, [group == 0, group == 1])?;
                if words[0] != 0 {
                    let packed = words[1];
                    let code = packed & 0xff;
                    if code == 0 {
                        return Err(BatchedExecutionError::Native(
                            "GPU returned an empty integrity constraint code".to_owned(),
                        ));
                    }
                    let constraint_index = code as usize - 1;
                    let Some(constraint) = self.constraints.get(constraint_index) else {
                        return Err(BatchedExecutionError::Native(format!(
                            "GPU returned unknown integrity constraint code {code}"
                        )));
                    };
                    let fault = BatchedIntegrityFault {
                        attempted_turn,
                        instance: packed >> 8,
                        constraint: IntegrityConstraintId::new(constraint.id),
                        constraint_name: constraint.name.clone().into_boxed_str(),
                    };
                    return Err(self.faults.record(fault));
                }
                self.last_output_group = Some(group);
                self.next_group = 1 - group;
            }
            Ok(started.elapsed())
        }

        fn read_integrity_fault(
            &mut self,
        ) -> Result<[u32; GPU_FAULT_WORDS], BatchedExecutionError> {
            let readback = self
                .integrity_readback
                .as_ref()
                .expect("checked GPU session has a fault readback");
            let slice = readback.buffer().slice(..);
            let (sender, receiver) = mpsc::channel();
            slice.map_async(wgpu::MapMode::Read, move |result| {
                drop(sender.send(result));
            });
            self.device.poll(wgpu::Maintain::Wait);
            receiver
                .recv()
                .map_err(|_| BatchedExecutionError::Native("map channel closed".to_owned()))?
                .map_err(|error| BatchedExecutionError::Native(error.to_string()))?;
            let cleanup = BufferMapCleanup(readback.buffer());
            let mapped = slice.get_mapped_range();
            let [device_object, host_object] = self
                .memory_plan
                .integrity_readback_objects()
                .ok_or_else(|| {
                    BatchedExecutionError::Native(
                        "checked GPU session has no planned integrity transfer".to_owned(),
                    )
                })?;
            let words = self
                .managed_memory
                .with_staged_host_transfer(host_object, &mapped, |bytes| {
                    let mut words = [0_u32; GPU_FAULT_WORDS];
                    words.copy_from_slice(bytemuck::cast_slice::<u8, u32>(bytes));
                    words
                })
                .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
            drop(mapped);
            drop(cleanup);
            self.managed_memory
                .record_device_write(
                    device_object,
                    (GPU_FAULT_WORDS * std::mem::size_of::<u32>()) as u64,
                )
                .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
            Ok(words)
        }

        pub const fn fault_count(&self) -> u64 {
            self.faults.fault_count
        }

        pub const fn attempted_turns(&self) -> u64 {
            self.faults.attempted_turns()
        }

        pub fn last_fault(&self) -> Option<&BatchedIntegrityFault> {
            self.faults.last_fault.as_ref()
        }

        pub fn read_state(
            &mut self,
        ) -> Result<(Duration, BTreeMap<CellSlotId, Vec<f32>>), BatchedExecutionError> {
            let group = self.last_output_group.ok_or_else(|| {
                BatchedExecutionError::Native("no batch turns have run".to_owned())
            })?;
            self.read_state_group(group, None, None)
        }

        /// Reads the currently published state, including the initial state or
        /// the estimate retained after a rejected candidate.
        pub fn read_published_state(
            &mut self,
        ) -> Result<(Duration, BTreeMap<CellSlotId, Vec<f32>>), BatchedExecutionError> {
            self.read_state_group(1 - self.next_group, None, None)
        }

        /// Reads one lane for only the selected published state buffers.
        /// This is the physical sampling boundary used by resident hosts: the
        /// full outer batch never crosses from device memory to the CPU.
        pub fn read_published_sample(
            &mut self,
            slots: &BTreeSet<CellSlotId>,
            instance: u32,
        ) -> Result<BTreeMap<CellSlotId, Vec<f32>>, BatchedExecutionError> {
            self.read_state_group(1 - self.next_group, Some(slots), Some(instance))
                .map(|(_, state)| state)
        }

        fn read_state_group(
            &mut self,
            group: usize,
            selected: Option<&BTreeSet<CellSlotId>>,
            sample_instance: Option<u32>,
        ) -> Result<(Duration, BTreeMap<CellSlotId, Vec<f32>>), BatchedExecutionError> {
            let started = Instant::now();
            let readback_hold = self
                .managed_memory
                .begin_prepared_submission(&self.readback_submission)
                .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Mech fixed-shape batch readback encoder"),
                });
            let mut readbacks = Vec::new();
            for (slot, buffer) in &self.output_buffers[group] {
                if selected.is_some_and(|selected| !selected.contains(slot)) {
                    continue;
                }
                let elements = if sample_instance.is_some() {
                    self.output_elements_per_instance[slot]
                } else {
                    self.output_elements[slot]
                };
                let size = (elements * std::mem::size_of::<f32>()) as u64;
                self.memory_plan
                    .assert_readback_bytes(*slot, size)
                    .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
                let source_offset =
                    sample_instance.map_or(0, |instance| u64::from(instance) * size);
                if source_offset.saturating_add(size) > buffer.buffer().size() {
                    return Err(BatchedExecutionError::Native(format!(
                        "sample instance {} exceeds the resident batch for slot {slot:?}",
                        sample_instance.expect("sample instance is present"),
                    )));
                }
                let readback = self.output_readbacks.get(slot).ok_or_else(|| {
                    BatchedExecutionError::Native(format!(
                        "GPU output slot {} has no realized readback buffer",
                        slot.get()
                    ))
                })?;
                encoder.copy_buffer_to_buffer(
                    buffer.buffer(),
                    source_offset,
                    readback.buffer(),
                    0,
                    size,
                );
                readbacks.push((*slot, size));
            }
            let mut uploaded_objects = Vec::new();
            uploaded_objects
                .try_reserve_exact(self.queued_uploads.len())
                .map_err(|_| {
                    BatchedExecutionError::Native(
                        "GPU upload publication reservation was not available".to_owned(),
                    )
                })?;
            let upload_holds = self.queued_uploads.drain(..).map(|(object, hold)| {
                uploaded_objects.push(object);
                hold
            });
            let unsubmitted = self
                .submission_tracker
                .reserve_batch(core::iter::once(readback_hold).chain(upload_holds))
                .map_err(BatchedExecutionError::Native)?;
            let submission = self.queue.submit(Some(encoder.finish()));
            unsubmitted.record_submitted(submission);

            let readback_result = (|| {
                let mut state = BTreeMap::new();
                for (slot, size) in &readbacks {
                    let readback = &self.output_readbacks[slot];
                    let slice = readback.buffer().slice(..*size);
                    let (sender, receiver) = mpsc::channel();
                    slice.map_async(wgpu::MapMode::Read, move |result| {
                        drop(sender.send(result));
                    });
                    self.device.poll(wgpu::Maintain::Wait);
                    receiver
                        .recv()
                        .map_err(|_| {
                            BatchedExecutionError::Native("map channel closed".to_owned())
                        })?
                        .map_err(|error| BatchedExecutionError::Native(error.to_string()))?;
                    let cleanup = BufferMapCleanup(readback.buffer());
                    let mapped = slice.get_mapped_range();
                    let host_object = self.memory_plan.readback_object(*slot).ok_or_else(|| {
                        BatchedExecutionError::Native(format!(
                            "GPU output slot {} has no planned host readback storage",
                            slot.get()
                        ))
                    })?;
                    let values = self
                        .managed_memory
                        .with_staged_host_transfer(host_object, &mapped, |bytes| {
                            bytemuck::cast_slice::<u8, f32>(bytes).to_vec()
                        })
                        .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
                    state.insert(*slot, values);
                    drop(mapped);
                    drop(cleanup);
                }
                Ok::<_, BatchedExecutionError>(state)
            })();
            let completion_result = crate::settle_submissions(
                &self.device,
                &mut self.submission_tracker,
                &self.managed_memory,
            )
            .map_err(|error| BatchedExecutionError::Native(error.to_string()));
            completion_result?;
            // Copy-only readback also flushes pending input uploads, but does
            // not execute a turn or publish any candidate state/derived value.
            self.record_completed_input_uploads(&uploaded_objects)?;
            let state = readback_result?;
            for slot in state.keys().copied() {
                let object = self
                    .memory_plan
                    .readback_device_object(slot)
                    .ok_or_else(|| {
                        BatchedExecutionError::Native(format!(
                            "GPU output slot {} has no planned device readback storage",
                            slot.get()
                        ))
                    })?;
                let bytes = self.memory_plan.readback_bytes(slot).ok_or_else(|| {
                    BatchedExecutionError::Native(format!(
                        "GPU output slot {} has no planned readback capacity",
                        slot.get()
                    ))
                })?;
                self.managed_memory
                    .record_device_write(object, bytes)
                    .map_err(|failure| BatchedExecutionError::Native(failure.to_string()))?;
            }
            Ok((started.elapsed(), state))
        }

        pub fn run_turns(
            &mut self,
            turns: u32,
        ) -> Result<BatchedDispatchProfile, BatchedExecutionError> {
            let dispatch = self.dispatch_turns(turns)?;
            let (readback, state) = self.read_state()?;
            Ok(BatchedDispatchProfile {
                adapter: self.adapter.clone(),
                turns,
                dispatch,
                readback,
                state,
            })
        }
    }

    impl Drop for BatchedResidentGpuSession {
        fn drop(&mut self) {
            if !self.queued_uploads.is_empty() {
                if let Ok(unsubmitted) = self
                    .submission_tracker
                    .reserve_batch(self.queued_uploads.drain(..).map(|(_, hold)| hold))
                {
                    let submission = self.queue.submit(core::iter::empty());
                    unsubmitted.record_submitted(submission);
                }
            }
            let _ = crate::settle_submissions(
                &self.device,
                &mut self.submission_tracker,
                &self.managed_memory,
            );
        }
    }
}

#[cfg(feature = "native")]
pub use native::*;
