//! Storage, CLI formatting and general range scheduling; all callbacks are native.
use mech_engine::native_sequence::control::{ControlKind, scalar_lanes};
use rayon::prelude::*;
use std::fmt::Write as _;
use std::{
    cell::RefCell,
    io::{BufWriter, Stdout, Write},
};
type Entry = unsafe extern "C" fn(*const u64, *mut u64) -> u64;
type Range = unsafe extern "C" fn(u64, u64, *const u64, *mut u64) -> u64;
type Scan = unsafe extern "C" fn(u64, *const u64, *mut u8, *mut u64) -> u64;
type ScanProducer = unsafe extern "C" fn(u64, *const u64, *mut u32, *mut u64) -> u64;
type ScanMapper = unsafe extern "C" fn(u64, *const u32, *mut u8, *mut u64) -> u64;

pub(super) fn signed_fields(kind: &ControlKind) -> Vec<bool> {
    scalar_lanes(kind)
        .into_iter()
        .map(|kind| kind == ControlKind::SignedInteger)
        .collect()
}

pub(super) fn reducer_codes(kind: &ControlKind, reducers: &[String]) -> Result<Vec<u8>, String> {
    let kinds = scalar_lanes(kind);
    if kinds.len() != reducers.len() {
        return Err("reducer field count mismatch".into());
    }
    kinds
        .iter()
        .zip(reducers)
        .map(|(kind, reducer)| match (kind, reducer.as_str()) {
            (ControlKind::Integer, "sum") => Ok(0),
            (ControlKind::Integer, "max") => Ok(1),
            (ControlKind::SignedInteger, "sum") => Ok(2),
            (ControlKind::SignedInteger, "max") => Ok(3),
            _ => Err("unsupported typed reducer".into()),
        })
        .collect()
}

pub(super) fn reduction_identity(codes: &[u8]) -> Vec<u64> {
    codes
        .iter()
        .map(|&code| if code == 3 { i64::MIN as u64 } else { 0 })
        .collect()
}

pub(super) fn reduction_window() -> usize {
    rayon::current_num_threads().saturating_mul(4).max(1)
}

pub(super) fn reduce_values(left: &mut [u64], right: &[u64], codes: &[u8]) -> Result<(), String> {
    if left.len() != right.len() || left.len() != codes.len() {
        return Err("reducer field count mismatch".into());
    }
    for ((left, &right), &code) in left.iter_mut().zip(right).zip(codes) {
        *left = match code {
            0 => left
                .checked_add(right)
                .ok_or("unsigned reduction overflow")?,
            1 => (*left).max(right),
            2 => {
                ((*left as i64)
                    .checked_add(right as i64)
                    .ok_or("signed reduction overflow")?) as u64
            }
            3 => (*left as i64).max(right as i64) as u64,
            _ => return Err("unsupported typed reducer".into()),
        };
    }
    Ok(())
}

pub(super) fn format_fields(
    format: &str,
    fields: &[u64],
    signed: &[bool],
) -> Result<String, String> {
    if !signed.is_empty() && fields.len() != signed.len() {
        return Err("format signedness count mismatch".into());
    }
    let mut text = String::new();
    let mut rest = format;
    for (field, &value) in fields.iter().enumerate() {
        let at = rest.find('{').ok_or("format field count mismatch")?;
        text.push_str(&rest[..at]);
        let (is_signed, width) = if rest[at..].starts_with("{:i64}") {
            (true, 6)
        } else if rest[at..].starts_with("{}") {
            (signed.get(field).copied().unwrap_or(false), 2)
        } else {
            return Err("unsupported format field".into());
        };
        if is_signed {
            write!(&mut text, "{}", value as i64).map_err(|error| error.to_string())?;
        } else {
            write!(&mut text, "{value}").map_err(|error| error.to_string())?;
        }
        rest = &rest[at + width..];
    }
    if rest.contains(['{', '}']) {
        return Err("format field count mismatch".into());
    }
    text.push_str(rest);
    Ok(text)
}
struct OutputSession {
    writer: BufWriter<Stdout>,
    error: Option<String>,
}
impl OutputSession {
    fn write(&mut self, bytes: &[u8]) -> u64 {
        if let Err(error) = self.writer.write_all(bytes) {
            self.error = Some(error.to_string());
            6
        } else {
            0
        }
    }
}
thread_local! {
    static OUTPUT: RefCell<Option<OutputSession>> = const { RefCell::new(None) };
}
pub(super) fn write_bytes(bytes: &[u8]) -> u64 {
    OUTPUT.with(|output| {
        let mut output = output.borrow_mut();
        let Some(session) = output.as_mut() else {
            return 6;
        };
        session.write(bytes)
    })
}

