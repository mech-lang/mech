//! Reorder the blocks of an emitted leaf according to measured branch use.

use crate::binemit::Reloc;
use crate::machinst::{FinalizedRelocTarget, MachBufferFinalized, Stencil};
use crate::{CodegenError, CodegenResult};
use alloc::{vec, vec::Vec};

const WORD_BYTES: usize = 4;
const B: u32 = 0x1400_0000;

#[derive(Clone, Copy)]
struct Branch {
    target: usize,
    shift: u32,
    bits: u32,
}

impl Branch {
    fn with_target(self, word: u32, source: usize, target: usize) -> Option<u32> {
        let relative = i64::try_from(target).ok()? - i64::try_from(source).ok()?;
        let bound = 1_i64 << (self.bits - 1);
        if !(-bound..bound).contains(&relative) {
            return None;
        }
        let mask = (1_u32 << self.bits) - 1;
        Some((word & !(mask << self.shift)) | (((relative as u32) & mask) << self.shift))
    }

    fn invert(self, word: u32) -> Option<u32> {
        if self.bits == 19 && word & 0xff00_0010 == 0x5400_0000 {
            // AL and NV do not form a reversible condition pair.
            (word & 15 < 14).then_some(word ^ 1)
        } else {
            Some(word ^ (1 << 24))
        }
    }
}

#[derive(Clone, Copy)]
enum Control {
    Next,
    End,
    Branch(Branch),
}

fn control(word: u32, at: usize) -> Option<Control> {
    let field = if word & 0xfc00_0000 == B {
        Some((0, 26))
    } else if word & 0xff00_0010 == 0x5400_0000 || word & 0x7e00_0000 == 0x3400_0000 {
        Some((5, 19))
    } else if word & 0x7e00_0000 == 0x3600_0000 {
        Some((5, 14))
    } else {
        None
    };
    if let Some((shift, bits)) = field {
        let extend = 32 - bits;
        let displacement = (((word >> shift) << extend) as i32) >> extend;
        let target = at.checked_add_signed(displacement as isize)?;
        return Some(Control::Branch(Branch {
            target,
            shift,
            bits,
        }));
    }
    let returns = word & 0xffff_fc1f == 0xd65f_0000 || matches!(word, 0xd65f_0bff | 0xd65f_0fff);
    let traps = word & 0xffe0_001f == 0xd420_0000 || word & 0xffff_0000 == 0;
    if returns || traps {
        return Some(Control::End);
    }
    // A relative data reference, unknown branch variant or call may use the
    // old location after reordering. Only copy position-independent words.
    if word & 0x1f00_0000 == 0x1000_0000
        || word & 0x3b00_0000 == 0x1800_0000
        || word & 0xfc00_0000 == 0x9400_0000
        || word & 0xff00_0000 == 0x5400_0000
        || word & 0xfe00_0000 == 0xd600_0000
    {
        return None;
    }
    Some(Control::Next)
}

/// Replace an unchanged extract on a branch edge with a no-op. The instruction
/// keeps its original extent, so branch, frame and source offsets stay valid.
pub(super) fn reuse_branch_bit_fields(buffer: &mut MachBufferFinalized<Stencil>, body_len: u32) {
    if buffer.data().len() != body_len as usize
        || body_len % WORD_BYTES as u32 != 0
        || !buffer.relocs.is_empty()
        || !buffer.call_sites.is_empty()
        || !buffer.patchable_call_sites.is_empty()
        || !buffer.exception_handlers.is_empty()
        || !buffer.user_stack_maps.is_empty()
    {
        return;
    }
    let words = buffer
        .data()
        .chunks_exact(WORD_BYTES)
        .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()))
        .collect::<Vec<_>>();
    let Some(redundant) = redundant_bit_fields(&words) else {
        return;
    };
    for at in redundant {
        let offset = at * WORD_BYTES;
        buffer.data_mut()[offset..offset + WORD_BYTES]
            .copy_from_slice(&0xd503_201fu32.to_le_bytes());
    }
}

