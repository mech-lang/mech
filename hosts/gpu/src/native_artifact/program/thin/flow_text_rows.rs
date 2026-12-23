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
    keys: Option<Id>,
}

/// A histogram reads every cell independently of its matrix position. A
/// rectangular concatenation used only by the next histogram can feed it
/// directly from its original rows or columns.
pub(super) fn matrix_histograms(facts: &NativeProgramFacts<'_>) -> Vec<Option<MatrixHistogram>> {
    let plan = facts.plan();
    let schema = |id: Id| plan.values()[id.get() as usize].definition().body();
    let mut matrices = vec![None; plan.values().len()];
    for (site, block) in plan.blocks().iter().enumerate() {
        let Action::LibraryCall { template, operands, output: histogram } = block.action() else { continue };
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
        // If the only observer is the immediately following keys call,
        // the counts never escape. Keep both extent checks in the fused call.
        let keys = (|| {
            let [Read::Action(reader)] = facts.read_roles(*histogram).ok()? else { return None };
            if block.terminator() != Term::Scalar(End::Jump(*reader))
                || !matches!(facts.definition_sites(histogram.get()), Ok([_]))
                || facts.strictly_dominates(site as u32, *reader) != Ok(true)
            {
                return None;
            }
            let consumer = &plan.blocks()[*reader as usize];
            let Action::LibraryCall { template, operands, output } = consumer.action() else { return None };
            (consumer.iteration().is_none() && template.primitive() == P::StringMapKeys
                && operands.as_ref() == [*histogram]
                && matches!(facts.definition_sites(output.get()), Ok([_])))
                .then_some(*output)
        })();
        matrices[input.get() as usize] = Some(MatrixHistogram { construction, extent, sum_extents, keys });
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
    // A complete tuple-field projection has no per-element control flow.
    // Copy the selected lane (or borrowed text span) in one pass, keeping
    // the normal collection finish for length checks and publication.
    fn tuple_column(&self, iteration: u32) -> Option<(Id, Id, u64, u64, bool, u32)> {
        use crate::native_artifact::program::prepare::collection_reductions::{after, generator};
        use super::{Loop, NativeStructuralObservation, NativeStructuralStep, Scalar, Source};
        let plan = self.plan;
        let Loop::Collection(g) = &plan.iterations()[iteration as usize] else { return None };
        let (id, cursor) = generator(plan, g.collection())?;
        let Source::Value(input) = *cursor.source() else { return None };
        let collection = &plan.collections()[g.collection() as usize];
        let output = collection.output();
        let index = output.get() as usize;
        let text = super::lines(self.schema(output).body());
        if id != iteration || cursor.parent().is_some()
            || !super::aggregate_buffer(self.schema(input).body())
            || self.private_rows.has_view(input)
            || self.lengths[index] || self.first_elements[index].is_some()
            || self.sum_overflow[index].is_some()
            || (self.buffers[index].is_none() && self.root_text_rows[index].is_none())
            || self.row_batches[g.collection() as usize].is_some()
            || self.ascii_byte_rows[index] || self.pair_indices.discarded(output)
            || !(text || super::words(self.schema(output).body()))
        {
            return None;
        }
        let item = cursor.element()?;
        let S::Tuple(fields) = self.schema(item).body() else { return None };
        let mut project = after(plan, cursor.body())?;
        if matches!(plan.blocks()[project as usize].action(), Action::Scalar(Scalar::None)) {
            project = after(plan, project)?;
        }
        let Action::Structural {
            source, path, observation: NativeStructuralObservation::CanonicalValue, output: value,
        } = plan.blocks()[project as usize].action() else { return None };
        let &[NativeStructuralStep::TupleItem { ordinal }] = path.as_ref() else { return None };
        let (before, rest) = fields.split_at_checked(ordinal as usize)?;
        let field = rest.first()?;
        if *source != item || after(plan, project)? != collection.push()
            || !matches!(plan.blocks()[collection.push() as usize].action(),
                Action::CollectionPush { collection, value: selected }
                    if selected == value && *collection == g.collection())
            || self.facts.read_roles(item).ok()? != [Read::Action(project)]
            || self.facts.read_roles(*value).ok()? != [Read::Action(collection.push())]
            || (if text { field != &S::String } else { super::width(field).ok()? != 1 })
        {
            return None;
        }
        let offset = before.iter().try_fold(0usize, |n, f| n.checked_add(super::width(f).ok()?))?;
        let stride = self.buffer_lanes(input).ok()?;
        Some((input, output, stride as u64, offset as u64, text, cursor.exit()))
    }

    pub(super) fn emit_tuple_column(&mut self, iteration: u32) -> Result<bool> {
        let Some((input, output, stride, offset, text, exit)) = self.tuple_column(iteration)
        else { return Ok(false) };
        let args = [self.buffer(output)?, self.word(input)?, self.iconst(stride), self.iconst(offset)];
        let name = if text { "mech_thin_text_row_column" } else { "mech_thin_flow_word_column" };
        let status = self.call(name, &args)?;
        self.check_status(status);
        self.body.b.ins().jump(self.blocks[exit as usize], &[]);
        Ok(true)
    }

    // Filtering out empty strings only changes the ends of a packed
    // text row. Prove an identity projection with exactly this guard;
    // never skip a call, conversion or subscript in the loop body.
    fn nonempty_row(&self, iteration: u32) -> Option<(Id, Id, u32)> {
        use crate::native_artifact::program::prepare::collection_reductions::{after, generator};
        use super::{Loop, Scalar, Source, ValueData};
        let plan = self.plan;
        let Loop::Collection(g) = &plan.iterations()[iteration as usize] else { return None };
        let (id, cursor) = generator(plan, g.collection())?;
        let collection = &plan.collections()[g.collection() as usize];
        let Source::Value(input) = *cursor.source() else { return None };
        let output = collection.output();
        if id != iteration || cursor.parent().is_some()
            || !super::lines(self.schema(input).body()) || !super::lines(self.schema(output).body())
            || self.lengths[output.get() as usize] || self.root_text_rows[output.get() as usize].is_none()
        {
            return None;
        }
        let item = cursor.element()?;
        let test = after(plan, cursor.body())?;
        let block = &plan.blocks()[test as usize];
        let Action::LibraryCall { template, operands, output: flag } = block.action() else { return None };
        let &[left, right] = operands.as_ref() else { return None };
        let other = if left == item { right } else if right == item { left } else { return None };
        let Term::Scalar(End::Branch { condition, yes, no }) = block.terminator() else { return None };
        if condition != *flag || no != cursor.latch() || template.primitive() != P::StringNotEqual
            || !matches!(self.constant(other), Some(ValueData::String(s)) if s.is_empty())
            || !matches!(plan.blocks()[yes as usize].action(), Action::Scalar(Scalar::None))
            || after(plan, yes)? != collection.push() || after(plan, collection.push())? != no
            || !matches!(plan.blocks()[collection.push() as usize].action(),
                Action::CollectionPush { collection, value } if *value == item && *collection == g.collection())
            || self.facts.read_roles(*flag).ok()?.len() != 1
            || self.facts.read_roles(item).ok()?.len() != 2
        {
            return None;
        }
        Some((input, output, cursor.exit()))
    }

    // A split followed by [-1] on each nonempty row needs only a
    // backwards word scan. Do not skip whitespace-only rows: indexing
    // their empty split must still fail.
    pub(super) fn last_words(&self, iteration: u32) -> Option<(Id, Id, u32)> {
        use crate::native_artifact::program::prepare::collection_reductions::{after, generator};
        use super::{Loop, NativeScalarOp, Scalar, Source, ValueData};
        let plan = self.plan;
        let Loop::Collection(g) = &plan.iterations()[iteration as usize] else { return None };
        let (id, cursor) = generator(plan, g.collection())?;
        let Source::Value(input) = *cursor.source() else { return None };
        let collection = &plan.collections()[g.collection() as usize];
        let output = collection.output();
        if id != iteration || cursor.parent().is_some()
            || !super::lines(self.schema(input).body()) || !super::lines(self.schema(output).body())
            || self.lengths[output.get() as usize] || self.root_text_rows[output.get() as usize].is_none()
        {
            return None;
        }
        let item = cursor.element()?;
        let len = after(plan, cursor.body())?;
        let Action::LibraryCall { template, operands, output: length } =
            plan.blocks()[len as usize].action() else { return None };
        if template.primitive() != P::SequenceLength || operands.as_ref() != [item] {
            return None;
        }
        let test = after(plan, len)?;
        let block = &plan.blocks()[test as usize];
        let Action::Scalar(Scalar::Primitive { op: NativeScalarOp::U64Gt, operands, output: flag }) =
            block.action() else { return None };
        let &[value, zero] = operands.as_ref() else { return None };
        let Term::Scalar(End::Branch { condition, yes, no }) = block.terminator() else { return None };
        if value != *length || !matches!(self.constant(zero), Some(ValueData::U64(0)))
            || condition != *flag || no != cursor.latch()
            || !matches!(plan.blocks()[yes as usize].action(), Action::Scalar(Scalar::None))
        {
            return None;
        }
        let split = after(plan, yes)?;
        let Action::LibraryCall { template, operands, output: words } =
            plan.blocks()[split as usize].action() else { return None };
        if template.primitive() != P::TextSplit || operands.as_ref() != [item] {
            return None;
        }
        let access = after(plan, split)?;
        let Action::LibraryCall { template, operands, output: word } =
            plan.blocks()[access as usize].action() else { return None };
        let &[row, index] = operands.as_ref() else { return None };
        if template.primitive() != P::MatrixScalarAccess || row != *words
            || !super::split_words::is_last_word(plan, index)
            || after(plan, access)? != collection.push() || after(plan, collection.push())? != no
            || !matches!(plan.blocks()[collection.push() as usize].action(),
                Action::CollectionPush { collection, value } if value == word && *collection == g.collection())
            || self.facts.read_roles(item).ok()?.len() != 2
            || self.facts.read_roles(*length).ok()? != [Read::Action(test)]
            || self.facts.read_roles(*flag).ok()?.len() != 1
            || self.facts.read_roles(*words).ok()? != [Read::Action(access)]
            || self.facts.read_roles(*word).ok()? != [Read::Action(collection.push())]
        {
            return None;
        }
        Some((input, output, cursor.exit()))
    }

    pub(super) fn bulk_row(&self, i: u32) -> bool {
        self.nonempty_row(i).is_some() || self.last_words(i).is_some() || self.tuple_column(i).is_some()
    }

    pub(super) fn emit_nonempty_row(&mut self, iteration: u32) -> Result<bool> {
        let (input, output, exit, symbol) = if let Some((x, y, exit)) = self.nonempty_row(iteration) {
            (x, y, exit, "mech_thin_text_row_nonempty")
        } else if let Some((x, y, exit)) = self.last_words(iteration) {
            (x, y, exit, "mech_thin_text_row_last_words")
        } else { return Ok(false) };
        if self.word_views.borrows_tails(output) {
            self.cache_lines(output, input)?;
            self.copy(input, output)?;
        } else {
            let target = self.buffer(output)?;
            let args = self.text_row_arguments(target, input);
            let status = self.call(symbol, &args)?;
            self.check_status(status);
        }
        self.body.b.ins().jump(self.blocks[exit as usize], &[]);
        Ok(true)
    }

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

    pub(super) fn gather_text_row(&mut self, source: Id, selector: Id, output: Id) -> Result<()> {
        let target = self.buffer(output)?;
        let mut args = self.text_row_arguments(target, source);
        args.push(self.word(selector)?);
        let status = self.call("mech_thin_text_row_gather", &args)?;
        self.check_status(status);
        self.write_text_row(output, target)
    }

    pub(super) fn text_histogram(&mut self, source: Id, output: Id) -> Result<()> {
        let matrix = self.matrix_histograms[source.get() as usize];
        if matrix.is_some_and(|matrix| matrix.keys.is_some()) {
            return Ok(());
        }
        let handle = self.buffer(output)?;
        let status = if let Some(matrix) = matrix {
            self.histogram_parts(matrix, handle, "mech_thin_flow_string_histogram_matrix")?
        } else {
            let args = self.text_row_arguments(handle, source);
            self.call("mech_thin_flow_string_histogram", &args)?
        };
        self.check_status(status);
        self.write(output, &[handle])
    }

    fn histogram_parts(&mut self, matrix: MatrixHistogram, handle: Value, helper: &str) -> Result<Value> {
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
        self.call(helper, &[handle, parts, count, expected, sum_extents])
    }

    pub(super) fn text_map_keys(&mut self, source: Id, output: Id) -> Result<()> {
        let handle = self.buffer(output)?;
        let fused = self.matrix_histograms.iter().flatten().find(|m| m.keys == Some(output)).copied();
        let status = if let Some(matrix) = fused {
            self.histogram_parts(matrix, handle, "mech_thin_flow_string_distinct_matrix")?
        } else {
            let source = self.word(source)?;
            self.call("mech_thin_flow_string_map_keys", &[handle, source])?
        };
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
