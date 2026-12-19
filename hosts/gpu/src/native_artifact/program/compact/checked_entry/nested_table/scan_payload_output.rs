//! Preserve the current byte row through end-of-block and public byte flushing.

use super::super::super::super::header_runs::{precode::writer as flushes, tuple_source};
use super::{
    Branch, Kind, Loop, Op, Place, Primitive, Resolver, Shape, Site, SourceValue as Value, Tail,
    Term, binary, parse_passes, scan_stored_block,
};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) end_read: Site,
    pub(super) block_append: Site,
    pub(super) block_return: Value,
    pub(super) public_append: Site,
    pub(super) maximum_block_flush_bytes: u64,
    pub(super) maximum_public_flush_bytes: u64,
    public_guard: Site,
    pub(super) selected: Value,
    output: Value,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    payload: &Tail,
    stored: &scan_stored_block::Proof,
    codewords: Value,
    maximum_width: u64,
    sentinel: u64,
    entry_guard: Site,
) -> Option<Proof> {
    let Loop::Tail(outer) = shape.plan().iterations().get(payload.parent()? as usize)? else {
        return None;
    };
    let (selected, stored_guard) = stored.output_join();
    let (stored_test, _, _) = shape.branch(stored_guard)?;
    let row = *shape.pack(outer.returned(), outer.finish())?.first()?;
    let (_, [_, (block_return, use_at)]) =
        shape.values_selected_by(selected, stored_test, shape.site(row)?)?;
    let flush = flushes::flush(shape, block_return, use_at)?;
    let [before, size] = binary(shape, flush.count, Op::U64Add, flush.site)?;
    let [buf, shifted] = binary(shape, flush.word, Op::U64BitOr, flush.site)?;
    let [entry, offset] = binary(shape, shifted, Op::U64ShlWrap, flush.site)?;
    let [packed, mask] = binary(shape, entry, Op::U64BitAnd, flush.site)?;
    let [same_packed, sixteen] = binary(shape, size, Op::U64ShrWrap, flush.site)?;
    let [count, count_mask] = binary(shape, offset, Op::U64BitAnd, flush.site)?;
    let (_, &[word]) = shape.primitive(packed, Op::U32ToU64)? else {
        return None;
    };
    let (codes, symbol, end_read) = shape.guarded_integer(word, shape.site(packed)?, Kind::U32)?;
    if packed != same_packed
        || shape.frame_projection(count) != Some((payload.result(), 2))
        || [mask, sixteen, count_mask].map(|value| shape.u64(value))
            != [Some(65535), Some(16), Some(255)]
        || tuple_source(shape, codes, end_read) != codewords
        || shape.u64(tuple_source(shape, symbol, end_read)) != Some(sentinel)
        || flushes::state_frame(shape, [flush.prefix, buf, before])? != payload.result()
        || !shape.definition_precedes(payload.exit(), flush.site)
    {
        return None;
    }
    let (public_append, public_guard, output) = publication(shape, outer, entry_guard)?;
    Some(Proof {
        end_read,
        block_append: flush.site,
        block_return,
        public_append,
        maximum_block_flush_bytes: maximum_width.checked_add(7)? / 8,
        maximum_public_flush_bytes: 1,
        public_guard,
        selected,
        output,
    })
}

fn publication(
    shape: &Shape<'_, '_>,
    outer: &Tail,
    entry_guard: Site,
) -> Option<(Site, Site, Value)> {
    let [output] = shape.plan().outputs() else {
        return None;
    };
    let end = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            (block.terminator() == Term::Scalar(Branch::Complete)).then_some(site as Site)
        })?;
    let resolver = Resolver::new(shape);
    let published = resolver.resolve(Place::value(output.value(), end));
    let (dispatch, _, _) = shape.branch(entry_guard)?;
    let (guard, [_, (normal, normal_at)]) =
        shape.values_selected_by(published.value, dispatch, published.at)?;
    if !published.fields.is_empty() || guard != entry_guard {
        return None;
    }
    let normal = resolver.resolve(Place::value(normal, normal_at));
    if !normal.fields.is_empty() {
        return None;
    }
    let (guard, [(append, append_at), (unchanged, unchanged_at)]) =
        super::super::branches(shape, None).find_map(|(site, test, _, _)| {
            let [count, zero] = binary(shape, test, Op::U64Gt, site)?;
            (shape.frame_projection(count) == Some((outer.result(), 2))
                && shape.u64(zero) == Some(0))
            .then(|| shape.values_selected_by(normal.value, test, normal.at))?
        })?;
    let idle = resolver.resolve(Place::value(unchanged, unchanged_at));
    let (site, [prefix, byte]) =
        parse_passes::call(shape, append, Primitive::SequenceAppend, append_at)?;
    let (_, &[masked]) = shape.primitive(byte, Op::U64ToU8)? else {
        return None;
    };
    let [bits, mask] = binary(shape, masked, Op::U64BitAnd, site)?;
    if !idle.same(&Place::field(outer.result(), 0, unchanged_at))
        || shape.u64(mask) != Some(255)
        || shape.frame_projection(prefix) != Some((outer.result(), 0))
        || shape.frame_projection(bits) != Some((outer.result(), 1))
        || !shape.definition_precedes(outer.exit(), site)
    {
        return None;
    }
    Some((site, guard, output.value()))
}
