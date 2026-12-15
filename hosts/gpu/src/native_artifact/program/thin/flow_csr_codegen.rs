//! Emit the proved adjacency construction and BFS as Cranelift control flow.
//! The thin host supplies word buffers and ordinary collection primitives.
use super::{CoordinateIndex, Degrees, Flow, Graph, GraphInput, Helper, Result, Search, Value};
use cranelift_codegen::ir::{Block, BlockArg, InstBuilder, MemFlags, condcodes::IntCC, types};
use mech_engine::native_artifact::NativeTailLoop;

#[path = "flow_csr_rectangle_codegen.rs"]
mod rectangle_codegen;
#[path = "flow_csr_text_codegen.rs"]
mod text_codegen;

#[derive(Clone, Copy)]
struct Words {
    data: Value,
    len: Value,
}

#[derive(Clone, Copy)]
enum Adjacency {
    /// Each row stores four one-based 32-bit neighbor slots.
    Packed(Words),
    Rows {
        labels: Words,
        starts: Value,
        neighbors: Value,
        first: Value,
        dense: Value,
    },
}

#[derive(Clone, Copy)]
struct Traversal {
    marks: Value,
    queue: Value,
    first: Value,
    end: Value,
    narrow: bool,
}

impl Adjacency {
    fn count(self) -> Value {
        match self {
            Self::Packed(groups) => groups.len,
            Self::Rows { labels, .. } => labels.len,
        }
    }
}

