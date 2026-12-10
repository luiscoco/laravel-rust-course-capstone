pub fn top_k(mut scores: Vec<(u64, f64)>, k: usize) -> Vec<(u64, f64)> {
    scores.retain(|(_, score)| score.is_finite());
    scores.sort_by(|a, b| b.1.total_cmp(&a.1));
    scores.truncate(k);
    scores
}
