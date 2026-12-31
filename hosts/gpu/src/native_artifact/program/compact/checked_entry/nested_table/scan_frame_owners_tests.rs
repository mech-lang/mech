use super::*;
use crate::native_artifact::program::compact::{recipes, test_artifacts::artifacts};

#[test]
fn joined_row_layouts_require_the_selected_owner_and_projection() {
    let source = r#"
narrow := row<[u16]:1,_>
wide := current<[u16]>
selected := (choose<bool>? | true => {items: narrow, cursor: 1u64} | false => {items: wide, cursor: 2u64})
independent := {items: wide, cursor: 3u64}
(selected.items[1u64], independent.items[1u64])
"#;
    for artifact in artifacts(source) {
        let plan = mech_engine::native_artifact::lower_native_program_artifact(
            &artifact,
            &mech_stdlib::source_catalog(),
        )
        .unwrap();
        let facts = plan.facts();
        let frames = facts.buffer_frames();
        let shape = Shape::new(&facts, Some(&frames));
        let layout = Layout::derive(&plan).unwrap();
        let mut actions = (0..plan.blocks().len())
            .map(|site| recipes::derive(&plan, &layout, site).unwrap())
            .collect::<Vec<_>>();
        let ledger = derive(&shape, None, &BTreeMap::new(), &BTreeSet::new());
        // A complete descriptor cannot by itself certify a current row extent.
        assert!(ledger.verify_selected(&layout, &actions).is_err());
        let mut private_slots = Vec::new();
        let mut projections = 0;
        for transfer in &ledger.transfers {
            let site = transfer.site as usize;
            transfer.verify_descriptor(&layout, &actions).unwrap();
            match transfer.role {
                Transfer::Pack => {
                    private_slots.push(frames.slot(transfer.destination.current.value).is_some());
                    let [_, to] = transfer.descriptor_offsets.unwrap();
                    for lane in 0..ARRAY_WORDS {
                        let Recipe::Aggregate(Aggregate::Pack { words, .. }) = &mut actions[site]
                        else {
                            panic!()
                        };
                        words[to + lane] = Word::Constant(0);
                        assert!(
                            transfer.verify_descriptor(&layout, &actions).is_err(),
                            "lane {lane}"
                        );
                        actions[site] = recipes::derive(&plan, &layout, site).unwrap();
                    }
                }
                Transfer::Projection => {
                    projections += 1;
                    let Recipe::Aggregate(Aggregate::Project { offset, .. }) = &mut actions[site]
                    else {
                        panic!()
                    };
                    *offset += 1;
                    assert!(transfer.verify_descriptor(&layout, &actions).is_err());
                    actions[site] = recipes::derive(&plan, &layout, site).unwrap();
                }
                _ => (),
            }
        }
        private_slots.sort_unstable();
        assert_eq!(private_slots, [false, false, true]);
        assert_eq!(projections, 2);
    }
}
