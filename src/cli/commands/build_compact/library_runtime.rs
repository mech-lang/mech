//! Runtime source for the generated static library.
use mech_gpu::native_artifact::{
    CompactByteContext, CompactByteLoan, CompactInvocationError, CompactInvocationLimits,
    CompactOutput, CompactTerminal, CompactTerminalOutput, LinkedCompactProgram,
    NativeCompactModule, NativeExecutionError, NativeWorkMeter,
};
use std::{
    alloc::{GlobalAlloc, Layout},
    ffi::c_void,
    mem::{align_of, size_of},
    ptr,
    sync::OnceLock,
};

unsafe extern "C" {
    static MODULE_SYMBOL: NativeCompactModule;
    // PACKAGE_EXTRA_MODULE
    fn mi_malloc_aligned(size: usize, alignment: usize) -> *mut u8;
    fn mi_zalloc_aligned(size: usize, alignment: usize) -> *mut u8;
    fn mi_realloc_aligned(p: *mut u8, size: usize, alignment: usize) -> *mut u8;
    fn mi_free(p: *mut u8);
    fn mi_version() -> i32;
}

struct Allocator;
// SAFETY: every allocation uses the same linked mimalloc instance, including
// reallocations and destructor calls after the invocation heap is gone.
unsafe impl GlobalAlloc for Allocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: Layout guarantees the required size and alignment.
        unsafe { mi_malloc_aligned(layout.size(), layout.align()) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: Layout guarantees the required size and alignment.
        unsafe { mi_zalloc_aligned(layout.size(), layout.align()) }
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: GlobalAlloc's caller owns the pointer from this same allocator.
        unsafe { mi_realloc_aligned(p, size, layout.align()) }
    }
    unsafe fn dealloc(&self, p: *mut u8, _: Layout) {
        // SAFETY: GlobalAlloc's caller owns the pointer from this same allocator.
        unsafe { mi_free(p) }
    }
}

#[global_allocator]
static ALLOCATOR: Allocator = Allocator;

#[repr(C)]
pub struct Context {
    program: LinkedCompactProgram,
    ports: [usize; 2],
    memory: CompactByteContext,
    terminal: Option<CompactTerminal>,
    work: u64,
    stack: u64,
}

#[repr(C, align(16))]
pub struct ResultStorage([u8; 128]);

struct ResultSlot {
    cookie: u64,
    output: Option<LibraryOutput>,
}
enum LibraryOutput {
    Owned(CompactOutput),
    Terminal(CompactTerminalOutput),
}
const COOKIE: u64 = 0x4d45_4348_4446_4c31;
const _: () = {
    assert!(size_of::<ResultStorage>() == 128 && align_of::<ResultStorage>() == 16);
    assert!(size_of::<ResultSlot>() <= size_of::<ResultStorage>());
    assert!(align_of::<ResultSlot>() <= align_of::<ResultStorage>());
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Loan {
    data: *const u8,
    len: usize,
    capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Status {
    class: u64,
    native_status: u64,
    native_origin: u64,
}
fn status(class: u64) -> Status {
    Status {
        class,
        native_status: 0,
        native_origin: 0,
    }
}
fn invocation_error(error: CompactInvocationError) -> Status {
    match error {
        CompactInvocationError::ArgumentCount { .. }
        | CompactInvocationError::ArgumentKind { .. }
        | CompactInvocationError::ArgumentShape { .. } => status(1),
        CompactInvocationError::ResourceOverflow => status(3),
        CompactInvocationError::Account(NativeExecutionError::WorkLimit { .. }) => status(4),
        CompactInvocationError::StackLimit { .. } => status(5),
        CompactInvocationError::SetupAllocation | CompactInvocationError::Account(_) => status(6),
        CompactInvocationError::Native {
            status: native_status,
            origin: native_origin,
        } => Status {
            class: 7,
            native_status,
            native_origin,
        },
        CompactInvocationError::InvalidResult => status(8),
    }
}

#[derive(Clone, Copy)]
struct Range(usize, usize);
impl Range {
    fn raw(ptr: *const c_void, bytes: usize) -> Option<Self> {
        let first = ptr as usize;
        (bytes <= isize::MAX as usize && (!ptr.is_null() || bytes == 0))
            .then_some(Self(first, first.checked_add(bytes)?))
    }
    fn object<T>(ptr: *const T) -> Option<Self> {
        if ptr.is_null() || !ptr.is_aligned() {
            return None;
        }
        Self::raw(ptr.cast(), size_of::<T>())
    }
    fn overlaps(self, other: Self) -> bool {
        self.0 < self.1 && other.0 < other.1 && self.0 < other.1 && other.0 < self.1
    }
}
impl Loan {
    fn range(self) -> Option<Range> {
        if self.len > self.capacity {
            return None;
        }
        Range::raw(self.data.cast(), self.capacity)
    }

    /// # Safety
    /// The caller owns the readable initialized range and declares valid capacity.
    unsafe fn bytes<'a>(self) -> &'a [u8] {
        if self.data.is_null() {
            &[]
        } else {
            // SAFETY: the initialized byte count and pointer were checked.
            unsafe { std::slice::from_raw_parts(self.data, self.len) }
        }
    }
    /// # Safety
    /// The checked allocation remains live through the caller's borrow.
    unsafe fn borrow<'a>(self) -> CompactByteLoan<'a> {
        // SAFETY: the caller supplies a live initialized range.
        let bytes = unsafe { self.bytes() };
        // SAFETY: the caller's allocation capacity was validated as representable.
        unsafe { CompactByteLoan::new(bytes, self.capacity) }.expect("validated loan")
    }
}

// SAFETY: the caller supplies writable, disjoint pointer storage for the context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn PACKAGE_NAME_context_create_v1(
    work: u64,
    memory: u64,
    stack: u64,
    out: *mut *mut Context,
) -> Status {
    // SAFETY: the caller provides the same output pointer contract.
    unsafe { create_context(PACKAGE_DEFAULT_ID, work, memory, stack, out) }
}

#[cfg(PACKAGE_LEVELS)]
// SAFETY: the caller supplies writable, disjoint pointer storage for the context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn PACKAGE_NAME_context_create_level_v1(
    level: u32,
    work: u64,
    memory: u64,
    stack: u64,
    out: *mut *mut Context,
) -> Status {
    // SAFETY: the caller provides the same output pointer contract.
    unsafe { create_context(level, work, memory, stack, out) }
}

