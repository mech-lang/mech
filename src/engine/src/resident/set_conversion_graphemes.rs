//! Materialize a String set directly from the String generator's graphemes.
use super::super::budget::{self, PreparedKernel, ResidentBudgetMeter};
use super::super::text_ops::{ScalarTextPlan, copy_text, joined_unicode_text};
use crate::intrinsics::text_graphemes::is_ascii_without_crlf;
use mech_core::snapshot::{
    CanonicalKeyValue, SnapshotCanonicalizationBudget, SnapshotValidationContext, ValueFootprint,
    heap_sort_set_keys,
};
use mech_core::*;
use std::sync::Arc;

pub(crate) fn supports_grapheme_set_target(target: &Schema) -> bool {
    let SchemaBody::Set {
        element,
        cardinality,
    } = target.body()
    else {
        return false;
    };
    element.as_ref() == &SchemaBody::String
        && match (cardinality, target.dimension_parameters()) {
            (CardinalitySpec::Dynamic { upper_bound: None }, []) => true,
            (CardinalitySpec::Exact(DimensionExpr::Parameter(id)), [parameter]) => {
                id.get() == 0
                    && parameter.lifetime() == DimensionLifetime::Turn
                    && parameter.lower_bound() == &DimensionExpr::Constant(0)
                    && parameter.upper_bound().is_none()
            }
            _ => false,
        }
}

struct TextSetSource {
    text: ScalarTextPlan,
    joined: bool,
}

