//! Keep adjacent, independent gather rows in one private loop. At a row
//! boundary only the row counter and cells in disjoint output vectors change.
//! Failed key checks replay the current row from its original seed.
use super::super::{ARRAY_OWNER, ARRAY_WORDS, Span, guard_sole_owner};
use super::{
    Address, Analysis, FLOAT, FunctionBuilder, INDEX, Inputs, InstBuilder, IntCC, Kernel,
    LayoutKind, Limit, MemFlags, Path, Pattern, Run, State, Tail, Value, Word, Words, cell_pointer,
    paired, span, types,
};
use cranelift_codegen::ir::Block;
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Cycle {
    row: usize,
    last: u64,
    end: u64,
    seeds: Vec<u64>,
    sources: Vec<(usize, u64)>,
    // Data slot in the carrier, accumulator index, source replacement site.
    stores: Vec<(usize, usize, usize)>,
}

impl Cycle {
    pub(super) fn summary(&self) -> serde_json::Value {
        serde_json::json!({
            "last":self.last, "terms":self.end-1,
            "stores":self.stores.iter().map(|x|x.2).collect::<Vec<_>>()
        })
    }

    pub(super) fn derive(
        a: &Analysis<'_>,
        tail: &Tail,
        inner: State,
        active: &Path,
        k: &Kernel,
    ) -> Option<Self> {
        let Limit::Carried(row) = k.gather?.row else {
            return None;
        };
        let Limit::Constant(end) = k.limit else {
            return None;
        };
        paired::Plan::prove(k)?;
        let (max_ordinal, sources) = k.fixed_rows(a.plan, a.flow)?;
        // Row-dependent fixed reads must follow this row, never an old
        // cursor. Every other input to the expression is loop invariant.
        if row == inner.cursor
            || end <= 1
            || !(end - 1).is_multiple_of(2)
            || k.reads
                .iter()
                .any(|r| matches!(r.address, Address::Fixed(Limit::Carried(i)) if i != row))
        {
            return None;
        }
        let carrier = tail.carrier().get();
        let ty = a.layout.ty(carrier);
        let LayoutKind::Tagged(variants) = &ty.kind else {
            return None;
        };
        let index = |payload: &super::Type, offset: usize| {
            payload
                .fields()
                .ok()?
                .iter()
                .any(|f| offset + f.offset == row && f.ty.kind == INDEX)
                .then_some(())
        };
        index(
            variants.get(inner.tag? as usize)?.ty.as_ref()?,
            inner.payload,
        )?;
        // Trace the inactive arm at the very same guard that the active
        // ordered fold proved. Its cursor is now the exclusive limit.
        let exit = a.walk(
            tail,
            State {
                cursor: row,
                pattern: Pattern::FoldBridge {
                    term: Some(inner.cursor),
                },
                ..inner
            },
            false,
            None,
            None,
        )?;
        if exit.sites[exit.cursor_entry] != active.cursor_entry
            || exit.trace.guard? != active.guard
            || exit.trace.last?.checked_add(1)? != end
        {
            return None;
        }
        let mut back = exit.trace.words(tail.next())?;
        let Word::Bits(tag) = back[0] else {
            return None;
        };
        let variant = variants.get(usize::try_from(tag).ok()?)?;
        let payload = variant.ty.as_ref()?;
        index(payload, variant.offset)?;
        if Some(tag) == inner.tag || variant.offset != inner.payload {
            return None;
        }
        let outer = State {
            tag: Some(tag),
            payload: variant.offset,
            payload_words: payload.words,
            cursor: row,
            pattern: Pattern::FoldBridge { term: None },
            buffers: None,
        };
        if back[row] != Word::Next {
            return None;
        }
        back[row] = Word::Cursor;
        if back != outer.basis(ty.words) {
            return None;
        }

        // The alternate tag may only initialize a fresh, constant-seed
        // fold for the same row. Every other live word must be identical.
        let begin = a.walk(tail, outer, false, None, None)?;
        let last = begin.trace.last?;
        if last < 2 || last - 1 > max_ordinal || last > (isize::MAX / 8) as u64 {
            return None;
        }
        let reached = begin.trace.words(tail.next())?;
        let mut seed = inner.basis(ty.words);
        seed[row] = Word::Cursor;
        seed[inner.cursor] = Word::Bits(1);
        let mut seeds = Vec::new();
        for &lane in &k.accumulators {
            let Word::Bits(bits) = reached[lane] else {
                return None;
            };
            seeds.push(bits);
            seed[lane] = Word::Bits(bits);
        }
        if seed != reached {
            return None;
        }

        let mut stores = Vec::new();
        let mut writes = Vec::new();
        let mut owners = BTreeSet::new();
        for &(site, slot, lane) in &exit.trace.row_stores {
            let accumulator = k.accumulators.iter().position(|&x| x == lane)?;
            for v in [variant, &variants[inner.tag? as usize]] {
                let fields = v.ty.as_ref()?.fields().ok()?;
                fields.iter().any(|f| v.offset + f.offset == slot &&
                    matches!(&f.ty.kind, LayoutKind::Array { element } if element.kind == FLOAT)
                ).then_some(())?;
            }
            let owner = k.base + slot + ARRAY_OWNER;
            if !owners.insert(owner) {
                return None;
            }
            writes.push((site, owner));
            stores.push((k.base + slot, accumulator, site));
        }
        // A descriptor has a single reaching store. State changes cannot
        // introduce another live payload, a latent owner or an alias.
        if stores.is_empty()
            || stores.len() > k.accumulators.len()
            || payload.words != stores.len() * ARRAY_WORDS + 1
            || inner.payload_words != payload.words + k.accumulators.len() + 1
            || owners != ty.owners.iter().map(|i| k.base + i).collect()
        {
            return None;
        }
        owners.extend(k.array_slots().map(|slot| slot + ARRAY_OWNER));
        let initial = owners.iter().map(|&slot| (slot, slot)).collect();
        let mut seen = active.sites.iter().copied().collect::<BTreeSet<_>>();
        for (from, to, updates) in [(&exit, &begin, writes.as_slice()), (&begin, &exit, &[][..])] {
            let entry = from.sites[from.cursor_entry];
            if !owners
                .iter()
                .all(|&slot| a.owners.live_at_entry(entry, slot))
            {
                return None;
            }
            let mut sites = from.sites[from.cursor_entry..].to_vec();
            sites.push(tail.latch() as usize);
            sites.extend_from_slice(&to.sites[..to.cursor_entry]);
            a.prove_owners(
                &sites,
                to.sites[to.cursor_entry],
                None,
                updates,
                &owners,
                &initial,
            )?;
            seen.extend(sites);
        }
        let guard = active.sites.iter().position(|&site| site == active.guard)?;
        if !a.no_escape(&seen, &active.sites[..=guard], carrier)
            || seen
                .iter()
                .flat_map(|&s| &a.flow.defs[s])
                .any(|v| k.captures.contains_key(v) || k.streams.contains_key(v))
        {
            return None;
        }
        Some(Self {
            row: k.base + row,
            last,
            end,
            seeds,
            sources,
            stores,
        })
    }