/// Run an admitted scalar callback in an exclusively projected core memory arena.
/// The realization is the sole physical storage authority. No per-record host
/// allocation, ownership registry, or benchmark-specific allocator is involved.
/// # Safety
/// The same-object emitter supplies a matching synchronous callback, initialized
/// scalar arguments and exact exclusive output storage. Its scoped-reference
/// type rules prohibit references in the callback arguments or return values.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_control_ref_arena(
    capacity: u64,
    arity: u64,
    layout: u64,
    function: u64,
    arguments: *const u64,
    argument_count: u64,
    output: *mut u64,
) -> u64 {
    use mech_core::{
        AllocationPlan, AllocationRole, ArenaBackingKind, ArenaPlacement, ArenaPlan, IntegerWidth,
        MemoryArenaId, MemoryBudgetLimits, MemoryDomain, MemoryLifetime, MemoryObjectId,
        MemoryObjectOwner, MemorySpace, PlannedSlotKind, PortDirection, ResourceDemand,
        RuntimePlanView, ScalarMemoryKind,
    };
    if capacity == 0
        || !(1..=32).contains(&arity)
        || layout == 0
        || function == 0
        || argument_count > 32
    {
        return 9;
    }
    let Some(bytes) = capacity
        .checked_mul(arity)
        .and_then(|n| n.checked_mul(8))
        .filter(|&n| n <= isize::MAX as u64)
    else {
        return 9;
    };
    let Ok(domain) = MemoryDomain::new() else {
        return 9;
    };
    let Ok(revision) = domain.issue_plan_revision() else {
        return 9;
    };
    let arena = MemoryArenaId::new(0);
    let object = MemoryObjectId::new(0);
    let allocations = [AllocationPlan {
        id: object,
        owner: MemoryObjectOwner::DirectCallPort {
            call: 0,
            direction: PortDirection::Output,
            port: 0,
        },
        role: AllocationRole::FixedStorage,
        slot: Some(PlannedSlotKind::FixedScalar(ScalarMemoryKind::Unsigned(
            IntegerWidth::W64,
        ))),
        space: MemorySpace::Host,
        current_bytes: bytes,
        capacity_bytes: bytes,
        payload_block_capacity: 0,
        alignment: 8,
        lifetime: MemoryLifetime::Activation,
        placement: ArenaPlacement { arena, offset: 0 },
        reuse_group: None,
    }];
    let arenas = [ArenaPlan {
        id: arena,
        space: MemorySpace::Host,
        backing: ArenaBackingKind::ContiguousBytes,
        alignment: 8,
        capacity_bytes: bytes,
        members: vec![object].into_boxed_slice(),
    }];
    let Ok(reservation) = domain.prepare_realization(RuntimePlanView::for_call(
        revision,
        &allocations,
        &arenas,
        ResourceDemand {
            activation_bytes: bytes,
            ..ResourceDemand::default()
        },
        0,
        MemoryBudgetLimits::default(),
        &[],
        1,
        &[],
    )) else {
        return 9;
    };
    let Ok(realized) = domain.materialize(reservation) else {
        return 9;
    };
    // Each generated allocation stores all fields before publishing the new
    // cursor. Readers validate the handle against that cursor, and frame exit
    // retires the suffix. Empty slots and padding must never be read.
    let Ok(mut storage) = domain.project_host_arena::<mech_core::UninitArenaWord>(
        &realized,
        arena,
        (bytes / 8) as usize,
    ) else {
        return 9;
    };
    let mut context = super::RefArenaContext {
        base: storage.as_mut_ptr().cast::<u64>(),
        capacity,
        cursor: 0,
        arity,
        layout,
    };
    type Callback = unsafe extern "C" fn(*mut super::RefArenaContext, *const u64, *mut u64) -> u64;
    // SAFETY: the private callback is emitted in the same object with this exact
    // ABI. Context and its exclusive typed projection stay live synchronously;
    // callback admission prevents references escaping this realization.
    unsafe {
        std::mem::transmute::<usize, Callback>(function as usize)(&mut context, arguments, output)
    }
}

/// Format unsigned scalar fields during ordered native source effects.
/// # Safety
/// Source-owned literal bytes and initialized values remain live for the exact
/// admitted lengths. Neither pointer escapes this synchronous formatting call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_control_print(
    format: *const u8,
    length: u64,
    fields: *const u64,
    count: u64,
) -> u64 {
    if length > 4096 || count > 32 {
        return 6;
    }
    // SAFETY: same-object print expression provides a nonempty literal and its exact length.
    let bytes = unsafe { std::slice::from_raw_parts(format, length as usize) };
    let Ok(format) = std::str::from_utf8(bytes) else {
        return 6;
    };
    // SAFETY: admitted print field count matches its private initialized scalar stack region.
    let fields = unsafe { std::slice::from_raw_parts(fields, count as usize) };
    let mut text = String::new();
    let mut rest = format;
    for value in fields {
        let Some((before, after)) = rest.split_once("{}") else {
            return 6;
        };
        text.push_str(before);
        use std::fmt::Write;
        if write!(&mut text, "{value}").is_err() {
            return 6;
        }
        rest = after;
    }
    if rest.contains(['{', '}']) {
        return 6;
    }
    text.push_str(rest);
    write_bytes(text.as_bytes())
}

/// Format scalar fields using signedness emitted from their source IR kinds.
/// # Safety
/// All pointers and exact lengths belong to one admitted native object.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_control_print_typed(
    format: *const u8,
    length: u64,
    fields: *const u64,
    count: u64,
    signed: *const u8,
) -> u64 {
    if length > 4096 || count > 32 {
        return 6;
    }
    // SAFETY: the compiler supplies initialized tables for the exact lengths.
    let (bytes, fields, codes) = unsafe {
        (
            std::slice::from_raw_parts(format, length as usize),
            std::slice::from_raw_parts(fields, count as usize),
            std::slice::from_raw_parts(signed, count as usize),
        )
    };
    let Ok(format) = std::str::from_utf8(bytes) else {
        return 6;
    };
    if codes.iter().any(|&code| code > 1) {
        return 6;
    }
    let signed = codes.iter().map(|&code| code == 1).collect::<Vec<_>>();
    match format_fields(format, fields, &signed) {
        Ok(text) => write_bytes(text.as_bytes()),
        Err(_) => 6,
    }
}

