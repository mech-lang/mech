//! Local cursor geometry for a validated collection activation.
use mech_engine::native_artifact::{
    NativeCollectionSource as Source, NativeControlLoop as Loop, NativeIterationAction as Action,
    NativeIterationTerminator as Term, NativeMatchTerminator as Branch, NativeProgramFacts,
};

/// The generic cursor starts at zero and increments on the one backedge. The
/// canonical plan has already validated initialization, source availability,
/// and the lifetime of the selected range preparation for this activation.
#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact::program) struct CollectionProgress {
    pub iteration: u32,
    pub initialize: u32,
    pub header: u32,
    pub body: u32,
    pub latch: u32,
    pub exit: u32,
}

type Refusal = (u32, &'static str);

impl CollectionProgress {
    pub fn derive(facts: &NativeProgramFacts<'_>, iteration: u32) -> Result<Self, Refusal> {
        let plan = facts.plan();
        let Some(Loop::Collection(generator)) = plan.iterations().get(iteration as usize) else {
            return Err((plan.entry(), "expected a canonical collection cursor"));
        };
        let proof = Self {
            iteration,
            initialize: generator.initialize(),
            header: generator.header(),
            body: generator.body(),
            latch: generator.latch(),
            exit: generator.exit(),
        };
        let at = |site: u32| &plan.blocks()[site as usize];
        let preds = facts
            .predecessors(proof.header)
            .map_err(|r| (proof.header, r))?;
        proof.edges(
            at(proof.initialize).terminator(),
            at(proof.header).terminator(),
            at(proof.latch).terminator(),
            preds,
        )?;
        for (site, correct) in [
            (
                proof.initialize,
                matches!(at(proof.initialize).action(),
                Action::Initialize { iteration: owner } if *owner == iteration),
            ),
            (
                proof.body,
                matches!(at(proof.body).action(),
                Action::CollectionElement { iteration: owner } if *owner == iteration),
            ),
            (
                proof.latch,
                matches!(at(proof.latch).action(),
                Action::Latch { iteration: owner } if *owner == iteration),
            ),
        ] {
            if !correct {
                return Err((site, "collection cursor action names the wrong generator"));
            }
        }
        if let Source::U64Range(cursor) = generator.source()
            && !matches!(at(cursor.prepare()).action(),
                Action::PrepareU64Range { iteration: owner } if *owner == iteration)
        {
            return Err((
                cursor.prepare(),
                "range preparation names the wrong generator",
            ));
        }
        Ok(proof)
    }

    fn edges(
        self,
        initialize: Term,
        header: Term,
        latch: Term,
        predecessors: &[u32],
    ) -> Result<(), Refusal> {
        if header
            != (Term::Header {
                iteration: self.iteration,
                body: self.body,
                exit: self.exit,
            })
        {
            return Err((
                self.header,
                "collection cursor header has inconsistent identity or edges",
            ));
        }
        let to_header = Term::Scalar(Branch::Jump(self.header));
        if initialize != to_header || latch != to_header {
            return Err((
                self.header,
                "collection cursor requires single initialization and latch edges",
            ));
        }
        if predecessors.len() != 2
            || !predecessors.contains(&self.initialize)
            || !predecessors.contains(&self.latch)
        {
            return Err((self.header, "collection cursor header has a reentry edge"));
        }
        Ok(())
    }
}

/// Preserve the selected range emitter's source representation limit.
pub(in crate::native_artifact::program) fn range_maximum() -> u64 {
    (isize::MAX as usize / std::mem::size_of::<mech_core::snapshot::ValueDataDraft>() - 2) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collection_progress_requires_matching_ids_and_exact_edges() {
        let cursor = CollectionProgress {
            iteration: 2,
            initialize: 5,
            header: 6,
            body: 7,
            latch: 8,
            exit: 9,
        };
        let header = |iteration, exit| Term::Header {
            iteration,
            body: 7,
            exit,
        };
        let jump = |site| Term::Scalar(Branch::Jump(site));
        let check = |init, head, latch, preds| cursor.edges(init, head, latch, preds);
        assert!(check(jump(6), header(2, 9), jump(6), &[5, 8]).is_ok());
        for (head, latch, preds, reason) in [
            (
                header(3, 9),
                jump(6),
                &[5, 8][..],
                "collection cursor header has inconsistent identity or edges",
            ),
            (
                header(2, 7),
                jump(6),
                &[5, 8],
                "collection cursor header has inconsistent identity or edges",
            ),
            (
                header(2, 9),
                jump(7),
                &[5, 8],
                "collection cursor requires single initialization and latch edges",
            ),
            (
                header(2, 9),
                jump(6),
                &[5, 8, 11],
                "collection cursor header has a reentry edge",
            ),
        ] {
            assert_eq!(check(jump(6), head, latch, preds), Err((6, reason)));
        }
        assert!(check(jump(7), header(2, 9), jump(6), &[5, 8]).is_err());
    }
}
