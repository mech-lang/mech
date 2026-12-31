//! Apply the existing two-queue merge and depth walk to direct,
//! fixed-size alphabet builders, outside a multi-phase table loop.
use super::super::super::production_entry::{RowFact, RowVersion};
use super::super::{
    CompactPortKind, huffman_widths,
    latest_write::Place,
    scanned_cursor::induction::resources::{scan_rows, scan_values::Transport},
};

use super::super::{
    Missing,
    header_runs::{self, tuple_projection},
    huffman_codes, huffman_lengths, huffman_tree,
    latest_write::Resolver,
    writer_scope_coverage::Coverage,
};
use super::{Alphabets, Loop, Op, Shape, Tail, binary, buckets::field};
use crate::native_artifact::program::compact_invocation::production_work::WorkDag;
use serde::Serialize;
use std::collections::BTreeMap;

#[path = "direct_header.rs"]
mod direct;

#[derive(Default, Serialize)]
pub(super) struct Tables {
    pub(super) trees: BTreeMap<u32, Result<huffman_tree::Proof, Missing>>,
    pub(super) lengths: BTreeMap<u32, huffman_lengths::Proof>,
    pub(super) starts: BTreeMap<u32, huffman_codes::Proof>,
    pub(super) widths: BTreeMap<u32, huffman_widths::Proof>,
    headers: BTreeMap<u32, header_runs::DirectRuns>,
    writers: BTreeMap<u32, direct::Direct>,
}

fn seed(
    shape: &Shape<'_, '_>,
    resolver: &Resolver<'_, '_>,
    alphabets: &Alphabets,
    tail: &Tail,
) -> Option<huffman_tree::QueueInput> {
    let init = tail.initialize();
    let &[row, leaf, branch, built, last] = shape.pack(tail.seed(), init)? else {
        return None;
    };
    let [used, one] = binary(shape, last, Op::U64Sub, init)?;
    let sorted = field(shape, row, 0, init)?;
    if [leaf, branch, built, one].map(|v| shape.u64(v)) != [Some(0), Some(0), Some(0), Some(1)]
        || field(shape, used, 1, shape.site(last)?)? != sorted
    {
        return None;
    }
    let &[words, sum] = shape.pack(sorted, shape.site(row)?)? else {
        return None;
    };
    let &(sort, copied) = resolver.tails.get(&words.get())?;
    let proof = alphabets.sorted.get(&sort)?;
    let layout = alphabets.partitions.get(&proof.partition)?;
    let gathered = alphabets.gathers.get(&layout.gather)?;
    let (low, high) = {
        let [a, b] = binary(shape, sum, Op::U64Add, shape.site(sorted)?)?;
        (
            field(shape, a, 1, shape.site(sum)?)?,
            field(shape, b, 2, shape.site(sum)?)?,
        )
    };
    if resolver.tails.get(&low.get())?.0 != proof.buckets
        || resolver.tails.get(&high.get())?.0 != proof.partition
        || copied.parent() != tail.parent()
        || !shape.definition_precedes(copied.exit(), shape.site(sorted)?)
    {
        return None;
    }
    // The guard before sorting refers to the gathered count. The
    // partition and both output walks establish low + high == used.
    let guarded = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .any(|(site, block)| {
            let site = site as u32;
            if block.iteration() != tail.parent() {
                return false;
            }
            let Some((test, _, _)) = shape.branch(site) else {
                return false;
            };
            let Some([rank, minimum]) = binary(shape, test, Op::U64Lt, site) else {
                return false;
            };
            let Some((source, 1, at)) = tuple_projection(shape, rank) else {
                return false;
            };
            gathered.active == source
                && shape.u64(minimum) == Some(2)
                && shape.definition_precedes(at, site)
                && resolver
                    .tails
                    .get(&source.get())
                    .is_some_and(|(_, producer)| shape.definition_precedes(producer.exit(), at))
                && shape.branch_edge_precedes(site, false, init)
        });
    guarded.then(|| huffman_tree::QueueInput {
        sort,
        gather: layout.gather,
        used,
        lengths: vec![proof.symbols],
        copy_bytes: layout.copy_bytes,
    })
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    coverage: &mut Coverage,
    alphabet: &mut Alphabets,
) {
    if alphabet.sorted.is_empty() {
        return;
    }
    let resolver = Resolver::new(shape);
    for (id, cycle) in shape.plan().iterations().iter().enumerate() {
        let Loop::Tail(tail) = cycle else { continue };
        let id = id as u32;
        if let Some(input) = seed(shape, &resolver, alphabet, tail) {
            let tree = huffman_tree::queues(shape, id, tail, input);
            if let Ok(tree) = &tree {
                let symbols = tree.initialized_lengths[0];
                coverage.include_counted(shape, dag, id, symbols - 1);
                for &site in &tree.writes {
                    alphabet.selectors.insert(site, symbols);
                }
            }
            alphabet.tables.trees.insert(id, tree);
        }
        if let Some(depth) =
            huffman_lengths::prove(shape, &resolver, id, tail, None, &alphabet.tables.trees)
        {
            coverage.include_counted(shape, dag, id, depth.visits[0] - 1);
            coverage.include_counted(shape, dag, depth.clamp.tail, depth.clamp.maximum_visits - 1);
            for (site, bytes, width) in depth.writes {
                alphabet.selectors.insert(site, bytes / width);
            }
            alphabet.tables.lengths.insert(id, depth);
        }
        if let Some(start) =
            huffman_codes::prove(shape, &resolver, id, tail, &alphabet.tables.lengths)
        {
            coverage.include_counted(shape, dag, id, start.visits[0] - 1);
            alphabet
                .selectors
                .insert(start.write, start.initializer.yields);
            alphabet.tables.starts.insert(id, start);
        }
    }
}