/// Run the object and its source-derived IO descriptor emitted together.
/// # Safety
/// `entry` must obey the admitted native ABI and match this compiler descriptor.
pub unsafe fn run_cli(entry: Entry, descriptor: &str) -> Result<(), String> {
    let spec: serde_json::Value = serde_json::from_str(descriptor).map_err(|e| e.to_string())?;
    let required = spec["arguments"].as_u64().ok_or("argument descriptor")? as usize;
    let count = spec["outputs"].as_u64().ok_or("output descriptor")? as usize;
    let args = std::env::args()
        .skip(1)
        .map(|s| {
            s.parse::<u64>()
                .map_err(|_| "expected unsigned integer arguments".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    if args.len() < required || required > 32 || count > 64 {
        return Err("missing arguments or malformed native descriptor".into());
    }
    execute(&spec, &args, |args, output| {
        // SAFETY: caller binds this entry to the source-derived descriptor.
        let status = unsafe { entry(args.as_ptr(), output.as_mut_ptr()) };
        if status == 0 {
            Ok(())
        } else {
            Err(format!(
                "native control error {status}: bounds, arithmetic domain or range callback"
            ))
        }
    })
}

pub(super) fn execute(
    spec: &serde_json::Value,
    args: &[u64],
    run: impl FnOnce(&[u64], &mut [u64]) -> Result<(), String>,
) -> Result<(), String> {
    let required = spec["arguments"].as_u64().ok_or("argument descriptor")? as usize;
    let count = spec["outputs"].as_u64().ok_or("output descriptor")? as usize;
    let format = spec["format"].as_str().ok_or("format descriptor")?;
    // Absent metadata preserves decoding of retained unsigned descriptors.
    let signed: Vec<bool> = spec
        .get("output_signed")
        .map(|value| serde_json::from_value(value.clone()).map_err(|error| error.to_string()))
        .transpose()?
        .unwrap_or_default();
    if args.len() < required || required > 32 || count > 64 {
        return Err("missing arguments or malformed descriptor".into());
    }
    if !signed.is_empty() && signed.len() != count {
        return Err("format signedness count mismatch".into());
    }
    let mut output = vec![0; count];
    let streaming = spec["stream_output"].as_bool().unwrap_or(false);
    if streaming {
        OUTPUT.with(|out| {
            let mut out = out.borrow_mut();
            if out.is_some() {
                return Err("nested output sessions unsupported".to_string());
            }
            *out = Some(OutputSession {
                writer: BufWriter::with_capacity(1048576, std::io::stdout()),
                error: None,
            });
            Ok(())
        })?;
    }
    let result = if spec["big_integers"].as_bool().unwrap_or(false) {
        super::bigint::with_session(|| run(args, &mut output)).and_then(|result| result)
    } else {
        run(args, &mut output)
    };
    if streaming {
        let mut session = OUTPUT
            .with(|out| out.borrow_mut().take())
            .ok_or("missing output session")?;
        session.writer.flush().map_err(|e| e.to_string())?;
        if let Some(error) = session.error {
            return Err(error);
        }
    }
    result?;
    let stdout = std::io::stdout();
    let mut writer = stdout.lock();
    let formatted = format_fields(format, &output, &signed)?;
    writer
        .write_all(formatted.as_bytes())
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Serialize constant text from an admitted object during its synchronous entry.
/// # Safety
/// The bytes must be initialized and remain live for the provided length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_control_write(bytes: *const u8, length: u64) -> u64 {
    let Ok(length) = usize::try_from(length) else {
        return 6;
    };
    if length == 0 {
        return write_bytes(&[]);
    }
    // SAFETY: the same-object emitter owns this immutable constant and exact length.
    write_bytes(unsafe { std::slice::from_raw_parts(bytes, length) })
}

/// Stream a stateful source scan through bounded byte storage and general wrapping.
/// # Safety
/// The callback and initialized scalar-state/separator regions come from one
/// admitted object. Output state is an exclusive region of exactly `fields` u64s.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_control_scan(
    count: u64,
    initial: *const u64,
    fields: u64,
    callback: u64,
    width: u64,
    separator: *const u8,
    separator_length: u64,
    buffer_size: u64,
    final_state: *mut u64,
) -> u64 {
    if fields == 0
        || fields > 32
        || callback == 0
        || buffer_size == 0
        || buffer_size > 1048576
        || separator_length > 4096
    {
        return 6;
    }
    let Ok(width) = usize::try_from(width) else {
        return 6;
    };
    let block = buffer_size as usize;
    let cap = if width == 0 {
        block
    } else {
        let Some(cap) = block.checked_add(
            block
                .div_ceil(width)
                .saturating_add(1)
                .saturating_mul(separator_length as usize),
        ) else {
            return 6;
        };
        if cap > 67108864 {
            return 6;
        }
        cap
    };
    // SAFETY: compiler-owned state pointers have fields initialized u64s and
    // disjoint output storage; the callback signature matches its emitted ABI.
    let mut state = unsafe { std::slice::from_raw_parts(initial, fields as usize) }.to_vec();
    let separator = if separator_length == 0 {
        &[][..]
    } else {
        // SAFETY: same-object constant byte length checked above; zero avoids a null slice.
        unsafe { std::slice::from_raw_parts(separator, separator_length as usize) }
    };
    // SAFETY: same-object admission binds this pointer to the exact four-argument Scan ABI.
    let function = unsafe { std::mem::transmute::<usize, Scan>(callback as usize) };
    let mut next = vec![0; fields as usize];
    let mut bytes = vec![0; block];
    let mut wrapped = Vec::with_capacity(cap);
    let mut remaining = count;
    let mut column = 0;
    while remaining > 0 {
        let length = remaining.min(buffer_size) as usize;
        // SAFETY: immutable state and exclusive next/byte buffers are live,
        // initialized and exact sized; the synchronous callback runs no host IO.
        let status = unsafe {
            function(
                length as u64,
                state.as_ptr(),
                bytes.as_mut_ptr(),
                next.as_mut_ptr(),
            )
        };
        if status != 0 {
            return status;
        }
        std::mem::swap(&mut state, &mut next);
        let status = write_scan_block(
            &bytes[..length],
            width,
            separator,
            &mut column,
            &mut wrapped,
        );
        if status != 0 {
            return status;
        }
        remaining -= length as u64;
    }
    if column != 0 {
        let status = write_bytes(separator);
        if status != 0 {
            return status;
        }
    }
    // SAFETY: native entry supplied exclusive final-state storage; all callbacks
    // have completed and the source state allocation is separate from that region.
    unsafe {
        std::ptr::copy_nonoverlapping(state.as_ptr(), final_state, fields as usize);
    }
    0
}

/// Schedule independent blocks with compiler-proven initial states. The
/// original scan callback still evaluates every transition and emits every
/// byte. Ordered publication retains the first failing block and its prefix.
///
/// # Safety
/// The ordinary scan ABI applies. The compiler proves the single-state step
/// pure, finite, and affine modulo m, with (mul, add) its exact block stride.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_control_scan_blocks(
    count: u64,
    initial: *const u64,
    fields: u64,
    callback: u64,
    width: u64,
    separator: *const u8,
    separator_length: u64,
    buffer_size: u64,
    final_state: *mut u64,
    mul: u64,
    add: u64,
    m: u64,
) -> u64 {
    let fallback = || {
        // SAFETY: forward the same admitted arguments without changing them.
        unsafe {
            mech_control_scan(
                count,
                initial,
                fields,
                callback,
                width,
                separator,
                separator_length,
                buffer_size,
                final_state,
            )
        }
    };
    if fields != 1
        || callback == 0
        || !(1024..=1048576).contains(&buffer_size)
        || !(2..=u32::MAX as u64).contains(&m)
        || mul >= m
        || add >= m
        || separator_length > 4096
        || count < (buffer_size * 2).max(131072)
    {
        return fallback();
    }
    // SAFETY: the admitted initial scalar belongs to the enclosing native call.
    let mut state = unsafe { *initial };
    if state >= m {
        return fallback();
    }
    let size = buffer_size as usize;
    let Ok(width) = usize::try_from(width) else {
        return fallback();
    };
    // A block can start partway through a row. At most ceil(size / width)
    // separators can fall in it, including the end of a preceding row.
    let cap = if width == 0 {
        size
    } else {
        let Some(cap) = size
            .div_ceil(width)
            .checked_mul(separator_length as usize)
            .and_then(|extra| size.checked_add(extra))
        else {
            return fallback();
        };
        cap
    };
    // Leave enough work to steal as workers finish at different times.
    // Both formatted buffers together occupy at most 16 MiB.
    let workers = rayon::current_num_threads();
    let window = workers
        .saturating_mul(8)
        .min(128)
        .min((8 << 20) / cap)
        .min(usize::try_from(count.div_ceil(buffer_size)).unwrap_or(usize::MAX));
    if workers < 2 || window < 2 {
        return fallback();
    }
    // SAFETY: the emitted object binds this callback to the Scan ABI.
    let step = unsafe { std::mem::transmute::<usize, Scan>(callback as usize) };
    let sep = if separator_length == 0 {
        &[][..]
    } else {
        // SAFETY: nonempty separator is immutable for the entire call.
        unsafe { std::slice::from_raw_parts(separator, separator_length as usize) }
    };
    struct Block<'a> {
        seed: u64,
        length: usize,
        column: usize,
        bytes: &'a mut [u8],
        next: u64,
        status: u64,
    }
    let mut output = vec![0; window * cap];
    let mut ready = Vec::new();
    let mut ready_len = 0;
    let mut remaining = count;
    let mut column = 0;
    while remaining > 0 {
        let used = (window as u64).min(remaining.div_ceil(buffer_size)) as usize;
        let mut batch = Vec::with_capacity(used);
        let mut rest = output.as_mut_slice();
        for _ in 0..used {
            let length = remaining.min(buffer_size) as usize;
            let start = column;
            // column + length cannot exceed the original u64 scan count.
            let rows = if width == 0 {
                0
            } else {
                let end = start as u64 + length as u64;
                column = (end % width as u64) as usize;
                (end / width as u64) as usize
            };
            let (bytes, tail) = rest.split_at_mut(length + rows * sep.len());
            rest = tail;
            batch.push(Block {
                seed: state,
                length,
                column: start,
                bytes,
                next: 0,
                status: 0,
            });
            remaining -= length as u64;
            state = (mul * state + add) % m;
        }
        // Keep the writer on the calling thread (it owns the output
        // session). Workers only borrow the other, disjoint batch. Joining
        // the scope before recycling storage also orders any errors.
        let status = rayon::in_place_scope(|scope| {
            scope.spawn(|_| {
                batch.par_iter_mut().for_each(|block| {
                    // Generate into the end of this block's exclusive output slice.
                    // Formatting moves bytes left, never over unread input.
                    let offset = block.bytes.len() - block.length;
                    // SAFETY: the suffix has exactly length bytes. Each callback sees
                    // an independent seed and exclusive byte and output-state buffers.
                    block.status = unsafe {
                        step(
                            block.length as u64,
                            &block.seed,
                            block.bytes[offset..].as_mut_ptr(),
                            &mut block.next,
                        )
                    };
                    if block.status == 0 && offset != 0 {
                        wrap_in_place(block.bytes, offset, block.column, width, sep);
                    }
                });
            });
            if ready_len == 0 {
                0
            } else {
                write_bytes(&ready[..ready_len])
            }
        });
        if status != 0 {
            return status;
        }
        let mut prefix = 0;
        let mut failure = 0;
        for block in batch {
            if block.status != 0 {
                failure = block.status;
                break;
            }
            if block.length == size && block.next != (mul * block.seed + add) % m {
                failure = 6;
                break;
            }
            prefix += block.bytes.len();
            state = block.next;
        }
        // Flush through the first failing block's predecessor, never
        // publishing any bytes from that block or a speculative successor.
        if failure != 0 || remaining == 0 {
            if prefix != 0 {
                let status = write_bytes(&output[..prefix]);
                if status != 0 {
                    return status;
                }
            }
            if failure != 0 {
                return failure;
            }
        } else {
            ready_len = prefix;
            std::mem::swap(&mut ready, &mut output);
            output.resize(window * cap, 0);
        }
    }
    if column != 0 {
        let status = write_bytes(sep);
        if status != 0 {
            return status;
        }
    }
    // SAFETY: all callbacks have joined and final_state holds one exclusive scalar.
    unsafe { *final_state = state };
    0
}

