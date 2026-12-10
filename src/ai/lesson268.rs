use std::sync::atomic::{AtomicBool, Ordering};
pub fn may_continue(cancelled: &AtomicBool) -> bool {
    !cancelled.load(Ordering::Acquire)
}
#[test]
fn cancellation_stops_next_step() {
    let cancelled = AtomicBool::new(false);
    assert!(may_continue(&cancelled));
    cancelled.store(true, Ordering::Release);
    assert!(!may_continue(&cancelled));
}