pub(super) fn bind(
    request: &ResidentKernelBindRequest<'_>,
    target: &Schema,
    joined: bool,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    let source = ScalarTextPlan::bind(request, &request.inputs[0])?;
    let output = &request.output;
    if !supports_grapheme_set_target(target)
        || output.kind != ResidentValueKind::Snapshot
        || output.shape != ResidentShape::SCALAR
        || output.schema_key != target.key()
    {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    target
        .instantiate_shape(output.shape_instance.parameter_values().into())
        .map_err(|_| ResidentKernelBindError::UnsupportedLayout)?;
    Ok(BoundResidentKernel::new(execute, Box::new([]))
        .with_retained_state(Arc::new(TextSetSource { text: source, joined }))
        .with_snapshot_schemas(request.schemas.clone())
        .with_snapshot_output(ResidentSnapshotOutput {
            schema: output.schema_id,
            schema_key: output.schema_key,
            shape: output.shape_instance.clone(),
            exact_cardinality: None,
            maximum_cardinality: None,
        })
        .with_work_accounting(ResidentKernelWorkAccounting::RuntimeMetered))
}

struct ScanCost {
    compute: u64,
    comparison: u64,
    scratch: u64,
}

impl ScanCost {
    fn admit(&self) -> Result<(), ResidentKernelError> {
        PreparedKernel::new(
            (),
            budget::resident_cost! {
                compute_work: self.compute, comparison_work: self.comparison,
                temporary_bytes: self.scratch, ..budget::KernelCostEstimate::default()
            },
        )
        .admit()?
        .into_plan();
        Ok(())
    }
}

fn execute(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    use budget::{checked_cost_product as mul, checked_cost_sum as sum};
    let _work_scope = budget::ControlWorkScopeGuard::enter();
    let source = kernel.retained_state::<TextSetSource>().ok_or(ResidentKernelError::InvalidInput)?;
    let text = source.text.text(inputs.get(0).ok_or(ResidentKernelError::InvalidInput)?)?;
    let ResidentValueMut::Snapshot([target]) = output else {
        return Err(ResidentKernelError::InvalidOutput);
    };

    let bytes = budget::checked_u64(text.len())?;
    let mut cost = ScanCost {
        compute: sum(&[mul(&[bytes, if source.joined { 8 } else { 4 }])?, 256])?,
        comparison: 0,
        scratch: 256, // ASCII membership, including the optional packed flags.
    };
    cost.admit()?;
    let one_byte_keys = if source.joined { text.is_ascii() } else { is_ascii_without_crlf(text) };
    if one_byte_keys {
        let seen = ascii_presence(text, source.joined);
        const ASCII: [u8; 128] = {
            let mut bytes = [0; 128];
            let mut index = 0;
            while index < bytes.len() {
                bytes[index] = index as u8;
                index += 1;
            }
            bytes
        };
        let keys = ASCII.iter().zip(seen).filter_map(|(byte, present)| {
            present.then(|| {
                core::str::from_utf8(core::slice::from_ref(byte)).expect("single ASCII byte")
            })
        });
        return publish(kernel, target, keys, cost);
    }

    let normalized = if source.joined {
        joined_unicode_text(text)?
    } else {
        std::borrow::Cow::Borrowed(text)
    };
    let normalized_capacity = match &normalized {
        std::borrow::Cow::Owned(joined) => budget::checked_u64(joined.capacity())?,
        std::borrow::Cow::Borrowed(_) => 0,
    };
    let text = normalized.as_ref();

    // Fund segmentation before inspecting variable-width graphemes. Only the
    // fallback sorts, and it sorts borrowed spans without copying key bytes.
    let unicode_scan = mul(&[bytes, 64])?;
    cost.compute = sum(&[cost.compute, unicode_scan])?;
    cost.admit()?;
    let (count, longest) = grapheme::Graphemes::from_usvs(text)
        .iter()
        .fold((0usize, 0usize), |(count, longest), item| {
            (count + 1, longest.max(item.as_str().len()))
        });
    let (comparison, _) = conversion_sort_comparison_units(
        &SchemaBody::String,
        &SchemaBody::String,
        count,
        budget::checked_u64(longest)?,
    )
    .ok_or(ResidentKernelError::InvalidShape)?;
    cost.comparison = comparison;
    let count_units = budget::checked_u64(count)?;
    cost.compute = sum(&[
        cost.compute,
        unicode_scan,
        comparison,
        mul(&[count_units, 32])?,
    ])?;
    cost.scratch = sum(&[
        normalized_capacity,
        mul(&[count_units, core::mem::size_of::<&str>() as u64])?,
    ])?;
    cost.admit()?;

    let mut keys = Vec::new();
    keys.try_reserve_exact(count)
        .map_err(|_| ResidentKernelError::InvalidShape)?;
    keys.extend(
        grapheme::Graphemes::from_usvs(text)
            .iter()
            .map(|item| item.as_str()),
    );
    heap_sort_set_keys(&mut keys, |left, right| {
        Ok::<_, ResidentKernelError>(left < right)
    })?;
    keys.dedup();
    publish(kernel, target, keys.iter().copied(), cost)
}

/// The caller proves that all bytes are ASCII and admits the complete scan.
/// Joining discards the same terminators as the ordinary line iterator.
fn ascii_presence(text: &str, joined: bool) -> [bool; 128] {
    let mut keys = [false; 128];
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    let mut wide = [0u8; 16];
    let mut record = |bytes: &[u8]| {
        #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
        if bytes.len() >= 64 {
            record_wide_ascii(&mut wide, bytes);
            return;
        }
        for &byte in bytes {
            keys[usize::from(byte)] = true;
        }
    };
    if joined {
        for line in text.lines() {
            record(line.as_bytes());
        }
    } else {
        record(text.as_bytes());
    }

    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    {
        let mut bits = u128::from_le_bytes(wide);
        while bits != 0 {
            keys[bits.trailing_zeros() as usize] = true;
            bits &= bits - 1;
        }
    }
    keys
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
fn record_wide_ascii(groups: &mut [u8; 16], bytes: &[u8]) {
    use core::arch::aarch64::*;

    fn record_missing(groups: &mut [u8; 16], bytes: &[u8]) {
        for &byte in bytes {
            groups[usize::from(byte >> 3)] |= 1 << (byte & 7);
        }
    }

    let (blocks, tail) = bytes.as_chunks::<64>();
    let (tail_words, partial) = tail.as_chunks::<16>();
    // An overlapping last word still contributes precisely the same keys.
    let last_word = (!partial.is_empty()).then(|| {
        bytes.last_chunk::<16>().expect("wide ASCII input has a full word")
    });
    // SAFETY: NEON is enabled. Every load is wholly contained in a full
    // block, a full tail word, or the final 16 bytes of the original slice.
    unsafe {
        let mut known = vld1q_u8(groups.as_ptr());
        let low_three = vdupq_n_u8(7);
        let one = vdupq_n_u8(1);
        let unseen = |known, word| {
            let seen = vqtbl1q_u8(known, vshrq_n_u8::<3>(word));
            let bit = vshlq_u8(one, vreinterpretq_s8_u8(vandq_u8(word, low_three)));
            vbicq_u8(bit, seen)
        };
        for block in blocks {
            let ptr = block.as_ptr();
            let a = unseen(known, vld1q_u8(ptr));
            let b = unseen(known, vld1q_u8(ptr.add(16)));
            let c = unseen(known, vld1q_u8(ptr.add(32)));
            let d = unseen(known, vld1q_u8(ptr.add(48)));
            if vmaxvq_u8(vorrq_u8(vorrq_u8(a, b), vorrq_u8(c, d))) != 0 {
                record_missing(groups, block);
                known = vld1q_u8(groups.as_ptr());
            }
        }
        for word in tail_words.iter().chain(last_word) {
            if vmaxvq_u8(unseen(known, vld1q_u8(word.as_ptr()))) != 0 {
                record_missing(groups, word);
                known = vld1q_u8(groups.as_ptr());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ascii_presence;

    fn reference(text: &str, joined: bool) -> [bool; 128] {
        let mut seen = [false; 128];
        let joined_text;
        let text = if joined {
            joined_text = text.lines().collect::<String>();
            joined_text.as_str()
        } else {
            text
        };
        for byte in text.bytes() {
            seen[usize::from(byte)] = true;
        }
        seen
    }

    #[test]
    fn ascii_presence_preserves_unknown_tail_bytes_and_line_terminators() {
        for width in 0..=160 {
            let line = "r".repeat(width);
            for suffix in ["", "o", "\r", "\r\n", "\r\r\n", "\n b", "\n\0"] {
                let text = "@\r\n".to_owned() + &line + suffix + &line + "y";
                for joined in [false, true] {
                    assert_eq!(ascii_presence(&text, joined), reference(&text, joined));
                }
            }
        }

        let every_byte = String::from_utf8((0..128).collect()).unwrap();
        let text = "r".repeat(65) + &every_byte + &"x".repeat(105);
        for joined in [false, true] {
            assert_eq!(ascii_presence(&text, joined), reference(&text, joined));
        }
    }
}

fn publish<'a>(
    kernel: &BoundResidentKernel,
    target: &mut Option<Value>,
    keys: impl Iterator<Item = &'a str> + Clone,
    scan: ScanCost,
) -> Result<bool, ResidentKernelError> {
    use budget::{checked_cost_product as mul, checked_cost_sum as sum};
    let metadata = kernel
        .snapshot_output()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let schemas = kernel
        .shared_snapshot_schemas()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let schema = schemas
        .get(metadata.schema)
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let parameters = schema.dimension_parameters().len();
    let (count, payload) = keys
        .clone()
        .try_fold((0u64, 0u64), |(count, payload), key| {
            Ok((
                sum(&[count, 1])?,
                sum(&[payload, budget::checked_u64(key.len())?])?,
            ))
        })?;
    let nodes = sum(&[count, 1])?;
    let prospective = budget::projected_canonical_value_footprint(
        ValueFootprint {
            encoded_bytes: sum(&[payload, mul(&[nodes, 8])?])?,
            retained_bytes: sum(&[
                payload,
                mul(&[nodes, core::mem::size_of::<ValueData>() as u64])?,
                mul(&[count, core::mem::size_of::<CanonicalKeyValue>() as u64])?,
            ])?,
            node_count: nodes,
        },
        parameters,
    )?;
    let mut meter = ResidentBudgetMeter::default();
    let equality = if let Some(previous) = target.as_ref() {
        let old = budget::published_canonical_footprint(&mut meter, previous, schemas)?;
        budget::projected_language_equality_work(
            schemas,
            previous,
            old,
            metadata.schema,
            parameters,
            prospective,
        )?
    } else {
        0
    };
    let measured = meter.estimate();
    // Sorted distinct keys take the ordinary finalizer's append path. Each
    // key can participate in two adjacent comparisons.
    let canonical_work = mul(&[prospective.encoded_bytes, 4])?;
    let shape_scratch = schema
        .clone_allocation_bound_bytes()
        .ok_or(ResidentKernelError::InvalidShape)?;
    let shape_scratch = sum(&[256, mul(&[shape_scratch, 4])?])?;
    let draft_bytes = mul(&[count, core::mem::size_of::<ValueDataDraft>() as u64])?;
    let compute = sum(&[
        scan.compute,
        measured.compute_work(),
        equality,
        canonical_work,
        mul(&[payload, 8])?,
        mul(&[nodes, 64])?,
        shape_scratch,
    ])?;
    let comparison = sum(&[
        scan.comparison,
        measured.comparison_work(),
        equality,
        canonical_work,
    ])?;
    PreparedKernel::new((), budget::resident_cost! {
        comparison_work: comparison, compute_work: compute, output_elements: count,
        output_bytes: prospective.retained_bytes,
        temporary_bytes: sum(&[prospective.retained_bytes, shape_scratch, draft_bytes, scan.scratch])?,
        cloned_bytes: mul(&[payload, 2])?, retained_nodes: mul(&[prospective.node_count, 2])?,
        ..budget::KernelCostEstimate::default()
    })
    .admit()?
    .into_plan();

    let extent = [count];
    let shape = shape_for_resolved_extents(schema, &extent[..parameters])
        .map_err(|_| ResidentKernelError::InvalidShape)?;
    let count = usize::try_from(count).map_err(|_| ResidentKernelError::InvalidShape)?;
    let mut drafts = Vec::new();
    drafts
        .try_reserve_exact(count)
        .map_err(|_| ResidentKernelError::InvalidShape)?;
    for key in keys {
        drafts.push(ValueDataDraft::String(copy_text(key)?));
    }
    let canonical = SnapshotCanonicalizationBudget::new(canonical_work);
    let context = SnapshotValidationContext::with_shared_schemas(
        kernel
            .shared_snapshot_schemas()
            .ok_or(ResidentKernelError::InvalidOutput)?,
    )
    .with_canonicalization_budget(&canonical);
    let next = ValueDraft {
        schema: metadata.schema,
        shape_values: shape.parameter_values().into(),
        data: ValueDataDraft::Set(drafts.into_boxed_slice()),
    }
    .finalize(&context)
    .map_err(|_| ResidentKernelError::InvalidOutput)?;
    let changed = match target.as_ref() {
        Some(previous) => !previous
            .snapshot_eq(schemas, &next, schemas)
            .map_err(|_| ResidentKernelError::InvalidOutput)?,
        None => true,
    };
    *target = Some(next);
    Ok(changed)
}
