pub struct IndexEntry {
    pub framework_version: String,
    pub text: String,
}
pub fn same_version<'a>(rows: &'a [IndexEntry], version: &str) -> Vec<&'a IndexEntry> {
    rows.iter().filter(|r| r.framework_version == version).collect()
}
