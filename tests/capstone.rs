use laravel::http::client;
use laravel::testing::prelude::*;

#[laravel::test]
async fn catalog_and_health(app: Application) {
    app.get("/up").await.assert_ok();
    app.get("/api/catalog/1").await.assert_ok().assert_json_path("id", 1);
    app.get("/api/catalog/999").await.assert_not_found();
}

#[laravel::test]
async fn offline_budget_and_citations(app: Application) {
    app.get("/api/labs/257")
        .await
        .assert_ok()
        .assert_json_path("result.first", true)
        .assert_json_path("result.second", false);
    app.get("/api/labs/248")
        .await
        .assert_ok()
        .assert_json_path("result.valid", true)
        .assert_json_path("result.invalid", false);
}

#[laravel::test]
async fn live_requests_require_access(app: Application) {
    app.post("/api/answers")
        .json(json!({"text":"Hello"}))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn invalid_input_does_not_call_provider(app: Application) {
    let http = client::fake();
    app.post("/api/answers")
        .token("test-token")
        .json(json!({"text":""}))
        .await
        .assert_status(422)
        .assert_invalid(&["text"]);
    http.assert_nothing_sent();
}

#[laravel::test]
async fn provider_answer_is_parsed(app: Application) {
    let http = client::fake().with(
        "api.openai.com/*",
        json!({
        "output":[{"type":"message","content":[{"type":"output_text","text":"A route matches a request."}]}],
        "usage":{"input_tokens":8,"output_tokens":7}}),
    );
    app.post("/api/answers")
        .token("test-token")
        .json(json!({"text":"Explain routing"}))
        .await
        .assert_ok()
        .assert_json_path("answer", "A route matches a request.");
    http.assert_sent_count(1);
}

#[laravel::test]
async fn agent_executes_only_the_registered_catalog_tool(app: Application) {
    let http = client::fake().with(
        "api.openai.com/*",
        client::sequence()
            .push(json!({"output":[{"type":"function_call","call_id":"call-1",
            "name":"lookup_lesson","arguments":"{\"id\":1}"}]}))
            .push(json!({"output":[{"type":"message","content":[{
            "type":"output_text","text":"Meet your Rust toolchain"}]}]})),
    );
    app.post("/api/agent-answers")
        .token("test-token")
        .json(json!({"text":"Find lesson 1"}))
        .await
        .assert_ok()
        .assert_json_path("answer", "Meet your Rust toolchain");
    http.assert_sent_count(2);
}

#[laravel::test]
async fn traced_lesson_executes_the_catalog_tool(app: Application) {
    let http = client::fake().with(
        "api.openai.com/*",
        client::sequence()
            .push(json!({"output":[{"type":"function_call","call_id":"lesson271-call",
            "name":"lookup_lesson","arguments":"{\"id\":1}"}]}))
            .push(json!({"output":[{"type":"message","content":[{
            "type":"output_text","text":"Meet your Rust toolchain"}]}]})),
    );
    app.post("/api/live-lessons/271/runs")
        .token("test-token")
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_path("lesson", 271)
        .assert_json_path("result", "Meet your Rust toolchain");
    http.assert_sent_count(2);
}

#[laravel::test]
async fn an_unknown_model_tool_is_rejected(app: Application) {
    let http = client::fake().with(
        "api.openai.com/*",
        json!({"output":[{
        "type":"function_call","call_id":"bad-call","name":"shell","arguments":"{}"}]}),
    );
    app.post("/api/agent-answers")
        .token("test-token")
        .json(json!({"text":"Use a different capability"}))
        .await
        .assert_server_error();
    http.assert_sent_count(1);
}