/// The scratch prefix holds exactly the space needed for complete rows.
/// Once the last separator is inserted the remaining suffix is in place.
fn wrap_in_place(bytes: &mut [u8], mut read: usize, column: usize, width: usize, sep: &[u8]) {
    let mut write = 0;
    let mut part = width - column;
    while read > write {
        bytes.copy_within(read..read + part, write);
        read += part;
        write += part;
        bytes[write..write + sep.len()].copy_from_slice(sep);
        write += sep.len();
        part = width;
    }
}

fn write_scan_block(
    bytes: &[u8],
    width: usize,
    separator: &[u8],
    column: &mut usize,
    wrapped: &mut Vec<u8>,
) -> u64 {
    if width == 0 {
        return write_bytes(bytes);
    }
    wrapped.clear();
    let mut position = 0;
    while position < bytes.len() {
        let part = (width - *column).min(bytes.len() - position);
        wrapped.extend_from_slice(&bytes[position..position + part]);
        *column += part;
        position += part;
        if *column == width {
            wrapped.extend_from_slice(separator);
            *column = 0;
        }
    }
    write_bytes(wrapped)
}

/// Replay a proven literal-table cycle through bounded, preformatted storage.
/// # Safety
/// The ordinary scan ABI applies. The same-object compiler additionally proves
/// one integer state, table lookup at state + 1, and next = (state + 1) % period.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_control_scan_periodic(
    count: u64,
    initial: *const u64,
    fields: u64,
    callback: u64,
    width: u64,
    separator: *const u8,
    separator_length: u64,
    buffer_size: u64,
    final_state: *mut u64,
    period: u64,
) -> u64 {
    // Keep small scans, invalid domains and oversized alignments on the ordinary
    // path, preserving its guards and avoiding work beyond the requested scan.
    let fallback = || {
        // SAFETY: this ABI forwards the same admitted callback and storage.
        unsafe {
            mech_control_scan(
                count,
                initial,
                fields,
                callback,
                width,
                separator,
                separator_length,
                buffer_size,
                final_state,
            )
        }
    };
    if fields != 1
        || period == 0
        || period > 1048576
        || callback == 0
        || buffer_size == 0
        || buffer_size > 1048576
        || separator_length > 4096
    {
        return fallback();
    }
    // SAFETY: one initialized scalar belongs to the admitted scan object.
    let start = unsafe { *initial };
    if start >= period {
        return fallback();
    }
    let alignment = if width == 0 {
        period
    } else {
        let (mut a, mut b) = (period, width);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let Some(alignment) = (period / a).checked_mul(width) else {
            return fallback();
        };
        alignment
    };
    if alignment > buffer_size || count < alignment {
        return fallback();
    }
    let length = (buffer_size / alignment) * alignment;
    let separators = if width == 0 { 0 } else { length / width };
    let Some(capacity) = separators
        .checked_mul(separator_length)
        .and_then(|n| n.checked_add(length))
    else {
        return fallback();
    };
    if capacity > 67108864 {
        return fallback();
    }
    // SAFETY: same-object admission binds this pointer to the four-argument Scan ABI.
    let function = unsafe { std::mem::transmute::<usize, Scan>(callback as usize) };
    let mut cycle = vec![0; period as usize];
    let mut next = 0;
    // SAFETY: callback storage has exactly period bytes and one initialized
    // input/output scalar. No callback IO or borrowed storage escapes this call.
    let status = unsafe { function(period, initial, cycle.as_mut_ptr(), &mut next) };
    if status != 0 {
        return status;
    }
    if next != start {
        return 6;
    }
    let separator = if separator_length == 0 {
        &[][..]
    } else {
        // SAFETY: this is the immutable same-object separator and exact length.
        unsafe { std::slice::from_raw_parts(separator, separator_length as usize) }
    };
    let mut block = Vec::with_capacity(capacity as usize);
    for i in 0..length {
        block.push(cycle[(i % period) as usize]);
        if width != 0 && (i + 1) % width == 0 {
            block.extend_from_slice(separator);
        }
    }
    let mut remaining = count;
    while remaining >= length {
        let status = write_bytes(&block);
        if status != 0 {
            return status;
        }
        remaining -= length;
    }
    let prefix = remaining
        + if width == 0 {
            0
        } else {
            (remaining / width) * separator_length
        };
    let status = write_bytes(&block[..prefix as usize]);
    if status != 0 {
        return status;
    }
    if width != 0 && remaining % width != 0 {
        let status = write_bytes(separator);
        if status != 0 {
            return status;
        }
    }
    // SAFETY: callbacks have completed, and the exclusive output scalar belongs
    // to this native entry. The proven period bounds make this addition exact.
    unsafe {
        *final_state = (start + count % period) % period;
    }
    0
}

