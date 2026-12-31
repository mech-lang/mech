//! Connect a fixed alphabet's actual run row and run count to both
//! header flushes and the final item walk. The precode is built beside
//! the data alphabets, without a phase carrier.
use super::super::super::super::production_entry::{RowFact, RowVersion};
use super::super::super::{
    Action, CompactPortKind, Primitive, Site, Value,
    header_runs::{precode, writer},
    latest_write::{Place, Resolver},
    scanned_cursor::induction::resources::{scan_rows, scan_values::Transport},
};
use super::{Alphabets, Tail, tuple_projection};
use crate::native_artifact::program::compact_invocation::production_work::WorkDag;
use precode::writer as lengths;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super::super) struct Direct {
    runs: u32,
    trim: u32,
    lengths: u32,
    items: u32,
    pub(super) prefix: Value,
    widths: [u64; 2],
    pub(super) writes: [Site; 3],
    pub(super) maximum_items: u64,
    pub(super) maximum_growth: u64,
}

pub(super) fn derive(
    rows: &Transport<'_, '_>,
    dag: &mut WorkDag,
    known: &BTreeMap<u32, RowFact>,
    resolver: &Resolver<'_, '_>,
    alphabet: &Alphabets,
    at: Site,
    id: u32,
    items: &Tail,
) -> Option<Direct> {
    let shape = rows.shape;
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(at)
    else {
        return None;
    };
    if template.primitive() != Primitive::SequenceAppendLeBytes {
        return None;
    }
    let &[row, word, width] = operands.as_ref() else {
        return None;
    };
    let init = items.initialize();
    let &[prefix, bits, count, list, number, codes, extra, rank] =
        shape.pack(items.seed(), init)?
    else {
        return None;
    };
    let current = resolver.resolve(Place::value(list, init));
    let total = resolver.resolve(Place::value(number, init));
    let &(runs, producer) = resolver.tails.get(&current.value.get())?;
    let header = alphabet.tables.headers.get(&runs)?;
    let items_limit = header.maximum_items;
    let frequencies = header.frequencies;
    if producer.parent() != items.parent()
        || total.value != current.value
        || current.fields != [1]
        || total.fields != [2]
        || !shape.definition_precedes(producer.exit(), current.at)
        || !shape.definition_precedes(producer.exit(), total.at)
        || shape.u64(rank) != Some(0)
    {
        return None;
    }
    let extra_bits = writer::verify_extras(shape, items, extra, frequencies)?;
    writer::body(shape, id, items, at, [row, word, width, *output])?;
    let frame = lengths::state_frame(shape, [prefix, bits, count])?;
    let second = lengths::flush(shape, frame, init)?;
    let (result, 0, read) = tuple_projection(shape, second.word)? else {
        return None;
    };
    let (other, 1, count_read) = tuple_projection(shape, second.count)? else {
        return None;
    };
    let &(lengths, walk) = resolver.tails.get(&result.get())?;
    if result != other
        || walk.parent() != items.parent()
        || !shape.definition_precedes(walk.exit(), read)
        || !shape.definition_precedes(walk.exit(), count_read)
        || !shape.definition_precedes(read, second.site)
    {
        return None;
    }
    let seed = walk.initialize();
    let &[words, permutation, explicit, one, carry, pending] = shape.pack(walk.seed(), seed)?
    else {
        return None;
    };
    let first = lengths::flush(
        shape,
        lengths::state_frame(shape, [second.prefix, carry, pending])?,
        seed,
    )?;
    let code = resolver.resolve(Place::value(codes, init));
    if !code.same(&resolver.resolve(Place::value(words, seed)))
        || shape.u64(one) != Some(1)
        || shape.scope(first.site) != items.parent()
        || shape.scope(second.site) != items.parent()
    {
        return None;
    }
    let count = resolver.resolve(Place::value(explicit, seed));
    let &(trim, trim_body) = resolver.tails.get(&count.value.get())?;
    if !count.fields.is_empty()
        || trim_body.parent() != items.parent()
        || !shape.definition_precedes(trim_body.exit(), count.at)
    {
        return None;
    }
    let branch = trim_body.initialize();
    let &[book, order, n] = shape.pack(trim_body.seed(), branch)? else {
        return None;
    };
    if order != permutation
        || shape.u64(n) != Some(frequencies)
        || !code.same(&resolver.resolve(Place::value(book, branch)))
    {
        return None;
    }
    let row = scan_rows::derive(
        dag,
        rows,
        RowVersion {
            value: book,
            at: branch,
        },
        Place::value(book, branch),
        known,
    )?;
    if row.row.kind != CompactPortKind::U32Row
        || row.row.extent.minimum != frequencies
        || row.alternatives.is_empty()
        || !row.alternatives.iter().all(|r| {
            shape
                .zero_initializer(r.value, trim_body, CompactPortKind::U32Row)
                .is_ok()
        })
        || !row
            .replacements
            .iter()
            .all(|r| super::bounded_word(shape, alphabet, r.at, 7))
    {
        return None;
    }
    let proof = precode::direct(shape, trim, trim_body, permutation, frequencies)?;
    let (_, widths, maximum) = proof.writer_domain();
    lengths::prove_body(shape, lengths, walk)?;
    // Both flushes leave fewer than eight pending bits. A precode
    // contributes up to seven bits plus at most seven extra bits.
    let last = (7 + 3 * (widths[1] - 1)) / 8;
    let growth = 8 + last + (7 + items_limit * (maximum + extra_bits)) / 8;
    Some(Direct {
        runs,
        trim,
        lengths,
        items: id,
        prefix: first.prefix,
        widths,
        writes: [first.site, second.site, at],
        maximum_items: items_limit,
        maximum_growth: growth,
    })
}
