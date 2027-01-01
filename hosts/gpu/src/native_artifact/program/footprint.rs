//! Physical resources of retained machine definitions. The source work
//! formula, runtime heap and caller-owned storage have separate contracts.
use super::NativeCodeFootprint;
use crate::native_artifact::{NativeCompileError, NativeCompileLimits, compiler::limit};
use cranelift_module::{FuncId, Module, ModuleReloc, ModuleRelocTarget};
use cranelift_object::ObjectProduct;
use std::collections::{BTreeMap, BTreeSet};

#[cfg(all(
    test,
    feature = "canonical-native-program",
    target_arch = "aarch64",
    target_os = "macos"
))]
#[path = "raw_frames.rs"]
pub(super) mod raw_frames;

#[cfg(feature = "canonical-native-program")]
use cranelift_codegen::ir::{ExternalName, FuncRef, Function};

#[cfg(feature = "canonical-native-program")]
pub(super) fn module_callee(caller: &Function, callee: FuncRef) -> Option<FuncId> {
    let ExternalName::User(name) = caller.dfg.ext_funcs[callee].name else {
        return None;
    };
    let name = &caller.params.user_named_funcs()[name];
    (name.namespace == 0).then(|| FuncId::from_u32(name.index))
}

type Result<T> = std::result::Result<T, NativeCompileError>;

fn invalid(reason: &'static str) -> NativeCompileError {
    NativeCompileError::StackMetadata { reason }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::native_artifact) enum Activation {
    #[default]
    Ordinary,
    // Includes the first invocation of this body. The caller has already
    // verified that each nested self call decrements the depth argument.
    #[cfg(test)]
    Recursive(u64),
    // The address is handed to a scoped thread, never invoked by the parent.
    Worker,
}

/// Extra live host frames belong to a particular call, never to every
/// child of a body. A callback can be reached directly and via the host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Calls {
    targets: BTreeMap<FuncId, u64>,
    service: u64,
}

impl Calls {
    pub fn invoke(&mut self, callee: FuncId, overhead: u64) {
        let current = self.targets.entry(callee).or_default();
        *current = (*current).max(overhead);
    }

    #[cfg(feature = "canonical-native-program")]
    pub fn contains(&self, callee: FuncId) -> bool {
        self.targets.contains_key(&callee)
    }

    #[cfg(any(test, feature = "canonical-native-program"))]
    pub fn reserve(&mut self, bytes: u64) {
        self.service = self.service.max(bytes);
    }
}

struct Body {
    frame: u64,
    code: u64,
    calls: Calls,
    activation: Activation,
}

#[derive(Default)]
pub(in crate::native_artifact) struct MachineBodies {
    // The native backend places definitions in publication order, which
    // can differ from both declaration order and call order.
    placement: Vec<(FuncId, u64)>,
    bodies: BTreeMap<FuncId, Body>,
    #[cfg(feature = "canonical-native-program")]
    pub scoped_entry: Option<super::codegen::hooks::ScopedEntry>,
}

pub(in crate::native_artifact) struct Measured {
    pub text: ObjectText,
    pub footprint: NativeCodeFootprint,
    #[cfg(any(test, feature = "canonical-native-program"))]
    pub peaks: BTreeMap<FuncId, u64>,
}

/// A definition at publication, before the enclosing ABI has chosen its
/// retained roots. Shared leaf emitters also return this to compact callers.
pub(in crate::native_artifact) struct CompiledBody {
    pub id: FuncId,
    pub usage: NativeCodeFootprint,
    alignment: u64,
    calls: Calls,
}

impl CompiledBody {
    pub fn compile(
        module: &mut dyn Module,
        id: FuncId,
        context: &mut cranelift_codegen::Context,
    ) -> Result<Self> {
        Self::compile_definition(module, id, context, false)
    }

