//! Dynamic string-keyed maps own their keys and payloads in thin host slots.
//! The ordinary thin carrier analysis handles their lifetimes across loops.
use super::{
    Action, Flow, Id, IntCC, MemFlags, NativeProgramFacts, NativeScalarKind, P, Plan, Read, Result, S, Scope, backend, types,
};
use cranelift_codegen::ir::{InstBuilder, Value};
use cranelift_frontend::{FunctionBuilder, Variable};

#[derive(Clone, Copy)]
pub(super) struct CoordinateView {
    pointer: Variable,
    geometry: [Variable; 4],
}

impl CoordinateView {
    pub(super) fn new(builder: &mut FunctionBuilder<'_>) -> Self {
        Self {
            pointer: builder.declare_var(types::I64),
            geometry: [(); 4].map(|()| builder.declare_var(types::I64)),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Payload {
    Text,
    Words(usize),
}

pub(super) fn payload(body: &S) -> Option<Payload> {
    fn scalar_lanes(body: &S) -> Option<usize> {
        match body {
            S::Tuple(fields) => fields.iter().try_fold(0usize, |count, field| {
                count.checked_add(scalar_lanes(field)?)
            }),
            _ => NativeScalarKind::from_schema_body(body).map(|_| 1),
        }
    }

    let S::Map { key, value, cardinality } = body else {
        return None;
    };
    if key.as_ref() != &S::String {
        return None;
    }
    match value.as_ref() {
        S::String => Some(Payload::Text),
        // Exact-size literal maps retain the ASCII lookup table.
        body if body == &super::U64
            && matches!(cardinality, mech_core::CardinalitySpec::Exact(mech_core::DimensionExpr::Constant(_))) => None,
        body => scalar_lanes(body)
            .filter(|&count| count != 0)
            .map(Payload::Words),
    }
}

pub(super) fn pair_key(body: &S) -> bool {
    matches!(body, S::Tuple(fields) if fields.as_ref() == [super::U64, super::U64])
}

fn set_lanes(body: &S) -> Option<u64> {
    let S::Set { cardinality: mech_core::CardinalitySpec::Dynamic { upper_bound: None }, .. } = body
    else { return None };
    if super::word_set(body) {
        Some(1)
    } else if super::pair_set(body) {
        Some(2)
    } else {
        None
    }
}

pub(super) fn pair_map_set_lanes(body: &S) -> Option<u64> {
    let S::Map { key, value, cardinality: mech_core::CardinalitySpec::Dynamic { upper_bound: None } } = body
    else { return None };
    pair_key(key).then(|| set_lanes(value)).flatten()
}

pub(super) fn coordinate_word_map(body: &S) -> bool {
    matches!(body, S::Map { key, value, cardinality: mech_core::CardinalitySpec::Dynamic { upper_bound: None } }
        if (key.as_ref() == &super::U64 || pair_key(key)) && value.as_ref() == &super::U64)
}

pub(super) fn coordinate_map(body: &S) -> bool {
    coordinate_word_map(body) || pair_map_set_lanes(body).is_some()
}

pub(super) fn coordinate_word_entries(input: &S, output: &S) -> bool {
    coordinate_word_map(output)
        && super::aggregate_buffer(input)
        && mech_core::conversion_map_fields(input, output).is_some_and(|(source, target)| source == target)
}

pub(super) fn pair_set_entries(body: &S) -> Option<u64> {
    let S::Matrix { element, dimensions } = body else { return None };
    let S::Tuple(fields) = element.as_ref() else { return None };
    let [key, value] = fields.as_ref() else { return None };
    if dimensions.len() != 2 || !dimensions.contains(&super::D::Constant(1)) || !pair_key(key) {
        return None;
    }
    set_lanes(value)
}

pub(super) fn entries_payload(source: &S, output: &S) -> Option<Payload> {
    if !super::aggregate_buffer(source) {
        return None;
    }
    let (source, target) = mech_core::conversion_map_fields(source, output)?;
    if source != target || source[0] != &S::String {
        return None;
    }
    payload(output)
}

/// A root map cannot be a privately edited input to a tail loop unless
/// that loop owns its only read path. A map published on a root exit keeps
/// its storage after the loop has stopped. Thus a lookup consuming a root
/// map can lend text directly from the retained snapshot.
pub(super) fn borrows_text(plan: &Plan, source: Id) -> bool {
    plan.value_scopes()[source.get() as usize] == (Scope::Immutable { iteration: None })
}

pub(super) fn borrows_any_text(plan: &Plan) -> bool {
    plan.blocks().iter().any(|block| {
        matches!(block.action(), Action::LibraryCall { template, operands, .. }
            if template.primitive() == P::MapKeyAccess
                && template.output().body() == &S::String
                && payload(template.inputs()[0].body()).is_some()
                && !operands.is_empty())
    })
}

#[derive(Clone, Copy)]
enum SetObservation {
    Size,
    Contains { member: Id, negated: bool },
}

#[derive(Clone, Copy)]
pub(super) struct PairMapRead {
    output: Id,
    lanes: u64,
    observation: SetObservation,
}

pub(super) struct PairMapReads {
    pub(super) read_at: Vec<Option<PairMapRead>>,
    pub(super) observed: Vec<bool>,
}

impl PairMapReads {
    pub(super) fn derive(facts: &NativeProgramFacts<'_>) -> Self {
        let plan = facts.plan();
        let mut reads = Self {
            read_at: vec![None; plan.values().len()],
            observed: vec![false; plan.values().len()],
        };
        for (site, block) in plan.blocks().iter().enumerate() {
            let Action::LibraryCall { template, operands, output: members } = block.action()
            else { continue };
            let [map, _] = operands.as_ref() else { continue };
            if template.primitive() != P::MapKeyAccess {
                continue;
            }
            let Some(lanes) = pair_map_set_lanes(plan.values()[map.get() as usize].definition().body())
            else { continue };
            let Ok([Read::Action(consumer)]) = facts.read_roles(*members)
            else { continue };
            let next = &plan.blocks()[*consumer as usize];
            if next.iteration() != block.iteration()
                || facts.strictly_dominates(site as u32, *consumer) != Ok(true)
            {
                continue;
            }
            let Action::LibraryCall { template, operands, output } = next.action() else { continue };
            if !matches!(facts.definition_sites(output.get()), Ok([only])
                if only.site() == Some(*consumer))
            {
                continue;
            }
            let observation = match (template.primitive(), operands.as_ref()) {
                (P::SetSize, [set]) if set == members => SetObservation::Size,
                (op @ (P::SetContains | P::SetNotContains), [member, set]) if set == members => {
                    // Use the member only if it is already available at the
                    // original map read. Any missing-key error stays there.
                    let Ok([definition]) = facts.definition_sites(member.get()) else { continue };
                    if definition.site().is_some_and(|defined| {
                        facts.strictly_dominates(defined, site as u32) != Ok(true)
                    }) {
                        continue;
                    }
                    SetObservation::Contains { member: *member, negated: op == P::SetNotContains }
                }
                _ => continue,
            };
            reads.read_at[members.get() as usize] = Some(PairMapRead {
                output: *output, lanes, observation,
            });
            reads.observed[output.get() as usize] = true;
        }
        reads
    }
}

impl Flow<'_, '_, '_> {
    pub(super) fn capture_coordinate_view(&mut self, view: CoordinateView, map: Value) -> Result<()> {
        let pointer = self.call("mech_thin_flow_pair_word_dense_mut", &[map])?;
        self.body.b.def_var(view.pointer, pointer);
        let available = self.body.b.ins().icmp_imm(IntCC::NotEqual, pointer, 0);
        let dense = self.body.b.create_block();
        let fallback = self.body.b.create_block();
        let join = self.body.b.create_block();
        let geometry = [(); 4].map(|()| self.body.b.append_block_param(join, types::I64));
        self.body.b.ins().brif(available, dense, &[], fallback, &[]);

        self.body.b.switch_to_block(dense);
        let values = self.coordinate_geometry(pointer);
        self.body.b.ins().jump(join, &values.map(Into::into));

        self.body.b.switch_to_block(fallback);
        let zero = self.iconst(0);
        self.body.b.ins().jump(join, &[zero.into(); 4]);

        self.body.b.switch_to_block(join);
        for (variable, value) in view.geometry.into_iter().zip(geometry) {
            self.body.b.def_var(variable, value);
        }
        Ok(())
    }

    pub(super) fn coordinate_word_map_from_entries(&mut self, entries: Id, output: Id) -> Result<()> {
        let target = self.buffer(output)?;
        let source = self.word(entries)?;
        let helper = match self.schema(output).body() {
            S::Map { key, .. } if key.as_ref() == &super::U64 => "mech_thin_flow_index_word_entries",
            _ => "mech_thin_flow_index_pair_word_entries",
        };
        let status = self.call(helper, &[target, source])?;
        self.check_status(status);
        self.write(output, &[target])
    }

    // A scalar key is a position in a single row of the same dense/sparse
    // index. Keep all 64 key bits, including zero and the largest key.
    fn coordinate_word_key(&mut self, key: Id) -> Result<[Value; 2]> {
        match self.get(key).as_slice() {
            [column] => Ok([self.iconst(0), *column]),
            [row, column] => Ok([*row, *column]),
            _ => Err(backend("invalid coordinate map key width")),
        }
    }

    pub(super) fn replace_coordinate_word(
        &mut self, source: Id, key: Id, value: Id, output: Id,
    ) -> Result<()> {
        let source = self.word(source)?;
        let target = if self.private_maps.updates(output) {
            source
        } else {
            self.buffer(output)?
        };
        let mut args = vec![target, source];
        args.extend(self.coordinate_word_key(key)?);
        args.push(self.word(value)?);
        if let Some(view) = self.private_maps.coordinate_update(output) {
            let pointer = self.body.b.use_var(view.pointer);
            let geometry = view.geometry.map(|variable| self.body.b.use_var(variable));
            let [_, _, x, y, word] = args.as_slice() else {
                return Err(backend("invalid scalar coordinate map update"));
            };
            let dense = self.body.b.create_block();
            let fallback = self.body.b.create_block();
            let done = self.body.b.create_block();
            let available = self.body.b.ins().icmp_imm(IntCC::NotEqual, pointer, 0);
            self.body.b.ins().brif(available, dense, &[], fallback, &[]);

            self.body.b.switch_to_block(dense);
            let address = self.dense_pair_word_address(pointer, geometry, *x, *y);
            let missing = self.body.b.ins().icmp_imm(IntCC::Equal, address, 0);
            self.body.reject(missing, self.body.failure);
            self.body.b.ins().store(MemFlags::trusted(), *word, address, 0);
            self.body.b.ins().jump(done, &[]);

            self.body.b.switch_to_block(fallback);
            let status = self.call("mech_thin_flow_replace_pair_word", &args)?;
            self.check_status(status);
            self.body.b.ins().jump(done, &[]);
            self.body.b.switch_to_block(done);
        } else {
            let status = self.call("mech_thin_flow_replace_pair_word", &args)?;
            self.check_status(status);
        }
        self.write(output, &[target])
    }

    pub(super) fn observe_coordinate_word(
        &mut self, map: Id, key: Id, output: Id, contains: bool,
    ) -> Result<()> {
        let mut args = vec![self.word(map)?];
        args.extend(self.coordinate_word_key(key)?);
        let address = if let Some(view) = self.private_maps.coordinate_read(map) {
            let pointer = self.body.b.use_var(view.pointer);
            let geometry = view.geometry.map(|variable| self.body.b.use_var(variable));
            let available = self.body.b.ins().icmp_imm(IntCC::NotEqual, pointer, 0);
            self.pair_word_address(pointer, available, Some(geometry), &args)?
        } else if let Some((pointer, length)) = self.stable_word_views[map.get() as usize] {
            let pointer = self.body.b.use_var(pointer);
            let length = self.body.b.use_var(length);
            let area = self.body.b.ins().load(types::I64, MemFlags::trusted(), pointer, 0);
            let expected = self.body.b.ins().iadd_imm(area, Self::COORDINATE_WORD_HEADER);
            let complete = self.body.b.ins().icmp(IntCC::Equal, length, expected);
            let nonempty = self.body.b.ins().icmp_imm(IntCC::NotEqual, area, 0);
            let available = self.body.b.ins().band(complete, nonempty);
            self.pair_word_address(pointer, available, None, &args)?
        } else {
            self.call("mech_thin_flow_pair_word_address", &args)?
        };
        let missing = self.body.b.ins().icmp_imm(IntCC::Equal, address, 0);
        let result = if contains {
            let found = self.body.b.ins().icmp_imm(IntCC::NotEqual, address, 0);
            self.body.b.ins().uextend(types::I64, found)
        } else {
            self.body.reject(missing, self.body.failure);
            self.body.b.ins().load(types::I64, MemFlags::trusted(), address, 0)
        };
        self.write(output, &[result])
    }

    const COORDINATE_WORD_HEADER: i64 = 5;

    fn pair_word_address(
        &mut self, pointer: Value, available: Value, geometry: Option<[Value; 4]>, args: &[Value],
    ) -> Result<Value> {
        let [_, x, y] = args else { return Err(backend("invalid scalar coordinate map read")); };
        let dense = self.body.b.create_block();
        let fallback = self.body.b.create_block();
        let join = self.body.b.create_block();
        let result = self.body.b.append_block_param(join, types::I64);
        self.body.b.ins().brif(available, dense, &[], fallback, &[]);

        self.body.b.switch_to_block(dense);
        let geometry = geometry.unwrap_or_else(|| self.coordinate_geometry(pointer));
        let address = self.dense_pair_word_address(pointer, geometry, *x, *y);
        self.body.b.ins().jump(join, &[address.into()]);

        self.body.b.switch_to_block(fallback);
        let address = self.call("mech_thin_flow_pair_word_address", args)?;
        self.body.b.ins().jump(join, &[address.into()]);
        self.body.b.switch_to_block(join);
        Ok(result)
    }

    fn coordinate_geometry(&mut self, pointer: Value) -> [Value; 4] {
        [8, 16, 24, 32].map(|offset| {
            self.body.b.ins().load(types::I64, MemFlags::trusted(), pointer, offset)
        })
    }

    fn dense_pair_word_address(&mut self, pointer: Value, geometry: [Value; 4], x: Value, y: Value) -> Value {
        let [min_x, min_y, columns, rows] = geometry;
        let row = self.body.b.ins().isub(x, min_x);
        let column = self.body.b.ins().isub(y, min_y);
        // Each stored axis has a nonwrapping extent, so an unsigned delta
        // is out of bounds for keys on either side of that axis.
        let valid_row = self.body.b.ins().icmp(IntCC::UnsignedLessThan, row, rows);
        let valid_column = self.body.b.ins().icmp(IntCC::UnsignedLessThan, column, columns);
        let valid = self.body.b.ins().band(valid_row, valid_column);
        let offset = self.body.b.ins().imul(row, columns);
        let index = self.body.b.ins().iadd(offset, column);
        let index = self.body.b.ins().iadd_imm(index, Self::COORDINATE_WORD_HEADER);
        let bytes = self.body.b.ins().ishl_imm(index, 3);
        let address = self.body.b.ins().iadd(pointer, bytes);
        let missing = self.iconst(0);
        self.body.b.ins().select(valid, address, missing)
    }

    pub(super) fn observe_pair_set(
        &mut self, read: PairMapRead, operands: &[Id],
    ) -> Result<()> {
        let [map, key] = operands else { return Err(backend("invalid coordinate map read")) };
        let mut args = vec![self.word(*map)?];
        args.extend(self.get(*key));
        let result = match read.observation {
            SetObservation::Size => {
                args.push(self.iconst(read.lanes));
                self.call("mech_thin_flow_coordinate_set_size", &args)?
            }
            SetObservation::Contains { member, negated } => {
                args.extend(self.get(member));
                let helper = if read.lanes == 1 {
                    "mech_thin_flow_coordinate_set_contains_word"
                } else {
                    "mech_thin_flow_coordinate_set_contains_pair"
                };
                let found = self.call(helper, &args)?;
                let failed = self.body.b.ins().icmp_imm(IntCC::Equal, found, -1);
                self.body.reject(failed, self.body.failure);
                let result = if negated {
                    self.body.b.ins().bxor_imm(found, 1)
                } else {
                    found
                };
                return self.write(read.output, &[result]);
            }
        };
        let failed = self.body.b.ins().icmp_imm(IntCC::Equal, result, -1);
        self.body.reject(failed, self.body.failure);
        self.write(read.output, &[result])
    }

    pub(super) fn map_from_entries(
        &mut self, source: Id, output: Id, payload: Payload,
    ) -> Result<()> {
        let target = self.buffer(output)?;
        let source = self.word(source)?;
        let width = self.iconst(match payload {
            Payload::Text => 0,
            Payload::Words(width) => width as u64,
        });
        let status = self.call("mech_thin_flow_string_map_from_entries", &[target, source, width])?;
        self.check_status(status);
        self.write(output, &[target])
    }

    pub(super) fn empty_map(&mut self, output: Id) -> Result<()> {
        let target = self.buffer(output)?;
        let status = self.call("mech_thin_flow_string_map_clear", &[target])?;
        self.check_status(status);
        self.write(output, &[target])
    }

    pub(super) fn insert_map(
        &mut self,
        source: Id,
        key: Id,
        value: Id,
        output: Id,
        payload: Payload,
    ) -> Result<()> {
        let source = self.word(source)?;
        let target = if self.private_maps.updates(output) {
            source
        } else {
            self.buffer(output)?
        };
        let mut args = vec![target, source];
        args.extend(self.get(key));
        let value = self.get(value);
        let helper = match payload {
            Payload::Text => {
                args.extend(value);
                "mech_thin_flow_string_map_put_text"
            }
            Payload::Words(2) if value.len() == 2 => {
                args.extend(value);
                "mech_thin_flow_string_map_put_pair"
            }
            Payload::Words(width) => {
                if width != value.len() {
                    return Err(backend("thin map value has the wrong number of lanes"));
                }
                for (index, word) in value.into_iter().enumerate() {
                    let offset = i32::try_from(index * size_of::<u64>())
                        .map_err(|_| backend("thin map value scratch offset is too large"))?;
                    self.body
                        .b
                        .ins()
                        .store(MemFlags::trusted(), word, self.scratch, offset);
                }
                args.extend([self.scratch, self.iconst(width as u64)]);
                "mech_thin_flow_string_map_put_words"
            }
        };
        let status = self.call(helper, &args)?;
        self.check_status(status);
        self.write(output, &[target])
    }

    pub(super) fn contains_map_key(&mut self, source: Id, key: Id, output: Id) -> Result<()> {
        let mut args = vec![self.word(source)?];
        args.extend(self.get(key));
        let result = self.call("mech_thin_flow_string_map_contains", &args)?;
        let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, result, -1);
        self.body.reject(invalid, self.body.failure);
        self.write(output, &[result])
    }

    pub(super) fn read_map(
        &mut self,
        source: Id,
        key: Id,
        output: Id,
        payload: Payload,
    ) -> Result<()> {
        let mut args = vec![self.word(source)?];
        args.extend(self.get(key));
        match payload {
            Payload::Text if borrows_text(self.plan, source) => {
                args.push(self.scratch);
                let status = self.call("mech_thin_flow_string_map_get_span", &args)?;
                self.check_status(status);
                let owner = self.iconst(u64::MAX);
                let start =
                    self.body
                        .b
                        .ins()
                        .load(types::I64, MemFlags::trusted(), self.scratch, 0);
                let length =
                    self.body
                        .b
                        .ins()
                        .load(types::I64, MemFlags::trusted(), self.scratch, 8);
                self.write(output, &[owner, start, length])
            }
            Payload::Text => {
                args.insert(
                    0,
                    self.text_buffers[output.get() as usize]
                        .ok_or_else(|| backend("missing thin map text buffer"))?,
                );
                args.push(self.scratch);
                let status = self.call("mech_thin_flow_string_map_get_text", &args)?;
                self.check_status(status);
                let text = [0, 8, 16].map(|offset| {
                    self.body
                        .b
                        .ins()
                        .load(types::I64, MemFlags::trusted(), self.scratch, offset)
                });
                self.write(output, &text)
            }
            Payload::Words(2) => {
                let address = self.call("mech_thin_flow_string_map_get_pair", &args)?;
                let missing = self.body.b.ins().icmp_imm(IntCC::Equal, address, 0);
                self.body.reject(missing, self.body.failure);
                let lanes = [0, 8].map(|offset| {
                    self.body
                        .b
                        .ins()
                        .load(types::I64, MemFlags::trusted(), address, offset)
                });
                self.write(output, &lanes)
            }
            Payload::Words(width) => {
                args.extend([self.scratch, self.iconst(width as u64)]);
                let status = self.call("mech_thin_flow_string_map_get_words", &args)?;
                self.check_status(status);
                let first = self.iconst(0);
                let values = self.load_buffer_element(self.scratch, first, width as i64);
                self.write(output, &values)
            }
        }
    }
}