unsafe fn create_context(
    level: u32,
    work: u64,
    memory: u64,
    stack: u64,
    out: *mut *mut Context,
) -> Status {
    if Range::object(out).is_none() {
        return status(1);
    }
    // SAFETY: out points to writable storage supplied by the caller.
    unsafe { out.write(ptr::null_mut()) };
    if work == 0 || memory == 0 || stack == 0 {
        return status(1);
    }
    // A cell belongs to one link-time symbol, even when several entries
    // accept the same argument shapes. No shared invocation state.
    static PRIMARY: OnceLock<Option<LinkedCompactProgram>> = OnceLock::new();
    // PACKAGE_EXTRA_CELLS
    // SAFETY: the package builder linked these immutable, checked modules.
    let (module, cell, ports) = unsafe {
        match level {
            PACKAGE_DEFAULT_ID => (&MODULE_SYMBOL, &PRIMARY, [INPUT_INDEX, PREFIX_INDEX]),
            // PACKAGE_LEVEL_ARM
            _ => return status(1),
        }
    };
    // SAFETY: this is the pinned allocator linked into the archive.
    if unsafe { mi_version() } != 217 {
        return status(2);
    }
    let Some(verified) = cell.get_or_init(|| {
        // SAFETY: the relocations and adapter are immutable for the life
        // of this static library. A malformed binding remains a failure.
        let program = unsafe { LinkedCompactProgram::from_compiled_module(module) }.ok()?;
        program.byte_loans()?;
        Some(program)
    }) else {
        return status(2);
    };
    let memory = CompactByteContext::new(memory);
    let terminal = verified.prepare_terminal(&memory, work, stack);
    let context = Box::new(Context {
        program: verified.fresh_instance(),
        ports,
        memory,
        terminal,
        work,
        stack,
    });
    // SAFETY: out remains writable and ownership transfers to the caller.
    unsafe { out.write(Box::into_raw(context)) };
    status(0)
}

// SAFETY: a nonnull context comes from create and is exclusively owned.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn PACKAGE_NAME_context_destroy_v1(context: *mut Context) {
    if Range::object(context).is_some() {
        // SAFETY: by contract this is the original Box and has no live call.
        unsafe { drop(Box::from_raw(context)) };
    }
}

// SAFETY: storage is uninitialized, writable, aligned and exclusive.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn PACKAGE_NAME_result_init_v1(raw: *mut ResultStorage) -> Status {
    if Range::object(raw).is_none() {
        return status(1);
    }
    // SAFETY: ResultSlot fits completely inside the supplied exclusive storage.
    unsafe {
        raw.cast::<ResultSlot>().write(ResultSlot {
            cookie: COOKIE,
            output: None,
        })
    };
    status(0)
}

