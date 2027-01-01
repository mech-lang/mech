//! Register interpreter for the scalar and text-control subset emitted by
//! thin lowering. Supported code is selected before any input is read.

use super::{host, text_vm_module::TextModule};
use cranelift_codegen::ir::{
    self, Block, BlockArg, BlockCall, Endianness, Function, InstructionData as Data, Opcode, Value,
    condcodes::{FloatCC, IntCC},
};
use cranelift_module::{Linkage, Module};

#[path = "text_vm_bytes.rs"]
mod bytes;

type Register = u16;

// Only registers assigned by Builder can occur in a lowered instruction.
// Each invocation allocates precisely the register file sized by that builder.
struct Registers<'a>(&'a mut [u128]);

impl core::ops::Index<Register> for Registers<'_> {
    type Output = u128;

    #[inline]
    fn index(&self, register: Register) -> &u128 {
        debug_assert!((register as usize) < self.0.len());
        // SAFETY: all register operands were allocated by the private builder.
        unsafe { self.0.get_unchecked(register as usize) }
    }
}

impl core::ops::IndexMut<Register> for Registers<'_> {
    #[inline]
    fn index_mut(&mut self, register: Register) -> &mut u128 {
        debug_assert!((register as usize) < self.0.len());
        // SAFETY: all register operands were allocated by the private builder.
        unsafe { self.0.get_unchecked_mut(register as usize) }
    }
}
const UNASSIGNED: Register = Register::MAX;
const MAX_ARGS: usize = 16;
const MAX_EDGE_MOVES: usize = 32;

#[derive(Clone, Copy)]
struct Edge {
    target: u32,
    first_move: u32,
    moves: u8,
    sequential: bool,
}

#[derive(Clone, Copy)]
enum Binary {
    Add,
    Sub,
    Mul,
    UnsignedMultiplyHigh,
    And,
    AndNot,
    Or,
    OrNot,
    Xor,
    Shl,
    Shr,
    Umax,
    Umin,
    FloatSub,
    FloatMul,
    ByteAdd,
    BytePairwiseAdd,
    ByteShiftRight,
    ByteEqual,
    ByteNotEqual,
    LaneAdd32,
    LaneMultiply32,
    LaneShiftRight32,
    Swizzle,
}

#[derive(Clone, Copy)]
enum Unary {
    Neg,
    Not,
    LeadingZeros,
    TrailingZeros,
    CountOnes,
    AnyLane,
    SplatByte,
    SplatWord,
    ExtractLane(u8),
    Swap,
    Truncate,
    UnsignedToFloat,
    FloatToUnsigned,
    FloatSqrt,
    FloatTruncate,
    SignExtend(u8),
    ShiftRight(u32),
    LowBits(u32),
}

#[derive(Clone, Copy)]
enum Checked {
    Add,
    Subtract,
    Multiply,
}

#[derive(Clone, Copy)]
enum Op {
    Binary(Binary, Register, Register, Register, u8),
    WordAdd(Register, Register, Register),
    WordSubtract(Register, Register, Register),
    WordMultiply(Register, Register, Register),
    WordAnd(Register, Register, Register),
    WordBinary(Binary, Register, Register, Register),
    Unary(Unary, Register, Register, u8),
    WordUnary(Unary, Register, Register),
    WordToFloat(Register, Register),
    FloatToWord(Register, Register),
    WordSqrt(Register, Register),
    WordShiftRight(Register, Register, u32),
    WordLowBits(Register, Register, u32),
    UnsignedDivide(Register, Register, Register),
    UnsignedRemainder(Register, Register, Register),
    SignedDivision(Register, Register, Register, bool),
    FloatToUnsignedChecked(Register, Register),
    Overflow(Checked, Register, Register, Register, Register, u8),
    SignedOverflow(Checked, Register, Register, Register, Register, u8),
    Compare(IntCC, Register, Register, Register, u8),
    FloatCompare(FloatCC, Register, Register, Register),
    Select(Register, Register, Register, Register),
    Load(Register, Register, i32, u8),
    Store(Register, Register, i32, u8),
    Fill(Register, Register, Register),
    StackAddress(Register, usize),
    Call(Register, u32),
    Jump(Edge),
    Branch(Register, u32),
    CompareBranch(IntCC, Register, Register, Register, u8, u32),
    Return(Register, Option<Register>),
}

#[derive(Clone, Copy)]
struct CallSite {
    target: host::WordCall,
    first: u32,
    arity: u8,
    width: u8,
}

pub(super) struct Code {
    instructions: Box<[Op]>,
    moves: Box<[(Register, Register)]>,
    branch_edges: Box<[(Edge, Edge)]>,
    call_arguments: Box<[Register]>,
    call_sites: Box<[CallSite]>,
    initial_registers: Box<[u128]>,
    parameters: [Register; 2],
    stack_words: usize,
}

struct Builder<'a> {
    function: &'a Function,
    module: &'a TextModule,
    instructions: Vec<Op>,
    moves: Vec<(Register, Register)>,
    branch_edges: Vec<(Edge, Edge)>,
    constants: Vec<(Register, u128)>,
    call_arguments: Vec<Register>,
    call_sites: Vec<CallSite>,
    registers: Vec<Register>,
    block_offsets: Vec<u32>,
    stack_offsets: Vec<usize>,
    slots: u16,
}

