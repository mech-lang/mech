//! Bound cached indices by the actual constant table and the largest
//! masked contribution. Prove the slot and position fields are disjoint.
use super::super::super::{
    huffman_tree::scalar, cursor_progress::indexed_blocks::Blocks,
    scanned_cursor::induction::resources::scan_values::Transport,
};
use super::super::project;
use super::*;
use mech_core::{ValueData, snapshot::SequenceView};

#[derive(Clone, Copy)]
pub(super) struct Index {
    pub lower: RelativeFields,
    pub position_mask: u64,
    pub slot: u64,
    pub maximum: u64,
}

fn valid_slot(shape: &Shape<'_, '_>, blocks: &Blocks) -> Option<Index> {
    let at = blocks.tokens.site;
    let [_, cached] = binary(shape, blocks.tokens.token, Op::U64BitOr, at)?;
    let [slot, shift] = binary(shape, cached, Op::U64ShlWrap, at)?;
    let [word, extra] = binary(shape, slot, Op::U64WrappingAdd, at)?;
    let &[loaded] = scalar(shape, word, Op::U8ToU64, at)? else {
        return None;
    };
    let (table, _, _) = shape.guarded_integer(loaded, shape.site(word)?, Kind::U8)?;
    let [high, by] = binary(shape, extra, Op::U64ShlWrap, at)?;
    let [bits, right] = binary(shape, high, Op::U64ShrWrap, at)?;
    let [_, mask] = binary(shape, bits, Op::U64BitAnd, at)?;
    let lower = blocks.tokens.lower;
    let slot = blocks.tokens.cache_shift;
    let position_mask = (1 << (slot - lower.shifts()[1])) - 1;
    let scale = 1u64.checked_shl(shape.u64(by)?.try_into().ok()?)?;
    let contribution = shape.u64(mask)?.checked_shr(shape.u64(right)?.try_into().ok()?)?
        .checked_mul(scale)?;
    if shape.u64(shift)? != slot || blocks.maximum_span > position_mask {
        return None;
    }
    let entries = shape
        .plan()
        .constants()
        .iter()
        .find(|e| e.value() == table)?
        .constant();
    let ValueData::Matrix(matrix) = entries.data() else {
        return None;
    };
    let largest = match matrix.elements() {
        SequenceView::U8(values) => *values.iter().max()?,
        SequenceView::Values(values) => values.iter().try_fold(0u8, |max, v| {
            let ValueData::U8(n) = v else { return None };
            Some(max.max(*n))
        })?,
        _ => return None,
    };
    let bound = u64::from(largest).checked_add(contribution)?;
    (bound <= u64::MAX >> slot)
        .then_some(Index { lower, position_mask, slot, maximum: bound })
}

pub(in super::super::super) fn derive(
    shape: &Shape<'_, '_>,
    parent: u32,
    blocks: &Blocks,
) -> BTreeMap<u32, Result<Writer, Missing>> {
    let resolver = Resolver::new(shape);
    let rows = Transport::new(shape);
    let Some(Loop::Tail(producer)) = shape.plan().iterations().get(blocks.block as usize) else {
        return BTreeMap::new();
    };
    let public = shape.plan().inputs()[blocks.port].value();
    shape.plan().iterations().iter().enumerate().filter_map(|(i,cycle)|{
        let Loop::Tail(body)=cycle else{return None};
        if body.parent()!=Some(parent){return None;}
        let init=body.initialize();
        let seed=shape.pack(body.seed(),init)?;
        if !matches!(seed.len(),11|13) || project(shape,seed[7])!=Some((producer.result(),3)){return None;}
        let id=i as u32;
        let proof=(|| {
            let (rank,count)=shape.rank_guard(id,body)?;
            if shape.lane(body.carrier(),rank)? as usize!=seed.len()-2 || shape.lane(body.carrier(),count)? as usize!=seed.len()-1
                || seed[4]!=blocks.begin || project(shape,seed[5])!=Some((producer.result(),5))
                || project(shape,*seed.last()?)!=Some((producer.result(),0))
                || project(shape,seed[3])!=Some((producer.result(),2))
                || !shape.definition_precedes(producer.exit(),init)
                || !rows.sources(Place::value(seed[3],init))?.iter().all(|p|p.fields.is_empty() && p.value==public){return None;}
            let index = valid_slot(shape,blocks)?;
            prove(shape,&resolver,Encoding::Indexed([blocks.begin,seed[5]], blocks.maximum, index),id,body,rank,count,seed[7])
        })().ok_or((init,"indexed writer must consume the certified count, slot, input and relative position"));
        Some((id,proof))
    }).collect()
}