    fn compile_definition(
        module: &mut dyn Module,
        id: FuncId,
        context: &mut cranelift_codegen::Context,
        scoped_entry: bool,
    ) -> Result<Self> {
        use crate::native_artifact::compiler::{backend, compiled_stack_bytes};
        use cranelift_codegen::binemit::Reloc;
        module.define_function(id, context).map_err(backend)?;
        #[cfg(all(
            test,
            feature = "canonical-native-program",
            target_arch = "aarch64",
            target_os = "macos"
        ))]
        raw_frames::record(module, id, context);
        let code = context
            .compiled_code()
            .ok_or_else(|| invalid("generated function has no machine code"))?;
        let mut calls = Calls::default();
        for reloc in code.buffer.relocs() {
            match ModuleReloc::from_mach_reloc(reloc, &context.func, id).name {
                ModuleRelocTarget::User {
                    namespace: 0,
                    index,
                } => {
                    let callee = FuncId::from_u32(index);
                    // Scoped workers start on their own stack. Only the address
                    // materialization for their proved dispatch can be skipped.
                    // Direct calls and unknown relocations still enter the graph.
                    if scoped_entry
                        && callee == id
                        && matches!(
                            reloc.kind,
                            Reloc::Abs8
                                | Reloc::X86PCRel4
                                | Reloc::X86GOTPCRel4
                                | Reloc::Aarch64AdrGotPage21
                                | Reloc::Aarch64AdrPrelPgHi21
                                | Reloc::Aarch64AddAbsLo12Nc
                                | Reloc::Aarch64Ld64GotLo12Nc
                        )
                    {
                        continue;
                    }
                    if module
                        .declarations()
                        .get_function_decl(callee)
                        .linkage
                        .is_definable()
                    {
                        calls.invoke(callee, 0);
                    }
                }
                // Local data and intra-function addresses are not call edges.
                // Imported helpers belong to the host's separate ABI budget.
                ModuleRelocTarget::User { namespace: 1, .. }
                | ModuleRelocTarget::LibCall(_)
                | ModuleRelocTarget::KnownSymbol(_) => {}
                ModuleRelocTarget::FunctionOffset(owner, _) if owner == id => {}
                _ => return Err(invalid("unknown generated function relocation")),
            }
        }
        Ok(Self {
            id,
            usage: NativeCodeFootprint {
                stack_bytes: compiled_stack_bytes(&code.buffer)?,
                code_bytes: code.code_buffer().len() as u64,
            },
            alignment: u64::from(code.buffer.alignment).max(module.isa().symbol_alignment()),
            calls,
        })
    }
}

impl MachineBodies {
    /// Managed and thin entries use actual relocations. Eliminated calls
    /// do not extend the generated call path.
    pub fn compile(
        &mut self,
        module: &mut dyn Module,
        id: FuncId,
        context: &mut cranelift_codegen::Context,
        activation: Activation,
    ) -> Result<NativeCodeFootprint> {
        self.retain(CompiledBody::compile(module, id, context)?, activation)
    }

    /// An ordinary exported entry closes the scalar or managed graph.
    /// Compact and thin hosts can retain several roots and select a plan
    /// only after all those entries have been laid out.
    pub fn finish_entry(
        mut self,
        module: &mut dyn Module,
        id: FuncId,
        context: &mut cranelift_codegen::Context,
        limits: NativeCompileLimits,
        stack: &'static str,
        code: &'static str,
    ) -> Result<Measured> {
        #[cfg(feature = "canonical-native-program")]
        let scoped = self
            .scoped_entry
            .is_some_and(|entry| entry.only_dispatches(&context.func, id));
        #[cfg(not(feature = "canonical-native-program"))]
        let scoped = false;
        if scoped {
            let body = CompiledBody::compile_definition(module, id, context, true)?;
            self.retain(body, Activation::Ordinary)?;
        } else {
            self.compile(module, id, context, Activation::Ordinary)?;
        }
        let measured = self.measure()?;
        measured.footprint.admit(limits, stack, code)?;
        Ok(measured)
    }

    pub fn retain(
        &mut self,
        body: CompiledBody,
        activation: Activation,
    ) -> Result<NativeCodeFootprint> {
        self.publish_aligned(body.id, body.usage, activation, body.calls, body.alignment)?;
        Ok(body.usage)
    }

    #[cfg(test)]
    pub fn define(
        &mut self,
        id: FuncId,
        body: NativeCodeFootprint,
        activation: Activation,
        calls: impl IntoIterator<Item = FuncId>,
    ) -> Result<()> {
        let mut sites = Calls::default();
        for callee in calls {
            sites.invoke(callee, 0);
        }
        self.publish(id, body, activation, sites)
    }

    #[cfg(any(test, feature = "canonical-native-program"))]
    pub(super) fn publish(
        &mut self,
        id: FuncId,
        body: NativeCodeFootprint,
        activation: Activation,
        calls: Calls,
    ) -> Result<()> {
        // Compact placement can be reordered after lowering. Its actual
        // object supplies alignment when the retained product is finalized.
        self.publish_aligned(id, body, activation, calls, 1)
    }

