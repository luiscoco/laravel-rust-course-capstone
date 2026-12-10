pub fn valid_citations(ids: &[String], allowed: &[String]) -> bool {
    !ids.is_empty() && ids.iter().all(|id| allowed.contains(id))
}
#[test]
fn unknown_source_is_rejected() {
    assert!(!valid_citations(&["doc-x".into()], &["doc-1".into()]));
}