impl Code {
    pub(super) fn lower(function: &Function, module: &TextModule) -> Result<Self, &'static str> {
        let mut stack_offsets = vec![0; function.sized_stack_slots.len()];
        let mut stack_bytes = 0usize;
        for (slot, layout) in function.sized_stack_slots.iter() {
            if layout.align_shift > 4 {
                return Err("unsupported interpreted stack alignment");
            }
            stack_bytes = stack_bytes
                .checked_next_multiple_of(1usize << layout.align_shift)
                .ok_or("interpreted stack size overflow")?;
            stack_offsets[slot.as_u32() as usize] = stack_bytes;
            stack_bytes = stack_bytes
                .checked_add(layout.size as usize)
                .ok_or("interpreted stack size overflow")?;
        }
        let mut builder = Builder {
            function,
            module,
            instructions: Vec::new(),
            moves: Vec::new(),
            branch_edges: Vec::new(),
            constants: Vec::new(),
            call_arguments: Vec::new(),
            call_sites: Vec::new(),
            registers: vec![UNASSIGNED; function.dfg.num_values()],
            block_offsets: vec![0; function.dfg.num_blocks()],
            stack_offsets,
            slots: 0,
        };
        let entry = function.layout.entry_block().ok_or("empty text control")?;
        let parameters = match *function.dfg.block_params(entry) {
            [context] => [builder.register(context)?, UNASSIGNED],
            [context, result] => [builder.register(context)?, builder.register(result)?],
            _ => return Err("unsupported interpreted text entry signature"),
        };
        for block in function.layout.blocks() {
            let start = builder.instructions.len();
            builder.block_offsets[block.as_u32() as usize] =
                u32::try_from(start).map_err(|_| "text code is too large")?;
            for instruction in function.layout.block_insts(block) {
                if let Some(op) = builder.lower(block, instruction)? {
                    builder.push_in_block(start, op);
                }
            }
        }
        let fix = |edge: &mut Edge| edge.target = builder.block_offsets[edge.target as usize];
        for op in &mut builder.instructions {
            match op {
                Op::Jump(edge) => fix(edge),
                _ => {}
            }
        }
        for (yes, no) in &mut builder.branch_edges {
            fix(yes);
            fix(no);
        }
        let mut initial_registers = vec![0u128; builder.slots as usize];
        for (register, value) in builder.constants {
            initial_registers[register as usize] = value;
        }
        Ok(Self {
            instructions: builder.instructions.into_boxed_slice(),
            moves: builder.moves.into_boxed_slice(),
            branch_edges: builder.branch_edges.into_boxed_slice(),
            call_arguments: builder.call_arguments.into_boxed_slice(),
            call_sites: builder.call_sites.into_boxed_slice(),
            initial_registers: initial_registers.into_boxed_slice(),
            parameters,
            stack_words: stack_bytes.div_ceil(16),
        })
    }

    // Inputs must match the verified entry ABI. Address operands refer to its
    // host buffers or this invocation's local stack and constants.
    pub(super) unsafe fn invoke(&self, inputs: [u64; 2]) -> [u64; 2] {
        let mut local_registers = [core::mem::MaybeUninit::<u128>::uninit(); 640];
        let mut heap_registers;
        let register_count = self.initial_registers.len();
        let registers = if register_count <= local_registers.len() {
            let destination = local_registers.as_mut_ptr().cast::<u128>();
            // SAFETY: the initialized source and stack destination are
            // disjoint and the capacity check covers the returned slice.
            unsafe {
                self.initial_registers
                    .as_ptr()
                    .copy_to_nonoverlapping(destination, register_count);
                core::slice::from_raw_parts_mut(destination, register_count)
            }
        } else {
            heap_registers = self.initial_registers.to_vec();
            &mut heap_registers[..]
        };
        let mut local_stack = [core::mem::MaybeUninit::<u128>::uninit(); 128];
        let mut heap_stack;
        let stack = if self.stack_words <= local_stack.len() {
            &mut local_stack[..self.stack_words]
        } else {
            heap_stack = Vec::new();
            if heap_stack.try_reserve_exact(self.stack_words).is_err() {
                return [1, 0];
            }
            heap_stack.resize_with(self.stack_words, core::mem::MaybeUninit::uninit);
            &mut heap_stack[..]
        };
        let stack = stack.as_mut_ptr() as u128;
        let mut registers = Registers(registers);
        registers[self.parameters[0]] = u128::from(inputs[0]);
        if self.parameters[1] != UNASSIGNED {
            registers[self.parameters[1]] = u128::from(inputs[1]);
        }
        let mut pc = 0;
        loop {
            let instruction = &self.instructions[pc];
            pc += 1;
            match *instruction {
                Op::Binary(op, to, left, right, width) => {
                    registers[to] = binary(op, registers[left], registers[right], width);
                }
                Op::WordAdd(to, left, right) => {
                    let value = (registers[left] as u64).wrapping_add(registers[right] as u64);
                    registers[to] = u128::from(value);
                }
                Op::WordSubtract(to, left, right) => {
                    let value = (registers[left] as u64).wrapping_sub(registers[right] as u64);
                    registers[to] = u128::from(value);
                }
                Op::WordMultiply(to, left, right) => {
                    let value = (registers[left] as u64).wrapping_mul(registers[right] as u64);
                    registers[to] = u128::from(value);
                }
                Op::WordAnd(to, left, right) => {
                    registers[to] = u128::from(registers[left] as u64 & registers[right] as u64);
                }
                Op::WordBinary(op, to, left, right) => {
                    registers[to] = binary(
                        op,
                        u128::from(registers[left] as u64),
                        u128::from(registers[right] as u64),
                        8,
                    );
                }
                Op::WordUnary(op, to, input) => {
                    registers[to] = unary(op, u128::from(registers[input] as u64), 8);
                }
                Op::WordToFloat(to, input) => {
                    registers[to] = u128::from((registers[input] as u64 as f64).to_bits());
                }
                Op::FloatToWord(to, input) => {
                    registers[to] = u128::from(f64::from_bits(registers[input] as u64) as u64);
                }
                Op::WordSqrt(to, input) => {
                    registers[to] =
                        u128::from(f64::from_bits(registers[input] as u64).sqrt().to_bits());
                }
                Op::WordShiftRight(to, input, shift) => {
                    registers[to] = u128::from(registers[input] as u64 >> shift);
                }
                Op::WordLowBits(to, input, bits) => {
                    registers[to] = u128::from(registers[input] as u64 & ((1u64 << bits) - 1));
                }
                Op::Unary(op, to, input, width) => {
                    registers[to] = unary(op, registers[input], width);
                }
                Op::UnsignedDivide(to, left, right) => {
                    let Some(value) = (registers[left] as u64).checked_div(registers[right] as u64)
                    else {
                        return [2, 0];
                    };
                    registers[to] = u128::from(value);
                }
                Op::UnsignedRemainder(to, left, right) => {
                    let Some(value) = (registers[left] as u64).checked_rem(registers[right] as u64)
                    else {
                        return [2, 0];
                    };
                    registers[to] = u128::from(value);
                }
                Op::SignedDivision(to, left, right, quotient) => {
                    let left = registers[left] as i64;
                    let right = registers[right] as i64;
                    let value = if quotient {
                        left.checked_div(right)
                    } else {
                        left.checked_rem(right)
                    };
                    let Some(value) = value else { return [2, 0] };
                    registers[to] = u128::from(value as u64);
                }
                Op::FloatToUnsignedChecked(to, input) => {
                    let value = f64::from_bits(registers[input] as u64).trunc();
                    if !(0.0..18446744073709551616.0).contains(&value) {
                        return [2, 0];
                    }
                    registers[to] = u128::from(value as u64);
                }
                Op::Compare(op, to, left, right, width) => {
                    registers[to] =
                        u128::from(compare(op, registers[left], registers[right], width));
                }
                Op::FloatCompare(op, to, left, right) => {
                    let left = f64::from_bits(registers[left] as u64);
                    let right = f64::from_bits(registers[right] as u64);
                    registers[to] = u128::from(compare_float(op, left, right));
                }
                Op::Overflow(operation, to, flag, left, right, width) => {
                    let left = registers[left];
                    let right = registers[right];
                    let (value, overflow) = match operation {
                        Checked::Add => left.overflowing_add(right),
                        Checked::Subtract => left.overflowing_sub(right),
                        Checked::Multiply => left.overflowing_mul(right),
                    };
                    registers[to] = value & mask(width);
                    registers[flag] = u128::from(overflow || value > mask(width));
                }
                Op::SignedOverflow(operation, to, flag, left, right, width) => {
                    let left = signed(registers[left], width);
                    let right = signed(registers[right], width);
                    // A signed operation on lanes at most 64 bits fits i128.
                    let result = match operation {
                        Checked::Add => left + right,
                        Checked::Subtract => left - right,
                        Checked::Multiply => left * right,
                    };
                    let word = result as u128 & mask(width);
                    registers[to] = word;
                    registers[flag] = u128::from(result != signed(word, width));
                }
                Op::Select(to, condition, yes, no) => {
                    let from = if registers[condition] == 0 { no } else { yes };
                    registers[to] = registers[from];
                }
                Op::Load(to, base, offset, bytes) => {
                    let pointer = address(registers[base], offset);
                    registers[to] = unsafe { load(pointer, bytes) };
                }
                Op::Store(from, base, offset, bytes) => {
                    let pointer = address(registers[base], offset);
                    unsafe { store(pointer, bytes, registers[from]) };
                }
                Op::Fill(base, byte, len) => {
                    let len = registers[len] as usize;
                    if len != 0 {
                        // The emitter bounds the fill to the admitted destination.
                        unsafe {
                            address(registers[base], 0).write_bytes(registers[byte] as u8, len)
                        };
                    }
                }
                Op::StackAddress(to, offset) => registers[to] = stack + offset as u128,
                Op::Jump(edge) => pc = self.take_edge(&mut registers, edge),
                Op::Branch(condition, edges) => {
                    let (yes, no) = self.branch_edges[edges as usize];
                    let edge = if registers[condition] == 0 { no } else { yes };
                    pc = self.take_edge(&mut registers, edge);
                }
                Op::CompareBranch(op, to, left, right, width, edges) => {
                    let condition = compare(op, registers[left], registers[right], width);
                    registers[to] = u128::from(condition);
                    let (yes, no) = self.branch_edges[edges as usize];
                    let edge = if condition { yes } else { no };
                    pc = self.take_edge(&mut registers, edge);
                }
                Op::Call(to, site) => {
                    let CallSite {
                        target,
                        first,
                        arity,
                        width,
                    } = self.call_sites[site as usize];
                    let mut args = [0; MAX_ARGS];
                    let first = first as usize;
                    let count = arity as usize;
                    for (arg, &register) in args[..count]
                        .iter_mut()
                        .zip(&self.call_arguments[first..first + count])
                    {
                        *arg = registers[register] as u64;
                    }
                    registers[to] = u128::from(unsafe { target(&args[..count]) }) & mask(width);
                }
                Op::Return(status, word) => {
                    return [
                        registers[status] as u64,
                        word.map_or(0, |word| registers[word] as u64),
                    ];
                }
            }
        }
    }

    #[inline]
    fn take_edge(&self, registers: &mut Registers<'_>, edge: Edge) -> usize {
        let first = edge.first_move as usize;
        match edge.moves {
            0 => {}
            1 => {
                let (to, from) = self.moves[first];
                registers[to] = registers[from];
            }
            2 => {
                let (a, from_a) = self.moves[first];
                let (b, from_b) = self.moves[first + 1];
                let left = registers[from_a];
                let right = registers[from_b];
                registers[a] = left;
                registers[b] = right;
            }
            count => {
                let moves = &self.moves[first..first + usize::from(count)];
                if edge.sequential {
                    for &(to, from) in moves {
                        registers[to] = registers[from];
                    }
                } else {
                    let mut values = [core::mem::MaybeUninit::<u128>::uninit(); MAX_EDGE_MOVES];
                    for (saved, &(_, from)) in values.iter_mut().zip(moves) {
                        saved.write(registers[from]);
                    }
                    for (&(to, _), saved) in moves.iter().zip(&values) {
                        // SAFETY: the first loop initializes one value for every move.
                        registers[to] = unsafe { saved.assume_init_read() };
                    }
                }
            }
        }
        edge.target as usize
    }
}

