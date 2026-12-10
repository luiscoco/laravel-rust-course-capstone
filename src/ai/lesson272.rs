#[derive(Debug)]
pub struct EvalCase {
    pub question: &'static str,
    pub expected_tool: &'static str,
    pub expected_id: u64,
}
pub fn fixture() -> EvalCase {
    EvalCase {
        question: "Find the first lesson title",
        expected_tool: "lookup_lesson",
        expected_id: 1,
    }
}