    fn publish_aligned(
        &mut self,
        id: FuncId,
        body: NativeCodeFootprint,
        activation: Activation,
        mut calls: Calls,
        alignment: u64,
    ) -> Result<()> {
        if !alignment.is_power_of_two() {
            return Err(invalid("invalid generated function alignment"));
        }
        self.placement.push((id, alignment));
        let frame = if let Some(overhead) = calls.targets.remove(&id) {
            let depth: u64 = match activation {
                #[cfg(test)]
                Activation::Recursive(depth) => Some(depth),
                _ => None,
            }
            .ok_or_else(|| invalid("generated self call lacks a decreasing depth bound"))?;
            if depth == 0 {
                return Err(invalid("recursive body has no admitted activation"));
            }
            body.stack_bytes
                .checked_mul(depth)
                .and_then(|frames| frames.checked_add(overhead.checked_mul(depth - 1)?))
                .ok_or_else(|| invalid("recursive frame bound overflows"))?
        } else {
            body.stack_bytes
        };
        let row = Body {
            frame,
            code: body.code_bytes,
            activation,
            calls,
        };
        if self.bodies.insert(id, row).is_some() {
            return Err(invalid("duplicate generated function definition"));
        }
        Ok(())
    }

    /// Use the retained call edges, never the number or order of textual
    /// call sites. Shared declarations and repeated calls do not add text.
    /// Compute leaves first so the compiler stack does not grow with the DAG.
    pub fn measure(self) -> Result<Measured> {
        let mut callers = BTreeMap::<FuncId, Vec<FuncId>>::new();
        let mut remaining = BTreeMap::new();
        let mut ready = Vec::new();
        let mut peaks = BTreeMap::<FuncId, u64>::new();
        let mut text = ObjectText::default();
        for (id, alignment) in self.placement {
            let body = &self.bodies[&id];
            text.bytes = text
                .bytes
                .checked_next_multiple_of(alignment)
                .and_then(|offset| offset.checked_add(body.code))
                .ok_or_else(|| invalid("aligned function size overflows"))?;
            text.symbols = text
                .symbols
                .checked_add(body.code)
                .ok_or_else(|| invalid("generated text size overflows"))?;
            remaining.insert(id, body.calls.targets.len());
            if body.calls.targets.is_empty() {
                ready.push(id);
            }
            for &callee in body.calls.targets.keys() {
                let target = self
                    .bodies
                    .get(&callee)
                    .ok_or_else(|| invalid("missing generated callee frame"))?;
                if target.activation == Activation::Worker {
                    return Err(invalid("worker root called on its parent's stack"));
                }
                callers.entry(callee).or_default().push(id);
            }
        }
        while let Some(id) = ready.pop() {
            let body = &self.bodies[&id];
            let mut child = body.calls.service;
            for (target, overhead) in &body.calls.targets {
                let path = peaks[target]
                    .checked_add(*overhead)
                    .ok_or_else(|| invalid("callback frame bound overflows"))?;
                child = child.max(path);
            }
            let peak = body
                .frame
                .checked_add(child)
                .ok_or_else(|| invalid("generated call path overflows its stack bound"))?;
            peaks.insert(id, peak);
            for parent in callers.get(&id).into_iter().flatten() {
                let count = remaining.get_mut(parent).expect("retained caller");
                *count -= 1;
                if *count == 0 {
                    ready.push(*parent);
                }
            }
        }
        if peaks.len() != self.bodies.len() {
            return Err(invalid("unbounded generated call cycle"));
        }
        let stack_bytes = peaks
            .values()
            .copied()
            .max()
            .ok_or_else(|| invalid("missing generated entry"))?;
        Ok(Measured {
            footprint: NativeCodeFootprint {
                stack_bytes,
                code_bytes: text.bytes,
            },
            text,
            #[cfg(any(test, feature = "canonical-native-program"))]
            peaks,
        })
    }
}