impl Builder<'_> {
    fn push_in_block(&mut self, start: usize, op: Op) {
        if let Op::Branch(condition, edges) = op
            && self.instructions.len() > start
            && let Some(last @ Op::Compare(..)) = self.instructions.last_mut()
            && let Op::Compare(code, target, left, right, width) = *last
            && target == condition
        {
            *last = Op::CompareBranch(code, target, left, right, width, edges);
        } else {
            self.instructions.push(op);
        }
    }

    fn register(&mut self, value: Value) -> Result<Register, &'static str> {
        let dfg = &self.function.dfg;
        let mut value = dfg.resolve_aliases(value);
        let original = value.as_u32() as usize;
        let register = loop {
            let index = value.as_u32() as usize;
            let existing = self.registers[index];
            if existing != UNASSIGNED {
                break existing;
            }
            // Scalar lanes already store the narrow integer as zero-extended
            // bits. Both conversions preserve that register representation.
            if let ir::ValueDef::Result(instruction, _) = dfg.value_def(value)
                && matches!(
                    dfg.insts[instruction].opcode(),
                    Opcode::Bitcast | Opcode::Uextend | Opcode::ScalarToVector
                )
                && let [input] = *dfg.inst_args(instruction)
            {
                value = dfg.resolve_aliases(input);
                continue;
            }
            let register = self.slots;
            self.slots = register.checked_add(1).ok_or("too many text registers")?;
            self.registers[index] = register;
            break register;
        };
        self.registers[original] = register;
        Ok(register)
    }

    fn constant(&mut self, value: Value, bits: u128) -> Result<Option<Op>, &'static str> {
        let register = self.register(value)?;
        self.constants.push((register, bits));
        Ok(None)
    }

    fn edge(&mut self, mut destination: BlockCall) -> Result<Edge, &'static str> {
        let pool = &self.function.dfg.value_lists;
        // The frontend emits empty control sites to preserve the native plan.
        // Let a single dispatch cross them when no parameter moves intervene.
        for _ in 0..self.function.dfg.num_blocks() {
            let block = destination.block(pool);
            if !self.function.dfg.block_params(block).is_empty() {
                break;
            }
            let mut instructions = self.function.layout.block_insts(block);
            let Some(instruction) = instructions.next() else {
                break;
            };
            let Data::Jump {
                destination: next, ..
            } = self.function.dfg.insts[instruction]
            else {
                break;
            };
            if instructions.next().is_some() {
                break;
            }
            destination = next;
        }
        let block = destination.block(pool);
        let first_move = u32::try_from(self.moves.len()).map_err(|_| "too many text edges")?;
        let count = destination.len(pool);
        if count > MAX_EDGE_MOVES || count != self.function.dfg.block_params(block).len() {
            return Err("unsupported text branch parameters");
        }
        for (arg, &param) in destination
            .args(pool)
            .zip(self.function.dfg.block_params(block))
        {
            let BlockArg::Value(value) = arg else {
                return Err("unsupported text branch result");
            };
            let to = self.register(param)?;
            let from = self.register(value)?;
            self.moves.push((to, from));
        }
        let moves = &self.moves[first_move as usize..];
        // The control edge assigns its parameters simultaneously. Use direct
        // moves when every source still has its original value in this order.
        let sequential = count > 2
            && moves.iter().enumerate().all(|(index, &(_, source))| {
                moves[..index]
                    .iter()
                    .all(|&(to, from)| to != source || to == from)
            });
        Ok(Edge {
            target: block.as_u32(),
            first_move,
            moves: count as u8,
            sequential,
        })
    }

    fn lower(&mut self, block: Block, instruction: ir::Inst) -> Result<Option<Op>, &'static str> {
        use Opcode::*;
        let dfg = &self.function.dfg;
        let data = &dfg.insts[instruction];
        let args = dfg.inst_args(instruction);
        let results = dfg.inst_results(instruction);
        let output_type = results.first().map(|&x| dfg.value_type(x));
        let width = |ty: ir::Type| ty.bytes() as u8;
        let result_width = output_type.map_or(0, width);
        if args
            .iter()
            .chain(results)
            .any(|&value| !supported_type(dfg.value_type(value)))
        {
            return Err("unsupported interpreted value type");
        }
        if matches!(data.opcode(), Bitcast | Uextend | ScalarToVector) {
            let [_] = *results else {
                return Err("bad conversion result");
            };
            let [from] = *args else {
                return Err("bad conversion operand");
            };
            if data.opcode() == Bitcast
                && (result_width != width(dfg.value_type(from))
                    || data.memflags().is_some_and(|flags| {
                        flags.endianness(Endianness::Little) != Endianness::Little
                    }))
            {
                return Err("incompatible interpreted bitcast");
            }
            // A scalar placed in the low vector lane already has zero upper bits.
            return Ok(None);
        }
        if matches!(data.opcode(), Udiv | Urem) {
            let [to] = *results else {
                return Err("bad division result");
            };
            let [left, right] = *args else {
                return Err("bad division operands");
            };
            let divisor = match dfg.value_def(dfg.resolve_aliases(right)) {
                ir::ValueDef::Result(instruction, _) => match dfg.insts[instruction] {
                    Data::UnaryImm {
                        opcode: Iconst,
                        imm,
                    } => Some(imm.bits() as i128 as u128 & mask(result_width)),
                    _ => None,
                },
                _ => None,
            };
            let to = self.register(to)?;
            let left = self.register(left)?;
            let quotient = data.opcode() == Udiv;
            if let Some(divisor) = divisor.filter(|divisor| divisor.is_power_of_two()) {
                let shift = divisor.trailing_zeros();
                return Ok(Some(match (result_width, quotient) {
                    (8, true) => Op::WordShiftRight(to, left, shift),
                    (8, false) => Op::WordLowBits(to, left, shift),
                    (_, true) => Op::Unary(Unary::ShiftRight(shift), to, left, result_width),
                    (_, false) => Op::Unary(Unary::LowBits(shift), to, left, result_width),
                }));
            }
            let right = self.register(right)?;
            return Ok(Some(if quotient {
                Op::UnsignedDivide(to, left, right)
            } else {
                Op::UnsignedRemainder(to, left, right)
            }));
        }
        if matches!(data.opcode(), Sdiv | Srem) && output_type == Some(ir::types::I64) {
            let [to] = *results else {
                return Err("bad signed division result");
            };
            let [left, right] = *args else {
                return Err("bad signed division operands");
            };
            return Ok(Some(Op::SignedDivision(
                self.register(to)?,
                self.register(left)?,
                self.register(right)?,
                data.opcode() == Sdiv,
            )));
        }
        if data.opcode() == FcvtToUint && output_type == Some(ir::types::I64) {
            let [to] = *results else {
                return Err("bad floating conversion result");
            };
            let [input] = *args else {
                return Err("bad floating conversion operand");
            };
            if dfg.value_type(input) != ir::types::F64 {
                return Err("unsupported interpreted floating conversion");
            }
            return Ok(Some(Op::FloatToUnsignedChecked(
                self.register(to)?,
                self.register(input)?,
            )));
        }
        if let Some(op) = binary_opcode(data.opcode()) {
            let [to] = *results else {
                return Err("bad binary result");
            };
            let [left, right] = *args else {
                return Err("bad binary operands");
            };
            let ty = dfg.value_type(to);
            let op = match (ty, op) {
                (ir::types::I8X16, Binary::Add) => Binary::ByteAdd,
                (ir::types::I8X16, Binary::Shr) => Binary::ByteShiftRight,
                (ir::types::I32X4, Binary::Add) => Binary::LaneAdd32,
                (ir::types::I32X4, Binary::Mul) => Binary::LaneMultiply32,
                (ir::types::I32X4, Binary::Shr) => Binary::LaneShiftRight32,
                _ => op,
            };
            if !match op {
                Binary::FloatSub | Binary::FloatMul => ty == ir::types::F64,
                Binary::ByteAdd
                | Binary::BytePairwiseAdd
                | Binary::ByteShiftRight
                | Binary::Swizzle => ty == ir::types::I8X16,
                Binary::LaneAdd32 | Binary::LaneMultiply32 | Binary::LaneShiftRight32 => {
                    ty == ir::types::I32X4
                }
                Binary::And | Binary::AndNot | Binary::Or | Binary::OrNot | Binary::Xor => {
                    ty.is_int() || ty.is_vector()
                }
                _ => ty.is_int(),
            } {
                return Err("unsupported interpreted arithmetic type");
            }
            let to = self.register(to)?;
            let left = self.register(left)?;
            let right = self.register(right)?;
            return Ok(Some(match (result_width, op) {
                (8, Binary::Add) => Op::WordAdd(to, left, right),
                (8, Binary::Sub) => Op::WordSubtract(to, left, right),
                (8, Binary::Mul) => Op::WordMultiply(to, left, right),
                (8, Binary::And) => Op::WordAnd(to, left, right),
                (8, _) => Op::WordBinary(op, to, left, right),
                _ => Op::Binary(op, to, left, right, result_width),
            }));
        }
        if let Some(op) = unary_opcode(
            data.opcode(),
            args.first().map(|&arg| width(dfg.value_type(arg))),
        ) {
            let [to] = *results else {
                return Err("bad unary result");
            };
            let [input] = *args else {
                return Err("bad unary operand");
            };
            let ty = dfg.value_type(to);
            let op = match (ty, op) {
                (ir::types::I32X4, Unary::SplatByte) => Unary::SplatWord,
                _ => op,
            };
            if !match op {
                Unary::UnsignedToFloat | Unary::FloatSqrt | Unary::FloatTruncate => {
                    ty == ir::types::F64
                }
                Unary::FloatToUnsigned => dfg.value_type(input) == ir::types::F64,
                Unary::AnyLane => dfg.value_type(input).is_vector(),
                Unary::SplatByte => ty == ir::types::I8X16,
                Unary::SplatWord => ty == ir::types::I32X4,
                Unary::Not => ty.is_int() || ty.is_vector(),
                _ => ty.is_int(),
            } {
                return Err("unsupported interpreted arithmetic type");
            }
            let to = self.register(to)?;
            let input = self.register(input)?;
            return Ok(Some(match (result_width, op) {
                (8, Unary::UnsignedToFloat) => Op::WordToFloat(to, input),
                (8, Unary::FloatToUnsigned) => Op::FloatToWord(to, input),
                (8, Unary::FloatSqrt) => Op::WordSqrt(to, input),
                (8, _) => Op::WordUnary(op, to, input),
                _ => Op::Unary(op, to, input, result_width),
            }));
        }
        let op = match *data {
            Data::UnaryImm {
                opcode: Iconst,
                imm,
            } => return self.constant(results[0], imm.bits() as i128 as u128 & mask(result_width)),
            Data::UnaryIeee64 {
                opcode: F64const,
                imm,
            } => return self.constant(results[0], u128::from(imm.bits())),
            Data::UnaryConst {
                opcode: Vconst,
                constant_handle,
            } => {
                let bytes = dfg.constants.get(constant_handle).as_slice();
                let bytes: [u8; 16] = bytes
                    .try_into()
                    .map_err(|_| "unsupported vector constant")?;
                return self.constant(results[0], u128::from_le_bytes(bytes));
            }
            Data::UnaryGlobalValue {
                opcode: SymbolValue | GlobalValue,
                global_value,
            } => {
                let ir::GlobalValueData::Symbol {
                    name: ir::ExternalName::User(name),
                    offset,
                    tls: false,
                    ..
                } = self.function.global_values[global_value]
                else {
                    return Err("unsupported symbol in text control");
                };
                let name = &self.function.params.user_named_funcs()[name];
                if name.namespace != 1 {
                    return Err("text symbol is not data");
                }
                let base = self
                    .module
                    .address(name.index as usize)
                    .ok_or("missing text constant")?;
                return self.constant(results[0], base.wrapping_add(offset.bits() as i128 as u128));
            }
            Data::Load {
                opcode: opcode @ (Load | Uload8 | Uload16 | Uload32),
                offset,
                flags,
                ..
            } if flags.endianness(Endianness::Little) == Endianness::Little => Op::Load(
                self.register(results[0])?,
                self.register(args[0])?,
                i32::from(offset),
                match opcode {
                    Uload8 => 1,
                    Uload16 => 2,
                    Uload32 => 4,
                    _ => result_width,
                },
            ),
            Data::Store {
                opcode: opcode @ (Store | Istore16 | Istore32),
                offset,
                flags,
                ..
            } if flags.endianness(Endianness::Little) == Endianness::Little => Op::Store(
                self.register(args[0])?,
                self.register(args[1])?,
                i32::from(offset),
                match opcode {
                    Istore16 => 2,
                    Istore32 => 4,
                    _ => width(dfg.value_type(args[0])),
                },
            ),
            Data::StackLoad {
                opcode: StackAddr,
                stack_slot,
                offset,
            } => {
                let offset =
                    usize::try_from(i32::from(offset)).map_err(|_| "invalid text stack address")?;
                let index = stack_slot.as_u32() as usize;
                if offset >= self.function.sized_stack_slots[stack_slot].size as usize {
                    return Err("text stack offset exceeds slot");
                }
                Op::StackAddress(
                    self.register(results[0])?,
                    self.stack_offsets[index] + offset,
                )
            }
            Data::BinaryImm8 {
                opcode: Extractlane,
                arg,
                imm,
            } => {
                let vector = dfg.value_type(arg);
                let lane = u8::from(imm);
                if u32::from(lane) >= vector.lane_count() {
                    return Err("invalid interpreted vector lane");
                }
                Op::Unary(
                    Unary::ExtractLane(lane),
                    self.register(results[0])?,
                    self.register(arg)?,
                    result_width,
                )
            }
            Data::IntCompare {
                opcode: Icmp, cond, ..
            } => {
                let ty = dfg.value_type(args[0]);
                let to = self.register(results[0])?;
                let left = self.register(args[0])?;
                let right = self.register(args[1])?;
                if ty.is_vector() {
                    let operation = match (ty, cond) {
                        (ir::types::I8X16, IntCC::Equal) => Binary::ByteEqual,
                        (ir::types::I8X16, IntCC::NotEqual) => Binary::ByteNotEqual,
                        _ => return Err("unsupported interpreted vector comparison"),
                    };
                    Op::Binary(operation, to, left, right, 16)
                } else {
                    Op::Compare(cond, to, left, right, width(ty))
                }
            }
            Data::Ternary { opcode: Select, .. } => Op::Select(
                self.register(results[0])?,
                self.register(args[0])?,
                self.register(args[1])?,
                self.register(args[2])?,
            ),
            Data::FloatCompare {
                opcode: Fcmp, cond, ..
            } if dfg.value_type(args[0]) == ir::types::F64 => Op::FloatCompare(
                cond,
                self.register(results[0])?,
                self.register(args[0])?,
                self.register(args[1])?,
            ),
            Data::Binary {
                opcode: opcode @ (UaddOverflow | UsubOverflow | UmulOverflow),
                ..
            } => {
                let operation = match opcode {
                    UaddOverflow => Checked::Add,
                    UsubOverflow => Checked::Subtract,
                    UmulOverflow => Checked::Multiply,
                    _ => unreachable!(),
                };
                Op::Overflow(
                    operation,
                    self.register(results[0])?,
                    self.register(results[1])?,
                    self.register(args[0])?,
                    self.register(args[1])?,
                    result_width,
                )
            }
            Data::Binary {
                opcode: opcode @ (SaddOverflow | SsubOverflow | SmulOverflow),
                ..
            } if matches!(result_width, 1 | 2 | 4 | 8) => {
                let operation = match opcode {
                    SaddOverflow => Checked::Add,
                    SsubOverflow => Checked::Subtract,
                    _ => Checked::Multiply,
                };
                Op::SignedOverflow(
                    operation,
                    self.register(results[0])?,
                    self.register(results[1])?,
                    self.register(args[0])?,
                    self.register(args[1])?,
                    result_width,
                )
            }
            Data::Brif {
                opcode: Brif,
                blocks,
                ..
            } => {
                let index =
                    u32::try_from(self.branch_edges.len()).map_err(|_| "too many text branches")?;
                let yes = self.edge(blocks[0])?;
                let no = self.edge(blocks[1])?;
                self.branch_edges.push((yes, no));
                Op::Branch(self.register(args[0])?, index)
            }
            Data::Jump {
                opcode: Jump,
                destination,
            } => {
                let edge = self.edge(destination)?;
                if edge.moves == 0
                    && self
                        .function
                        .layout
                        .next_block(block)
                        .is_some_and(|next| next.as_u32() == edge.target)
                {
                    return Ok(None);
                }
                Op::Jump(edge)
            }
            Data::MultiAry { opcode: Return, .. } => match *args {
                [status] => Op::Return(self.register(status)?, None),
                [status, word] => Op::Return(self.register(status)?, Some(self.register(word)?)),
                _ => return Err("unsupported interpreted text return"),
            },
            Data::Call {
                opcode: Call,
                func_ref,
                ..
            } => {
                let info = &dfg.ext_funcs[func_ref];
                let ir::ExternalName::User(name) = info.name else {
                    return Err("unsupported external text call");
                };
                let name = &self.function.params.user_named_funcs()[name];
                if name.namespace != 0 {
                    return Err("text call target is not a function");
                }
                let declaration = self
                    .module
                    .declarations()
                    .get_function_decl(cranelift_module::FuncId::from_u32(name.index));
                let name = declaration
                    .name
                    .as_deref()
                    .ok_or("missing text helper name")?;
                if name == "memset"
                    && declaration.linkage == Linkage::Import
                    && let [base, byte, len] = *args
                    && results.is_empty()
                    && args
                        .iter()
                        .all(|&arg| dfg.value_type(arg) == ir::types::I64)
                {
                    return Ok(Some(Op::Fill(
                        self.register(base)?,
                        self.register(byte)?,
                        self.register(len)?,
                    )));
                }
                let (arity, return_width, call) =
                    host::interpreted_symbol(name).ok_or("unsupported text helper")?;
                if arity != args.len()
                    || args.len() > MAX_ARGS
                    || results.len() != 1
                    || result_width != return_width
                    || args
                        .iter()
                        .any(|&arg| dfg.value_type(arg) != ir::types::I64)
                    || !matches!(output_type, Some(ir::types::I32 | ir::types::I64))
                {
                    return Err("invalid text helper signature");
                }
                let first = u32::try_from(self.call_arguments.len())
                    .map_err(|_| "too many text call arguments")?;
                for &arg in args {
                    let register = self.register(arg)?;
                    self.call_arguments.push(register);
                }
                let site =
                    u32::try_from(self.call_sites.len()).map_err(|_| "too many text calls")?;
                self.call_sites.push(CallSite {
                    target: call,
                    first,
                    arity: arity as u8,
                    width: result_width,
                });
                Op::Call(self.register(results[0])?, site)
            }
            _ => return Err("unsupported instruction in text interpreter"),
        };
        Ok(Some(op))
    }
}

