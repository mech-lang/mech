//! Indexed matches store a 32-bit block-relative position and the
//! precomputed offset slot. A guarded byte table supplies at most 15,
//! and the three-bit quotient contributes at most another 14.
use super::super::super::{
    huffman_tree::scalar, cursor_progress::indexed_blocks::Blocks,
    scanned_cursor::induction::resources::scan_values::Transport,
};
use super::super::project;
use super::*;
use mech_core::{ValueData, snapshot::SequenceView};

fn valid_slot(shape: &Shape<'_, '_>, blocks: &Blocks) -> Option<()> {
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
    if [shift, by, right, mask].map(|v| shape.u64(v)) != [57, 1, 29, u64::from(u32::MAX)].map(Some)
    {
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
    match matrix.elements() {
        SequenceView::U8(values) => values.iter().all(|&n| n <= 15),
        SequenceView::Values(values) => values.iter().all(|v| matches!(v, ValueData::U8(0..=15))),
        _ => false,
    }
    .then_some(())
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
            valid_slot(shape,blocks)?;
            prove(shape,&resolver,Encoding::Indexed([blocks.begin,seed[5]], blocks.maximum),id,body,rank,count,seed[7])
        })().ok_or((init,"indexed writer must consume the certified count, slot, input and relative position"));
        Some((id,proof))
    }).collect()
}
