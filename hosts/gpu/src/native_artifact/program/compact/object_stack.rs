//! Native stack accounting for the exact set of definitions retained in the object.
//! A caller remains live for the largest one of its children. Sibling calls,
//! repeated calls and independent exported entries never stack on one another.
use super::{
    Body, FuncId, FuncOrDataId, Linkage, ModuleRelocTarget, NativeCompileError, PreparedObject,
    symbol,
};
use std::collections::{BTreeMap, BTreeSet};

struct Frame {
    bytes: u64,
    callees: BTreeSet<FuncId>,
}

fn invalid(reason: &'static str) -> NativeCompileError {
    NativeCompileError::StackMetadata { reason }
}

fn peaks(frames: BTreeMap<FuncId, Frame>) -> Result<BTreeMap<FuncId, u64>, NativeCompileError> {
    // Walk leaves first. Avoid recursing on the compiler's own stack for a
    // large generated graph. A cycle has no finite general frame bound.
    let mut callers = BTreeMap::<FuncId, Vec<FuncId>>::new();
    let mut remaining = BTreeMap::new();
    let mut ready = Vec::new();
    let mut result = BTreeMap::new();
    for (&id, frame) in &frames {
        remaining.insert(id, frame.callees.len());
        if frame.callees.is_empty() {
            ready.push(id);
        }
        for &callee in &frame.callees {
            callers.entry(callee).or_default().push(id);
        }
    }
    while let Some(id) = ready.pop() {
        let frame = &frames[&id];
        let child = frame.callees.iter().map(|f| result[f]).max().unwrap_or(0);
        let peak = frame
            .bytes
            .checked_add(child)
            .ok_or_else(|| invalid("generated call path overflows its stack bound"))?;
        result.insert(id, peak);
        for parent in callers.get(&id).into_iter().flatten() {
            let count = remaining.get_mut(parent).expect("recorded caller");
            *count -= 1;
            if *count == 0 {
                ready.push(*parent);
            }
        }
    }
    if result.len() != frames.len() {
        return Err(invalid("recursive or unresolved generated call path"));
    }
    Ok(result)
}

impl PreparedObject {
    pub(in crate::native_artifact::program) fn retained_stack(
        &self,
    ) -> Result<(u64, BTreeMap<String, u64>), NativeCompileError> {
        let mut frames = BTreeMap::new();
        for key in self
            .reachable()
            .map_err(crate::native_artifact::compiler::backend)?
        {
            let (FuncOrDataId::Func(id), Some(Body::Text(body))) = (key, self.bodies.get(&key))
            else {
                continue;
            };
            let bytes = body
                .frame
                .clone()
                .ok_or_else(|| invalid("missing retained function frame"))??;
            // FunctionOffset names code labels, including jump table entries.
            // Only a function reference can enter another generated frame.
            // Imported services are outside the generated native stack.
            let callees = body
                .relocs
                .iter()
                .filter_map(|reloc| {
                    if !matches!(reloc.name, ModuleRelocTarget::User { namespace: 0, .. }) {
                        return None;
                    }
                    let key = symbol(&reloc.name)?;
                    let FuncOrDataId::Func(child) = key else {
                        return None;
                    };
                    self.bodies.contains_key(&key).then_some(child)
                })
                .collect();
            frames.insert(id, Frame { bytes, callees });
        }
        let peaks = peaks(frames)?;
        let max = peaks
            .values()
            .copied()
            .max()
            .ok_or_else(|| invalid("missing numeric entry"))?;
        let entries = peaks
            .iter()
            .filter_map(|(&id, &stack)| {
                let decl = self.declarations.get_function_decl(id);
                if decl.linkage == Linkage::Local {
                    return None;
                }
                Some((decl.name.clone()?, stack))
            })
            .collect();
        Ok((max, entries))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::entity::EntityRef;

    fn frame(bytes: u64, children: &[usize]) -> Frame {
        Frame {
            bytes,
            callees: children.iter().copied().map(FuncId::new).collect(),
        }
    }

    #[test]
    fn shared_descendants_and_siblings_contribute_only_their_peak() {
        let frames = BTreeMap::from([
            (FuncId::new(0), frame(16, &[1, 2, 2])),
            (FuncId::new(1), frame(32, &[3])),
            (FuncId::new(2), frame(64, &[3])),
            (FuncId::new(3), frame(96, &[])),
        ]);
        let result = peaks(frames).unwrap();
        assert_eq!(result[&FuncId::new(0)], 176);
        assert_eq!(result[&FuncId::new(1)], 128);
    }

    #[test]
    fn missing_recursive_and_overflowing_frame_dependencies_fail_closed() {
        for next in [frame(8, &[2]), frame(8, &[0]), frame(u64::MAX, &[])] {
            assert!(
                peaks(BTreeMap::from([
                    (FuncId::new(0), frame(16, &[1])),
                    (FuncId::new(1), next),
                ]))
                .is_err()
            );
        }
    }
}
