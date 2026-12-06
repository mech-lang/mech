//! Prove the paired-coordinate count before replacing the two collections.
use super::{
    A, CountKeyKind, Cursor, Facts, NativeCollectionResult, NativeCollectionSource, Op, P, Plan,
    Read, SchemaBody, V, ValueData, after, grid_height, length_site, u64_body,
    unrestricted_row,
};
use crate::{ComprehensionKind, native_artifact::NativeProgramProducerRole as Producer};

/// Describes the exact materialized coordinate source and the single-consumer
/// square count. All inputs and operations were matched on the typed CFG.
pub struct NativeRotatedSquareCount {
    coordinates: u32,
    rows: V,
    keys: V,
    needle: u8,
    elided_height: Option<u32>,
    length: u32,
}

struct Coordinates {
    rows: V,
    height: V,
    radix: V,
    needle: V,
    height_site: Option<u32>,
    height_uses: [u32; 2],
}

fn packed_coordinates(plan: &Plan, facts: &Facts<'_>, id: u32) -> Option<Coordinates> {
    let c = plan.collections().get(id as usize)?;
    let &[row_loop, col_loop] = c.generators() else {
        return None;
    };
    if c.kind() != ComprehensionKind::Matrix
        || c.parent().is_some()
        || c.parent_collection().is_some()
        || !matches!(c.result(), NativeCollectionResult::Materialized)
        || !unrestricted_row(
            plan.values()[c.output().get() as usize].definition(),
            CountKeyKind::U64,
        )
    {
        return None;
    }
    let mut path = Cursor {
        plan,
        at: after(plan, c.begin())?,
    };
    let (rows, height, height_site) = grid_height(&mut path, facts)?;
    let limit_site = path.at;
    let limit = path.increment(height)?;
    let (row, row_latch) = path.range(row_loop, id, None, (None, limit), c.finish())?;
    let row_guard = path.at;
    path.within(row, height, row_latch)?;
    let line = path.library(P::MatrixScalarAccess, &SchemaBody::String, &[rows, row])?;
    let width = path.library(P::SequenceLength, &u64_body(), &[line])?;
    let limit = path.increment(width)?;
    let (col, latch) = path.range(col_loop, id, Some(row_loop), (None, limit), row_latch)?;
    path.within(col, width, latch)?;
    let needle = path.corner(line, col, latch)?;
    let constant = plan
        .constants()
        .iter()
        .find(|constant| matches!(constant.constant().data(), ValueData::U64(4_294_967_296)))?;
    let radix = constant.value();
    let high = path.scalar(Op::U64Mul, &[row, radix])?;
    let key = path.scalar(Op::U64Add, &[high, col])?;
    if path.at != c.push()
        || !matches!(path.block()?.action(), A::CollectionPush { collection, value }
                     if *collection == id && *value == key)
        || after(plan, path.at)? != latch
    {
        return None;
    }
    Some(Coordinates {
        rows,
        height,
        radix,
        needle,
        height_site,
        height_uses: [limit_site, row_guard],
    })
}

impl NativeRotatedSquareCount {
    pub fn coordinates(&self) -> u32 {
        self.coordinates
    }
    pub fn rows(&self) -> V {
        self.rows
    }
    pub fn keys(&self) -> V {
        self.keys
    }
    pub fn needle(&self) -> u8 {
        self.needle
    }
    pub fn elided_height(&self) -> Option<u32> {
        self.elided_height
    }
    pub(crate) fn length(&self) -> u32 {
        self.length
    }

    /// Cheap source-independent screen before constructing the full typed plan.
    pub fn has_candidate(artifact: &crate::ProgramArtifact) -> bool {
        use crate::{
            BindingDeclaration, ComprehensionStep, ComprehensionValue, ExecutableNodeBody,
        };
        artifact.nodes().iter().any(|node| {
            let ExecutableNodeBody::Comprehension(control) = &node.body else {
                return false;
            };
            if control.steps.len() < 18 {
                return false;
            }
            let mut inputs = control.steps.iter().filter_map(|step| match step {
                ComprehensionStep::Generator {
                    source: ComprehensionValue::Input(i),
                    ..
                } => Some(*i),
                _ => None,
            });
            let (Some(a), Some(b), None) = (inputs.next(), inputs.next(), inputs.next()) else {
                return false;
            };
            let source = |i| match artifact
                .bindings()
                .get(node.input_bindings.start as usize + usize::from(i))
            {
                Some(BindingDeclaration::Input { source, .. }) => Some(*source),
                _ => None,
            };
            source(a).is_some_and(|value| source(b) == Some(value))
        })
    }