struct ScanBlock {
    length: usize,
    column: usize,
    initial: u64,
    state: u64,
    status: u64,
    samples: Vec<u32>,
    bytes: Vec<u8>,
    wrapped: Vec<u8>,
}
impl ScanBlock {
    fn new(size: usize, capacity: usize) -> Self {
        Self {
            length: 0,
            column: 0,
            initial: 0,
            state: 0,
            status: 0,
            samples: vec![0; size],
            bytes: vec![0; size],
            wrapped: Vec::with_capacity(capacity),
        }
    }
}

/// Overlap source state generation with independent source byte mapping.
/// # Safety
/// The ordinary scan ABI applies. The same-object compiler proves one integer
/// state, u32 next-state samples, and byte mapping dependent only on those
/// samples. Callbacks are pure and synchronous; private buffers cross a bounded
/// channel. The worker exclusively owns the output session while this call runs;
/// it joins and restores that session before any later source effect can execute.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_control_scan_pipeline(
    count: u64,
    initial: *const u64,
    fields: u64,
    callback: u64,
    width: u64,
    separator: *const u8,
    separator_length: u64,
    buffer_size: u64,
    final_state: *mut u64,
    producer: u64,
    mapper: u64,
) -> u64 {
    let fallback = || {
        // SAFETY: this forwards the ordinary ABI's admitted callback/storage.
        unsafe {
            mech_control_scan(
                count,
                initial,
                fields,
                callback,
                width,
                separator,
                separator_length,
                buffer_size,
                final_state,
            )
        }
    };
    if fields != 1
        || callback == 0
        || producer == 0
        || mapper == 0
        || buffer_size == 0
        || buffer_size > 1048576
        || separator_length > 4096
        || buffer_size < 1024
        || count < buffer_size.saturating_mul(2).max(131072)
    {
        return fallback();
    }
    let Ok(width) = usize::try_from(width) else {
        return 6;
    };
    let size = buffer_size as usize;
    let cap = if width == 0 {
        size
    } else {
        let Some(cap) = size.checked_add(
            size.div_ceil(width)
                .saturating_add(1)
                .saturating_mul(separator_length as usize),
        ) else {
            return 6;
        };
        if cap > 67108864 {
            return 6;
        }
        cap
    };
    let separator = if separator_length == 0 {
        &[][..]
    } else {
        // SAFETY: same-object immutable separator remains live through all writes.
        unsafe { std::slice::from_raw_parts(separator, separator_length as usize) }
    };
    // SAFETY: compiler admission binds all three functions to their exact ABIs.
    let (source, produce, map) = unsafe {
        (
            std::mem::transmute::<usize, Scan>(callback as usize),
            std::mem::transmute::<usize, ScanProducer>(producer as usize),
            std::mem::transmute::<usize, ScanMapper>(mapper as usize),
        )
    };
    // SAFETY: admission provides one initialized integer state scalar.
    let mut state = unsafe { *initial };
    let Some(output) = OUTPUT.with(|out| out.borrow_mut().take()) else {
        return 6;
    };
    let output = std::sync::Arc::new(std::sync::Mutex::new(output));
    let status = std::thread::scope(|scope| {
        let (send, jobs) = std::sync::mpsc::sync_channel::<ScanBlock>(1);
        let (completed, receive) = std::sync::mpsc::sync_channel::<ScanBlock>(1);
        let worker_output = output.clone();
        let worker = std::thread::Builder::new()
            .name("mech-scan-map".into())
            .spawn_scoped(scope, move || {
                let mut output = worker_output.lock().unwrap_or_else(|e| e.into_inner());
                while let Ok(mut block) = jobs.recv() {
                    if block.status == 0 {
                        let mut unused = 0;
                        // SAFETY: the worker exclusively owns exact-sized,
                        // initialized sample/byte buffers and runs a pure callback.
                        block.status = unsafe {
                            map(
                                block.length as u64,
                                block.samples.as_ptr(),
                                block.bytes.as_mut_ptr(),
                                &mut unused,
                            )
                        };
                    }
                    if block.status != 0 {
                        // Splitting changes evaluation order within a block.
                        // Re-evaluate the original callback to retain its first error.
                        let mut next = 0;
                        // SAFETY: admitted source callback and exclusive exact-sized storage.
                        let status = unsafe {
                            source(
                                block.length as u64,
                                &block.initial,
                                block.bytes.as_mut_ptr(),
                                &mut next,
                            )
                        };
                        block.status = if status == 0 { 6 } else { status };
                    }
                    if block.status == 0 && width != 0 {
                        block.wrapped.clear();
                        let mut column = block.column;
                        let mut position = 0;
                        while position < block.length {
                            let part = (width - column).min(block.length - position);
                            block
                                .wrapped
                                .extend_from_slice(&block.bytes[position..position + part]);
                            column += part;
                            position += part;
                            if column == width {
                                block.wrapped.extend_from_slice(separator);
                                column = 0;
                            }
                        }
                    }
                    if block.status == 0 {
                        block.status = output.write(if width == 0 {
                            &block.bytes[..block.length]
                        } else {
                            &block.wrapped
                        });
                    }
                    let failed = block.status != 0;
                    if completed.send(block).is_err() || failed {
                        break;
                    }
                }
            });
        let Ok(worker) = worker else {
            return 7;
        };
        let mut column = 0;
        let status = (|| {
            let mut spare = ScanBlock::new(size, cap);
            let mut remaining = count;
            let mut pending = false;
            let mut second = Some(ScanBlock::new(size, cap));
            while remaining > 0 {
                spare.length = remaining.min(buffer_size) as usize;
                spare.column = column;
                if width != 0 {
                    column = ((column as u128 + spare.length as u128) % width as u128) as usize;
                }
                spare.initial = state;
                // SAFETY: the caller exclusively owns exact-sized initialized
                // sample/state buffers. Generation is synchronous and source-derived.
                spare.status = unsafe {
                    produce(
                        spare.length as u64,
                        &spare.initial,
                        spare.samples.as_mut_ptr(),
                        &mut spare.state,
                    )
                };
                state = spare.state;
                remaining -= spare.length as u64;
                let mut recycled = if pending {
                    let Ok(block) = receive.recv() else {
                        return 6;
                    };
                    let status = block.status;
                    if status != 0 {
                        return status;
                    }
                    block
                } else {
                    second.take().unwrap()
                };
                if send.send(spare).is_err() {
                    return 6;
                }
                recycled.status = 0;
                spare = recycled;
                pending = true;
            }
            if pending {
                let Ok(block) = receive.recv() else {
                    return 6;
                };
                let status = block.status;
                if status != 0 {
                    return status;
                }
            }
            0
        })();
        // Drop both endpoints on every path so error handling cannot strand a
        // worker waiting for input or result capacity. All native calls then join.
        drop(send);
        drop(receive);
        if worker.join().is_err() {
            return 6;
        }
        if status != 0 {
            return status;
        }
        if column != 0 {
            let status = output
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .write(separator);
            if status != 0 {
                return status;
            }
        }
        // SAFETY: no worker or callback can access the exclusive output scalar.
        unsafe {
            *final_state = state;
        }
        0
    });
    // The worker has joined (or never started), so this is again the sole owner.
    let output = std::sync::Arc::try_unwrap(output)
        .ok()
        .expect("joined scan output owner")
        .into_inner()
        .unwrap_or_else(|e| e.into_inner());
    OUTPUT.with(|out| *out.borrow_mut() = Some(output));
    if status == 7 { fallback() } else { status }
}