impl NativeCodeFootprint {
    pub(super) fn fits(self, limits: NativeCompileLimits) -> bool {
        #[cfg(all(
            test,
            feature = "canonical-native-program",
            target_arch = "aarch64",
            target_os = "macos"
        ))]
        raw_frames::observe_limit(self);
        self.stack_bytes <= limits.max_stack_bytes && self.code_bytes <= limits.max_code_bytes
    }

    pub(in crate::native_artifact) fn admit(
        self,
        limits: NativeCompileLimits,
        stack: &'static str,
        code: &'static str,
    ) -> Result<()> {
        if self.fits(limits) {
            return Ok(());
        }
        limit(stack, self.stack_bytes, limits.max_stack_bytes)?;
        limit(code, self.code_bytes, limits.max_code_bytes)
    }
}

/// An object may share a section between several entries and insert
/// alignment between them. Account for each executable section once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::native_artifact) struct ObjectText {
    pub symbols: u64,
    pub bytes: u64,
}

impl ObjectText {
    pub fn verify(self, product: &ObjectProduct) -> Result<()> {
        if self != Self::read(product)? {
            return Err(invalid("emitted text disagrees with machine publication"));
        }
        Ok(())
    }

    pub fn read(product: &ObjectProduct) -> Result<Self> {
        let mut sections = BTreeSet::new();
        let mut symbols = 0u64;
        let mut bytes = 0u64;
        for &(id, defined) in product.functions.values().flatten() {
            if !defined {
                continue;
            }
            let symbol = product.object.symbol(id);
            let section = symbol
                .section
                .id()
                .ok_or_else(|| invalid("function has no text section"))?;
            let size = product.object.section(section).data().len() as u64;
            if symbol
                .value
                .checked_add(symbol.size)
                .is_none_or(|end| end > size)
            {
                return Err(invalid("function lies outside retained text"));
            }
            symbols = symbols
                .checked_add(symbol.size)
                .ok_or_else(|| invalid("object symbol sizes overflow"))?;
            if sections.insert(section) {
                bytes = bytes
                    .checked_add(size)
                    .ok_or_else(|| invalid("object text size overflows"))?;
            }
        }
        if symbols > bytes {
            return Err(invalid("function sizes exceed retained text"));
        }
        Ok(Self { symbols, bytes })
    }

