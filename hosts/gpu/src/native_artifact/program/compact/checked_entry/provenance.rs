use super::invalid;
use crate::native_artifact::NativeCompileError;
use crate::native_artifact::program::prepare::collection_progress::CollectionProgress;
use cranelift_codegen::ir::SourceLoc;
use mech_engine::native_artifact::NativeMatchValue;
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::compact) const SITE_MASK: u32 = 0x1fff_ffff;
pub(super) const SPAN: u32 = 0x2000_0000;
pub(in crate::native_artifact::program::compact) const HEADER: u32 = 0x4000_0000;
pub(in crate::native_artifact::program::compact) const LATCH: u32 = 0x6000_0000;
pub(super) const PREFIX: u32 = 0x8000_0000;
pub(super) const SEED: u32 = 0xa000_0000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum LoopDomain {
    EmptySeededTail { constructor: u32 },
    BorrowedPrefixTail,
    MaterializedCollection { typed_width: Option<u64> },
    Production,
}
impl LoopDomain {
    fn constructor(self) -> Option<u32> {
        match self {
            Self::EmptySeededTail { constructor } => Some(constructor),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct SourceAppend {
    pub scope: Option<u32>,
    pub row: NativeMatchValue,
    pub element: NativeMatchValue,
    pub output: NativeMatchValue,
    pub width: u8,
}

#[derive(Clone, Debug)]
pub(in crate::native_artifact) struct LoopSites {
    pub(super) iteration: u32,
    pub(super) header: usize,
    pub(super) latch: usize,
    domain: LoopDomain,
    pub(super) spans: BTreeSet<u32>,
    pub(super) mutations: BTreeSet<u32>,
    pub(super) composition: Option<CompositionSites>,
    fixed: Option<FixedSites>,
    allocations: BTreeSet<u32>,
    pub(super) retirements: BTreeSet<u32>,
    pub(super) scalar_appends: BTreeSet<u32>,
    pub(super) element_appends: BTreeMap<u32, SourceAppend>,
    pub(super) direct_writables: BTreeSet<u32>,
    pub(super) reads: BTreeMap<u32, super::production_reads::SourceRead>,
    pub(super) replacements: BTreeMap<u32, super::production_reads::SourceRead>,
    pub(super) collection_reads: BTreeMap<u32, (u32, mech_engine::native_artifact::NativeMatchValue, mech_engine::native_artifact::NativeMatchValue, u8)>,
    pub(super) inactive_branches: BTreeMap<u32, (u32, u32)>,
    pub(super) collapsed_scopes: BTreeMap<u32, Option<u32>>,
}
#[derive(Clone, Debug, serde::Serialize)]
pub(super) struct FixedCycle {
    pub header: usize,
    pub latch: usize,
    pub parent: Option<u32>,
    pub visits: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregate_parent: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phase_visits: Option<Vec<u64>>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, serde::Serialize)]
pub(super) struct FixedCopy {
    pub bytes: u64,
    pub width: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span_bytes: Option<u64>,
}
impl FixedCopy {
    pub fn row(bytes: u64, width: u64) -> Self {
        Self { bytes, width, span_bytes: None }
    }
}

#[derive(Clone, Debug)]
struct FixedSites {
    cycles: BTreeMap<u32, FixedCycle>,
    copies: BTreeMap<u32, FixedCopy>,
}
#[derive(Clone, Debug)]
pub(super) struct CompositionSites {
    pub cycles: BTreeMap<u32, (usize, usize, Option<u32>)>,
    pushes: BTreeMap<u32, (usize, u64)>,
    tail: bool,
}
impl LoopSites {
    pub(super) fn bind_element_append(
        &mut self,
        actions: &[crate::native_artifact::program::compact::recipes::Recipe],
        site: u32,
        source: SourceAppend,
    ) -> Result<(), NativeCompileError> {
        use crate::native_artifact::program::compact::recipes::Recipe;
        use mech_engine::native_artifact::NativeCollectionPrimitive as Primitive;
        if !matches!(source.width, 1 | 2 | 4 | 8)
            || !matches!(actions.get(site as usize),
                Some(Recipe::Buffer { operation: Primitive::SequenceAppend, operands, output })
                    if operands.as_ref() == [source.row, source.element] && *output == source.output)
            || self.element_appends.contains_key(&site)
        {
            return Err(invalid("prepared append changed its certified row, element or result"));
        }
        self.element_appends.insert(site, source);
        self.scalar_appends.insert(site);
        Ok(())
    }

    pub(super) fn bind_collection_read(
        &mut self,
        plan: &mech_engine::native_artifact::NativeProgramArtifactPlan,
        site: u32,
        generator: u32,
        source: mech_engine::native_artifact::NativeMatchValue,
        element: mech_engine::native_artifact::NativeMatchValue,
        width: u8,
    ) -> Result<(), NativeCompileError> {
        use mech_engine::native_artifact::{NativeCollectionSource, NativeControlLoop, NativeIterationAction};
        let NativeControlLoop::Collection(cursor) = &plan.iterations()[generator as usize] else {
            return Err(invalid("production selected collection read lost its cursor"));
        };
        if !matches!(plan.blocks()[site as usize].action(), NativeIterationAction::CollectionElement { iteration } if *iteration == generator)
            || !matches!(cursor.source(), NativeCollectionSource::Value(value) if *value == source)
            || cursor.element() != Some(element)
            || !matches!(width, 1 | 2 | 4 | 8)
            || self.collection_reads.insert(site, (generator, source, element, width)).is_some()
        {
            return Err(invalid("production collection read changed its current row or cursor"));
        }
        Ok(())
    }

    pub(super) fn new(
        iteration: u32,
        header: usize,
        latch: usize,
        domain: LoopDomain,
        spans: BTreeSet<u32>,
        mutations: BTreeSet<u32>,
        blocks: usize,
    ) -> Result<Self, NativeCompileError> {
        if iteration > SITE_MASK
            || blocks.saturating_sub(1) > SITE_MASK as usize
            || domain.constructor().is_some_and(|s| s as usize >= blocks)
        {
            return Err(invalid("bounded compact provenance ID exceeds 29 bits"));
        }
        Ok(Self {
            iteration,
            header,
            latch,
            domain,
            spans,
            mutations,
            composition: None,
            fixed: None,
            allocations: BTreeSet::new(),
            retirements: BTreeSet::new(),
            scalar_appends: BTreeSet::new(),
            element_appends: BTreeMap::new(),
            direct_writables: BTreeSet::new(),
            reads: BTreeMap::new(),
            replacements: BTreeMap::new(),
            collection_reads: BTreeMap::new(),
            inactive_branches: BTreeMap::new(),
            collapsed_scopes: BTreeMap::new(),
        })
    }
    pub(super) fn composition(
        cursors: &BTreeMap<u32, (CollectionProgress, Option<u32>, u32)>,
        pushes: BTreeMap<u32, (usize, u64)>,
        blocks: usize,
    ) -> Result<Self, NativeCompileError> {
        let (&first, &(cursor, _, _)) = cursors
            .first_key_value()
            .ok_or_else(|| invalid("missing checked composition loops"))?;
        if cursors.keys().any(|&id| id > SITE_MASK) {
            return Err(invalid("bounded compact provenance ID exceeds 29 bits"));
        }
        let mut sites = Self::new(
            first,
            cursor.header as usize,
            cursor.latch as usize,
            LoopDomain::MaterializedCollection { typed_width: None },
            BTreeSet::new(),
            pushes.keys().copied().collect(),
            blocks,
        )?;
        sites.composition = Some(CompositionSites {
            cycles: cursors
                .iter()
                .map(|(&id, &(c, p, _))| (id, (c.header as usize, c.latch as usize, p)))
                .collect(),
            pushes,
            tail: false,
        });
        Ok(sites)
    }

    pub(super) fn fixed(
        cycles: BTreeMap<u32, FixedCycle>,
        copies: BTreeMap<u32, FixedCopy>,
        append: u32,
        blocks: usize,
    ) -> Result<Self, NativeCompileError> {
        let (&first, cycle) = cycles.first_key_value()
            .ok_or_else(|| invalid("missing fixed byte-table regions"))?;
        if cycles.keys().any(|&id| id > SITE_MASK) {
            return Err(invalid("bounded compact provenance ID exceeds 29 bits"));
        }
        let mut sites = Self::new(
            first,
            cycle.header,
            cycle.latch,
            LoopDomain::MaterializedCollection { typed_width: None },
            BTreeSet::new(),
            copies.keys().copied().chain([append]).collect(),
            blocks,
        )?;
        sites.composition = Some(CompositionSites {
            cycles: cycles.iter().map(|(&id, c)| (id, (c.header, c.latch, c.parent))).collect(),
            pushes: BTreeMap::new(),
            tail: true,
        });
        sites.fixed = Some(FixedSites { cycles, copies });
        Ok(sites)
    }

    pub(super) fn production(
        cycles: BTreeMap<u32, (usize, usize, Option<u32>)>,
        blocks: usize,
        allocations: BTreeSet<u32>,
    ) -> Result<Self, NativeCompileError> {
        let (&first, &(header, latch, _)) = cycles.first_key_value()
            .ok_or_else(|| invalid("missing production scope provenance"))?;
        if cycles.keys().any(|&id| id > SITE_MASK) {
            return Err(invalid("production loop provenance exceeds 29 bits"));
        }
        let mut result = Self::new(
            first, header, latch, LoopDomain::Production, BTreeSet::new(), BTreeSet::new(), blocks,
        )?;
        result.composition = Some(CompositionSites { cycles, pushes: BTreeMap::new(), tail: false });
        if allocations.iter().any(|&site| {
            site as usize >= blocks || super::production_marks::allocation(site).is_none()
        }) {
            return Err(invalid("production allocation marker outside prepared sites"));
        }
        result.allocations = allocations;
        Ok(result)
    }

    pub(in crate::native_artifact::program::compact) fn allocation(&self, site: usize) -> Option<SourceLoc> {
        let site = u32::try_from(site).ok()?;
        self.allocations.contains(&site).then_some(())?;
        super::production_marks::allocation(site)
    }



    pub(in crate::native_artifact::program) fn production_scope_at(&self, at: usize) -> Option<u32> {
        self.composition.as_ref()?.cycles.iter().find_map(|(&scope, &(header, _, _))| (header == at).then_some(scope))
    }

    pub(in crate::native_artifact::program::compact) fn production_header(&self, scope: u32) -> Option<usize> {
        self.composition.as_ref()?.cycles.get(&scope).map(|&(header, _, _)| header)
    }

    pub(in crate::native_artifact::program) fn production_parent(&self, scope: u32) -> Option<Option<u32>> {
        self.composition.as_ref()?.cycles.get(&scope).map(|&(_, _, parent)| parent)
    }

    pub(in crate::native_artifact::program::compact) fn physical_scope(&self, scope: Option<u32>) -> Option<u32> {
        scope.and_then(|id| self.collapsed_scopes.get(&id).copied().unwrap_or(Some(id)))
    }

    pub(in crate::native_artifact::program::compact) fn inactive_branch(&self, site: usize) -> Option<(u32, u32)> {
        self.inactive_branches.get(&u32::try_from(site).ok()?).copied()
    }

    pub(in crate::native_artifact::program::compact) fn direct_writable(&self, site: usize) -> Option<u32> {
        let site = u32::try_from(site).ok()?;
        self.direct_writables.contains(&site).then_some(site)
    }

    pub(in crate::native_artifact::program::compact) fn replacement(
        &self, site: usize,
    ) -> Option<super::production_reads::SourceRead> {
        self.replacements.get(&u32::try_from(site).ok()?).copied()
    }

    pub(in crate::native_artifact::program::compact) fn scalar_append(&self, site: usize) -> bool {
        u32::try_from(site).ok().is_some_and(|site| self.scalar_appends.contains(&site))
    }

    pub(in crate::native_artifact::program::compact) fn moves_append_owner(&self, site: usize) -> bool {
        let Ok(site) = u32::try_from(site) else { return false };
        self.is_production() && (self.spans.contains(&site) || self.direct_writables.contains(&site))
    }

    pub(in crate::native_artifact::program::compact) fn retires_at(&self, site: u32) -> bool {
        self.is_production() && self.retirements.contains(&site)
    }

    pub(in crate::native_artifact::program::compact) fn has_collection_read(&self, iteration: u32) -> bool {
        self.collection_reads.values().any(|&(cursor, ..)| cursor == iteration)
    }

    pub(in crate::native_artifact::program::compact) fn is_production(&self) -> bool {
        self.domain == LoopDomain::Production
    }

    pub(super) fn fixed_visits(&self) -> Option<&BTreeMap<u32, FixedCycle>> {
        self.fixed.as_ref().map(|p| &p.cycles)
    }

    pub(super) fn fixed_copies(&self) -> Option<&BTreeMap<u32, FixedCopy>> {
        self.fixed.as_ref().map(|p| &p.copies)
    }

    pub(in crate::native_artifact::program::compact) fn is_fixed(&self) -> bool {
        self.fixed.is_some()
    }

    pub(super) fn add_countdown(
        &mut self,
        id: u32,
        header: u32,
        latch: u32,
    ) -> Result<(), NativeCompileError> {
        if id > SITE_MASK {
            return Err(invalid("bounded compact provenance ID exceeds 29 bits"));
        }
        let composition = self.composition.as_mut().expect("checked composition");
        composition.tail = true;
        composition
            .cycles
            .insert(id, (header as usize, latch as usize, None));
        Ok(())
    }

    pub(in crate::native_artifact::program::compact) fn has_countdown(&self) -> bool {
        self.composition.as_ref().is_some_and(|plan| plan.tail)
    }

    fn mark(&self, site: usize, target: Option<usize>) -> Option<u32> {
        if let Some(composition) = &self.composition {
            return composition
                .cycles
                .iter()
                .find_map(|(&id, &(header, latch, _))| match target {
                    None if site == header => Some(id),
                    Some(to) if site == latch && to == header => Some(id),
                    _ => None,
                });
        }
        match target {
            None if site == self.header => Some(self.iteration),
            Some(to) if site == self.latch && to == self.header => Some(self.iteration),
            _ => None,
        }
    }
    pub(in crate::native_artifact::program::compact) fn borrows_destination(&self) -> bool {
        self.domain == LoopDomain::BorrowedPrefixTail
    }
    pub(super) fn constructor(&self) -> Option<u32> {
        self.domain.constructor()
    }
    pub(in crate::native_artifact::program::compact) fn is_collection(&self) -> bool {
        matches!(self.domain, LoopDomain::MaterializedCollection { .. })
    }
    pub(super) fn typed_width(&self) -> Option<u64> {
        match self.domain {
            LoopDomain::MaterializedCollection { typed_width } => typed_width,
            _ => None,
        }
    }
    pub(in crate::native_artifact::program::compact) fn operation(
        &self,
        site: usize,
    ) -> Option<SourceLoc> {
        let i = u32::try_from(site).ok()?;
        if Some(i) == self.constructor() {
            Some(SourceLoc::new(SEED | i))
        } else if self.mutations.contains(&i) {
            Some(SourceLoc::new(PREFIX | i))
        } else {
            None
        }
    }
    pub(in crate::native_artifact::program::compact) fn read(
        &self,
        site: usize,
    ) -> Option<super::production_reads::SourceRead> {
        self.reads.get(&u32::try_from(site).ok()?).copied()
    }
    pub(in crate::native_artifact::program::compact) fn span(
        &self,
        site: usize,
    ) -> Option<SourceLoc> {
        let i = u32::try_from(site).ok()?;
        if !self.spans.contains(&i) { return None; }
        if self.is_production() {
            super::production_marks::span_copy(i)
        } else {
            Some(SourceLoc::new(SPAN | i))
        }
    }
    pub(in crate::native_artifact::program::compact) fn header(
        &self,
        site: usize,
    ) -> Option<SourceLoc> {
        self.mark(site, None).map(|id| SourceLoc::new(HEADER | id))
    }
    pub(in crate::native_artifact::program::compact) fn latch(
        &self,
        site: usize,
        target: usize,
    ) -> Option<SourceLoc> {
        self.mark(site, Some(target))
            .map(|id| SourceLoc::new(LATCH | id))
    }
    pub(super) fn origin(&self, bits: u32, inherited: Origin) -> Origin {
        let site = bits & SITE_MASK;
        match bits & !SITE_MASK {
            PREFIX if self.mutations.contains(&site) => {
                if let Some(fixed) = &self.fixed {
                    return fixed.copies.get(&site).copied().map_or(Origin::Prefix, Origin::FixedCopy);
                }
                self.composition.as_ref().map_or(Origin::Prefix, |c| {
                    let (builder, width) = c.pushes[&site];
                    Origin::Builder(builder, width)
                })
            }
            SPAN if self.spans.contains(&site) => Origin::Span,
            SEED if self.constructor() == Some(site) => Origin::Seed,
            0 => inherited,
            _ if bits == u32::MAX => inherited,
            _ => Origin::None,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(super) enum Origin {
    None,
    Prefix,
    Builder(usize, u64),
    FixedCopy(FixedCopy),
    Span,
    Seed,
}
