use super::*;
use crate::DimensionLifetime::{Activation, Turn as Live};

#[test]
fn evidence_needs_the_same_dependencies_on_every_incoming_path() {
    let mut entry = Evidence::default();
    entry.update("width", Activation);
    entry.update("contents", Live);
    entry.update("index", Activation);
    entry.record("valid index", ["index", "width"]).unwrap();
    entry.record("matching rows", ["contents"]).unwrap();
    let mut changed = entry.clone();
    changed.update("contents", Live);
    assert!(changed.holds(&"valid index"));
    assert!(!changed.holds(&"matching rows"));
    changed.record("guard true", ["contents"]).unwrap();
    entry.join(&changed);
    assert!(entry.holds(&"valid index"));
    assert!(!entry.holds(&"matching rows"));
    assert!(!entry.holds(&"guard true"));
    entry.record("content proof", ["contents"]).unwrap();
    entry.next_turn();
    assert!(entry.holds(&"valid index"));
    assert!(!entry.holds(&"content proof"));
    let mut other = entry.clone();
    for branch in [&mut entry, &mut other] {
        branch.update("width", Live);
        branch.record("valid index", ["index", "width"]).unwrap();
    }
    entry.join(&other);
    assert!(!entry.holds(&"valid index"));
}

#[test]
fn independent_byte_budgets_need_every_physical_cost() {
    use history::TurnBytes;
    let mut estimate = TurnBytes {
        retained: Some(6480),
        pending_output: Some(2160),
        readers: Some(0),
        snapshots: Some(2160),
        scratch: Some(0),
        metadata: Some(128),
        queued_effects: None,
    };
    let limits = TurnBytes {
        queued_effects: Some(32),
        ..estimate
    };
    assert_eq!(estimate.total(), None);
    assert_eq!(estimate.fits(limits), None);
    estimate.queued_effects = Some(32);
    assert_eq!(estimate.total(), Some(10960));
    assert_eq!(estimate.fits(limits), Some(true));
    estimate.queued_effects = Some(33);
    assert_eq!(estimate.fits(limits), Some(false));
    estimate.scratch = Some(u64::MAX);
    assert_eq!(estimate.total(), None);
}