    #[cfg(any(test, feature = "canonical-native-program"))]
    pub fn finalize(self, body: NativeCodeFootprint) -> Result<NativeCodeFootprint> {
        if self.symbols != body.code_bytes {
            return Err(invalid(
                "machine definitions disagree with retained object symbols",
            ));
        }
        Ok(NativeCodeFootprint {
            code_bytes: self.bytes,
            ..body
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::entity::EntityRef;

    fn add(
        bodies: &mut MachineBodies,
        id: usize,
        stack_bytes: u64,
        activation: Activation,
        calls: &[usize],
    ) -> Result<()> {
        bodies.define(
            FuncId::new(id),
            NativeCodeFootprint {
                stack_bytes,
                code_bytes: 12,
            },
            activation,
            calls.iter().copied().map(FuncId::new),
        )
    }

    #[test]
    fn sequence_nesting_and_shared_fallback_have_different_live_frames() {
        use Activation::Ordinary;
        for (nested, expected) in [(false, 224), (true, 320)] {
            let mut bodies = MachineBodies::default();
            // Repeated calls and a directly reachable retry share the last body.
            add(&mut bodies, 0, 64, Ordinary, &[1, 1, 2]).unwrap();
            add(
                &mut bodies,
                1,
                96,
                Ordinary,
                if nested { &[2] } else { &[] },
            )
            .unwrap();
            add(&mut bodies, 2, 160, Ordinary, &[]).unwrap();
            let result = bodies.measure().unwrap();
            assert_eq!(result.footprint.stack_bytes, expected);
            assert_eq!(result.peaks[&FuncId::new(0)], expected);
            assert_eq!(result.footprint.code_bytes, 36);
        }
    }

    #[test]
    fn worker_stacks_are_independent_and_keep_their_own_callees() {
        let mut bodies = MachineBodies::default();
        add(&mut bodies, 0, 64, Activation::Ordinary, &[]).unwrap();
        add(&mut bodies, 1, 96, Activation::Worker, &[3]).unwrap();
        add(&mut bodies, 2, 144, Activation::Worker, &[3]).unwrap();
        add(&mut bodies, 3, 160, Activation::Ordinary, &[]).unwrap();
        let result = bodies.measure().unwrap();
        assert_eq!(result.footprint.stack_bytes, 304);
        assert_eq!(result.peaks[&FuncId::new(0)], 64);
        assert_eq!(result.footprint.code_bytes, 48);
    }

    #[test]
    fn scoped_host_frames_apply_only_to_their_callbacks() {
        let mut calls = Calls::default();
        calls.reserve(120);
        calls.invoke(FuncId::new(1), 0);
        calls.invoke(FuncId::new(1), 32);
        calls.invoke(FuncId::new(2), 0);
        let mut bodies = MachineBodies::default();
        bodies
            .publish(
                FuncId::new(0),
                NativeCodeFootprint {
                    stack_bytes: 64,
                    code_bytes: 12,
                },
                Activation::Ordinary,
                calls,
            )
            .unwrap();
        add(&mut bodies, 1, 96, Activation::Ordinary, &[]).unwrap();
        add(&mut bodies, 2, 112, Activation::Ordinary, &[]).unwrap();
        let result = bodies.measure().unwrap();
        assert_eq!(result.footprint.stack_bytes, 64 + 32 + 96);
        assert_eq!(result.footprint.code_bytes, 36);
    }

    #[test]
    fn bounded_self_calls_stack_frames_but_not_their_sibling_calls() {
        let mut bodies = MachineBodies::default();
        add(&mut bodies, 0, 64, Activation::Ordinary, &[1]).unwrap();
        add(&mut bodies, 1, 96, Activation::Recursive(3), &[1, 2]).unwrap();
        add(&mut bodies, 2, 160, Activation::Ordinary, &[]).unwrap();
        let measured = bodies.measure().unwrap();
        let usage = measured.footprint;
        assert_eq!(usage.stack_bytes, 64 + 3 * 96 + 160);
        let limits = NativeCompileLimits {
            max_stack_bytes: 511,
            ..Default::default()
        };
        assert!(matches!(
            usage.admit(limits, "stack_bytes", "code_bytes"),
            Err(NativeCompileError::Limit {
                dimension: "stack_bytes",
                required: 512,
                limit: 511
            })
        ));
        assert!(
            usage
                .admit(
                    NativeCompileLimits {
                        max_stack_bytes: 512,
                        ..limits
                    },
                    "stack_bytes",
                    "code_bytes"
                )
                .is_ok()
        );
    }

    #[test]
    fn missing_cycles_worker_substitution_and_resource_overflow_refuse() {
        use Activation::*;
        for (target, bytes, child) in [
            (Ordinary, 8, 2),
            (Ordinary, 8, 0),
            (Worker, 8, 2),
            (Ordinary, u64::MAX, 0),
        ] {
            let mut bodies = MachineBodies::default();
            add(&mut bodies, 0, 64, Ordinary, &[1]).unwrap();
            let edge = [child];
            add(
                &mut bodies,
                1,
                bytes,
                target,
                if bytes == u64::MAX || target == Worker {
                    &[]
                } else {
                    &edge
                },
            )
            .unwrap();
            assert!(bodies.measure().is_err());
        }
        for activation in [Ordinary, Recursive(0), Recursive(2)] {
            assert!(add(&mut MachineBodies::default(), 0, u64::MAX, activation, &[0]).is_err());
        }
        let mut bodies = MachineBodies::default();
        add(&mut bodies, 0, 64, Ordinary, &[]).unwrap();
        bodies
            .define(
                FuncId::new(1),
                NativeCodeFootprint {
                    code_bytes: u64::MAX,
                    stack_bytes: 0,
                },
                Ordinary,
                [],
            )
            .unwrap();
        assert!(bodies.measure().is_err());
    }

    #[test]
    fn altered_body_inventory_cannot_shrink_the_object_limit() {
        let text = ObjectText {
            symbols: 88,
            bytes: 96,
        };
        let body = NativeCodeFootprint {
            code_bytes: 88,
            stack_bytes: 64,
        };
        let valid = text.finalize(body).unwrap();
        assert_eq!(valid.code_bytes, 96);
        assert!(
            text.finalize(NativeCodeFootprint {
                code_bytes: 24,
                ..body
            })
            .is_err()
        );
        let limits = NativeCompileLimits {
            max_code_bytes: 95,
            ..Default::default()
        };
        assert!(matches!(
            valid.admit(limits, "stack", "code"),
            Err(NativeCompileError::Limit {
                dimension: "code",
                required: 96,
                limit: 95
            })
        ));
    }
}