// SAFETY: storage is a live initialized result and is shared for this read.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn PACKAGE_NAME_result_view_v1(raw: *const ResultStorage) -> Loan {
    let empty = Loan {
        data: ptr::null(),
        len: 0,
        capacity: 0,
    };
    if Range::object(raw).is_none() {
        return empty;
    }
    // SAFETY: the caller promises a live initialized result slot.
    let slot = unsafe { &*raw.cast::<ResultSlot>() };
    if slot.cookie != COOKIE {
        return empty;
    }
    match &slot.output {
        Some(LibraryOutput::Terminal(row)) => Loan {
            data: row.as_slice().as_ptr(),
            len: row.as_slice().len(),
            capacity: row.capacity(),
        },
        Some(LibraryOutput::Owned(CompactOutput::Bytes(row))) => Loan {
            data: if row.capacity() == 0 {
                ptr::null()
            } else {
                row.as_slice().as_ptr()
            },
            len: row.len(),
            capacity: row.capacity(),
        },
        _ => empty,
    }
}

// SAFETY: storage is a live initialized result and is exclusive for release.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn PACKAGE_NAME_result_release_v1(raw: *mut ResultStorage) -> Status {
    if Range::object(raw).is_none() {
        return status(1);
    }
    // SAFETY: the caller promises a live, exclusive result slot.
    let slot = unsafe { &mut *raw.cast::<ResultSlot>() };
    if slot.cookie != COOKIE {
        return status(1);
    }
    slot.output = None;
    status(0)
}

// SAFETY: context and result are live. The caller keeps both byte loans
// readable and prevents use of a view after successful replacement.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn PACKAGE_NAME_invoke_v1(
    context: *const Context,
    input: Loan,
    prefix: Loan,
    result: *mut ResultStorage,
) -> Status {
    let (Some(context_range), Some(result_range), Some(input_range), Some(prefix_range)) = (
        Range::object(context),
        Range::object(result),
        input.range(),
        prefix.range(),
    ) else {
        return status(1);
    };
    if context_range.overlaps(result_range)
        || [input_range, prefix_range]
            .iter()
            .any(|r| r.overlaps(context_range) || r.overlaps(result_range))
    {
        return status(1);
    }
    // SAFETY: both objects are live and are disjoint from the byte loans.
    let context = unsafe { &*context };
    let slot = result.cast::<ResultSlot>();
    // SAFETY: the caller promises that the result header was initialized.
    if unsafe { (*slot).cookie } != COOKIE {
        return status(1);
    }
    if let Some(terminal) = &context.terminal {
        let [a, b] = context.ports;
        // SAFETY: the caller validated the ranges and lends them until
        // invocation ends, including an earlier output used as a prefix.
        let rows = unsafe {
            [
                (input.bytes(), input.capacity),
                (prefix.bytes(), prefix.capacity),
            ]
        };
        if let Some(output) = terminal.try_append([rows[a], rows[b]]) {
            // SAFETY: the new lease owns independent backing and the input
            // borrows ended before releasing any previous result.
            unsafe { (*slot).output = Some(LibraryOutput::Terminal(output)) };
            return status(0);
        }
    }
    // SAFETY: ranges and the result cookie were checked above. A declined
    // terminal append leaves the old result and both loans untouched.
    unsafe { invoke_owned(context, input, prefix, slot) }
}

// Keep the full invocation's stack frame off the terminal path.
// SAFETY: the validated loans stay readable until the exclusive slot is
// replaced. An old output may supply either loan.
#[inline(never)]
unsafe fn invoke_owned(
    context: &Context,
    input: Loan,
    prefix: Loan,
    slot: *mut ResultSlot,
) -> Status {
    let Ok(mut meter) = NativeWorkMeter::new(context.work) else {
        return status(4);
    };
    let mut staged = None;
    {
        // SAFETY: the caller's allocation stays alive until invocation returns.
        let loans = unsafe { [input.borrow(), prefix.borrow()] };
        let invocation = context.program.byte_loans().expect("checked at creation");
        let [input_index, prefix_index] = context.ports;
        if let Err(error) = invocation.invoke_in_context(
            [loans[input_index], loans[prefix_index]],
            &mut meter,
            &context.memory,
            CompactInvocationLimits {
                max_native_stack_bytes: context.stack,
            },
            &mut staged,
        ) {
            return invocation_error(error);
        }
    }
    // SAFETY: both loans have ended. The caller supplies exclusive access to
    // the initialized slot, including when the old result provided the prefix.
    unsafe { (*slot).output = staged.map(LibraryOutput::Owned) };
    status(0)
}