fn supported_type(ty: ir::Type) -> bool {
    use ir::types::*;
    matches!(
        ty,
        I8 | I16 | I32 | I64 | F64 | I8X16 | I16X8 | I32X4 | I64X2
    )
}

fn binary_opcode(op: Opcode) -> Option<Binary> {
    use Opcode::*;
    Some(match op {
        Iadd => Binary::Add,
        IaddPairwise => Binary::BytePairwiseAdd,
        Isub => Binary::Sub,
        Imul => Binary::Mul,
        Umulhi => Binary::UnsignedMultiplyHigh,
        Band => Binary::And,
        BandNot => Binary::AndNot,
        Bor => Binary::Or,
        BorNot => Binary::OrNot,
        Bxor => Binary::Xor,
        Ishl => Binary::Shl,
        Ushr => Binary::Shr,
        Umax => Binary::Umax,
        Umin => Binary::Umin,
        Fsub => Binary::FloatSub,
        Fmul => Binary::FloatMul,
        Swizzle => Binary::Swizzle,
        _ => return None,
    })
}

fn unary_opcode(op: Opcode, from_width: Option<u8>) -> Option<Unary> {
    use Opcode::*;
    Some(match op {
        Ineg => Unary::Neg,
        Bnot => Unary::Not,
        Clz => Unary::LeadingZeros,
        Ctz => Unary::TrailingZeros,
        Popcnt => Unary::CountOnes,
        VanyTrue => Unary::AnyLane,
        Splat => Unary::SplatByte,
        Bswap => Unary::Swap,
        Ireduce => Unary::Truncate,
        FcvtFromUint => Unary::UnsignedToFloat,
        FcvtToUintSat => Unary::FloatToUnsigned,
        Sqrt => Unary::FloatSqrt,
        Trunc => Unary::FloatTruncate,
        Sextend => Unary::SignExtend(from_width?),
        _ => return None,
    })
}

