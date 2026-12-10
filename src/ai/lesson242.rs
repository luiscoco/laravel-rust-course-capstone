#[test]
fn cosine_similarity() {
    let a = [1.0, 0.0, 0.0];
    let b = [0.0, 1.0, 0.0];
    assert_eq!(crate::ai::cosine(&a, &a), Some(1.0));
    assert_eq!(crate::ai::cosine(&a, &b), Some(0.0));
    assert_eq!(crate::ai::cosine(&a, &[0.0; 3]), None);
}
