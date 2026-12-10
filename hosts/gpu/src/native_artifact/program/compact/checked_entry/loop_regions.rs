//! Natural regions of certified backedges in reachable source or selected CFGs.
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Regions<N> {
    pub blocks: BTreeMap<u32, BTreeSet<N>>,
    pub parents: BTreeMap<u32, Option<u32>>,
}

pub(super) fn verify<N: Copy + Ord>(
    entry: N,
    graph: &BTreeMap<N, Vec<N>>,
    cycles: &BTreeMap<u32, (N, N)>,
) -> Result<Regions<N>, &'static str> {
    if cycles.values().any(|(header, latch)| header == latch) {
        return Err("certified latch is the original header");
    }
    let cycles = cycles.iter().map(|(&id, &(header, latch))| (id, (header, vec![latch]))).collect();
    verify_latches(entry, graph, &cycles)
}

pub(super) fn verify_latches<N: Copy + Ord>(
    entry: N,
    graph: &BTreeMap<N, Vec<N>>,
    cycles: &BTreeMap<u32, (N, Vec<N>)>,
) -> Result<Regions<N>, &'static str> {
    let cuts: BTreeSet<_> = cycles.values()
        .flat_map(|(header, latches)| latches.iter().map(|&latch| (latch, *header)))
        .collect();
    if cuts.len() != cycles.values().map(|(_, latches)| latches.len()).sum::<usize>() {
        return Err("certified loops share a backedge");
    }
    let mut predecessors: BTreeMap<N, Vec<N>> =
        graph.keys().map(|&node| (node, Vec::new())).collect();
    let mut degree: BTreeMap<N, usize> = graph.keys().map(|&node| (node, 0)).collect();
    for (&from, edges) in graph {
        for &to in edges {
            predecessors
                .get_mut(&to)
                .ok_or("unknown CFG target")?
                .push(from);
            if !cuts.contains(&(from, to)) {
                *degree.get_mut(&to).expect("known target") += 1;
            }
        }
    }
    let mut todo: Vec<_> = degree
        .iter()
        .filter_map(|(&node, &n)| (n == 0).then_some(node))
        .collect();
    let mut removed = 0;
    while let Some(node) = todo.pop() {
        removed += 1;
        for &to in &graph[&node] {
            if !cuts.contains(&(node, to)) {
                let n = degree.get_mut(&to).expect("known target");
                *n -= 1;
                if *n == 0 {
                    todo.push(to);
                }
            }
        }
    }
    if removed != graph.len() {
        return Err("additional CFG cycle outside certified backedges");
    }
    let mut blocks = BTreeMap::new();
    for (&id, (header, latches)) in cycles {
        let header = *header;
        if latches.is_empty() || latches.iter().any(|&latch| {
            !graph.get(&latch).is_some_and(|edges| edges.contains(&header))
        }) {
            return Err("certified latch does not target its header");
        }
        let mut region = BTreeSet::from([header]);
        let mut todo = latches.clone();
        // Reverse reachability without crossing the header identifies the
        // natural loop. Reaching entry would expose a bypass of its header.
        while let Some(node) = todo.pop() {
            if !region.insert(node) {
                continue;
            }
            if node == entry {
                return Err("loop region has an entry that bypasses its header");
            }
            todo.extend(predecessors[&node].iter().copied());
        }
        blocks.insert(id, region);
    }
    let mut parents = BTreeMap::new();
    for (&id, region) in &blocks {
        let mut parent: Option<(usize, u32)> = None;
        for (&other, candidate) in &blocks {
            if id == other || region.is_disjoint(candidate) {
                continue;
            }
            if region.len() < candidate.len() && region.is_subset(candidate) {
                let enclosing = (candidate.len(), other);
                parent = Some(parent.map_or(enclosing, |current| current.min(enclosing)));
            } else if !(candidate.len() < region.len() && candidate.is_subset(region)) {
                return Err("certified loop regions cross");
            }
        }
        parents.insert(id, parent.map(|(_, id)| id));
    }
    Ok(Regions { blocks, parents })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_forwarded_backedges_share_one_verified_loop() {
        let graph = BTreeMap::from([
            (0, vec![1]), (1, vec![2, 5]), (2, vec![3, 4]),
            (3, vec![1]), (4, vec![1]), (5, vec![]),
        ]);
        assert!(verify(0, &graph, &BTreeMap::from([(7, (1, 3))])).is_err());
        let cycles = BTreeMap::from([(7, (1, vec![3, 4]))]);
        let proved = verify_latches(0, &graph, &cycles).unwrap();
        assert_eq!(proved.blocks[&7], BTreeSet::from([1, 2, 3, 4]));
        let mut bypass = graph;
        bypass.get_mut(&0).unwrap().push(4);
        assert!(verify_latches(0, &bypass, &cycles).is_err());
    }

    #[test]
    fn rejects_uncertified_backedge_and_header_bypass() {
        let graph = BTreeMap::from([
            (0, vec![1]),
            (1, vec![2, 7]),
            (2, vec![3]),
            (3, vec![4, 6]),
            (4, vec![5]),
            (5, vec![3]),
            (6, vec![1]),
            (7, vec![]),
        ]);
        let cycles = BTreeMap::from([(9, (1, 6)), (4, (3, 5))]);
        let regions = verify(0, &graph, &cycles).unwrap();
        assert_eq!(regions.parents, BTreeMap::from([(4, Some(9)), (9, None)]));
        assert_eq!(regions.blocks[&4], BTreeSet::from([3, 4, 5]));
        for (node, successor) in [(0, 4), (4, 2)] {
            let mut corrupted = graph.clone();
            corrupted.get_mut(&node).unwrap().push(successor);
            assert!(verify(0, &corrupted, &cycles).is_err());
        }
    }
}
