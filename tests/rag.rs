use laravel::http::client;
use laravel::testing::prelude::*;

#[laravel::test]
async fn documents_are_indexed_and_retrieved_by_version(app: Application) -> laravel::Result<()> {
    let embedding = client::fake().with("api.openai.com/*", json!({"data":[{"embedding":[1.0,0.0]}]}));
    app.post("/api/documents")
        .token("test-token")
        .json(json!({
        "source":"lesson-3","body":"A route matches a request.","framework_version":"0.2.0"}))
        .await
        .assert_ok()
        .assert_json_path("chunks", 1);
    embedding.assert_sent_count(1);
    drop(embedding);
    let id = laravel::db::query!("SELECT id FROM course_documents LIMIT 1")
        .scalar::<i64>()
        .await?
        .unwrap();
    let answer = serde_json::to_string(&json!({"answer":"A route matches a request.",
        "citations":[format!("doc-{id}")],"grounded":true}))?;
    let http = client::fake().with(
        "api.openai.com/*",
        client::sequence()
            .push(json!({"data":[{"embedding":[1.0,0.0]}]}))
            .push(json!({"output":[{"type":"message","content":[{"type":"output_text","text":answer}]}]})),
    );
    app.post("/api/rag-answers")
        .token("test-token")
        .json(json!({
        "text":"What does a route do?","framework_version":"0.2.0"}))
        .await
        .assert_ok()
        .assert_json_path("grounded", true)
        .assert_json_path("answer", "A route matches a request.");
    http.assert_sent_count(2);
    Ok(())
}

#[laravel::test]
async fn an_empty_or_other_version_does_not_invent_an_answer(app: Application) {
    let http = client::fake();
    app.post("/api/rag-answers")
        .token("test-token")
        .json(json!({
        "text":"Explain routing","framework_version":"missing-version"}))
        .await
        .assert_ok()
        .assert_json_path("grounded", false);
    http.assert_nothing_sent();
}

#[laravel::test]
async fn indexing_requires_access(app: Application) {
    app.post("/api/documents")
        .json(json!({"source":"demo","body":"Text","framework_version":"0.2.0"}))
        .await
        .assert_unauthorized();
}