impl Alphabets {
    pub(in super::super) fn header(
        &self, shape: &Shape<'_, '_>, prefix: super::Value, result: super::Value, at: super::Site,
    ) -> Option<(u32, u64)> {
        self.tables.writers.iter().find_map(|(&id, writer)| {
            let Loop::Tail(items) = &shape.plan().iterations()[id as usize] else { return None };
            (writer.prefix == prefix && items.result() == result
                && shape.definition_precedes(items.exit(), at))
                .then_some((id, writer.maximum_growth))
        })
    }

    pub(in super::super) fn flushes(&self, id: u32) -> Option<[super::Site; 3]> {
        Some(self.tables.writers.get(&id)?.writes)
    }

    pub(in super::super) fn widths(
        &mut self,
        rows: &Transport<'_, '_>,
        dag: &mut WorkDag,
        scopes: &mut Coverage,
        known: &BTreeMap<u32, RowFact>,
    ) {
        if self.tables.lengths.is_empty() {
            return;
        }
        let shape = rows.shape;
        let resolve = Resolver::new(shape);
        for (i, cycle) in shape.plan().iterations().iter().enumerate() {
            let Loop::Tail(tail) = cycle else { continue };
            let id = i as u32;
            let init = tail.initialize();
            let Some(&[_, entries, _, _, _, base]) = shape.pack(tail.seed(), init) else {
                continue;
            };
            let Some(offset) = shape.u64(base) else {
                continue;
            };
            let Some(actual) = scan_rows::derive(
                dag,
                rows,
                RowVersion {
                    value: entries,
                    at: init,
                },
                Place::value(entries, init),
                known,
            ) else {
                continue;
            };
            if actual.row.kind != CompactPortKind::U32Row {
                continue;
            }
            let Some(initialized) = actual
                .row
                .extent
                .exact
                .and_then(|expr| dag.constant_value(expr))
            else {
                continue;
            };
            let destination = huffman_widths::Destination::Direct { initialized };
            let Some(proof) =
                huffman_widths::proof(shape, &resolve, id, tail, destination, &self.tables.lengths)
            else {
                continue;
            };
            let depth = proof.visits[0] - 1;
            let symbols = proof.symbols.visits - 1;
            scopes.include_counted(shape, dag, id, depth);
            scopes.include_terminal(shape, dag, proof.symbols.tail, id, symbols + depth);
            self.selectors.insert(proof.symbols.write, offset + symbols);
            self.tables.widths.insert(id, proof);
        }
        for (i, cycle) in shape.plan().iterations().iter().enumerate() {
            let Loop::Tail(tail) = cycle else { continue };
            let id = i as u32;
            if let Some(proof) = super::assign::derive(shape, &resolve, self, id, tail) {
                scopes.include_counted(shape, dag, id, proof.symbols);
                self.selectors.insert(proof.word_write, proof.entry_limit);
                self.selectors
                    .insert(proof.counter_write, proof.counter_limit);
                self.assignments.insert(id, proof);
            }
        }
        direct_headers(self, rows, dag, scopes, known, &resolve);
    }
}

