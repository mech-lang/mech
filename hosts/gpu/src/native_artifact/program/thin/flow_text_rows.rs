//! Native string rows and the selected operations that materialize them.
use super::{Action, D, End, Flow, Id, IntCC, P, Plan, Read, Result, S, Term, Value, backend, matrix};
use cranelift_codegen::ir::InstBuilder;
use mech_engine::native_artifact::NativeProgramFacts;

pub(super) const MATERIALIZED: u64 = u64::MAX;

#[derive(Clone, Copy)]
pub(super) struct MatrixHistogram {
    construction: u32,
    extent: u64,
    sum_extents: bool,
}

/// A histogram reads every cell independently of its matrix position. A
/// rectangular concatenation used only by the next histogram can feed it
/// directly from its original rows or columns.
pub(super) fn matrix_histograms(facts: &NativeProgramFacts<'_>) -> Vec<Option<MatrixHistogram>> {
    let plan = facts.plan();
    let schema = |id: Id| plan.values()[id.get() as usize].definition().body();
    let mut matrices = vec![None; plan.values().len()];
    for (site, block) in plan.blocks().iter().enumerate() {
        let Action::LibraryCall { template, operands, .. } = block.action() else { continue };
        let &[input] = operands.as_ref() else { continue };
        if template.primitive() != P::StringHistogram
            || block.iteration().is_some()
            || !matches!(facts.read_roles(input), Ok([Read::Action(reader)]) if *reader == site as u32)
        {
            continue;
        }
        let S::Matrix { element, dimensions } = schema(input) else { continue };
        if element.as_ref() != &S::String || dimensions.len() != 2 {
            continue;
        }
        let Ok([definition]) = facts.definition_sites(input.get()) else { continue };
        let Some(construction) = definition.site() else { continue };
        let producer = &plan.blocks()[construction as usize];
        if producer.iteration().is_some()
            || producer.terminator() != Term::Scalar(End::Jump(site as u32))
            || facts.strictly_dominates(construction, site as u32) != Ok(true)
        {
            continue;
        }
        let Action::LibraryCall { template, operands, output } = producer.action() else { continue };
        let (shared, joined) = match template.primitive() {
            P::MatrixHorizontal(_) => (0, 1),
            P::MatrixVertical(_) => (1, 0),
            _ => continue,
        };
        let unit_blocks = |axis| {
            operands.iter().all(|&operand| {
                matrix::is_text_vector(schema(operand))
                    && matches!(schema(operand), S::Matrix { dimensions, .. }
                        if dimensions[axis] == D::Constant(1))
            })
        };
        let sum_extents = dimensions[shared] == D::Constant(1) && unit_blocks(shared);
        if *output != input || (!sum_extents
            && (dimensions[joined] != D::Constant(operands.len() as u64) || !unit_blocks(joined)))
        {
            continue;
        }
        let extent = match &dimensions[if sum_extents { joined } else { shared }] {
            D::Constant(extent) if *extent < u64::MAX => *extent,
            D::Parameter(_) => u64::MAX,
            _ if sum_extents => u64::MAX,
            _ => continue,
        };
        matrices[input.get() as usize] = Some(MatrixHistogram { construction, extent, sum_extents });
    }
    matrices
}

pub(super) fn row_producer(op: P, output: &S) -> bool {
    matrix::is_text_vector(output)
        && matches!(
            op,
            P::MatrixHorizontal(_) | P::MatrixVertical(_) | P::StringMapKeys
        )
}

pub(super) fn optional_number(op: P) -> bool {
    matches!(
        op,
        P::OptionalU64Conversion | P::OptionalI64Conversion | P::OptionalF64Conversion
    )
}

