use std::collections::HashSet;
pub fn first_attempt(seen: &mut HashSet<String>, key: &str) -> bool {
    seen.insert(key.to_owned())
}
#[test]
fn duplicate_key_is_rejected() {
    let mut seen = HashSet::new();
    assert!(first_attempt(&mut seen, "request-1"));
    assert!(!first_attempt(&mut seen, "request-1"));
}
