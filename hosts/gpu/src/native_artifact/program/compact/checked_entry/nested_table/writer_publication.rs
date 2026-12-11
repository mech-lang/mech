//! A writer with its own optional final byte has already proved its
//! internal join. Walk backwards from the public result to check that
//! every reachable leaf belongs to exactly one of those joins, or is
//! the single stored-only bypass. An equal extent cannot identify a leaf.
use super::*;
use std::collections::BTreeSet;

#[derive(Serialize)]
#[serde(untagged)]
pub(in super::super) enum Publication {
    Shared(JoinedPublication),
    Independent(Separate),
}
impl Publication {
    pub(in super::super) fn returned(&self) -> RowFact {
        match self {
            Self::Shared(v) => v.returned,
            Self::Independent(v) => v.returned,
        }
    }
}

#[derive(Serialize)]
pub(in super::super) struct Separate {
    pub(in super::super) returned: RowFact,
    stored: FrameRow,
    branches: Vec<BranchOutput>,
}
#[derive(Serialize)]
struct BranchOutput {
    source: FrameRow,
    guard: Site,
    optional_byte: WriterEffect,
    unchanged: RowFact,
}
struct Stream {
    ports: [usize; 2],
    source: FrameRow,
    append: WriterEffect,
}

#[derive(Default)]
pub(in super::super) struct Choices<'a> {
    streams: Vec<Stream>,
    stored: Vec<&'a standalone::StandaloneStored>,
}

impl<'a> Choices<'a> {
    pub(in super::super) fn stored(&mut self, writer: &'a standalone::StandaloneStored) {
        self.stored.push(writer);
    }
    pub(in super::super) fn literal(&mut self, writer: &LiteralResources) {
        if let LiteralPublication::SharedFlush {
            literal,
            other_streams,
            final_append,
            ..
        } = &writer.publication
            && other_streams.is_empty()
        {
            self.streams.push(Stream {
                ports: writer.ports,
                source: *literal,
                append: *final_append,
            });
        }
    }
    pub(in super::super) fn direct(&mut self, writer: &direct::Joined) {
        self.streams.push(Stream {
            ports: writer.ports,
            source: writer.stored,
            append: writer.final_append,
        });
    }
    pub(in super::super) fn regular(&mut self, writer: &regular::Joined) {
        let output = &writer.output;
        if let Some(&append) = writer.effects.last() {
            self.streams.push(Stream {
                ports: [writer.input_port, output.prefix_port],
                source: frame(output.result.value, output.result.at),
                append,
            });
        }
    }

    pub(in super::super) fn join(
        self,
        shape: &Shape<'_, '_>,
        dag: &mut WorkDag,
    ) -> Result<Separate, Missing> {
        let bad = (
            shape.plan().entry(),
            "separately flushed outputs require a unique stored bypass and public row",
        );
        let [stored] = self.stored.as_slice() else {
            return Err(bad);
        };
        let [result] = shape.plan().outputs() else {
            return Err(bad);
        };
        let output = result.value();
        let at = completion(shape).ok_or(bad)?;
        let mut streams = BTreeMap::new();
        for stream in self.streams {
            let site = stream.append.site;
            if stream.ports != [stored.input_port, stored.prefix_port]
                || stream.append.scope.is_some()
                || !matches!(stream.append.kind, EffectKind::AppendByte { .. })
                || streams.insert(site, stream).is_some()
            {
                return Err((
                    site,
                    "separate writers must use the same public input and prefix and distinct final bytes",
                ));
            }
        }
        let resolver = Resolver::new(shape);
        let mut pending = vec![Place::value(output, at)];
        let mut branches = Vec::new();
        let mut seen = BTreeSet::new();
        let mut bypass = false;
        let mut upper = stored.extent.upper;
        while let Some(place) = pending.pop() {
            let leaf = resolver.resolve(place);
            let bad = (
                leaf.at,
                "this return must select the current stored row or the exact optional byte of a proved writer",
            );
            if shape.scope(leaf.at).is_some()
                || !seen.insert((leaf.value.get(), leaf.at, leaf.fields.clone()))
            {
                return Err(bad);
            }
            if leaf.at == stored.returned.frame.at && is_field(&leaf, stored.returned) {
                if bypass {
                    return Err(bad);
                }
                bypass = true;
                continue;
            }
            if !leaf.fields.is_empty() {
                return Err(bad);
            }
            let arms = resolver.copies(&leaf).ok_or(bad)?;
            let Some(site) = arms
                .iter()
                .filter_map(|arm| shape.site(arm.value))
                .find(|site| streams.contains_key(site))
            else {
                pending.extend(arms);
                continue;
            };
            let stream = streams.remove(&site).ok_or(bad)?;
            let LiteralPublication::SharedFlush {
                guard,
                final_append,
                no_byte,
                returned,
                ..
            } = public_flush(
                shape,
                &resolver,
                dag,
                leaf,
                stream.source,
                stream.append.current.extent,
                output,
                at,
            )
            .ok_or(bad)?
            else {
                return Err(bad);
            };
            if final_append.site != site
                || final_append.current != stream.append.current
                || final_append.result != stream.append.result
                || returned.row != (RowVersion { value: output, at })
            {
                return Err(bad);
            }
            upper = dag
                .binary(WorkOp::Maximum, upper, returned.extent.upper)
                .ok_or(bad)?;
            branches.push(BranchOutput {
                source: stream.source,
                guard,
                optional_byte: final_append,
                unchanged: no_byte,
            });
        }
        if !bypass || branches.is_empty() || !streams.is_empty() {
            return Err((
                at,
                "the public return must exhaust the current writer alternatives",
            ));
        }
        branches.sort_unstable_by_key(|branch| branch.guard);
        Ok(Separate {
            stored: stored.returned,
            branches,
            returned: row(output, at, CompactPortKind::U8, bounded(upper)),
        })
    }
}
