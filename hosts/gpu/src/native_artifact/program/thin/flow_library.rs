//! Selected leaf calls on the thin control representation.
use super::{
    Flow, Helper, Id, IntCC, MemFlags, NativeProgramLibraryTemplate, P, Result, S, Scope, U64,
    Value, ValueData, U128, aggregate_buffer, backend, flat_buffer, lines, shapes, types, wide,
    word_set, words, private_rows,
};
use cranelift_codegen::ir::InstBuilder;
use mech_core::{DimensionExpr, DimensionLifetime};

/// A row or column assembled from scalar cells or single-cell matrices.
pub(super) fn fixed_word_vector(
    plan: &super::Plan,
    template: &NativeProgramLibraryTemplate,
    operands: &[Id],
) -> bool {
    let body = template.output().body();
    let varying_axis = match template.primitive() {
        P::MatrixHorizontal(_) => 1,
        P::MatrixVertical(_) => 0,
        _ => return false,
    };
    let S::Matrix { element, dimensions } = body else {
        return false;
    };
    let mut expected = [super::D::Constant(1), super::D::Constant(1)];
    expected[varying_axis] = super::D::Constant(operands.len() as u64);
    !operands.is_empty()
        && words(body)
        && dimensions.as_ref() == expected
        && operands.iter().all(|id| {
            let body = plan.values()[id.get() as usize].definition().body();
            body == element.as_ref()
                || matches!(body, S::Matrix { element: cell, dimensions }
                    if cell == element && dimensions.as_ref() == [super::D::Constant(1), super::D::Constant(1)])
        })
}

pub(super) fn materializes_word_range(template: &NativeProgramLibraryTemplate) -> bool {
    matches!(
        template.primitive(),
        P::RangeInclusive | P::RangeExclusive | P::RangeIncrementInclusive | P::RangeIncrementExclusive
    ) && super::super::super::lower::is_open_u64_row(template.output())
        && template.inputs().iter().all(|input| input.body() == &U64)
}

