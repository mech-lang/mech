//! Complete-use applicability for a private map/keys view. These facts grant no
//! runtime authority: a selected Engine loan must still pin/admit the snapshot.
use super::matrix_map_keys;
use mech_engine::native_artifact::{
    NativeBufferFrameOperation as Frame, NativeBufferFrames, NativeCollectionPrimitive as P,
    NativeIterationAction as A, NativeMatchValue, NativeProgramFacts as Facts,
    NativeProgramReadRole as Read,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct PrivateFrameUse {
    pub pack: usize,
    pub output: NativeMatchValue,
    pub field: usize,
    pub retires_snapshot_handle: bool,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct Region {
    pub producer: usize,
    pub snapshot: NativeMatchValue,
    /// The original result and the selected, cell-preserving opening
    /// (if any) have separate logical homes and checked visits.
    pub original: NativeMatchValue,
    pub opening: Option<usize>,
    pub output: NativeMatchValue,
    pub lengths: Vec<usize>,
    pub cells: Vec<usize>,
    pub private_frames: Vec<PrivateFrameUse>,
}
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(in crate::native_artifact) struct Layout {
    pub regions: Vec<Region>,
}
impl Layout {
    pub fn producer(&self, site: usize) -> Option<&Region> {
        self.regions.iter().find(|r| r.producer == site)
    }
    pub fn opening(&self, site: usize) -> Option<&Region> {
        self.regions.iter().find(|r| r.opening == Some(site))
    }
    pub fn length(&self, site: usize) -> Option<&Region> {
        self.regions.iter().find(|r| r.lengths.contains(&site))
    }
    pub fn frame(&self, site: usize) -> Option<(&Region, &PrivateFrameUse)> {
        self.regions.iter().find_map(|r| {
            r.private_frames
                .iter()
                .find(|f| f.pack == site)
                .map(|f| (r, f))
        })
    }
    /// The caller must first validate the plan. Every use is freshly derived;
    /// there are no serialized frame paths, pointers or snapshot identities.
    pub fn derive(
        facts: &Facts<'_>,
        frames: &NativeBufferFrames,
        cells: &matrix_map_keys::Layout,
    ) -> Result<Self, &'static str> {
        let plan = facts.plan();
        if cells.regions.is_empty() || plan.blocks().len() > 16_384 {
            return Ok(Self::default());
        }
        let mut layout = Self::default();
        for (producer, block) in plan.blocks().iter().enumerate() {
            let A::LibraryCall {
                template,
                operands,
                output,
            } = block.action()
            else {
                continue;
            };
            if template.primitive() != P::StringMapKeys || operands.len() != 1 {
                continue;
            }
            let snapshot = operands[0];
            let [definition] = facts.definition_sites(output.get())? else {
                continue;
            };
            if definition.site() != Some(producer as u32)
                || plan.activation_boundary() == Some(producer as u32)
            {
                continue;
            }
            let mut region = Region {
                producer,
                snapshot,
                original: *output,
                opening: None,
                output: *output,
                lengths: Vec::new(),
                cells: Vec::new(),
                private_frames: Vec::new(),
            };
            let mut supported = true;
            // A live length can still read the original row. Only the
            // selected conversion may change the home used by the key
            // consumer. A second writer or a constrained target declines.
            for role in facts.read_roles(*output)? {
                if let Read::Action(site) = *role
                    && matches!(plan.blocks()[site as usize].action(), A::LibraryCall { .. })
                    && let Some((source, target)) = plan.array_copy(site as usize)
                    && source == *output
                {
                    if region.opening.is_some()
                        || !matches!(facts.definition_sites(target.get())?, [d] if d.site() == Some(site))
                        || !facts.strictly_dominates(producer as u32, site)?
                    {
                        supported = false;
                        break;
                    }
                    region.opening = Some(site as usize);
                    region.output = target;
                }
            }
            if !supported {
                continue;
            }
            let homes = [Some(region.original), region.opening.map(|_| region.output)];
            for home in homes.into_iter().flatten() {
                for role in facts.read_roles(home)? {
                    let Read::Action(site) = role else {
                        supported = false;
                        break;
                    };
                    let site = *site as usize;
                    if plan.activation_boundary() == Some(site as u32) {
                        supported = false;
                        break;
                    }
                    if let A::LibraryCall {
                        template, operands, ..
                    } = plan.blocks()[site].action()
                        && template.primitive() == P::SequenceLength
                        && operands.as_ref() == [home]
                    {
                        region.lengths.push(site);
                        continue;
                    }
                    if home != region.output {
                        if region.opening == Some(site) {
                            continue;
                        }
                        supported = false;
                        break;
                    }
                    if cells
                        .producer(site)
                        .is_some_and(|(_, cell)| cell.source == home)
                    {
                        region.cells.push(site);
                        continue;
                    }
                    let Some(action) = frames.action(site) else {
                        supported = false;
                        break;
                    };
                    let Frame::Pack { output: frame } = action.operation() else {
                        supported = false;
                        break;
                    };
                    let A::LibraryCall { operands, .. } = plan.blocks()[site].action() else {
                        supported = false;
                        break;
                    };
                    let fields = operands
                        .iter()
                        .enumerate()
                        .filter(|(_, value)| **value == home)
                        .map(|(ordinal, _)| ordinal)
                        .collect::<Vec<_>>();
                    let [field] = fields.as_slice() else {
                        supported = false;
                        break;
                    };
                    let [definition] = facts.definition_sites(frame.get())? else {
                        supported = false;
                        break;
                    };
                    if definition.site() != Some(site as u32) {
                        supported = false;
                        break;
                    }
                    // The only supported frame uses project OTHER fields. The
                    // logical borrowed field still participates in pack shape and
                    // footprint admission; it is never physically read or escaped.
                    for role in facts.read_roles(*frame)? {
                        let Read::Action(reader) = role else {
                            supported = false;
                            break;
                        };
                        if !matches!(frames.action(*reader as usize).map(|a| a.operation()),
                        Some(Frame::Project { source, ordinal, .. }) if source == frame && ordinal != field)
                        {
                            supported = false;
                            break;
                        }
                    }
                    if !supported {
                        break;
                    }
                    region.private_frames.push(PrivateFrameUse {
                        pack: site,
                        output: *frame,
                        field: *field,
                        retires_snapshot_handle: action.retire().contains(&snapshot),
                    });
                }
                if !supported {
                    break;
                }
            }
            if supported && region.cells.len() == 1 {
                layout.regions.push(region);
            }
        }
        Ok(layout)
    }
}

#[cfg(all(test, feature = "canonical-native-program"))]
mod tests {
    use super::*;
    use crate::native_artifact::program::prepare::matrix_map_keys::tests::{artifact, source};
    fn derive(source: &str) -> Layout {
        let artifact = artifact(source);
        let plan = mech_engine::native_artifact::lower_native_program_artifact(
            &artifact,
            &mech_stdlib::source_catalog(),
        )
        .unwrap();
        plan.validate_current_visits().unwrap();
        let facts = plan.facts();
        let (frames, owners) = facts.buffer_frame_owner_layouts().unwrap();
        let cells = matrix_map_keys::Layout::derive(&facts, Some(&owners)).unwrap();
        Layout::derive(&facts, &frames, &cells).unwrap()
    }
    #[test]
    fn borrowed_map_keys_prove_dead_private_frame_field_and_refuse_escapes() {
        let original = source("at + 1u64", "at", "at + 1u64", "histogram");
        let layout = derive(&original);
        assert_eq!(layout.regions.len(), 1, "{layout:?}");
        assert!(!layout.regions[0].private_frames.is_empty(), "{layout:?}");
        // A top-level public tuple can already lower without the separate
        // dynamic-to-exact Map-cardinality return conversion. The otherwise
        // identical nonescaping source must qualify, so rejection below
        // exercises complete uses, not an unrelated eligibility miss.
        let declarations = original.split("\nbuild(").next().unwrap();
        let top = format!(
            "{declarations}\nwords := tags<[string]>\nfirst := sequence/length(words)\nhistogram := map/histogram(words)\nkeys := map/keys(histogram)\nend := sequence/length(keys)\nindex := renumber(keys,first,end,histogram)\nindex\n"
        );
        let positive = derive(&top);
        assert_eq!(positive.regions.len(), 1, "{positive:?}");
        let escaping = top.strip_suffix("index\n").unwrap().to_owned() + "(index,keys)\n";
        assert!(derive(&escaping).regions.is_empty());
    }
    #[test]
    #[ignore = "requires retained benchmark source explicitly supplied by caller"]
    fn borrowed_map_keys_actual_source_pins_snapshot_across_original_handle_retirement() {
        let source =
            crate::native_artifact::program::prepare::matrix_map_keys::tests::retained_source(
                "MECH_MATRIX_KEY_BENCH_SOURCE",
            );
        let layout = derive(&source);
        assert_eq!(layout.regions.len(), 3);
        for (r, (producer, snapshot, original, output, cell)) in layout.regions.iter().zip([
            (39, 57, 58, 60, 63),
            (3474, 2194, 2195, 2197, 3498),
            (4134, 2571, 2572, 2574, 4158),
        ]) {
            assert_eq!(
                (
                    r.producer,
                    r.snapshot.get(),
                    r.original.get(),
                    r.output.get()
                ),
                (producer, snapshot, original, output)
            );
            assert_eq!(r.cells, [cell]);
            assert_eq!(r.lengths, [producer + 1]);
            assert_eq!(r.opening, Some(producer + 2));
            assert!(
                r.private_frames
                    .iter()
                    .any(|f| f.pack == producer + 3 && f.field == 0)
            );
        }
        assert!(layout.regions[0].private_frames[0].retires_snapshot_handle);
        println!("{layout:?}");
    }
}
