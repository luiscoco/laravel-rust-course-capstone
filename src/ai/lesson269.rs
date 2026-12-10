pub fn run_key(tenant: u64, day: &str) -> String {
    format!("daily-summary:{tenant}:{day}")
}
#[test]
fn recurring_key_is_stable() {
    let first = run_key(7, "2026-12-08");
    assert_eq!(first, run_key(7, "2026-12-08"));
    assert_ne!(first, run_key(8, "2026-12-08"));
}