    fn emit_pairs(
        &self,
        k: &Kernel,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        first: Value,
        seeds: &[Value],
        outputs: &[(Span, usize)],
        pointers: &BTreeMap<u32, Value>,
        external: &BTreeMap<u32, Value>,
        limit: Value,
        finished: Block,
    ) -> Value {
        let gather = k.gather.expect("proved gather");
        let stride_bytes = (gather.stride * 8) as i64;
        let flags = MemFlags::new();
        let body = b.create_block();
        let row = b.append_block_param(body, types::I64);
        let tail = b.create_block();
        let next_single = b.append_block_param(tail, types::I64);
        let pair_guard = |b: &mut FunctionBuilder<'_>, row| {
            b.ins()
                .icmp_imm(IntCC::UnsignedLessThan, row, (self.last - 1) as i64)
        };

        let fits = pair_guard(b, first);
        b.ins()
            .brif(fits, body, &[first.into()], tail, &[first.into()]);
        b.switch_to_block(body);
        let ordinal = b.ins().iadd_imm(row, -1);
        let offset = b.ins().imul_imm(ordinal, stride_bytes);
        let keys = b.ins().iadd(pointers[&gather.table.get()], offset);
        let stable = k
            .reads
            .iter()
            .map(|read| {
                read.fixed().map(|index| {
                    let base = pointers[&read.source.get()];
                    if index == gather.row {
                        let ptr = cell_pointer(b, base, row);
                        // Both rows fit every admitted immutable span.
                        b.ins().load(types::F64X2, flags, ptr, 0)
                    } else {
                        let cell = index.emit(b, words, k);
                        let ptr = cell_pointer(b, base, cell);
                        let fixed = b.ins().load(types::F64, flags, ptr, 0);
                        b.ins().splat(types::F64X2, fixed)
                    }
                })
            })
            .collect();
        let inputs = Inputs {
            pointers: pointers.clone(),
            external: external.clone(),
            keys: Some(keys),
            key_limit: Some(limit),
            stable,
        };
        // A larger group exposes more outstanding reads in a stream.
        // Keep the shorter schedule when the declared inputs and results
        // fit in the target's L1 data cache. This only chooses a schedule.
        let result_words = self.last.saturating_mul(self.stores.len() as u64);
        let working_bytes = self
            .sources
            .iter()
            .fold(result_words, |words, &(_, len)| words.saturating_add(len))
            .saturating_mul(8);
        let streaming = cfg!(all(target_os = "macos", target_arch = "aarch64"))
            && working_bytes > super::super::super::APPLE_L1_DATA_BYTES;
        let retry = b.create_block();
        let sums = paired::Plan::prove(k)
            .expect("proved ordered reductions")
            .reduce_rows(
                k,
                b,
                self.end - 1,
                stride_bytes,
                streaming,
                seeds,
                &inputs,
                retry,
            );
        // Neither row publishes until all its terms and the adjacent row
        // have succeeded. On a miss, ordinary replay starts at this pair's
        // first row, with the original seeds and the previous pairs intact.
        for (view, index) in outputs {
            let out = cell_pointer(b, view.data, row);
            b.ins().store(flags, sums[*index], out, 0);
        }
        let next = b.ins().iadd_imm(row, 2);
        let fits = pair_guard(b, next);
        b.ins()
            .brif(fits, body, &[next.into()], tail, &[next.into()]);
        b.seal_block(body);
        b.switch_to_block(retry);
        b.seal_block(retry);
        b.ins().jump(finished, &[row.into()]);
        b.switch_to_block(tail);
        b.seal_block(tail);
        next_single
    }

    pub(super) fn emit(
        &self,
        k: &Kernel,
        admitted: Value,
        run: &Run,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
    ) {
        let valid_row = |b: &mut FunctionBuilder<'_>, row| {
            let ordinal = b.ins().iadd_imm(row, -1);
            b.ins()
                .icmp_imm(IntCC::UnsignedLessThan, ordinal, (self.last - 1) as i64)
        };
        let first = words.read(b, self.row);
        let in_range = valid_row(b, first);
        let mut valid = b.ins().band(admitted, in_range);
        let (tag_slot, tag) = run.tag.expect("proved row tag");
        for (slot, bits) in [(tag_slot, tag), (run.cursor, 1)].into_iter().chain(
            k.accumulators
                .iter()
                .zip(&self.seeds)
                .map(|(&lane, &bits)| (k.base + lane, bits)),
        ) {
            let actual = words.read(b, slot);
            let matches = b.ins().icmp_imm(IntCC::Equal, actual, bits as i64);
            valid = b.ins().band(valid, matches);
        }
        // The immutable input spans and their pointer additions were
        // checked once by fixed_inputs. No output may overlap any of them.
        let mut ranges = Vec::new();
        for &(slot, len) in &self.sources {
            let data = words.read(b, slot);
            let owner = words.read(b, slot + ARRAY_OWNER);
            let end = b.ins().iadd_imm(data, (len * 8) as i64);
            ranges.push((owner, data, end));
        }
        let zero = b.ins().iconst(types::I64, 0);
        let length = b.ins().iconst(types::I64, self.last as i64);
        let bytes = b.ins().iconst(types::I64, (self.last * 8) as i64);
        let mut outputs = Vec::new();
        for &(slot, acc, _) in &self.stores {
            let view = span(b, words, slot, zero, bytes, length);
            valid = b.ins().band(valid, view.valid);
            for &(other, lo, hi) in &ranges {
                let different = b.ins().icmp(IntCC::NotEqual, other, view.owner);
                let before = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, hi, view.lower);
                let after = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, view.limit, lo);
                let apart = b.ins().bor(before, after);
                let distinct = b.ins().band(different, apart);
                valid = b.ins().band(valid, distinct);
            }
            ranges.push((view.owner, view.lower, view.limit));
            outputs.push((view, acc));
        }
        let inspect = b.create_block();
        let ordinary = b.create_block();
        b.ins().brif(valid, inspect, &[], ordinary, &[]);
        b.switch_to_block(inspect);
        b.seal_block(inspect);
        for (view, _) in &outputs {
            guard_sole_owner(b, view.owner, ordinary);
        }

        let flags = MemFlags::new();
        let pointers = k
            .streams
            .iter()
            .map(|(&id, &slot)| (id, words.read(b, slot)))
            .collect::<BTreeMap<_, _>>();
        let external = k
            .captures
            .iter()
            .map(|(&id, &slot)| (id, words.read(b, slot)))
            .collect();
        let seeds = self
            .seeds
            .iter()
            .map(|&bits| {
                let raw = b.ins().iconst(types::I64, bits as i64);
                b.ins().bitcast(types::F64, flags, raw)
            })
            .collect::<Vec<_>>();
        let first_term = b.ins().iconst(types::I64, 1);
        let end = b.ins().iconst(types::I64, self.end as i64);
        let limit = b
            .ins()
            .iconst(types::I64, k.key_extent.expect("fixed keys") as i64);
        let gather = k.gather.expect("proved gather");
        let body = b.create_block();
        let row = b.append_block_param(body, types::I64);
        let retry = b.create_block();
        let finished = b.create_block();
        let resume = b.append_block_param(finished, types::I64);
        if self.last > 2 && self.end >= 5 && self.seeds.len() > 1 {
            let next = self.emit_pairs(
                k, b, words, first, &seeds, &outputs, &pointers, &external, limit, finished,
            );
            let more = valid_row(b, next);
            b.ins()
                .brif(more, body, &[next.into()], finished, &[next.into()]);
        } else {
            b.ins().jump(body, &[first.into()]);
        }
        b.switch_to_block(body);
        let ordinal = b.ins().iadd_imm(row, -1);
        let offset = b.ins().imul_imm(ordinal, gather.stride as i64);
        let bytes = b.ins().ishl_imm(offset, 3);
        let keys = b.ins().iadd(pointers[&gather.table.get()], bytes);
        let stable = k
            .reads
            .iter()
            .map(|read| {
                read.fixed().map(|index| {
                    let cell = if index == gather.row {
                        row
                    } else {
                        index.emit(b, words, k)
                    };
                    let ptr = cell_pointer(b, pointers[&read.source.get()], cell);
                    let value = b.ins().load(types::F64, flags, ptr, 0);
                    b.ins().bitcast(types::I64, flags, value)
                })
            })
            .collect();
        let inputs = Inputs {
            pointers,
            external,
            keys: Some(keys),
            key_limit: Some(limit),
            stable,
        };
        let sums = paired::Plan::prove(k)
            .expect("proved ordered reductions")
            .reduce(k, b, first_term..end, &seeds, &inputs, retry);
        // The earlier rows are already exactly as the source left them.
        // The current row commits only after every checked read succeeded.
        for (view, index) in &outputs {
            let out = cell_pointer(b, view.data, row);
            b.ins().store(flags, sums[*index], out, 0);
        }
        let next = b.ins().iadd_imm(row, 1);
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, next, self.last as i64);
        b.ins()
            .brif(more, body, &[next.into()], finished, &[next.into()]);
        b.seal_block(body);
        b.switch_to_block(retry);
        b.seal_block(retry);
        b.ins().jump(finished, &[row.into()]);
        b.switch_to_block(finished);
        b.seal_block(finished);
        // Leave the terminal row for the original state transition, which
        // may take an entirely different exit after publishing its stores.
        words.write(b, self.row, resume);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        b.seal_block(ordinary);
    }
}