/// Generic parallel half-open range reduction over emitted pure callbacks.
/// # Safety
/// Pointers/function and lengths must come from one admitted native object.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_control_reduce(
    start: u64,
    end: u64,
    grain: u64,
    arguments: *const u64,
    argument_count: u64,
    function: u64,
    reducers: *const u8,
    fields: u64,
    output: *mut u64,
) -> u64 {
    if end < start
        || grain == 0
        || argument_count > 32
        || fields == 0
        || fields > 64
        || function == 0
    {
        return 5;
    }
    // SAFETY: compiler ABI supplies initialized, immutable regions with validated
    // lengths, a matching native Range function, and an exclusive result region.
    let (args, codes, callback) = unsafe {
        (
            std::slice::from_raw_parts(arguments, argument_count as usize).to_vec(),
            std::slice::from_raw_parts(reducers, fields as usize).to_vec(),
            std::mem::transmute::<usize, Range>(function as usize),
        )
    };
    if codes.iter().any(|&r| r > 3) {
        return 5;
    }
    let tasks = (end - start).div_ceil(grain);
    // Indexed collection retains range order. Checked addition cannot be
    // reassociated into a Rayon reduction tree: intermediate overflow matters.
    let result = (|| {
        let mut result = reduction_identity(&codes);
        let mut first = 0;
        let window = reduction_window().saturating_mul(4);
        while first < tasks {
            let last = first.saturating_add(window as u64).min(tasks);
            // Workers claim complete source ranges on demand. Each range
            // retains its own input bounds and private result. Joining the
            // bounded window before the ordered fold keeps both checked
            // arithmetic and the first reported range failure in source order.
            use std::sync::atomic::{AtomicUsize, Ordering};
            let count = (last - first) as usize;
            let next = AtomicUsize::new(0);
            let workers = count.min(rayon::current_num_threads());
            let groups = (0..workers)
                .into_par_iter()
                .with_max_len(1)
                .map(|_| {
                    let mut group = Vec::new();
                    loop {
                        let offset = next.fetch_add(1, Ordering::Relaxed);
                        if offset >= count {
                            break;
                        }
                        let task = first + offset as u64;
                        let begin = start + task * grain;
                        let last = begin.saturating_add(grain).min(end);
                        let mut result = vec![0; fields as usize];
                        // SAFETY: private task output and immutable captures stay live
                        // until every callback in this bounded indexed window joins.
                        let status =
                            unsafe { callback(begin, last, args.as_ptr(), result.as_mut_ptr()) };
                        group.push((offset, if status == 0 { Ok(result) } else { Err(status) }));
                    }
                    group
                })
                .collect::<Vec<_>>();
            let mut results = vec![Err(5u64); count];
            for (index, result) in groups.into_iter().flatten() {
                results[index] = result;
            }
            for item in results {
                reduce_values(&mut result, &item?, &codes).map_err(|_| 2u64)?;
            }
            first = last;
        }
        Ok::<_, u64>(result)
    })();
    match result {
        Ok(values) => {
            // SAFETY: exclusive compiler-owned result buffer is exactly fields u64s;
            // callbacks have joined, and values is separate initialized storage.
            unsafe { std::ptr::copy_nonoverlapping(values.as_ptr(), output, fields as usize) };
            0
        }
        Err(status) => status,
    }
}

