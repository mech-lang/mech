//! A stable four-word argument for a synchronous compact F64 input loan.
use std::marker::PhantomData;

/// The payload is an initialized, shared slice whose elements are F64 bit
/// patterns. The compiler checks the logical shape against its length.
/// Loans may share storage with each other. The caller keeps them disjoint
/// from the output packet and memory available for writes through the heap.
#[repr(C)]
pub struct BorrowedF64Input<'a> {
    data: u64,
    length: u64,
    rows: u64,
    columns: u64,
    loan: PhantomData<&'a [u64]>,
}

impl<'a> BorrowedF64Input<'a> {
    pub(crate) const WORDS: usize = 4;

    pub fn from_bits(words: &'a [u64], rows: u64, columns: u64) -> Self {
        const { assert!(align_of::<u64>() >= align_of::<f64>()) };
        Self {
            data: words.as_ptr() as u64,
            length: words.len() as u64,
            rows,
            columns,
            loan: PhantomData,
        }
    }
}

const _: () = assert!(size_of::<BorrowedF64Input<'_>>() == BorrowedF64Input::WORDS * 8);
