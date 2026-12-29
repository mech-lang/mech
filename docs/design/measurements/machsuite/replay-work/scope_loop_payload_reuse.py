"""Keep allocation reuse for loops which carry a bank above small scratch capacity."""
from pathlib import Path

native = Path("hosts/gpu/src/native_artifact")
runtime = native / "compact_runtime"
compiler = native / "program/compact"


def edit(path, old, new):
    text = path.read_text()
    assert text.count(old) == 1, (path, old)
    path.write_text(text.replace(old, new, 1))


edit(runtime / "small_scratch.rs", '''#[cfg(feature = "canonical-native-program")]
pub(crate) fn reusable_payload_size(bytes: usize) -> bool {''',
    '''#[cfg(feature = "canonical-native-program")]
pub(crate) fn loop_payload_exceeds_scratch(bytes: usize) -> bool {
    size_class(bytes).is_none() && SmallScratch::permits_loop_payload(bytes)
}

#[cfg(feature = "canonical-native-program")]
pub(crate) fn reusable_payload_size(bytes: usize) -> bool {''')
edit(runtime / "mod.rs", "pub(crate) use small_scratch::reusable_payload_size;",
     "pub(crate) use small_scratch::{loop_payload_exceeds_scratch, reusable_payload_size};")
edit(runtime / "mod.rs",
    """        if record.alignment_and_mapping == Owner::LOOP_F64 {
            let base = NonNull::new(data).ok_or(INVALID)?;
            if !self.registry().scratch.save_loop_payload(base, bytes) {
                // SAFETY: the registered owner held the original allocation.
                unsafe { dealloc(data, layout) };
            }
            // SAFETY: the owner and payload have independent backing.
            unsafe { self.retire_record(owner) };
        } else if let Some(registry) = self""",
    """        if let Some(registry) = self""")
edit(runtime / "mod.rs",
    """        let alignment = unsafe { (*owner).alignment() };
        match Layout::from_size_align(bytes, alignment) {
            Ok(layout) => Ok(Some(layout)),
            Err(_) => {""",
    """        let alignment = unsafe { (*owner).alignment_and_mapping } & !Owner::MAPPED;
        match Layout::from_size_align(bytes, alignment) {
            Ok(layout) => Ok(Some(layout)),
            Err(_) if alignment == Owner::LOOP_F64 => {
                // SAFETY: the regular release checked the registered owner.
                unsafe { self.release_loop_payload(owner, bytes)? };
                Ok(None)
            }
            Err(_) => {""")
edit(runtime / "mod.rs",
    """    #[inline(always)]
    unsafe fn release_layout(""",
    """    unsafe fn release_loop_payload(
        &mut self,
        owner: *mut Owner,
        bytes: usize,
    ) -> Result<(), u64> {
        // SAFETY: the owner is live, registered here, and has zero references.
        let record = unsafe { &*owner };
        let slot = record.slot;
        let base = NonNull::new(record.data).ok_or(INVALID)?;
        if !self.registry().scratch.save_loop_payload(base, bytes) {
            let layout = Layout::from_size_align(bytes, std::mem::align_of::<u64>())
                .map_err(|_| INVALID)?;
            // SAFETY: the owner transfers the exact original allocation.
            unsafe { dealloc(base.as_ptr(), layout) };
        }
        // SAFETY: the standalone payload and its owner have separate backing.
        unsafe { self.retire_record(owner) };
        self.remove_slot(slot);
        self.counters.live_payload_bytes -= bytes as u64;
        Ok(())
    }

    #[inline(always)]
    unsafe fn release_layout(""")
edit(compiler / "allocation_stubs.rs",
    '''/// Use the reusable backing class at fixed-size numeric allocation sites in a
/// loop. The provider still validates the allocation and bounded workspace.
pub(super) fn reuse_in_loops<M: Module>(
    module: &mut M,
    context: &mut Context,
) -> Result<usize, NativeCompileError> {''',
    '''/// Enable larger reusable backing when a reachable tail carries fixed-size
/// matrix state whose storage exceeds the ordinary scratch classes.
pub(super) fn carries_large_matrix(plan: &mech_engine::native_artifact::NativeProgramArtifactPlan,
                                   flow: &super::flow::Flow) -> bool {
    use mech_core::{DimensionExpr, FloatWidth, SchemaBody};
    use mech_engine::native_artifact::NativeControlLoop;

    fn has_large_matrix(body: &SchemaBody) -> bool {
        match body {
            SchemaBody::Matrix { element, dimensions }
                if matches!(element.as_ref(), SchemaBody::FloatingPoint(FloatWidth::W64)) =>
            {
                dimensions.iter().try_fold(8_u64, |bytes, axis| {
                    let DimensionExpr::Constant(cells) = axis else { return None; };
                    bytes.checked_mul(*cells)
                })
                .and_then(|bytes| usize::try_from(bytes).ok())
                .is_some_and(crate::native_artifact::compact_runtime::loop_payload_exceeds_scratch)
            }
            SchemaBody::Tuple(fields) => fields.iter().any(has_large_matrix),
            SchemaBody::Record(fields) => fields.iter().any(|field| has_large_matrix(&field.schema)),
            SchemaBody::Enum { variants, .. } => variants.iter()
                .filter_map(|variant| variant.payload.as_ref()).any(has_large_matrix),
            SchemaBody::Option(payload) => has_large_matrix(payload),
            _ => false,
        }
    }

    plan.iterations().iter().any(|control| {
        let NativeControlLoop::Tail(tail) = control else { return false; };
        flow.reachable[tail.latch() as usize]
            && has_large_matrix(plan.values()[tail.carrier().get() as usize].definition().body())
    })
}

/// Select reusable backing only for calls that are reached inside loops.
/// The provider still validates each allocation and bounded workspace.
pub(super) fn reuse_in_loops<M: Module>(
    module: &mut M,
    context: &mut Context,
    reuse_register_backing: bool,
) -> Result<usize, NativeCompileError> {''')
edit(compiler / "allocation_stubs.rs",
    '''                    if params == [word; 5]
                        && returns == [word; 2]
                        && constant(f, *zeroed) == Some(0) =>''',
    '''                    if reuse_register_backing
                        && params == [word; 5]
                        && returns == [word; 2]
                        && constant(f, *zeroed) == Some(0) =>''')
edit(compiler / "emit.rs",
    "            let reused = super::allocation_stubs::reuse_in_loops(module, &mut context)?;",
    """            let reusable = super::allocation_stubs::carries_large_matrix(plan, &flow);
            let reused = super::allocation_stubs::reuse_in_loops(module, &mut context, reusable)?;""")