fn direct_headers(
    alphabet: &mut Alphabets,
    rows: &Transport<'_, '_>,
    dag: &mut WorkDag,
    scopes: &mut Coverage,
    known: &BTreeMap<u32, RowFact>,
    resolver: &Resolver<'_, '_>,
) {
    let shape = rows.shape;
    for (index, cycle) in shape.plan().iterations().iter().enumerate() {
        let Loop::Tail(tail) = cycle else { continue };
        let id = index as u32;
        if scopes.covers(id) {
            continue;
        }
        let init = tail.initialize();
        let Some(&[codes, _, _, _, _, _, _, _, width]) = shape.pack(tail.seed(), init) else {
            continue;
        };
        if !shape.is_zero_u8(width) {
            continue;
        }
        let Some(row) = scan_rows::derive(
            dag,
            rows,
            RowVersion {
                value: codes,
                at: init,
            },
            Place::value(codes, init),
            known,
        ) else {
            continue;
        };
        // Trace every incoming replacement to a zeroed seed. A width
        // assignment writes at most 15 and a subsequent code word
        // retains it. A literal replacement has its own checked bound.
        if row.alternatives.is_empty()
            || !row.alternatives.iter().all(|source| {
                shape
                    .zero_initializer(source.value, tail, CompactPortKind::U32Row)
                    .is_ok()
            })
            || !row
                .replacements
                .iter()
                .all(|write| bounded_word(shape, alphabet, write.at, 15))
        {
            continue;
        }
        let Some(proof) = header_runs::direct_runs(shape, resolver, id, tail, row, 15) else {
            continue;
        };
        // The successive searches
        // partition 1..=H, including their final comparisons.
        scopes.include_counted(shape, dag, id, proof.maximum_items);
        scopes.include_terminal(shape, dag, proof.search, id, proof.maximum_items);
        alphabet
            .selectors
            .insert(proof.writes[0], proof.frequencies);
        alphabet
            .selectors
            .insert(proof.writes[1], proof.maximum_items);
        alphabet.tables.headers.insert(id, proof);
    }
    for (site, block) in shape.plan().blocks().iter().enumerate() {
        let Some(id) = block.iteration() else {
            continue;
        };
        let Loop::Tail(items) = &shape.plan().iterations()[id as usize] else {
            continue;
        };
        if let Some(proof) =
            direct::derive(rows, dag, known, resolver, alphabet, site as u32, id, items)
        {
            scopes.include_counted(shape, dag, id, proof.maximum_items);
            alphabet.tables.writers.insert(id, proof);
        }
    }
}

fn bounded_word(shape: &Shape<'_, '_>, alphabet: &Alphabets, site: u32, maximum: u64) -> bool {
    if alphabet
        .assignments
        .values()
        .any(|proof| proof.word_write == site && proof.counter_limit <= maximum + 1)
        || alphabet
            .tables
            .widths
            .values()
            .any(|proof| proof.symbols.write == site && proof.visits[0] <= maximum + 1)
    {
        return true;
    }
    let super::Action::LibraryCall { operands, .. } = shape.action(site) else {
        return false;
    };
    let &[_, value, _] = operands.as_ref() else {
        return false;
    };
    shape
        .u32(value)
        .is_some_and(|v| u64::from(v >> 16) <= maximum)
}
