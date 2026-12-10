pub fn recall(found: &[u64], relevant: &[u64]) -> f64 {
    if relevant.is_empty() {
        return 0.0;
    }
    let hits = relevant.iter().filter(|id| found.contains(id)).count();
    hits as f64 / relevant.len() as f64
}
#[test]
fn retrieval_recall() {
    assert_eq!(recall(&[1, 3], &[1, 2]), 0.5);
}
