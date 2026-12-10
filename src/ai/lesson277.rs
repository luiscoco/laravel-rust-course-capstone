pub struct Memory {
    pub expires_at: u64,
}
pub fn expire(rows: &mut Vec<Memory>, now: u64) {
    rows.retain(|row| row.expires_at > now);
}
#[test]
fn old_memory_is_removed() {
    let mut rows = vec![Memory { expires_at: 10 }];
    expire(&mut rows, 10);
    assert!(rows.is_empty());
}