pub(super) fn register_symbols(builder: &mut cranelift_jit::JITBuilder) {
    for (name, address) in [
        ("mech_control_reduce", mech_control_reduce as *const u8),
        (
            "mech_control_print_typed",
            mech_control_print_typed as *const u8,
        ),
        ("mech_control_scan", mech_control_scan as *const u8),
        (
            "mech_control_scan_blocks",
            mech_control_scan_blocks as *const u8,
        ),
        (
            "mech_control_scan_periodic",
            mech_control_scan_periodic as *const u8,
        ),
        (
            "mech_control_scan_pipeline",
            mech_control_scan_pipeline as *const u8,
        ),
        ("mech_control_write", mech_control_write as *const u8),
        (
            "mech_control_ref_arena",
            mech_control_ref_arena as *const u8,
        ),
        ("mech_control_print", mech_control_print as *const u8),
        (
            "mech_control_bigint",
            super::bigint::mech_control_bigint as *const u8,
        ),
    ] {
        builder.symbol(name, address);
    }
}

#[cfg(test)]
mod signed_tests {
    use super::*;
    #[test]
    fn range_dispatch_preserves_boundaries_prefixes_and_first_failure() {
        unsafe extern "C" fn range(start: u64, end: u64, args: *const u64, out: *mut u64) -> u64 {
            // SAFETY: invoke supplies exactly one mode and a private output word.
            let mode = unsafe { *args };
            if end != start.saturating_add(3).min(1004) || start % 3 != 1 {
                return 9;
            }
            if mode == 1 && start == 4 {
                return 7;
            }
            if mode == 1 && start == 7 {
                return 8;
            }
            let value = match (mode, start) {
                (2, 1) => i64::MAX as u64,
                (2, 4) => 1,
                (2, 7) => u64::MAX,
                _ => end - start,
            };
            unsafe { *out = value };
            0
        }
        let invoke = |mode: u64| {
            let mut out = 0u64;
            let reducer = u8::from(mode == 2) * 2;
            // SAFETY: the typed synchronous callback receives a valid input
            // and one result per range. No pointer escapes the invocation.
            let status = unsafe {
                mech_control_reduce(
                    1,
                    1004,
                    3,
                    &mode,
                    1,
                    range as Range as usize as u64,
                    &reducer,
                    1,
                    &mut out,
                )
            };
            (status, out)
        };
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(3)
            .build()
            .unwrap();
        pool.install(|| {
            assert_eq!(invoke(0), (0, 1003));
            assert_eq!(invoke(1), (7, 0));
            assert_eq!(invoke(2), (2, 0));
        });
    }

