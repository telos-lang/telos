//! Test-only structural attribution for the RIF forcing gate.
//! Thread-local because unit tests run concurrently; no shipping instrumentation.
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Counts {
    pub class: u64,
    pub selector_decode: u64,
    pub selector_intern: u64,
    pub world_method_lookup: u64,
    pub method_object: u64,
    pub cache_probe: u64,
    pub frame_push: u64,
    pub native_context: u64,
    pub layout: u64,
    pub argument_view: u64,
    pub argument_vec: u64,
}
thread_local! { static COUNTS: Cell<Counts> = Cell::new(Counts::default()); }

pub(crate) fn record(update: impl FnOnce(&mut Counts)) {
    COUNTS.with(|cell| {
        let mut counts = cell.get();
        update(&mut counts);
        cell.set(counts);
    });
}

pub(crate) fn take() -> Counts {
    COUNTS.with(|cell| cell.replace(Counts::default()))
}