#[inline]
fn mask(bytes: u8) -> u128 {
    u128::MAX >> (128 - u32::from(bytes) * 8)
}

#[inline]
fn signed(value: u128, bytes: u8) -> i128 {
    let shift = 128 - u32::from(bytes) * 8;
    ((value << shift) as i128) >> shift
}

#[inline]
fn compare(op: IntCC, a: u128, b: u128, width: u8) -> bool {
    use IntCC::*;
    match op {
        Equal => a == b,
        NotEqual => a != b,
        SignedLessThan => signed(a, width) < signed(b, width),
        SignedLessThanOrEqual => signed(a, width) <= signed(b, width),
        SignedGreaterThan => signed(a, width) > signed(b, width),
        SignedGreaterThanOrEqual => signed(a, width) >= signed(b, width),
        UnsignedLessThan => a < b,
        UnsignedLessThanOrEqual => a <= b,
        UnsignedGreaterThan => a > b,
        UnsignedGreaterThanOrEqual => a >= b,
    }
}

#[inline]
fn compare_float(op: FloatCC, left: f64, right: f64) -> bool {
    use FloatCC::*;
    match op {
        Ordered => !left.is_nan() && !right.is_nan(),
        Unordered => left.is_nan() || right.is_nan(),
        Equal => left == right,
        NotEqual => left != right,
        OrderedNotEqual => left < right || left > right,
        UnorderedOrEqual => left.is_nan() || right.is_nan() || left == right,
        LessThan => left < right,
        LessThanOrEqual => left <= right,
        GreaterThan => left > right,
        GreaterThanOrEqual => left >= right,
        UnorderedOrLessThan => !(left >= right),
        UnorderedOrLessThanOrEqual => !(left > right),
        UnorderedOrGreaterThan => !(left <= right),
        UnorderedOrGreaterThanOrEqual => !(left < right),
    }
}

