#[cfg(test)]
use crate::ai::lesson244::{Document, visible};
#[test]
fn memory_is_tenant_scoped() {
    let docs = vec![
        Document {
            tenant_id: 1,
            body: "A".into(),
        },
        Document {
            tenant_id: 2,
            body: "B".into(),
        },
    ];
    let found = visible(&docs, 1);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].body, "A");
}