impl Flow<'_, '_, '_> {
    pub(super) fn reserve_text_row(&mut self) -> Result<Value> {
        let handle = self.call("mech_thin_text_row_new", &[])?;
        let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, handle, 0);
        self.body.reject(invalid, self.body.failure);
        self.body.value_slots += 1;
        Ok(handle)
    }

    pub(super) fn clear_text_row(&mut self, handle: Value) -> Result<()> {
        let status = self.call("mech_thin_text_row_clear", &[handle])?;
        self.check_status(status);
        Ok(())
    }

    pub(super) fn push_text_row(&mut self, handle: Value, item: Id) -> Result<()> {
        if self.schema(item).body() != &S::String {
            return Err(backend("thin text row requires a string item"));
        }
        let mut args = vec![handle];
        args.extend(self.get(item));
        let status = self.call("mech_thin_text_row_push", &args)?;
        self.check_status(status);
        Ok(())
    }

    fn text_row_arguments(&mut self, target: Value, source: Id) -> Vec<Value> {
        let mode = self
            .word_views
            .view(source)
            .map_or(0, |view| view.separator + 1);
        let mut args = vec![target];
        args.extend(self.get(source));
        args.push(self.iconst(mode));
        args
    }

    pub(super) fn write_text_row(&mut self, output: Id, handle: Value) -> Result<()> {
        let count = self.call("mech_thin_text_row_length", &[handle])?;
        let bad = self.body.b.ins().icmp_imm(IntCC::Equal, count, -1);
        self.body.reject(bad, self.body.failure);
        let S::Matrix { dimensions, .. } = self.schema(output).body() else {
            return Err(backend("thin text row requires a matrix schema"));
        };
        let extent = match dimensions.as_ref() {
            [super::D::Constant(1), columns] => columns,
            [rows, super::D::Constant(1)] => rows,
            _ => return Err(backend("thin text vector requires a unit axis")),
        };
        if let super::D::Constant(expected) = extent {
            let expected = *expected as i64;
            let wrong_length = self.body.b.ins().icmp_imm(IntCC::NotEqual, count, expected);
            self.body.reject(wrong_length, self.body.failure);
        }
        let marker = self.iconst(MATERIALIZED);
        self.write(output, &[handle, marker, count])
    }

    pub(super) fn text_row_concat(&mut self, cells: &[Id], output: Id) -> Result<()> {
        let handle = self.buffer(output)?;
        self.clear_text_row(handle)?;
        for &cell in cells {
            if matrix::is_text_vector(self.schema(cell).body()) {
                let args = self.text_row_arguments(handle, cell);
                let status = self.call("mech_thin_text_row_extend", &args)?;
                self.check_status(status);
            } else {
                self.push_text_row(handle, cell)?;
            }
        }
        self.write_text_row(output, handle)
    }

    pub(super) fn text_histogram(&mut self, source: Id, output: Id) -> Result<()> {
        let handle = self.buffer(output)?;
        let status = if let Some(matrix) = self.matrix_histograms[source.get() as usize] {
            let Action::LibraryCall { operands, .. } =
                self.plan.blocks()[matrix.construction as usize].action()
            else {
                unreachable!("matrix histogram has a validated concatenation producer")
            };
            let mut parts = Vec::new();
            for &operand in operands {
                parts.extend(self.text_operand(operand));
            }
            let (parts, _) = self.body.array(&parts)?;
            let count = self.iconst(operands.len() as u64);
            let expected = self.iconst(matrix.extent);
            let sum_extents = self.iconst(u64::from(matrix.sum_extents));
            self.call("mech_thin_flow_string_histogram_matrix", &[handle, parts, count, expected, sum_extents])?
        } else {
            let args = self.text_row_arguments(handle, source);
            self.call("mech_thin_flow_string_histogram", &args)?
        };
        self.check_status(status);
        self.write(output, &[handle])
    }

    pub(super) fn text_map_keys(&mut self, source: Id, output: Id) -> Result<()> {
        let handle = self.buffer(output)?;
        let source = self.word(source)?;
        let status = self.call("mech_thin_flow_string_map_keys", &[handle, source])?;
        self.check_status(status);
        self.write_text_row(output, handle)
    }

    pub(super) fn parse_text_row(&mut self, op: P, source: Id, output: Id) -> Result<()> {
        let helper = match op {
            P::OptionalU64Conversion => "mech_thin_text_row_u64",
            P::OptionalI64Conversion => "mech_thin_text_row_i64",
            P::OptionalF64Conversion => "mech_thin_text_row_f64",
            _ => unreachable!("the selected leaf is an optional number conversion"),
        };
        let handle = self.buffer(output)?;
        let args = self.text_row_arguments(handle, source);
        let status = self.call(helper, &args)?;
        self.check_status(status);
        self.write(output, &[handle])
    }
}