#[inline]
fn binary(op: Binary, left: u128, right: u128, width: u8) -> u128 {
    match op {
        Binary::Add => left.wrapping_add(right) & mask(width),
        Binary::Sub => left.wrapping_sub(right) & mask(width),
        Binary::Mul => left.wrapping_mul(right) & mask(width),
        Binary::UnsignedMultiplyHigh => {
            let word = mask(width);
            ((left & word) * (right & word)) >> (u32::from(width) * 8)
        }
        Binary::And => left & right,
        Binary::AndNot => left & !right,
        Binary::Or => left | right,
        Binary::OrNot => (left | !right) & mask(width),
        Binary::Xor => left ^ right,
        Binary::Shl => (left << (right as u32 & (u32::from(width) * 8 - 1))) & mask(width),
        Binary::Shr => left >> (right as u32 & (u32::from(width) * 8 - 1)),
        Binary::Umax => left.max(right),
        Binary::Umin => left.min(right),
        Binary::FloatSub => {
            (f64::from_bits(left as u64) - f64::from_bits(right as u64)).to_bits() as u128
        }
        Binary::FloatMul => {
            (f64::from_bits(left as u64) * f64::from_bits(right as u64)).to_bits() as u128
        }
        Binary::ByteAdd => bytes::add(left, right),
        Binary::BytePairwiseAdd => bytes::add_pairs(left, right),
        Binary::ByteShiftRight => {
            let amount = (right & 7) as u32;
            (left >> amount) & u128::from_le_bytes([u8::MAX >> amount; 16])
        }
        Binary::ByteEqual => bytes::equal(left, right),
        Binary::ByteNotEqual => !bytes::equal(left, right),
        Binary::LaneAdd32 => bytes::add_words(left, right),
        Binary::LaneMultiply32 => bytes::multiply_words(left, right),
        Binary::LaneShiftRight32 => {
            let amount = (right & 31) as u32;
            (left >> amount) & splat_word(u32::MAX >> amount)
        }
        Binary::Swizzle if right == 0x0001_0203_0405_0607_0809_0a0b_0c0d_0e0f => left.swap_bytes(),
        Binary::Swizzle => bytes::swizzle(left, right),
    }
}