fn redundant_bit_fields(words: &[u32]) -> Option<Vec<usize>> {
    const CMP_IMMEDIATE: u32 = 0x7100_001f;
    const CMP_REGISTER: u32 = 0x6b00_001f;
    let controls = words
        .iter()
        .enumerate()
        .map(|(at, &word)| control(word, at))
        .collect::<Option<Vec<_>>>()?;
    let mut incoming = vec![0usize; words.len()];
    if let Some(entry) = incoming.first_mut() {
        *entry = 1;
    }
    for (at, &flow) in controls.iter().enumerate() {
        if let Control::Branch(branch) = flow {
            *incoming.get_mut(branch.target)? += 1;
        }
        if !matches!(
            flow,
            Control::End | Control::Branch(Branch { bits: 26, .. })
        ) && let Some(next) = incoming.get_mut(at + 1)
        {
            *next += 1;
        }
    }
    let mut redundant = Vec::new();
    for (at, triple) in words.windows(3).enumerate() {
        let &[extract, compare, _] = triple else {
            unreachable!()
        };
        let destination = extract & 31;
        let source = (extract >> 5) & 31;
        let start = (extract >> 16) & 63;
        let end = (extract >> 10) & 63;
        // UBFM without wrapping is UBFX. If the destination is also the
        // source, a second application can change the value.
        if !matches!(extract & 0xffc0_0000, 0x5300_0000 | 0xd340_0000)
            || start > end
            || source == destination
            || destination == 31
            || (compare & 0x7f00_001f != CMP_IMMEDIATE && compare & 0x7f20_001f != CMP_REGISTER)
            || (compare >> 5) & 31 != destination
            || incoming[at + 1] != 1
            || incoming[at + 2] != 1
        {
            continue;
        }
        let Control::Branch(branch) = controls[at + 2] else {
            continue;
        };
        if branch.bits == 26 {
            continue;
        }
        // CMP changes only flags. Neither conditional edge changes the
        // extracted register or its source. Require the whole path into the
        // candidate to be unique, including the compare and branch.
        for to in [at + 3, branch.target] {
            if to != at && words.get(to) == Some(&extract) && incoming[to] == 1 {
                redundant.push(to);
            }
        }
    }
    Some(redundant)
}

#[cfg(test)]
#[test]
fn reuses_branch_bit_fields_only_along_sole_paths() {
    let ubfx = 0xd360_a181;
    let original = [
        ubfx,
        0xf100_043f, // CMP x1, #1
        0x5400_00e0, // B.EQ to RET
        ubfx,
        0xeb09_003f, // CMP x1, x9
        0x5400_0063, // B.LO to the third UBFX
        0xd280_000d, // MOV x13, #0
        0x1400_0002, // B to RET
        ubfx,
        0xd65f_03c0, // RET
    ];
    assert_eq!(redundant_bit_fields(&original), Some(vec![3, 8]));

    let mut second_incoming = original;
    second_incoming[7] = 0x1400_0001;
    assert_eq!(redundant_bit_fields(&second_incoming), Some(vec![3]));

    let mut enters_at_compare = original;
    enters_at_compare[7] = 0x17ff_fffa;
    assert_eq!(redundant_bit_fields(&enters_at_compare), Some(vec![8]));

    let mut changed_source = original;
    for at in [0, 3, 8] {
        changed_source[at] = (ubfx & !(31 << 5)) | (1 << 5);
    }
    assert_eq!(redundant_bit_fields(&changed_source), Some(vec![]));

    let mut indirect = original;
    indirect[7] = 0xd61f_0000; // BR x0
    assert_eq!(redundant_bit_fields(&indirect), None);
}

fn add_branch(code: &mut Vec<u32>, pending: &mut Vec<(usize, Branch)>, word: u32, branch: Branch) {
    pending.push((code.len(), branch));
    code.push(word);
}

fn add_jump(code: &mut Vec<u32>, pending: &mut Vec<(usize, Branch)>, target: usize) {
    add_branch(
        code,
        pending,
        B,
        Branch {
            target,
            shift: 0,
            bits: 26,
        },
    );
}

