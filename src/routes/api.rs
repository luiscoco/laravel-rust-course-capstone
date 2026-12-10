use crate::studio;
use laravel::prelude::*;
pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        Json(serde_json::json!({"laravel":laravel::VERSION}))
    });
    route.get("/catalog/{id}", studio::catalog);
    route.get("/manifest", studio::manifest);
    route.get("/labs/{id}", studio::offline);
    route.middleware(studio::authorized).group(|route| {
        route.post("/documents", crate::rag::store);
        route.post("/rag-answers", crate::rag::answer);
        route.post("/answers", studio::answer);
        route.get("/agent-events", studio::agent_events);
        route.post("/agent-answers", studio::agent_answer);
        route.post("/live-lessons/{id}/runs", studio::live_lesson);
        route.post("/vector-schema", studio::vector_schema);
    });
}