#[inline]
fn splat_word(value: u32) -> u128 {
    u128::from(value) * 0x0000_0001_0000_0001_0000_0001_0000_0001
}

#[inline]
fn unary(op: Unary, input: u128, width: u8) -> u128 {
    match op {
        Unary::Neg => input.wrapping_neg() & mask(width),
        Unary::Not => !input & mask(width),
        Unary::LeadingZeros => u128::from(input.leading_zeros() - (128 - u32::from(width) * 8)),
        Unary::TrailingZeros => u128::from(input.trailing_zeros().min(u32::from(width) * 8)),
        Unary::CountOnes => u128::from((input & mask(width)).count_ones()),
        Unary::AnyLane => u128::from(input != 0),
        Unary::SplatByte => u128::from_le_bytes([input as u8; 16]),
        Unary::SplatWord => splat_word(input as u32),
        Unary::ExtractLane(lane) => {
            (input >> (u32::from(lane) * u32::from(width) * 8)) & mask(width)
        }
        Unary::Swap => input.swap_bytes() >> (128 - u32::from(width) * 8),
        Unary::Truncate => input & mask(width),
        Unary::UnsignedToFloat => (input as f64).to_bits() as u128,
        Unary::FloatToUnsigned => {
            let input = f64::from_bits(input as u64);
            (input as u128).min(mask(width))
        }
        Unary::FloatSqrt => f64::from_bits(input as u64).sqrt().to_bits() as u128,
        Unary::FloatTruncate => f64::from_bits(input as u64).trunc().to_bits() as u128,
        Unary::ShiftRight(shift) => input >> shift,
        Unary::LowBits(bits) => input & ((1u128 << bits) - 1),
        Unary::SignExtend(input_width) => (signed(input, input_width) as u128) & mask(width),
    }
}

#[inline]
fn address(base: u128, offset: i32) -> *mut u8 {
    (base as usize).wrapping_add_signed(offset as isize) as *mut u8
}

#[inline]
unsafe fn load(pointer: *const u8, bytes: u8) -> u128 {
    unsafe {
        match bytes {
            1 => pointer.read() as u128,
            2 => pointer.cast::<u16>().read_unaligned() as u128,
            4 => pointer.cast::<u32>().read_unaligned() as u128,
            8 => pointer.cast::<u64>().read_unaligned() as u128,
            16 => pointer.cast::<u128>().read_unaligned(),
            _ => unreachable!("compiled text load width"),
        }
    }
}

#[inline]
unsafe fn store(pointer: *mut u8, bytes: u8, word: u128) {
    unsafe {
        match bytes {
            1 => pointer.write(word as u8),
            2 => pointer.cast::<u16>().write_unaligned(word as u16),
            4 => pointer.cast::<u32>().write_unaligned(word as u32),
            8 => pointer.cast::<u64>().write_unaligned(word as u64),
            16 => pointer.cast::<u128>().write_unaligned(word),
            _ => unreachable!("compiled text store width"),
        }
    }
}