pub(super) fn apply(
    buffer: &mut MachBufferFinalized<Stencil>,
    layout: &[u32],
    literal_start: Option<u32>,
    thread_jumps: bool,
) -> CodegenResult<()> {
    apply_with_body(buffer, layout, literal_start, None, thread_jumps)
}

#[derive(Clone, Copy)]
pub(super) struct BodyBoundary {
    pub end: u32,
    pub previous_literal: Option<u32>,
}

pub(super) fn apply_with_body(
    buffer: &mut MachBufferFinalized<Stencil>,
    layout: &[u32],
    literal_start: Option<u32>,
    body: Option<BodyBoundary>,
    thread_jumps: bool,
) -> CodegenResult<()> {
    let unsupported = |reason| {
        CodegenError::Unsupported(alloc::format!("AArch64 block layout profile: {reason}"))
    };
    if buffer.data.len() % WORD_BYTES != 0 {
        return Err(unsupported("unaligned machine buffer"));
    }
    if !buffer.call_sites.is_empty() || !buffer.patchable_call_sites.is_empty() {
        return Err(unsupported("call-site metadata"));
    }
    if !buffer.exception_handlers.is_empty()
        || !buffer.debug_tags.is_empty()
        || !buffer.user_stack_maps.is_empty()
    {
        return Err(unsupported("exception, debug or stack-map metadata"));
    }
    if buffer
        .srclocs
        .iter()
        .any(|location| !location.loc.is_default())
    {
        return Err(unsupported("nondefault source locations"));
    }
    let pool_start = literal_start.map_or(Some(buffer.data.len()), |offset| {
        let offset = usize::try_from(offset).ok()?;
        (offset > 0 && offset % WORD_BYTES == 0 && offset < buffer.data.len()).then_some(offset)
    }).ok_or_else(|| CodegenError::Unsupported(alloc::format!(
        "AArch64 block layout profile: literal pool at {literal_start:?} in {} emitted bytes",
        buffer.data.len(),
    )))?;
    let code_end = body.map_or(pool_start, |body| body.end as usize);
    if code_end % WORD_BYTES != 0
        || code_end > pool_start
        || buffer.data[code_end..pool_start]
            .chunks_exact(WORD_BYTES)
            .any(|word| {
                !matches!(
                    u32::from_le_bytes(word.try_into().unwrap()),
                    0 | 0xd503_201f
                )
            })
    {
        return Err(unsupported(
            "executable words between the body and literal pool",
        ));
    }
    let mut original: Vec<_> = buffer.data[..code_end]
        .chunks_exact(WORD_BYTES)
        .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()))
        .collect();
    if literal_start.is_some() {
        // A terminal return can be followed by alignment NOPs before its
        // literal pool. Drop only that suffix; any branch into it is rejected
        // when all branch destinations are validated against instruction heads.
        while original.last() == Some(&0xd503_201f) {
            original.pop();
        }
    }
    if original.is_empty() {
        return Err(unsupported("empty code"));
    }
    let mut external = vec![false; original.len()];
    for reloc in &buffer.relocs {
        if !matches!(reloc.target, FinalizedRelocTarget::ExternalName(_)) {
            return Err(unsupported("non-external relocation"));
        }
        let at = reloc.offset as usize;
        let slot = external
            .get_mut(at / WORD_BYTES)
            .ok_or_else(|| unsupported("relocation outside code"))?;
        if at % WORD_BYTES != 0 || core::mem::replace(slot, true) {
            return Err(unsupported("duplicate or unaligned relocation"));
        }
        let word = original[at / WORD_BYTES];
        // External page/offset relocations remain owned by the linker. Only
        // their instruction positions move; their targets/addends stay exact.
        if !matches!(reloc.kind,
            Reloc::Aarch64AdrGotPage21 | Reloc::Aarch64AdrPrelPgHi21
                if word & 0x9f00_0000 == 0x9000_0000)
            && !matches!(reloc.kind,
                Reloc::Aarch64Ld64GotLo12Nc if word & 0xffc0_0000 == 0xf940_0000)
            && !matches!(reloc.kind,
                Reloc::Aarch64AddAbsLo12Nc if word & 0xffc0_0000 == 0x9100_0000)
        {
            return Err(unsupported("unsupported external relocation"));
        }
    }
    let mut literals = Vec::new();
    let flow: Vec<_> = original
        .iter()
        .enumerate()
        .map(|(index, &word)| {
            if external[index] {
                return Some(Control::Next);
            }
            if word & 0x3b00_0000 == 0x1800_0000 {
                literal_start?;
                let width = match ((word >> 26) & 1, word >> 30) {
                    (0 | 1, 0) | (0, 2) => 4,
                    (0 | 1, 1) => 8,
                    (1, 2) => 16,
                    _ => return None, // PRFM and unallocated encodings.
                };
                let displacement = (((word >> 5) << 13) as i32) >> 13;
                let target = index.checked_add_signed(displacement as isize)?;
                let byte = target.checked_mul(WORD_BYTES)?;
                if byte < pool_start || byte.checked_add(width)? > buffer.data.len() {
                    return None;
                }
                literals.push((index, target));
                return Some(Control::Next);
            }
            control(word, index)
        })
        .collect::<Option<_>>()
        .ok_or_else(|| unsupported("unrecognized control transfer or literal reference"))?;
    if matches!(
        flow.last(),
        Some(Control::Next | Control::Branch(Branch { bits: 14 | 19, .. }))
    ) {
        return Err(unsupported("code ends in fallthrough"));
    }

    let mut heads = vec![false; original.len()];
    heads[0] = true;
    for (at, &entry) in flow.iter().enumerate() {
        if let Control::Branch(branch) = entry {
            *heads
                .get_mut(branch.target)
                .ok_or_else(|| unsupported("branch outside code"))? = true;
        }
        if !matches!(entry, Control::Next) && at + 1 < original.len() {
            heads[at + 1] = true;
        }
    }
    let mut ends = vec![0; original.len()];
    let mut head = 0;
    for (at, &boundary) in heads.iter().enumerate().skip(1) {
        if boundary {
            ends[head] = at;
            head = at;
        }
    }
    ends[head] = original.len();
    let relocated = body
        .and_then(|body| body.previous_literal)
        .zip(literal_start)
        .and_then(|(previous, current)| relocate_suffix(layout, &heads, previous, current));
    let layout = relocated.as_deref().unwrap_or(layout);
    let head_count = heads.iter().filter(|&&head| head).count();
    let mut order = Vec::with_capacity(layout.len());
    for &byte in layout {
        let offset = byte as usize;
        if offset % WORD_BYTES != 0
            || !heads
                .get_mut(offset / WORD_BYTES)
                .is_some_and(core::mem::take)
        {
            let nearby: Vec<_> = ends.iter().enumerate().filter_map(|(word, &end)| {
                let at = word * WORD_BYTES;
                (end != 0 && at.abs_diff(offset) <= 32).then_some(at)
            }).collect();
            return Err(CodegenError::Unsupported(alloc::format!(
                "AArch64 block layout profile: {byte} is not a distinct emitted block head ({} emitted words, {} emitted heads, {} saved heads, nearby {nearby:?})",
                original.len(),
                head_count,
                layout.len(),
            )));
        }
        order.push(offset / WORD_BYTES);
    }
    if order.first() != Some(&0) || heads.into_iter().any(|unlisted| unlisted) {
        return Err(unsupported(
            "order omits emitted block heads or moves the entry",
        ));
    }
    // Prologue unwind instructions must remain attached to their original
    // positions in the entry block. Other offset-bearing metadata is handled below.
    if buffer
        .unwind_info
        .iter()
        .any(|&(offset, _)| offset as usize > WORD_BYTES * (ends[0] - 1))
    {
        return Err(unsupported("unwind record outside entry prologue"));
    }

    // The validated leaf has no indirect transfers or interior code
    // references. A non-entry block containing only B can therefore be
    // bypassed by rewriting its taken and fallthrough predecessors.
    let jump_targets = thread_jumps.then(|| {
        let only_jump = |begin: usize| {
            (ends[begin] == begin + 1)
                .then_some(flow[begin])
                .and_then(|control| match control {
                    Control::Branch(branch) if branch.bits == 26 => Some(branch.target),
                    _ => None,
                })
        };
        let mut targets: Vec<_> = (0..original.len()).collect();
        for &begin in &order[1..] {
            if let Some(target) = only_jump(begin)
                && only_jump(target).is_none()
            {
                // Resolve one hop. Keeping jumps into jump-only blocks
                // avoids erasing an unconditional cycle.
                targets[begin] = target;
            }
        }
        order.retain(|&begin| targets[begin] == begin);
        targets
    });
    let target = |at| jump_targets.as_ref().map_or(at, |targets| targets[at]);

    let mut code = Vec::with_capacity(original.len());
    let mut targets = vec![0; original.len()];
    let mut copied = vec![None; original.len()];
    let mut branches = Vec::new();
    for (index, &begin) in order.iter().enumerate() {
        let following = order.get(index + 1).copied();
        let end = ends[begin];
        let last = end - 1;
        targets[begin] = code.len();
        for at in begin..last {
            copied[at] = Some(code.len());
            code.push(original[at]);
        }
        match flow[last] {
            Control::Next | Control::End => {
                copied[last] = Some(code.len());
                code.push(original[last]);
                if matches!(flow[last], Control::Next) && following != Some(target(end)) {
                    add_jump(&mut code, &mut branches, target(end));
                }
            }
            Control::Branch(branch) if branch.bits == 26 => {
                let taken = target(branch.target);
                if following != Some(taken) {
                    add_jump(&mut code, &mut branches, taken);
                }
            }
            Control::Branch(mut branch) => {
                let fallthrough = target(end);
                branch.target = target(branch.target);
                if branch.target == fallthrough {
                    if following != Some(fallthrough) {
                        add_jump(&mut code, &mut branches, fallthrough);
                    }
                } else if following == Some(branch.target) {
                    branch.target = fallthrough;
                    add_branch(
                        &mut code,
                        &mut branches,
                        branch
                            .invert(original[last])
                            .ok_or_else(|| unsupported("condition cannot be reversed"))?,
                        branch,
                    );
                } else {
                    add_branch(&mut code, &mut branches, original[last], branch);
                    if following != Some(fallthrough) {
                        add_jump(&mut code, &mut branches, fallthrough);
                    }
                }
            }
        }
    }
    for (at, branch) in branches {
        let target = *targets
            .get(branch.target)
            .ok_or_else(|| unsupported("unknown target"))?;
        code[at] = branch
            .with_target(code[at], at, target)
            .ok_or_else(|| unsupported("reordered branch outside instruction range"))?;
    }
    if literal_start.is_some() {
        // Preserve the trailing pool's position modulo 16, so all aligned
        // 4/8/16-byte entries remain aligned when the pool moves together.
        let alignment = 16 / WORD_BYTES;
        let original_residue = (pool_start / WORD_BYTES) % alignment;
        while code.len() % alignment != original_residue {
            code.push(0xd503_201f);
        }
        let pool = code.len();
        for (old, target) in literals {
            let at =
                copied[old].ok_or_else(|| unsupported("missing instruction for literal load"))?;
            let target = pool
                .checked_add(target - pool_start / WORD_BYTES)
                .ok_or_else(|| unsupported("literal offset overflow"))?;
            code[at] = Branch {
                target,
                shift: 5,
                bits: 19,
            }
            .with_target(code[at], at, target)
            .ok_or_else(|| unsupported("reordered literal outside instruction range"))?;
        }
        code.extend(
            buffer.data[pool_start..]
                .chunks_exact(WORD_BYTES)
                .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap())),
        );
    }
    let mut relocs = buffer.relocs.clone();
    for reloc in &mut relocs {
        let old = reloc.offset as usize / WORD_BYTES;
        reloc.offset = moved_offset(&copied, old).ok_or_else(|| unsupported("lost relocation"))?;
    }
    relocs.sort_by_key(|reloc| reloc.offset);
    let mut traps = buffer.traps.clone();
    for trap in &mut traps {
        let offset = trap.offset as usize;
        if offset % WORD_BYTES != 0 {
            return Err(unsupported("unaligned trap"));
        }
        trap.offset =
            moved_offset(&copied, offset / WORD_BYTES).ok_or_else(|| unsupported("lost trap"))?;
    }
    traps.sort_by_key(|trap| trap.offset);
    let end = u32::try_from(code.len().saturating_mul(WORD_BYTES))
        .map_err(|_| unsupported("reordered code exceeds offset range"))?;
    buffer.relocs = relocs;
    buffer.traps = traps;
    buffer.srclocs.truncate(1);
    if let Some(location) = buffer.srclocs.first_mut() {
        location.start = 0;
        location.end = end;
    }
    buffer.data = code.into_iter().flat_map(u32::to_le_bytes).collect();
    Ok(())
}