    #[test]
    fn typed_formatting_displays_signed_values_and_preserves_retained_descriptors() {
        assert_eq!(
            format_fields(
                "{} {} {}",
                &[i64::MIN as u64, (-1i64) as u64, u64::MAX],
                &[true, true, false]
            )
            .unwrap(),
            "-9223372036854775808 -1 18446744073709551615"
        );
        assert_eq!(
            format_fields("{}", &[u64::MAX], &[]).unwrap(),
            "18446744073709551615"
        );
        assert_eq!(format_fields("{:i64}", &[u64::MAX], &[]).unwrap(), "-1");
        assert!(format_fields("{} {}", &[1], &[true]).is_err());
        assert!(format_fields("{}", &[1], &[true, false]).is_err());
    }

    #[test]
    fn typed_reductions_preserve_checked_prefixes_and_negative_maxima() {
        let kinds = ControlKind::Tuple(vec![
            ControlKind::SignedInteger,
            ControlKind::SignedInteger,
            ControlKind::Integer,
        ]);
        let codes = reducer_codes(&kinds, &["sum".into(), "max".into(), "sum".into()]).unwrap();
        assert_eq!(codes, [2, 3, 0]);
        let mut total = reduction_identity(&codes);
        for result in [
            [i64::MIN as u64, (-5i64) as u64, 1],
            [i64::MAX as u64, (-3i64) as u64, 1],
            [1, (-7i64) as u64, 1],
        ] {
            reduce_values(&mut total, &result, &codes).unwrap();
        }
        assert_eq!(total, [0, (-3i64) as u64, 3]);
        let mut total = [i64::MAX as u64];
        assert!(reduce_values(&mut total, &[1], &[2]).is_err());
        let mut total = [u64::MAX];
        assert!(reduce_values(&mut total, &[1], &[0]).is_err());
    }
}

/// Scope a safe executor over the core's planned reference backing storage.
pub(super) fn with_arena_storage<T>(
    capacity: u64,
    arity: u64,
    run: impl FnOnce(&mut [u64]) -> Result<T, String>,
) -> Result<T, String> {
    use mech_core::{
        AllocationPlan, AllocationRole, ArenaBackingKind, ArenaPlacement, ArenaPlan, IntegerWidth,
        MemoryArenaId, MemoryBudgetLimits, MemoryDomain, MemoryLifetime, MemoryObjectId,
        MemoryObjectOwner, MemorySpace, PlannedSlotKind, PortDirection, ResourceDemand,
        RuntimePlanView, ScalarMemoryKind,
    };
    if capacity == 0 || !(1..=32).contains(&arity) {
        return Err("invalid or unavailable reference arena".into());
    }
    let Some(bytes) = capacity
        .checked_mul(arity)
        .and_then(|n| n.checked_mul(8))
        .filter(|&n| n <= isize::MAX as u64)
    else {
        return Err("invalid or unavailable reference arena".into());
    };
    let Ok(domain) = MemoryDomain::new() else {
        return Err("invalid or unavailable reference arena".into());
    };
    let Ok(revision) = domain.issue_plan_revision() else {
        return Err("invalid or unavailable reference arena".into());
    };
    let arena = MemoryArenaId::new(0);
    let object = MemoryObjectId::new(0);
    let allocations = [AllocationPlan {
        id: object,
        owner: MemoryObjectOwner::DirectCallPort {
            call: 0,
            direction: PortDirection::Output,
            port: 0,
        },
        role: AllocationRole::FixedStorage,
        slot: Some(PlannedSlotKind::FixedScalar(ScalarMemoryKind::Unsigned(
            IntegerWidth::W64,
        ))),
        space: MemorySpace::Host,
        current_bytes: bytes,
        capacity_bytes: bytes,
        payload_block_capacity: 0,
        alignment: 8,
        lifetime: MemoryLifetime::Activation,
        placement: ArenaPlacement { arena, offset: 0 },
        reuse_group: None,
    }];
    let arenas = [ArenaPlan {
        id: arena,
        space: MemorySpace::Host,
        backing: ArenaBackingKind::ContiguousBytes,
        alignment: 8,
        capacity_bytes: bytes,
        members: vec![object].into_boxed_slice(),
    }];
    let Ok(reservation) = domain.prepare_realization(RuntimePlanView::for_call(
        revision,
        &allocations,
        &arenas,
        ResourceDemand {
            activation_bytes: bytes,
            ..ResourceDemand::default()
        },
        0,
        MemoryBudgetLimits::default(),
        &[],
        1,
        &[],
    )) else {
        return Err("invalid or unavailable reference arena".into());
    };
    let Ok(realized) = domain.materialize(reservation) else {
        return Err("invalid or unavailable reference arena".into());
    };
    let Ok(mut storage) = domain.project_host_arena::<u64>(&realized, arena, (bytes / 8) as usize)
    else {
        return Err("invalid or unavailable reference arena".into());
    };
    run(&mut storage)
}
