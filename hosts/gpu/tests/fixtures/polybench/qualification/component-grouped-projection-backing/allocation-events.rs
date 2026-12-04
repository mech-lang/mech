use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::RefCell;

#[derive(Clone, Copy)]
pub struct Event {
    pub allocate: bool,
    pub base: usize,
    pub size: usize,
    pub alignment: usize,
}

const EMPTY: Event = Event { allocate: false, base: 0, size: 0, alignment: 0 };
const CAPACITY: usize = 64;
pub struct Trace {
    count: usize,
    events: [Event; CAPACITY],
}

thread_local! {
    static TRACE: RefCell<Option<Trace>> = const { RefCell::new(None) };
}

pub struct Census;

fn record(allocate: bool, pointer: *mut u8, layout: Layout) {
    let _ = TRACE.try_with(|trace| {
        if let Some(trace) = trace.borrow_mut().as_mut() {
            if trace.count < CAPACITY {
                trace.events[trace.count] = Event {
                    allocate, base: pointer as usize, size: layout.size(), alignment: layout.align(),
                };
            }
            trace.count += 1;
        }
    });
}

// The live Object continues to use the system allocator. Each observed request
// and release retains its original pointer, layout, and return value.
unsafe impl GlobalAlloc for Census {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() { record(true, pointer, layout); }
        pointer
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc_zeroed(layout) };
        if !pointer.is_null() { record(true, pointer, layout); }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        record(false, pointer, layout);
        unsafe { System.dealloc(pointer, layout) };
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let updated = unsafe { System.realloc(pointer, layout, new_size) };
        if !updated.is_null() {
            record(false, pointer, layout);
            // Successful System::realloc guarantees this nonzero layout.
            let newer = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
            record(true, updated, newer);
        }
        updated
    }
}

pub fn capture<T>(run: impl FnOnce() -> T) -> (T, Trace) {
    TRACE.with(|slot| assert!(slot.borrow_mut().replace(Trace { count: 0, events: [EMPTY; CAPACITY] }).is_none()));
    let result = run();
    let trace = TRACE.with(|slot| slot.borrow_mut().take().expect("active capture"));
    assert!(trace.count <= CAPACITY, "allocation census overflow");
    (result, trace)
}

impl Trace {
    pub fn events(&self) -> &[Event] { &self.events[..self.count] }
}