impl Flow<'_, '_, '_> {
    pub(in super::super) fn graph_block(&mut self, lanes: usize) -> Block {
        let block = self.body.b.create_block();
        for _ in 0..lanes {
            self.body.b.append_block_param(block, types::I64);
        }
        block
    }

    pub(in super::super) fn graph_jump(&mut self, block: Block, words: &[Value]) {
        let arguments: Vec<_> = words.iter().copied().map(BlockArg::Value).collect();
        self.body.b.ins().jump(block, &arguments);
    }

    pub(in super::super) fn graph_guard(&mut self, condition: Value, fallback: Block) {
        let next = self.graph_block(0);
        self.body.b.ins().brif(condition, next, &[], fallback, &[]);
        self.body.b.switch_to_block(next);
    }

    pub(in super::super) fn graph_params<const N: usize>(&self, block: Block) -> [Value; N] {
        self.body
            .b
            .block_params(block)
            .try_into()
            .expect("matching generated block parameters")
    }

    pub(in super::super) fn graph_if<const N: usize>(
        &mut self,
        condition: Value,
        yes: impl FnOnce(&mut Self) -> Result<[Value; N]>,
        no: impl FnOnce(&mut Self) -> Result<[Value; N]>,
    ) -> Result<[Value; N]> {
        let on_yes = self.graph_block(0);
        let on_no = self.graph_block(0);
        let joined = self.graph_block(N);
        self.body.b.ins().brif(condition, on_yes, &[], on_no, &[]);
        self.body.b.switch_to_block(on_yes);
        let values = yes(self)?;
        self.graph_jump(joined, &values);
        self.body.b.switch_to_block(on_no);
        let values = no(self)?;
        self.graph_jump(joined, &values);
        self.body.b.switch_to_block(joined);
        Ok(self.graph_params(joined))
    }

    pub(in super::super) fn graph_scan<const N: usize>(
        &mut self,
        start: Value,
        end: Value,
        initial: [Value; N],
        step: impl FnOnce(&mut Self, Value, [Value; N]) -> Result<[Value; N]>,
    ) -> Result<[Value; N]> {
        let head = self.graph_block(1 + N);
        let item = self.graph_block(0);
        let done = self.graph_block(N);
        let mut arguments = Vec::with_capacity(1 + N);
        arguments.push(start);
        arguments.extend(initial);
        self.graph_jump(head, &arguments);
        self.body.b.switch_to_block(head);
        let (cursor, lanes) = self
            .body
            .b
            .block_params(head)
            .split_first()
            .expect("loop cursor parameter");
        let index = *cursor;
        let state: [Value; N] = lanes.try_into().expect("matching loop state parameters");
        let more = self.body.b.ins().icmp(IntCC::UnsignedLessThan, index, end);
        let retired = state.map(BlockArg::Value);
        self.body.b.ins().brif(more, item, &[], done, &retired);
        self.body.b.switch_to_block(item);
        let state = step(self, index, state)?;
        let next = self.body.b.ins().iadd_imm(index, 1);
        arguments.clear();
        arguments.push(next);
        arguments.extend(state);
        self.graph_jump(head, &arguments);
        self.body.b.switch_to_block(done);
        Ok(self.graph_params(done))
    }

    fn graph_words(&mut self, handle: Value) -> Result<Words> {
        let data = self.body.handle(Helper::Data, &[handle])?;
        let len = self.body.raw(Helper::Length, &[handle])?;
        Ok(Words { data, len })
    }

    fn graph_alloc(&mut self, words: Value) -> Result<(Value, Value)> {
        let handle = self.body.handle(Helper::Zeroed, &[words])?;
        let data = self.body.handle(Helper::DataMut, &[handle])?;
        Ok((handle, data))
    }

    pub(in super::super) fn graph_store(&mut self, pointer: Value, index: Value, word: Value) {
        let offset = self.body.b.ins().ishl_imm(index, 3);
        let address = self.body.b.ins().iadd(pointer, offset);
        self.body
            .b
            .ins()
            .store(MemFlags::trusted(), word, address, 0);
    }

    fn graph_truncate(&mut self, handle: Value, words: Value) -> Result<()> {
        let status = self.body.raw(Helper::Truncate, &[handle, words])?;
        self.check_status(status);
        Ok(())
    }

    pub(in super::super) fn graph_output(&mut self, handle: Value, words: Value) -> Result<Value> {
        let status = self.call("mech_thin_flow_resize_words", &[handle, words])?;
        self.check_status(status);
        self.body.handle(Helper::DataMut, &[handle])
    }

    fn edge_pair(&mut self, edges: Words, ordinal: Value) -> (Value, Value) {
        let start = self.body.b.ins().ishl_imm(ordinal, 1);
        let second = self.body.b.ins().iadd_imm(start, 1);
        (
            self.native_word_at(edges.data, start),
            self.native_word_at(edges.data, second),
        )
    }

    fn graph_rows(&mut self, edges: Words, pairs: Value) -> Result<[Value; 3]> {
        // Materialize the symmetric pair comprehension in one pass. Sorting
        // and deduplication are the same primitives used for any pair set.
        let zero = self.iconst(0);
        let words = self.body.b.ins().ishl_imm(pairs, 2);
        let (arcs, data) = self.graph_alloc(words)?;
        self.graph_scan(zero, pairs, [], |emitter, p, []| {
            let (a, b) = emitter.edge_pair(edges, p);
            let start = emitter.body.b.ins().ishl_imm(p, 2);
            for (i, lane) in [a, b, b, a].into_iter().enumerate() {
                let index = emitter.body.b.ins().iadd_imm(start, i as i64);
                emitter.graph_store(data, index, lane);
            }
            Ok([])
        })?;
        let status = self.call("mech_thin_flow_deduplicate_pairs", &[arcs])?;
        self.check_status(status);
        let arcs = self.graph_words(arcs)?;
        let arcs_count = self.body.b.ins().ushr_imm(arcs.len, 1);
        let starts_capacity = self.body.b.ins().iadd_imm(arcs_count, 1);
        let (labels, ids) = self.graph_alloc(arcs_count)?;
        let (starts, offsets) = self.graph_alloc(starts_capacity)?;
        let (neighbors, targets) = self.graph_alloc(arcs_count)?;

        // Project the targets and group boundaries without a temporary
        // sources row. Offsets retain the source function's one-based layout.
        let [count, _] = self.graph_scan(
            zero,
            arcs_count,
            [zero, zero],
            |emitter, edge, [count, prior]| {
                let (a, b) = emitter.edge_pair(arcs, edge);
                emitter.graph_store(targets, edge, b);
                let first = emitter.body.b.ins().icmp_imm(IntCC::Equal, edge, 0);
                let changes = emitter.body.b.ins().icmp(IntCC::NotEqual, prior, a);
                let new_group = emitter.body.b.ins().bor(first, changes);
                let [count] = emitter.graph_if(
                    new_group,
                    |emitter| {
                        let offset = emitter.body.b.ins().iadd_imm(edge, 1);
                        emitter.graph_store(ids, count, a);
                        emitter.graph_store(offsets, count, offset);
                        Ok([emitter.body.b.ins().iadd_imm(count, 1)])
                    },
                    |_| Ok([count]),
                )?;
                Ok([count, a])
            },
        )?;
        self.graph_store(offsets, count, starts_capacity);
        let ends = self.body.b.ins().iadd_imm(count, 1);
        self.graph_truncate(labels, count)?;
        self.graph_truncate(starts, ends)?;
        Ok([labels, starts, neighbors])
    }

    fn packed_groups(&mut self, handle: Value) -> Result<Words> {
        let words = self.graph_words(handle)?;
        let len = self.body.b.ins().ushr_imm(words.len, 1);
        Ok(Words { data: words.data, len })
    }

    fn allocate_groups(&mut self, capacity: Value) -> Result<(Value, Value)> {
        let words = self.body.b.ins().ishl_imm(capacity, 1);
        self.graph_alloc(words)
    }

    fn group_address(&mut self, groups: Value, index: Value) -> Value {
        let offset = self.body.b.ins().ishl_imm(index, 4);
        self.body.b.ins().iadd(groups, offset)
    }

    fn packed_group(&mut self, groups: Value, index: Value) -> [Value; 2] {
        let address = self.group_address(groups, index);
        [0, 8].map(|offset| {
            self.body.b.ins().load(types::I64, MemFlags::trusted(), address, offset)
        })
    }

    fn packed_lane(&mut self, group: [Value; 2], lane: usize) -> Value {
        let word = group[lane / 2];
        if lane % 2 == 0 {
            self.body.b.ins().band_imm(word, u32::MAX as i64)
        } else {
            self.body.b.ins().ushr_imm(word, 32)
        }
    }

    fn packed_has_neighbor(&mut self, group: [Value; 2], slot: Value) -> Value {
        let lane_ones = self.iconst(0x0000_0001_0000_0001);
        let broadcast = self.body.b.ins().imul(slot, lane_ones);
        let zeros = group.map(|word| {
            let difference = self.body.b.ins().bxor(word, broadcast);
            let zero_bits = self.body.b.ins().isub(difference, lane_ones);
            self.body.b.ins().band_not(zero_bits, difference)
        });
        let present = self.body.b.ins().bor(zeros[0], zeros[1]);
        let present = self.body.b.ins().band_imm(present, 0x8000_0000_8000_0000_u64 as i64);
        self.body.b.ins().icmp_imm(IntCC::NotEqual, present, 0)
    }

    fn insert_packed_neighbor(
        &mut self,
        groups: Value,
        index: Value,
        [low, high]: [Value; 2],
        slot: Value,
    ) {
        let carry = self.body.b.ins().ushr_imm(low, 32);
        let low = self.body.b.ins().ishl_imm(low, 32);
        let high = self.body.b.ins().ishl_imm(high, 32);
        let words = [
            self.body.b.ins().bor(low, slot),
            self.body.b.ins().bor(high, carry),
        ];
        let address = self.group_address(groups, index);
        for (offset, word) in [0, 8].into_iter().zip(words) {
            self.body.b.ins().store(MemFlags::trusted(), word, address, offset);
        }
    }

    fn add_packed_pair(&mut self, groups: Value, a: Value, b: Value, fallback: Block) {
        let forward = self.packed_group(groups, a);
        let to = self.body.b.ins().iadd_imm(b, 1);
        let present = self.packed_has_neighbor(forward, to);
        // Each previous insertion added both directions. One membership
        // test therefore covers repeated and reversed input pairs.
        let done = self.graph_block(0);
        let absent = self.graph_block(0);
        self.body.b.ins().brif(present, done, &[], absent, &[]);
        self.body.b.switch_to_block(absent);
        let reverse = self.packed_group(groups, b);
        let filled = self.body.b.ins().bor(forward[1], reverse[1]);
        let high_lane = self.body.b.ins().ushr_imm(filled, 32);
        let full = self.body.b.ins().icmp_imm(IntCC::NotEqual, high_lane, 0);
        let room = self.graph_block(0);
        self.body.b.ins().brif(full, fallback, &[], room, &[]);
        self.body.b.switch_to_block(room);
        let from = self.body.b.ins().iadd_imm(a, 1);
        // If a == b, the two writes are identical.
        self.insert_packed_neighbor(groups, a, forward, to);
        self.insert_packed_neighbor(groups, b, reverse, from);
        self.graph_jump(done, &[]);
        self.body.b.switch_to_block(done);
    }

    fn graph_private_layout(&mut self, edges: Words, pairs: Value) -> Result<[Value; 4]> {
        let zero = self.iconst(0);
        let [maximum] = self.graph_scan(zero, pairs, [zero], |emitter, p, [maximum]| {
            let (a, b) = emitter.edge_pair(edges, p);
            let max = emitter.body.b.ins().umax(a, b);
            Ok([emitter.body.b.ins().umax(maximum, max)])
        })?;
        // Small, sufficiently dense IDs admit a private four-lane directory.
        // The sorted representation handles sparse IDs and arbitrary degrees.
        let extent = self.body.b.ins().iadd_imm(maximum, 1);
        let density = self.body.b.ins().iadd_imm(edges.len, 16);
        let bounded = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, maximum, u32::MAX as i64);
        let dense = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, extent, density);
        let use_packed = self.body.b.ins().band(bounded, dense);
        let compact = self.graph_block(0);
        let fallback = self.graph_block(0);
        let done = self.graph_block(4);
        self.body
            .b
            .ins()
            .brif(use_packed, compact, &[], fallback, &[]);
        self.body.b.switch_to_block(compact);
        let (packed, groups) = self.allocate_groups(extent)?;
        self.graph_scan(zero, pairs, [], |emitter, p, []| {
            let (a, b) = emitter.edge_pair(edges, p);
            emitter.add_packed_pair(groups, a, b, fallback);
            Ok([])
        })?;
        self.graph_jump(done, &[zero, zero, zero, packed]);
        self.body.b.switch_to_block(fallback);
        let [labels, starts, neighbors] = self.graph_rows(edges, pairs)?;
        self.graph_jump(done, &[labels, starts, neighbors, zero]);
        self.body.b.switch_to_block(done);
        Ok(self.graph_params(done))
    }

    fn graph_from_text(&mut self, text: [Value; 3], delimiters: u64) -> Result<[Value; 4]> {
        let zero = self.iconst(0);
        let [line, item] = [delimiters as u8, (delimiters >> 8) as u8];
        let join = if line.is_ascii_punctuation() && item.is_ascii_punctuation() && line != item {
            let fallback = self.graph_block(0);
            self.body.b.set_cold_block(fallback);
            let join = self.graph_block(4);
            let packed = self.emit_text_adjacency(text, [line, item], fallback)?;
            self.graph_jump(join, &[zero, zero, zero, packed]);
            self.body.b.switch_to_block(fallback);
            Some(join)
        } else {
            None
        };

        let [owner, start, length] = text;
        let pairs = self.body.handle(Helper::Zeroed, &[zero])?;
        let delimiters = self.iconst(delimiters);
        let status = self.call(
            "mech_thin_flow_parse_flat_pairs",
            &[pairs, zero, owner, start, length, delimiters],
        )?;
        self.check_status(status);
        let edges = self.graph_words(pairs)?;
        let count = self.body.b.ins().ushr_imm(edges.len, 1);
        let layout = self.graph_private_layout(edges, count)?;
        if let Some(join) = join {
            self.graph_jump(join, &layout);
            self.body.b.switch_to_block(join);
            Ok(self.graph_params(join))
        } else {
            Ok(layout)
        }
    }

    pub(in super::super) fn build_csr(&mut self, graph: Graph) -> Result<()> {
        let rows = match graph.input {
            GraphInput::Edges(edges) => {
                let edges = self.word(edges)?;
                let edges = self.graph_words(edges)?;
                let count = self.body.b.ins().ushr_imm(edges.len, 1);
                self.graph_rows(edges, count)?
            }
            GraphInput::Text(text) => {
                let span = self
                    .get(text.input)
                    .try_into()
                    .map_err(|_| super::super::backend("invalid thin graph text"))?;
                let [labels, starts, neighbors, packed] =
                    self.graph_from_text(span, text.delimiters)?;
                let output = graph.output.get() as usize;
                self.csr_indexes[output] = Some(packed);
                if graph.cache_coordinates {
                    self.csr_coordinates[output] = Some(self.compute_coordinates(packed)?);
                }
                [labels, starts, neighbors]
            }
        };
        self.write(graph.output, &rows)?;
        self.body
            .b
            .ins()
            .jump(self.blocks[graph.continuation as usize], &[]);
        Ok(())
    }

    fn csr_adjacency(&mut self, handles: [Value; 3]) -> Result<Adjacency> {
        let [ids, starts, neighbors] = handles;
        let labels = self.graph_words(ids)?;
        let starts = self.body.handle(Helper::Data, &[starts])?;
        let neighbors = self.body.handle(Helper::Data, &[neighbors])?;
        let nonempty = self.body.b.ins().icmp_imm(IntCC::NotEqual, labels.len, 0);
        let [first, dense] = self.graph_if(
            nonempty,
            |emitter| {
                let zero = emitter.iconst(0);
                let end = emitter.body.b.ins().iadd_imm(labels.len, -1);
                let first = emitter.native_word_at(labels.data, zero);
                let last = emitter.native_word_at(labels.data, end);
                let span = emitter.body.b.ins().isub(last, first);
                let dense = emitter.body.b.ins().icmp(IntCC::Equal, span, end);
                let dense = emitter.body.b.ins().uextend(types::I64, dense);
                Ok([first, dense])
            },
            |emitter| {
                let zero = emitter.iconst(0);
                Ok([zero, zero])
            },
        )?;
        Ok(Adjacency::Rows {
            labels,
            starts,
            neighbors,
            first,
            dense,
        })
    }

    fn graph_view<const N: usize>(
        &mut self,
        graph: super::Id,
        use_view: impl Fn(&mut Self, Adjacency) -> Result<[Value; N]>,
    ) -> Result<[Value; N]> {
        let handles = self
            .get(graph)
            .try_into()
            .map_err(|_| super::super::backend("invalid thin compressed adjacency"))?;
        if let Some(index) = self.csr_indexes[graph.get() as usize] {
            let packed = self.body.b.ins().icmp_imm(IntCC::NotEqual, index, 0);
            self.graph_if(
                packed,
                |emitter| {
                    let view = Adjacency::Packed(emitter.packed_groups(index)?);
                    use_view(emitter, view)
                },
                |emitter| {
                    let view = emitter.csr_adjacency(handles)?;
                    use_view(emitter, view)
                },
            )
        } else {
            let view = self.csr_adjacency(handles)?;
            use_view(self, view)
        }
    }

    fn matching_slot(&mut self, row: Words, key: Value) -> Result<Value> {
        // Return a one-based position, using zero as the absent sentinel.
        let zero = self.iconst(0);
        let find = self.graph_block(2);
        let advance = self.graph_block(0);
        let found = self.graph_block(0);
        self.graph_jump(find, &[zero, row.len]);
        self.body.b.switch_to_block(find);
        let [lo, hi] = self.graph_params(find);
        let more = self.body.b.ins().icmp(IntCC::UnsignedLessThan, lo, hi);
        self.body.b.ins().brif(more, advance, &[], found, &[]);
        self.body.b.switch_to_block(advance);
        let span = self.body.b.ins().isub(hi, lo);
        let half = self.body.b.ins().ushr_imm(span, 1);
        let pivot = self.body.b.ins().iadd(lo, half);
        let value = self.native_word_at(row.data, pivot);
        let earlier = self.body.b.ins().icmp(IntCC::UnsignedLessThan, value, key);
        let past = self.body.b.ins().iadd_imm(pivot, 1);
        let next_lo = self.body.b.ins().select(earlier, past, lo);
        let next_hi = self.body.b.ins().select(earlier, hi, pivot);
        self.graph_jump(find, &[next_lo, next_hi]);
        self.body.b.switch_to_block(found);
        let exists = self.body.b.ins().icmp(IntCC::UnsignedLessThan, lo, row.len);
        let [at] = self.graph_if(
            exists,
            |emitter| {
                let value = emitter.native_word_at(row.data, lo);
                let equal = emitter.body.b.ins().icmp(IntCC::Equal, value, key);
                let ordinal = emitter.body.b.ins().iadd_imm(lo, 1);
                Ok([emitter.body.b.ins().select(equal, ordinal, zero)])
            },
            |_| Ok([zero]),
        )?;
        Ok(at)
    }

    fn graph_slot(&mut self, view: Adjacency, label: Value) -> Result<Value> {
        let zero = self.iconst(0);
        let [slot] = match view {
            Adjacency::Packed(groups) => {
                let within = self
                    .body
                    .b
                    .ins()
                    .icmp(IntCC::UnsignedLessThan, label, groups.len);
                self.graph_if(
                    within,
                    |emitter| {
                        let [first, _] = emitter.packed_group(groups.data, label);
                        let present = emitter.body.b.ins().icmp_imm(IntCC::NotEqual, first, 0);
                        let position = emitter.body.b.ins().iadd_imm(label, 1);
                        Ok([emitter.body.b.ins().select(present, position, zero)])
                    },
                    |_| Ok([zero]),
                )?
            }
            Adjacency::Rows {
                labels,
                first,
                dense,
                ..
            } => {
                let direct = self.body.b.ins().icmp_imm(IntCC::NotEqual, dense, 0);
                self.graph_if(
                    direct,
                    |emitter| {
                        let position = emitter.body.b.ins().isub(label, first);
                        let in_range = emitter.body.b.ins().icmp(
                            IntCC::UnsignedLessThan,
                            position,
                            labels.len,
                        );
                        let ordinal = emitter.body.b.ins().iadd_imm(position, 1);
                        Ok([emitter.body.b.ins().select(in_range, ordinal, zero)])
                    },
                    |emitter| Ok([emitter.matching_slot(labels, label)?]),
                )?
            }
        };
        Ok(slot)
    }

    fn graph_label(&mut self, view: Adjacency, index: Value) -> Value {
        match view {
            Adjacency::Packed(_) => index,
            Adjacency::Rows { labels, .. } => self.native_word_at(labels.data, index),
        }
    }

    fn vertex_at(&mut self, data: Value, index: Value, narrow: bool) -> Value {
        if narrow {
            let offset = self.body.b.ins().ishl_imm(index, 2);
            let address = self.body.b.ins().iadd(data, offset);
            self.body
                .b
                .ins()
                .uload32(MemFlags::trusted(), address, 0)
        } else {
            self.native_word_at(data, index)
        }
    }

    fn write_vertex(&mut self, data: Value, index: Value, value: Value, narrow: bool) {
        if narrow {
            let offset = self.body.b.ins().ishl_imm(index, 2);
            let address = self.body.b.ins().iadd(data, offset);
            self.body
                .b
                .ins()
                .istore32(MemFlags::trusted(), value, address, 0);
        } else {
            self.graph_store(data, index, value);
        }
    }

    fn discover_slot(
        &mut self,
        marks: Value,
        queue: Value,
        end: Value,
        slot: Value,
        depth: Value,
        narrow: bool,
    ) -> Value {
        let old = self.vertex_at(marks, slot, narrow);
        let fresh = self.body.b.ins().icmp_imm(IntCC::Equal, old, 0);
        let retained = self.body.b.ins().select(fresh, depth, old);
        self.write_vertex(marks, slot, retained, narrow);
        // One spare queue entry makes this store valid even on a duplicate.
        self.write_vertex(queue, end, slot, narrow);
        let append = self.body.b.ins().uextend(types::I64, fresh);
        self.body.b.ins().iadd(end, append)
    }

    fn graph_layers(
        &mut self,
        view: Adjacency,
        seeds: Words,
        retain_depth: bool,
    ) -> Result<Traversal> {
        let zero = self.iconst(0);
        let one = self.iconst(1);
        let narrow = matches!(view, Adjacency::Packed(_));
        let slots = self.body.b.ins().iadd_imm(view.count(), 1);
        let words = if narrow {
            // Packed adjacency guarantees that the largest one-based slot
            // and every finite distance plus one fit in 32 bits.
            let rounded = self.body.b.ins().iadd_imm(slots, 1);
            self.body.b.ins().ushr_imm(rounded, 1)
        } else {
            slots
        };
        let storage = self.body.b.ins().ishl_imm(words, 1);
        let (_, marks) = self.graph_alloc(storage)?;
        let queue_offset = self.body.b.ins().ishl_imm(words, 3);
        let queue = self.body.b.ins().iadd(marks, queue_offset);
        self.write_vertex(marks, zero, one, narrow);
        let [end] = self.graph_scan(zero, seeds.len, [zero], |emitter, i, [end]| {
            let seed = emitter.native_word_at(seeds.data, i);
            let slot = emitter.graph_slot(view, seed)?;
            Ok([emitter.discover_slot(marks, queue, end, slot, one, narrow)])
        })?;

        let layer = self.graph_block(3);
        let visit = self.graph_block(0);
        let done = self.graph_block(2);
        self.graph_jump(layer, &[zero, end, one]);
        self.body.b.switch_to_block(layer);
        let [first, end, depth] = self.graph_params(layer);
        let nonempty = self.body.b.ins().icmp(IntCC::UnsignedLessThan, first, end);
        self.body
            .b
            .ins()
            .brif(nonempty, visit, &[], done, &[first.into(), end.into()]);
        self.body.b.switch_to_block(visit);

        let next_depth = self.body.b.ins().iadd_imm(depth, 1);
        let mark = if retain_depth { next_depth } else { one };
        let [next] = self.graph_scan(first, end, [end], |emitter, i, [tail]| {
            let slot = emitter.vertex_at(queue, i, narrow);
            let index = emitter.body.b.ins().iadd_imm(slot, -1);
            let tail = match view {
                Adjacency::Packed(groups) => {
                    let group = emitter.packed_group(groups.data, index);
                    let mut tail = tail;
                    for lane in 0..4 {
                        let neighbor = emitter.packed_lane(group, lane);
                        tail = emitter.discover_slot(marks, queue, tail, neighbor, mark, narrow);
                    }
                    tail
                }
                Adjacency::Rows {
                    starts, neighbors, ..
                } => {
                    let start = emitter.native_word_at(starts, index);
                    let stop = emitter.native_word_at(starts, slot);
                    let start = emitter.body.b.ins().iadd_imm(start, -1);
                    let stop = emitter.body.b.ins().iadd_imm(stop, -1);
                    let [tail] =
                        emitter.graph_scan(start, stop, [tail], |emitter, arc, [tail]| {
                            let neighbor = emitter.native_word_at(neighbors, arc);
                            let next = emitter.graph_slot(view, neighbor)?;
                            Ok([emitter.discover_slot(marks, queue, tail, next, mark, narrow)])
                        })?;
                    tail
                }
            };
            Ok([tail])
        })?;
        let exhausted = self.body.b.ins().icmp(IntCC::Equal, next, end);
        self.body.b.ins().brif(
            exhausted,
            done,
            &[first.into(), end.into()],
            layer,
            &[end.into(), next.into(), next_depth.into()],
        );
        self.body.b.switch_to_block(done);
        let [first, end] = self.graph_params(done);
        Ok(Traversal {
            marks,
            queue,
            first,
            end,
            narrow,
        })
    }

    fn emit_graph_distances(
        &mut self,
        view: Adjacency,
        traversal: Traversal,
        seeds: Words,
        probes: Words,
        target: Value,
    ) -> Result<()> {
        let capacity = self.body.b.ins().ishl_imm(probes.len, 1);
        let output = self.graph_output(target, capacity)?;
        let zero = self.iconst(0);
        let [count] = self.graph_scan(zero, probes.len, [zero], |emitter, i, [count]| {
            let label = emitter.native_word_at(probes.data, i);
            let slot = emitter.graph_slot(view, label)?;
            let exists = emitter.body.b.ins().icmp_imm(IntCC::NotEqual, slot, 0);
            let [depth] = emitter.graph_if(
                exists,
                |emitter| Ok([emitter.vertex_at(traversal.marks, slot, traversal.narrow)]),
                |emitter| {
                    let seed = emitter.matching_slot(seeds, label)?;
                    let present = emitter.body.b.ins().icmp_imm(IntCC::NotEqual, seed, 0);
                    Ok([emitter.body.b.ins().uextend(types::I64, present)])
                },
            )?;
            let reached = emitter.body.b.ins().icmp_imm(IntCC::NotEqual, depth, 0);
            emitter.graph_if(
                reached,
                |emitter| {
                    let position = emitter.body.b.ins().iadd_imm(count, 1);
                    let distance = emitter.body.b.ins().iadd_imm(depth, -1);
                    emitter.graph_store(output, count, label);
                    emitter.graph_store(output, position, distance);
                    Ok([emitter.body.b.ins().iadd_imm(count, 2)])
                },
                |_| Ok([count]),
            )
        })?;
        self.graph_truncate(target, count)
    }

    fn emit_graph_farthest(
        &mut self,
        view: Adjacency,
        traversal: Traversal,
        seeds: Value,
        target: Value,
    ) -> Result<()> {
        let remain_seed = self.body.b.ins().icmp_imm(IntCC::Equal, traversal.first, 0);
        self.graph_if(
            remain_seed,
            |emitter| {
                let status = emitter.call("mech_thin_flow_copy_words", &[target, seeds])?;
                emitter.check_status(status);
                Ok([])
            },
            |emitter| {
                let count = emitter.body.b.ins().isub(traversal.end, traversal.first);
                let output = emitter.graph_output(target, count)?;
                let zero = emitter.iconst(0);
                emitter.graph_scan(zero, count, [], |emitter, i, []| {
                    let index = emitter.body.b.ins().iadd(traversal.first, i);
                    let slot = emitter.vertex_at(traversal.queue, index, traversal.narrow);
                    let key = emitter.body.b.ins().iadd_imm(slot, -1);
                    let label = emitter.graph_label(view, key);
                    emitter.graph_store(output, i, label);
                    Ok([])
                })?;
                let sort = emitter
                    .body
                    .b
                    .ins()
                    .icmp_imm(IntCC::UnsignedGreaterThan, count, 1);
                emitter.graph_if(
                    sort,
                    |emitter| {
                        let status = emitter.call("mech_thin_flow_deduplicate_words", &[target])?;
                        emitter.check_status(status);
                        Ok([])
                    },
                    |_| Ok([]),
                )
            },
        )?;
        Ok(())
    }

    pub(in super::super) fn search_csr(
        &mut self,
        search: Search,
        tail: &NativeTailLoop,
    ) -> Result<()> {
        let seeds_handle = self.word(search.seeds)?;
        let seeds = self.graph_words(seeds_handle)?;
        let target = if let &[(0, target)] = self.result_buffers[tail.result().get() as usize].as_slice() {
            target
        } else {
            let zero = self.iconst(0);
            self.body.handle(Helper::Zeroed, &[zero])?
        };
        let probes = search
            .probes
            .map(|id| {
                let handle = self.word(id)?;
                self.graph_words(handle)
            })
            .transpose()?;
        let index = self.csr_coordinates[search.graph.get() as usize];
        self.graph_view(search.graph, |emitter, view| {
            let ready = if let (Adjacency::Packed(groups), Some(index)) = (view, index) {
                let reject = emitter.graph_block(0);
                let ready = emitter.graph_block(0);
                emitter.search_rectangle(groups, index, seeds, probes, target, reject)?;
                emitter.graph_jump(ready, &[]);
                emitter.body.b.switch_to_block(reject);
                Some(ready)
            } else {
                None
            };
            let traversal = emitter.graph_layers(view, seeds, probes.is_some())?;
            match probes {
                Some(probes) => {
                    emitter.emit_graph_distances(view, traversal, seeds, probes, target)?
                }
                None => emitter.emit_graph_farthest(view, traversal, seeds_handle, target)?,
            }
            if let Some(ready) = ready {
                emitter.graph_jump(ready, &[]);
                emitter.body.b.switch_to_block(ready);
            }
            Ok([])
        })?;
        self.write(tail.result(), &[target])?;
        self.body
            .b
            .ins()
            .jump(self.blocks[search.continuation as usize], &[]);
        Ok(())
    }

    fn packed_degree(&mut self, [low, high]: [Value; 2]) -> Value {
        // Insertion fills the least significant lanes first.
        let second_word = self.body.b.ins().icmp_imm(IntCC::NotEqual, high, 0);
        let last = self.body.b.ins().select(second_word, high, low);
        let leading = self.body.b.ins().clz(last);
        let used = self.body.b.ins().irsub_imm(leading, 95);
        let used = self.body.b.ins().ushr_imm(used, 5);
        let offset = self.body.b.ins().uextend(types::I64, second_word);
        let offset = self.body.b.ins().ishl_imm(offset, 1);
        self.body.b.ins().iadd(used, offset)
    }

    fn project_degrees(&mut self, view: Adjacency, target: Value) -> Result<()> {
        let limit = view.count();
        let words = self.body.b.ins().ishl_imm(limit, 1);
        let output = self.graph_output(target, words)?;
        let zero = self.iconst(0);
        let [count] = self.graph_scan(zero, limit, [zero], |emitter, index, [count]| {
            let (label, degree) = match view {
                Adjacency::Packed(groups) => {
                    let group = emitter.packed_group(groups.data, index);
                    (index, emitter.packed_degree(group))
                }
                Adjacency::Rows { starts, .. } => {
                    let next = emitter.body.b.ins().iadd_imm(index, 1);
                    let first = emitter.native_word_at(starts, index);
                    let last = emitter.native_word_at(starts, next);
                    (
                        emitter.graph_label(view, index),
                        emitter.body.b.ins().isub(last, first),
                    )
                }
            };
            // A rejected entry may write the next slot. That slot is
            // still inside the allocation and will be overwritten or trimmed.
            emitter.graph_store(output, count, label);
            let second = emitter.body.b.ins().iadd_imm(count, 1);
            emitter.graph_store(output, second, degree);
            let width = if matches!(view, Adjacency::Packed(_)) {
                let occupied = emitter.body.b.ins().icmp_imm(IntCC::NotEqual, degree, 0);
                let present = emitter.body.b.ins().uextend(types::I64, occupied);
                emitter.body.b.ins().ishl_imm(present, 1)
            } else {
                emitter.iconst(2)
            };
            Ok([emitter.body.b.ins().iadd(count, width)])
        })?;
        self.graph_truncate(target, count)
    }

    pub(in super::super) fn csr_degrees(&mut self, degrees: Degrees) -> Result<()> {
        let target = self.buffer(degrees.output)?;
        self.graph_view(degrees.graph, |emitter, view| {
            emitter.project_degrees(view, target)?;
            Ok([])
        })?;
        self.write(degrees.output, &[target])?;
        self.body
            .b
            .ins()
            .jump(self.blocks[degrees.continuation as usize], &[]);
        Ok(())
    }
}