    pub fn prove(plan: &Plan, facts: &Facts<'_>, id: u32) -> Option<Self> {
        let c = plan.collections().get(id as usize)?;
        let &[first, second] = c.generators() else {
            return None;
        };
        if c.kind() != ComprehensionKind::Matrix
            || c.parent().is_some()
            || c.parent_collection().is_some()
            || !matches!(c.result(), NativeCollectionResult::Materialized)
            || !unrestricted_row(
                plan.values()[c.output().get() as usize].definition(),
                CountKeyKind::U64,
            )
        {
            return None;
        }
        let length = length_site(plan, facts, c.output())?;
        let mut path = Cursor {
            plan,
            at: after(plan, c.begin())?,
        };
        let outer = path.collection_loop(first, id, None)?;
        let &NativeCollectionSource::Value(keys) = outer.source() else {
            return None;
        };
        let mut definitions = facts
            .definition_sites(keys.get())
            .ok()?
            .iter()
            .filter(|definition| definition.role() != Producer::CollectionBuilder);
        let definition = definitions.next()?;
        if definition.role() != Producer::MaterializedCollection || definitions.next().is_some() {
            return None;
        }
        let A::CollectionFinish { collection: source } =
            plan.blocks().get(definition.site()? as usize)?.action()
        else {
            return None;
        };
        let source = *source;
        if source == id {
            return None;
        }
        let roles = facts.read_roles(keys).ok()?;
        if roles.len() != 2
            || !roles.contains(&Read::CollectionSource(first))
            || !roles.contains(&Read::CollectionSource(second))
        {
            return None;
        }
        let coords = packed_coordinates(plan, facts, source)?;
        let (a, outer_latch) = path.enter(first, outer, c.finish())?;
        let a_row = path.scalar(Op::U64Div, &[a, coords.radix])?;
        let a_col = path.scalar(Op::U64Rem, &[a, coords.radix])?;
        let inner = path.collection_loop(second, id, Some(first))?;
        if !matches!(inner.source(), NativeCollectionSource::Value(other) if *other == keys) {
            return None;
        }
        let (b, latch) = path.enter(second, inner, outer_latch)?;
        let b_row = path.scalar(Op::U64Div, &[b, coords.radix])?;
        let b_col = path.scalar(Op::U64Rem, &[b, coords.radix])?;
        path.compare(Op::U64Gt, b_col, a_col, latch)?;
        path.compare(Op::U64Ge, b_row, a_row, latch)?;
        let dx = path.scalar(Op::U64Sub, &[b_col, a_col])?;
        let dy = path.scalar(Op::U64Sub, &[b_row, a_row])?;
        path.compare(Op::U64Lt, dy, a_col, latch)?;
        let d_row = path.scalar(Op::U64Add, &[b_row, dx])?;
        let height_use = path.at;
        path.within(d_row, coords.height, latch)?;
        let c_row = path.scalar(Op::U64Add, &[a_row, dx])?;
        let c_line = path.library(
            P::MatrixScalarAccess,
            &SchemaBody::String,
            &[coords.rows, c_row],
        )?;
        let d_line = path.library(
            P::MatrixScalarAccess,
            &SchemaBody::String,
            &[coords.rows, d_row],
        )?;
        let c_col = path.scalar(Op::U64Sub, &[a_col, dy])?;
        let d_col = path.scalar(Op::U64Sub, &[b_col, dy])?;
        for (line, col) in [(c_line, c_col), (d_line, d_col)] {
            let width = path.library(P::SequenceLength, &u64_body(), &[line])?;
            path.within(col, width, latch)?;
        }
        if path.corner(c_line, c_col, latch)? != coords.needle
            || path.corner(d_line, d_col, latch)? != coords.needle
            || path.at != c.push()
            || !matches!(path.block()?.action(), A::CollectionPush { collection, value }
                     if *collection == id && *value == a)
            || after(plan, path.at)? != latch
        {
            return None;
        }
        let constant = plan
            .constants()
            .iter()
            .find(|constant| constant.value() == coords.needle)?;
        let ValueData::String(text) = constant.constant().data() else {
            return None;
        };
        let &[needle] = text.as_bytes() else {
            return None;
        };
        let elided_height = coords.height_site.filter(|_| {
        facts.read_roles(coords.height).is_ok_and(|roles| {
            roles.iter().all(|role| {
                matches!(role, Read::Action(site) if *site == height_use || coords.height_uses.contains(site))
            })
        })
    });
        needle.is_ascii().then_some(Self {
            coordinates: source,
            rows: coords.rows,
            keys,
            needle,
            elided_height,
            length,
        })
    }
}
