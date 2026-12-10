pub struct Document {
    pub tenant_id: u64,
    pub body: String,
}
pub fn visible<'a>(docs: &'a [Document], tenant: u64) -> Vec<&'a Document> {
    docs.iter().filter(|d| d.tenant_id == tenant).collect()
}