impl Flow<'_, '_, '_> {
    fn parse_u64(&mut self, source: Id, required: bool) -> Result<[Value; 2]> {
        let mut span = self.get(source);
        span.push(self.scratch);
        let present = self.call("mech_thin_flow_parse_u64", &span)?;
        let (condition, tag) = if required { (IntCC::NotEqual, 1) } else { (IntCC::Equal, -1) };
        let invalid = self.body.b.ins().icmp_imm(condition, present, tag);
        self.body.reject(invalid, self.body.failure);
        let value = self.body.b.ins().load(types::I64, MemFlags::trusted(), self.scratch, 0);
        Ok([present, value])
    }

    pub(super) fn library(
        &mut self,
        template: &NativeProgramLibraryTemplate,
        operands: &[Id],
        output: Id,
        iteration: Option<u32>,
    ) -> Result<()> {
        let unsupported = || {
            backend(format!(
                "unsupported thin control operation {:?} returning {:?}",
                template.primitive(),
                template.output().body()
            ))
        };
        let root = iteration.is_none()
            && matches!(
                self.plan.value_scopes()[output.get() as usize],
                Scope::Immutable { iteration: None }
            );
        match (template.primitive(), operands, template.output().body()) {
            (P::TextLines, [text], result) if lines(result) => self.copy(*text, output),
            (P::TextSplit, [text], result) if lines(result) => {
                let text = self.get(*text);
                self.transform_text("mech_thin_flow_split_words", &text, output)
            }
            (P::TextSplitOnce, [source, separator], S::Option(_)) => {
                let [owner, start, length] = self.get(*source).try_into()
                    .map_err(|_| backend("invalid thin split-once source span"))?;
                let [needle, needle_start, needle_length] = self.get(*separator).try_into()
                    .map_err(|_| backend("invalid thin split-once separator span"))?;
                let offset = self.call("mech_thin_flow_split_once",
                    &[owner, start, length, needle, needle_start, needle_length])?;
                let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, offset, -1);
                self.body.reject(invalid, self.body.failure);
                let found = self.body.b.ins().icmp_imm(IntCC::NotEqual, offset, -2);
                let zero = self.iconst(0);
                let left = self.body.b.ins().select(found, offset, zero);
                let separator = self.body.b.ins().select(found, needle_length, zero);
                let after = self.body.b.ins().iadd(left, separator);
                let right_start = self.body.b.ins().iadd(start, after);
                let right_length = self.body.b.ins().isub(length, after);
                let present = self.body.b.ins().uextend(types::I64, found);
                self.write(output, &[present, owner, start, left, owner, right_start, right_length])
            }
            (P::TextReplace, [source, from, to], S::String) => {
                let mut spans = self.get(*source);
                spans.extend(self.get(*from));
                spans.extend(self.get(*to));
                self.transform_text("mech_thin_flow_replace", &spans, output)
            }
            (P::NumberFormatRadix, [source, radix], S::String) => {
                let operands = [self.word(*source)?, self.word(*radix)?];
                self.transform_text("mech_thin_flow_format_radix", &operands, output)
            }
            (P::TextJoin | P::TextJoinLines, [text, separator], S::String)
                if root && self.constant(*separator).is_some() =>
            {
                let mut text = self.get(*text);
                text.push(self.get(*separator)[0]);
                let owner = self.call("mech_thin_flow_join", &text)?;
                let missing = self.body.b.ins().icmp_imm(IntCC::Equal, owner, 0);
                self.body.reject(missing, self.body.failure);
                self.body.value_slots += 1;
                let text = self.full_text(owner)?;
                self.write(output, &text)
            }
            (op @ (P::StringEqual | P::StringNotEqual), [left, right], S::Bool) => {
                let left = self.get(*left);
                let right = self.get(*right);
                let equal = self.equal_text(&left, &right)?;
                let result = if op == P::StringNotEqual {
                    self.body.b.ins().bxor_imm(equal, 1)
                } else {
                    equal
                };
                self.write(output, &[result])
            }
            (P::StringConcat, [left, right], S::String) => {
                let mut spans = self.get(*left);
                spans.extend(self.get(*right));
                let owner = if let Some(owner) = self.text_buffers[output.get() as usize] {
                    spans.insert(0, owner);
                    let status = self.call("mech_thin_flow_string_concat_into", &spans)?;
                    self.check_status(status);
                    owner
                } else if root {
                    let owner = self.call("mech_thin_flow_string_concat", &spans)?;
                    let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, owner, 0);
                    self.body.reject(invalid, self.body.failure);
                    self.body.value_slots += 1;
                    owner
                } else {
                    return Err(backend("thin concatenated text can outlive its iteration"));
                };
                let text = self.full_text(owner)?;
                self.write(output, &text)
            }
            (P::OptionalU64Conversion, [input], S::Option(item))
                if item.as_ref() == &U64 && self.schema(*input).body() == &S::String =>
            {
                let [present, value] = self.parse_u64(*input, false)?;
                self.write(output, &[present, value])
            }
            (P::NumberParseU64, [input], &U64) => {
                let [_, value] = self.parse_u64(*input, true)?;
                self.write(output, &[value])
            }
            (P::RangeInclusive | P::RangeExclusive, [_, _], _)
                if self.string_ranges[output.get() as usize].is_some() =>
            {
                self.emit_string_selector_range(template.primitive(), operands, output)
            }
            (P::StringScalarAccess, [source, position], S::String) => {
                let position = self.string_position(*position)?;
                self.string_slice(*source, position, position, output)
            }
            (P::StringRangeAccess, [source, range], S::String)
                if self.string_ranges[range.get() as usize].is_some() =>
            {
                let [first, last] = self
                    .get(*range)
                    .try_into()
                    .map_err(|_| backend("invalid thin string range lanes"))?;
                let above_portable = self.body.b.ins().icmp_imm(
                    IntCC::UnsignedGreaterThan,
                    last,
                    mech_core::selector::PORTABLE_SELECTOR_INDEX_MAX as i64,
                );
                self.body.reject(above_portable, self.body.failure);
                self.string_slice(*source, first, last, output)
            }
            (P::SetSize, [input], &U64) if word_set(self.schema(*input).body()) => {
                let handle = self.word(*input)?;
                let length = self.buffer_length(*input, handle)?;
                self.write(output, &[length])
            }
            (P::SequenceLength, [input], &U64) => {
                let length = if self.lengths[input.get() as usize] {
                    self.word(*input)?
                } else if flat_buffer(self.schema(*input).body()) {
                    let handle = self.word(*input)?;
                    self.buffer_length(*input, handle)?
                } else if lines(self.schema(*input).body()) || self.schema(*input).body() == &S::String {
                    let helper = if lines(self.schema(*input).body()) {
                        "mech_thin_flow_line_count"
                    } else {
                        "mech_thin_flow_text_len"
                    };
                    let lanes = self.get(*input);
                    let length = self.call(helper, &lanes)?;
                    let bad = self.body.b.ins().icmp_imm(IntCC::Equal, length, -1);
                    self.body.reject(bad, self.body.failure);
                    length
                } else {
                    return Err(unsupported());
                };
                self.write(output, &[length])
            }
            (P::MatrixHorizontal(_) | P::MatrixVertical(_), cells, _)
                if fixed_word_vector(self.plan, template, cells) =>
            {
                let handle = self.buffer(output)?;
                let pointer = self.body.handle(Helper::DataMut, &[handle])?;
                for (index, &value) in cells.iter().enumerate() {
                    let offset = i32::try_from(index)
                        .ok()
                        .and_then(|index| index.checked_mul(size_of::<u64>() as i32))
                        .ok_or_else(|| backend("thin word vector offset overflows"))?;
                    let mut word = self.word(value)?;
                    if matches!(self.schema(value).body(), S::Matrix { .. }) {
                        let length = self.body.raw(Helper::Length, &[word])?;
                        let wrong_length =
                            self.body.b.ins().icmp_imm(IntCC::NotEqual, length, 1);
                        self.body.reject(wrong_length, self.body.failure);
                        let source = self.body.handle(Helper::Data, &[word])?;
                        word = self.body.b.ins().load(types::I64, MemFlags::new(), source, 0);
                    }
                    self.body.b.ins().store(MemFlags::new(), word, pointer, offset);
                }
                self.write(output, &[handle])
            }
            (P::CompositePack(_), entries, S::Map { key, value, .. })
                if key.as_ref() == &S::String && value.as_ref() == &U64 =>
            {
                self.literal_map(entries, output)
            }
            (P::EnumPack, [ordinal, payload], S::Enum { variants, .. }) => {
                let Some(ValueData::Index(ordinal)) = self.constant(*ordinal) else {
                    return Err(unsupported());
                };
                let index = ordinal.checked_sub(1).and_then(|index| usize::try_from(index).ok())
                    .ok_or_else(unsupported)?;
                let field = variants.get(index).and_then(|variant| variant.payload.as_ref())
                    .ok_or_else(unsupported)?;
                shapes::validate_move(self.schema(*payload).body(), field)?;
                let lanes = self.get(*payload);
                if lanes.len() != super::width(field)? {
                    return Err(unsupported());
                }
                let mut words = vec![self.iconst(index as u64)];
                words.extend(lanes);
                let zero = self.iconst(0);
                words.resize(self.variables[output.get() as usize].len(), zero);
                self.write(output, &words)
            }
            (P::CompositePack(_), entries, S::Tuple(items)) if entries.len() == items.len() => {
                let mut lanes = Vec::new();
                for (&value, field) in entries.iter().zip(items) {
                    shapes::validate_move(self.schema(value).body(), field)?;
                    lanes.extend(self.get(value));
                }
                self.write(output, &lanes)
            }
            (P::MapKeyAccess, [source, key], &U64) if self.schema(*key).body() == &S::String => {
                self.map_key(*source, *key, output)
            }
            (P::MatrixScalarAccess, [row, index], S::String) if lines(self.schema(*row).body()) => {
                let mut lanes = self.get(*row);
                lanes.push(self.string_position(*index)?);
                lanes.push(self.scratch);
                let status = self.call("mech_thin_flow_line_at", &lanes)?;
                self.check_status(status);
                let selected = [0, 8, 16].map(|offset| {
                    self.body.b.ins().load(types::I64, MemFlags::new(), self.scratch, offset)
                });
                self.write(output, &selected)
            }
            (P::MatrixIndexedReplace, [row, value, index], _) if private_rows::is_replace(template) => {
                self.replace_word(*row, *index, *value, output)
            }
            (P::MatrixScalarAccess, [row, index], &U64)
                if wide::is_flat_word_matrix(self.schema(*row).body(), &U64) =>
            {
                let value = self.matrix_word(*row, *index)?;
                self.write(output, &[value])
            }
            (P::MatrixScalarAccess, [row, index], element @ (S::Tuple(_) | &U128))
                if aggregate_buffer(self.schema(*row).body())
                    || wide::is_word_row(self.schema(*row).body(), element) =>
            {
                let handle = self.word(*row)?;
                let length = self.buffer_length(*row, handle)?;
                let position = self.positional_index(*index, length)?;
                let lanes = self.buffer_element(*row, handle, position)?;
                self.write(output, &lanes)
            }
            (P::SequenceValueSortIndices, [row, direction], result)
                if words(result)
                    && matches!(result, S::Matrix { element, .. } if element.as_ref() == &S::Index)
                    && words(self.schema(*row).body())
                    && matches!(self.schema(*row).body(), S::Matrix { element, .. } if element.as_ref() == &U64) =>
            {
                let handle = self.word(*row)?;
                let output_handle = self.buffer(output)?;
                let Some(ValueData::Enum(direction_value)) = self.constant(*direction) else {
                    return Err(unsupported());
                };
                let S::Enum { variants, .. } = self.schema(*direction).body() else {
                    return Err(unsupported());
                };
                let direction = match variants
                    .get(direction_value.ordinal() as usize)
                    .map(|variant| variant.name.as_str())
                {
                    Some("asc") => self.iconst(0),
                    Some("desc") => self.iconst(1),
                    _ => return Err(unsupported()),
                };
                let status =
                    self.call("mech_thin_flow_sort", &[output_handle, handle, direction])?;
                self.check_status(status);
                self.write(output, &[output_handle])
            }
            (P::MatrixRangeAccess, [row, index], result)
                if words(result)
                    && words(self.schema(*row).body())
                    && matches!(self.schema(*index).body(), S::Matrix { element, .. } if element.as_ref() == &S::Index) =>
            {
                let handle = self.word(*row)?;
                let indices = self.word(*index)?;
                let output_handle = self.buffer(output)?;
                let status =
                    self.call("mech_thin_flow_gather", &[output_handle, handle, indices])?;
                self.check_status(status);
                self.write(output, &[output_handle])
            }
            (operation, bounds, _) if materializes_word_range(template) => {
                let target = self.buffer(output)?;
                let (first, step, last) = match bounds {
                    [first, last] => (self.word(*first)?, self.iconst(1), self.word(*last)?),
                    [first, step, last] => (self.word(*first)?, self.word(*step)?, self.word(*last)?),
                    _ => return Err(unsupported()),
                };
                let inclusive = self.iconst(u64::from(matches!(
                    operation,
                    P::RangeInclusive | P::RangeIncrementInclusive
                )));
                let status = self.call(
                    "mech_thin_flow_range",
                    &[target, first, step, last, inclusive],
                )?;
                self.check_status(status);
                self.write(output, &[target])
            }
            (P::MatrixToSetConversion, [source], body)
                if word_set(body) && wide::is_flat_word_matrix(self.schema(*source).body(), &U64) =>
            {
                let count = super::word_set_cardinality(template.output())?;
                let source = self.word(*source)?;
                let target = self.buffer(output)?;
                let status = self.call("mech_thin_flow_unique_words", &[target, source])?;
                self.check_status(status);
                if let Some(count) = count {
                    let length = self.body.raw(Helper::Length, &[target])?;
                    let wrong = self.body.b.ins().icmp_imm(IntCC::NotEqual, length, count as i64);
                    self.body.reject(wrong, self.body.failure);
                }
                self.write(output, &[target])
            }
            (op @ (P::SetUnion | P::SetDifference), [left, right], body)
                if word_set(body)
                    && word_set(self.schema(*left).body())
                    && word_set(self.schema(*right).body()) =>
            {
                let left = self.word(*left)?;
                let right = self.word(*right)?;
                let target = self.buffer(output)?;
                let union = self.iconst(u64::from(op == P::SetUnion));
                let status = self.call("mech_thin_flow_merge_sets", &[target, left, right, union])?;
                self.check_status(status);
                self.write(output, &[target])
            }
            (P::MatrixConversion, [source], _)
                if wide::is_widening_conversion(template) =>
            {
                let source = self.word(*source)?;
                let target = self.buffer(output)?;
                let status = self.call("mech_thin_flow_widen_u64", &[target, source])?;
                self.check_status(status);
                self.write(output, &[target])
            }
            (P::Sum, [row], &U128)
                if wide::is_flat_word_matrix(self.schema(*row).body(), &U128) =>
            {
                let result = self.sum_wide(*row)?;
                self.write(output, &result)
            }
            (P::ScalarTextConversion, [wide], S::String)
                if root && self.schema(*wide).body() == &U128 =>
            {
                let words = self.get(*wide);
                let owner = self.call("mech_thin_flow_text_u128", &words)?;
                let missing = self.body.b.ins().icmp_imm(IntCC::Equal, owner, 0);
                self.body.reject(missing, self.body.failure);
                self.body.value_slots += 1;
                let text = self.full_text(owner)?;
                self.write(output, &text)
            }
            (P::Sum, [row], &U64)
                if wide::is_flat_word_matrix(self.schema(*row).body(), &U64) =>
            {
                let accumulated = self.sum_words(*row)?;
                self.write(output, &[accumulated])
            }
            (P::ScalarTextConversion, [word], S::String) if self.schema(*word).body() == &U64 => {
                let value = self.word(*word)?;
                let owner = if let Some(owner) = self.text_buffers[output.get() as usize] {
                    let status = self.call("mech_thin_flow_format_u64", &[owner, value])?;
                    self.check_status(status);
                    owner
                } else if root {
                    self.body.handle(Helper::Text, &[value])?
                } else {
                    return Err(unsupported());
                };
                let text = self.full_text(owner)?;
                self.write(output, &text)
            }
            _ => Err(unsupported()),
        }
    }

    fn transform_text(&mut self, helper: &str, input: &[Value], output: Id) -> Result<()> {
        let owner = self.text_buffers[output.get() as usize]
            .ok_or_else(|| backend("missing private thin text buffer"))?;
        let mut operands = Vec::with_capacity(input.len() + 1);
        operands.push(owner);
        operands.extend_from_slice(input);
        let status = self.call(helper, &operands)?;
        self.check_status(status);
        let text = self.full_text(owner)?;
        self.write(output, &text)
    }

    pub(super) fn constant(&self, id: Id) -> Option<&ValueData> {
        self.plan
            .constants()
            .iter()
            .find(|entry| entry.value() == id)
            .map(|entry| entry.constant().data())
    }

    fn literal_map(&mut self, entries: &[Id], output: Id) -> Result<()> {
        let (pairs, remainder) = entries.as_chunks::<2>();
        if !remainder.is_empty() {
            return Err(backend("invalid thin literal map"));
        }
        // Two words per ASCII key. Presence is independent of every U64 value.
        let mut table = [0_u64; 256];
        for &[key, value] in pairs {
            let (Some(ValueData::String(key)), Some(ValueData::U64(value))) =
                (self.constant(key), self.constant(value))
            else {
                return Err(backend(
                    "thin maps require constant ASCII keys and U64 values",
                ));
            };
            let [byte] = key.as_bytes() else {
                return Err(backend("thin map key is not a single ASCII byte"));
            };
            if !byte.is_ascii() {
                return Err(backend("thin map key is not ASCII"));
            }
            let offset = usize::from(*byte) * 2;
            if table[offset] != 0 {
                return Err(backend("duplicate key in thin literal map"));
            }
            table[offset] = 1;
            table[offset + 1] = *value;
        }
        let bytes = table.into_iter().flat_map(u64::to_ne_bytes).collect();
        let pointer = self.body.static_data(bytes, 8)?;
        self.write(output, &[pointer])
    }

    fn map_key(&mut self, source: Id, key: Id, output: Id) -> Result<()> {
        let span = self.get(key);
        let code = self.call("mech_thin_flow_ascii_key", &span)?;
        let unsupported = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThan, code, 127);
        self.body.reject(unsupported, self.body.failure);
        let base = self.word(source)?;
        let offset = self.body.b.ins().ishl_imm(code, 4);
        let address = self.body.b.ins().iadd(base, offset);
        let present = self
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::new(), address, 0);
        let absent = self.body.b.ins().icmp_imm(IntCC::Equal, present, 0);
        self.body.reject(absent, self.body.failure);
        let value = self
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::new(), address, 8);
        self.write(output, &[value])
    }

    fn matrix_word(&mut self, row: Id, index: Id) -> Result<Value> {
        if let Some((pointer, length)) = self.private_row(row) {
            let position = self.positional_index(index, length)?;
            return Ok(self.native_word_at(pointer, position));
        }
        if let Some((pointer, length)) = self.stable_word_views[row.get() as usize] {
            let pointer = self.body.b.use_var(pointer);
            let length = self.body.b.use_var(length);
            let position = self.positional_index(index, length)?;
            return Ok(self.native_word_at(pointer, position));
        }
        let handle = self.word(row)?;
        let length = self.body.raw(Helper::Length, &[handle])?;
        let index = self.positional_index(index, length)?;
        let pointer = self.body.handle(Helper::Data, &[handle])?;
        Ok(self.native_word_at(pointer, index))
    }

    fn replace_word(&mut self, row: Id, index: Id, value: Id, output: Id) -> Result<()> {
        let source = self.word(row)?;
        let value = self.word(value)?;
        let (handle, pointer, position) = if self.private_rows.has_update(row, output) {
            let (pointer, length) = self.private_row(row).expect("proved thin private row");
            (source, pointer, self.positional_index(index, length)?)
        } else {
            let length = self.body.raw(Helper::Length, &[source])?;
            let position = self.positional_index(index, length)?;
            let handle = if self.private_rows.root_update(output) {
                source
            } else {
                let target = self.buffer(output)?;
                let status = self.call("mech_thin_flow_copy_words", &[target, source])?;
                self.check_status(status);
                target
            };
            (handle, self.body.handle(Helper::DataMut, &[handle])?, position)
        };
        let bytes = self.body.b.ins().ishl_imm(position, 3);
        let address = self.body.b.ins().iadd(pointer, bytes);
        self.body.b.ins().store(MemFlags::new(), value, address, 0);
        self.write(output, &[handle])
    }

    fn positional_index(&mut self, index: Id, length: Value) -> Result<Value> {
        let (position, from_end) = if let Some(value) = self.constant(index) {
            let position = mech_core::selector::signed_positional_ordinal(value)
                .map_err(|_| backend("unsupported thin constant ordinal"))?;
            (self.iconst(position.unsigned_abs()), position < 0)
        } else if self.schema(index).body() == &S::Index || self.schema(index).body() == &U64 {
            (self.word(index)?, false)
        } else {
            return Err(backend("unsupported thin dynamic ordinal"));
        };
        let b = &mut self.body.b;
        let portable = b.ins().iconst(types::I64, mech_core::selector::PORTABLE_SELECTOR_INDEX_MAX as i64);
        let fits_portable = b.ins().icmp(IntCC::UnsignedLessThan, length, portable);
        let limit = b.ins().select(fits_portable, length, portable);
        let zero_based = b.ins().iadd_imm(position, -1);
        let invalid = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, zero_based, limit);
        self.body.reject(invalid, self.body.failure);
        Ok(if from_end {
            self.body.b.ins().isub(length, position)
        } else {
            zero_based
        })
    }

    fn sum_words(&mut self, row: Id) -> Result<Value> {
        let handle = self.word(row)?;
        let length = self.body.raw(Helper::Length, &[handle])?;
        let pointer = self.body.handle(Helper::Data, &[handle])?;
        let test = self.body.b.create_block();
        let element = self.body.b.create_block();
        let done = self.body.b.create_block();
        let index = self.body.b.append_block_param(test, types::I64);
        let sum = self.body.b.append_block_param(test, types::I64);
        let output = self.body.b.append_block_param(done, types::I64);
        let zero = self.iconst(0);
        self.body.b.ins().jump(test, &[zero.into(), zero.into()]);
        self.body.b.switch_to_block(test);
        let more = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, index, length);
        self.body
            .b
            .ins()
            .brif(more, element, &[], done, &[sum.into()]);
        self.body.b.switch_to_block(element);
        let value = self.native_word_at(pointer, index);
        let (sum, overflow) = self.body.b.ins().uadd_overflow(sum, value);
        self.body.reject(overflow, self.body.overflow);
        let next = self.body.b.ins().iadd_imm(index, 1);
        self.body.b.ins().jump(test, &[next.into(), sum.into()]);
        self.body.b.switch_to_block(done);
        Ok(output)
    }
}
