pub fn p95(mut samples: Vec<u64>) -> Option<u64> {
    if samples.is_empty() {
        return None;
    }
    samples.sort_unstable();
    let rank = (samples.len() * 95).div_ceil(100);
    Some(samples[rank - 1])
}
#[test]
fn tail_sample() {
    assert_eq!(p95(vec![10, 20, 90]), Some(90));
}