fn moved_offset(copied: &[Option<usize>], old: usize) -> Option<u32> {
    let new_word = copied.get(old).copied().flatten()?;
    u32::try_from(WORD_BYTES.checked_mul(new_word)?).ok()
}

/// A matched pre-allocation profile can retain its block permutation when
/// final emission changes the extent of blocks in the direction of the pool
/// displacement. It may also remove one old head. Every current head must
/// still match in order, with a unique correspondence to the saved order.
fn relocate_suffix(
    layout: &[u32],
    heads: &[bool],
    previous: u32,
    current: u32,
) -> Option<Vec<u32>> {
    let extra = layout.len().checked_sub(heads.iter().filter(|&&head| head).count())?;
    let mut original = layout.to_vec();
    original.sort_unstable();
    if extra > 1
        || original.first() != Some(&0)
        || original.windows(2).any(|pair| pair[0] == pair[1])
        || original
            .iter()
            .any(|&offset| offset >= previous || offset % WORD_BYTES as u32 != 0)
    {
        return None;
    }
    let delta = i64::from(current) - i64::from(previous);
    if delta == 0 || delta % WORD_BYTES as i64 != 0 {
        return None;
    }
    let emitted = heads.iter().enumerate().filter_map(|(word, &head)| {
        head.then(|| u32::try_from(word * WORD_BYTES).ok()).flatten()
    }).collect::<Vec<_>>();
    let pairs = |skip| {
        original.iter().copied().filter(move |&old| Some(old) != skip)
            .zip(emitted.iter().copied())
    };
    let matches = |skip| {
        pairs(skip).try_fold(0, |previous, (old, new)| {
            let displacement = (i64::from(new) - i64::from(old)) * delta.signum();
            (previous..=delta.abs()).contains(&displacement).then_some(displacement)
        }) == Some(delta.abs())
    };
    let skip = if extra == 0 {
        if !matches(None) {
            return None;
        }
        None
    } else {
        let mut removed = original.iter().copied().skip(1).filter(|&old| matches(Some(old)));
        let only = removed.next()?;
        if removed.next().is_some() {
            return None;
        }
        Some(only)
    };
    let mapped = pairs(skip).collect::<Vec<_>>();
    layout.iter().copied().filter(|&old| Some(old) != skip).map(|old| {
        let position = mapped.binary_search_by_key(&old, |&(saved, _)| saved).ok()?;
        Some(mapped[position].1)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::{BodyBoundary, apply, apply_with_body, relocate_suffix};
    use crate::isa::aarch64::inst::Inst;
    use crate::machinst::{MachBuffer, VCodeConstants};
    use alloc::vec::Vec;
    use cranelift_control::ControlPlane;

    #[test]
    fn saved_order_can_omit_one_head_removed_by_final_emission() {
        let old = [0, 20, 8, 12];
        let heads = |middle| {
            let mut heads = [false; 8];
            for word in [0, middle, 6] {
                heads[word] = true;
            }
            heads
        };
        assert_eq!(relocate_suffix(&old, &heads(2), 28, 32), Some(vec![0, 24, 8]));
        // With a different head, two old blocks can plausibly be the one
        // that disappeared. The profile must not choose between them.
        assert_eq!(relocate_suffix(&old, &heads(3), 28, 32), None);
    }

    #[test]
    fn saved_order_maps_multiple_changed_block_extents_without_guessing() {
        let mut heads = [false; 10];
        for word in [0, 3, 6, 8] {
            heads[word] = true;
        }
        assert_eq!(relocate_suffix(&[0, 24, 8, 16], &heads, 32, 40), Some(vec![0, 32, 12, 24]));
        heads[6] = false;
        heads[4] = true;
        assert_eq!(relocate_suffix(&[0, 24, 8, 16], &heads, 32, 40), None);
    }

    #[test]
    fn preserves_alignment_of_an_eight_byte_literal_pool_after_reordering() {
        let mut buffer = MachBuffer::<Inst>::new();
        let nop = 0xd503_201f;
        let ret = 0xd65f_03c0;
        let literal = [0x89ab_cdef, 0x0123_4567];
        for word in [
            0x5800_0140,
            0x1400_0003,
            0xd280_0000,
            ret,
            ret,
            nop,
            nop,
            nop,
            nop,
            nop,
        ]
        .into_iter()
        .chain(literal)
        {
            buffer.put4(word);
        }
        let mut buffer = buffer.finish(&VCodeConstants::default(), &mut ControlPlane::default());
        apply(&mut buffer, &[0, 16, 8], Some(40), true).unwrap();
        let expected = [0x5800_00c0, ret, 0xd280_0000, ret, nop, nop]
            .into_iter()
            .chain(literal)
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>();
        assert_eq!(buffer.data(), expected);
    }

    #[test]
    fn hot_loop_backedge_bypasses_empty_jump_block() {
        let mut buffer = MachBuffer::<Inst>::new();
        let instructions = [0x1100_0400, 0x5400_0040, 0x17ff_fffe, 0xd65f_03c0];
        for word in instructions {
            buffer.put4(word);
        }
        let mut buffer = buffer.finish(&VCodeConstants::default(), &mut ControlPlane::default());
        // Place the return next to the conditional. The continuing edge
        // points directly to the loop header and the return falls through.
        apply(&mut buffer, &[0, 12, 8], None, true).unwrap();
        let expected: Vec<_> = [instructions[0], 0x54ff_ffe1, instructions[3]]
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect();
        assert_eq!(buffer.data(), expected);
    }

    #[test]
    fn emitted_literal_start_requires_the_complete_original_block_order() {
        let mut buffer = MachBuffer::<Inst>::new();
        let ret = 0xd65f_03c0;
        for word in [
            0x5800_0140,
            0x1400_0003,
            0xd280_0000,
            ret,
            ret,
            0,
            0,
            0,
            0,
            0,
            0x89ab_cdef,
            0x0123_4567,
        ] {
            buffer.put4(word);
        }
        let mut buffer = buffer.finish(&VCodeConstants::default(), &mut ControlPlane::default());
        let original = buffer.data().to_vec();
        assert!(apply(&mut buffer, &[0, 16, 8], Some(8), true).is_err());
        let body = BodyBoundary {
            end: 20,
            previous_literal: None,
        };
        assert!(apply_with_body(&mut buffer, &[0, 12, 8], Some(40), Some(body), true).is_err());
        assert_eq!(buffer.data(), original);
        let invalid = BodyBoundary {
            previous_literal: Some(32),
            ..body
        };
        assert!(apply_with_body(&mut buffer, &[0, 12, 8], Some(40), Some(invalid), true).is_err());
        assert_eq!(buffer.data(), original);
        let shifted = BodyBoundary {
            previous_literal: Some(36),
            ..body
        };
        apply_with_body(&mut buffer, &[0, 12, 8], Some(40), Some(shifted), true).unwrap();
        assert_eq!(&buffer.data()[buffer.data().len() - 8..], &original[40..]);
    }

    #[test]
    fn unconditional_cycle_keeps_its_behavior() {
        let mut buffer = MachBuffer::<Inst>::new();
        for word in [0x1400_0001, 0x1400_0001, 0x17ff_ffff] {
            buffer.put4(word);
        }
        let mut buffer = buffer.finish(&VCodeConstants::default(), &mut ControlPlane::default());
        apply(&mut buffer, &[0, 4, 8], None, true).unwrap();
        assert_eq!(buffer.data(), 0x1400_0000u32.to_le_bytes());
    }
}
