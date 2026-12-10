use laravel::http::sse::EventStream;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::ai;
use crate::config::services::Tutor;

pub async fn index() -> laravel::view::Html {
    laravel::view::Html::raw(include_str!("../resources/views/studio.html"))
}

pub async fn manifest() -> Json<Value> {
    Json(json!({"course":"Laravel Rust","lessons":300,
        "framework":laravel::VERSION,"app":"AI and agentic capstone",
        "local_catalog_count":300,"max_agent_rounds":5,
        "provider_adapter":"course code, not a first-party Laravel AI SDK",
        "live_calls":"POST routes require the configured course bearer token"}))
}

pub async fn catalog(Params(id): Params<u64>) -> laravel::Result<Json<Value>> {
    let value = ai::lookup(id);
    if value.get("error").is_some() {
        laravel::abort!(404);
    }
    Ok(Json(value))
}

#[middleware]
pub async fn authorized(request: Request, next: Next) -> laravel::Result<Response> {
    let config = laravel::config();
    let expected = &config.section::<Tutor>().token;
    if expected.is_empty() || request.bearer_token() != Some(expected.as_str()) {
        laravel::abort!(401, "A valid course bearer token is required.");
    }
    if !config.app.env.is_local() && expected == "local-course-token" {
        laravel::abort!(503, "Configure a private token for this environment.");
    }
    Ok(next.run(request).await)
}

#[laravel::input]
#[validate(anyone)]
pub struct Question {
    #[validate(required, max_length(500))]
    pub text: String,
}

pub async fn answer(Valid(question): Valid<Question>) -> laravel::Result<Json<Value>> {
    let response = ai::responses(json!({"input":question.text,
        "instructions":"Teach Laravel Rust accurately. Keep the answer concise.",
        "max_output_tokens":512}))
    .await?;
    Ok(Json(json!({"answer":ai::text(&response),"usage":response["usage"]})))
}

pub async fn agent_answer(Valid(question): Valid<Question>) -> laravel::Result<Json<Value>> {
    let answer = ai::agent(&question.text).await?;
    Ok(Json(
        json!({"answer":answer,"allowed_tools":["lookup_lesson"],"max_rounds":5}),
    ))
}

pub async fn agent_events() -> EventStream {
    ai::lesson260::answer().await
}

pub async fn vector_schema() -> laravel::Result<Json<Value>> {
    laravel::db::transaction(async |tx| {
        if tx.driver() != laravel::db::Driver::Postgres {
            laravel::abort!(422, "Start the PostgreSQL profile and configure that connection first.");
        }
        ai::lesson245::migrate(tx).await?;
        Ok(Json(json!({"table":"documents","dimensions":1536})))
    })
    .await
}

pub async fn live_lesson(Params(id): Params<u16>) -> laravel::Result<Json<Value>> {
    macro_rules! run {
        ($module:ident) => {
            serde_json::to_value(ai::$module::demo().await?)?
        };
    }
    let value = match id {
        221 => run!(lesson221),
        222 => run!(lesson222),
        223 => run!(lesson223),
        224 => run!(lesson224),
        225 => run!(lesson225),
        226 => run!(lesson226),
        227 => run!(lesson227),
        228 => run!(lesson228),
        229 => run!(lesson229),
        230 => run!(lesson230),
        231 => run!(lesson231),
        232 => run!(lesson232),
        233 => run!(lesson233),
        234 => run!(lesson234),
        235 => run!(lesson235),
        238 => run!(lesson238),
        239 => run!(lesson239),
        241 => run!(lesson241),
        247 => run!(lesson247),
        256 => run!(lesson256),
        261 => run!(lesson261),
        270 => run!(lesson270),
        271 => json!(ai::lesson271::answer("Look up lesson 1.").await?),
        279 => run!(lesson279),
        280 => run!(lesson280),
        265 => {
            ai::lesson265::AnswerQuestion {
                question: "Look up the title of lesson 1.".into(),
            }
            .dispatch()
            .await?;
            json!({"queued":true,"worker":"cargo run -- queue:work"})
        }
        266 => {
            ai::lesson266::TutorFlow {
                question: "Look up the title of lesson 1.".into(),
            }
            .start()
            .await?;
            json!({"started":true,"worker":"cargo run -- queue:work"})
        }
        _ => laravel::abort!(
            404,
            "Use the offline lab or the dedicated request endpoint for this lesson."
        ),
    };
    Ok(Json(json!({"lesson":id,"result":value})))
}

pub async fn offline(Params(id): Params<u16>) -> laravel::Result<Json<Value>> {
    use ai::lesson236::Tutor as TutorContract;
    let result = match id {
        240 => json!({"mode":"validated live provider endpoint",
            "post":"/api/answers","body":{"text":"Explain an HTTP route in one sentence."},
            "requires":["course bearer token","configured provider credentials"],
            "source":"src/ai/lesson240.rs"}),
        221..=235 | 238 | 239 | 241 | 247 | 256 | 261 | 265 | 266 | 270 | 271 | 279 | 280 => {
            json!({"mode":"live provider or dedicated endpoint",
                "post":format!("/api/live-lessons/{id}/runs"),
                "requires":["course bearer token","configured provider credentials"],
                "source":format!("src/ai/lesson{id}.rs")})
        }
        236 | 237 => json!({"fake_answer":ai::lesson236::DemoTutor.answer("routing").await?}),
        242 => json!({"same":ai::cosine(&[1.,0.], &[1.,0.]),
            "orthogonal":ai::cosine(&[1.,0.], &[0.,1.]),
            "zero":ai::cosine(&[0.,0.], &[1.,0.])}),
        243 => json!({"chunks":ai::lesson243::chunks("Laravel Rust 🦀 HTTP",5)}),
        244 | 259 => {
            let docs = vec![
                ai::lesson244::Document {
                    tenant_id: 1,
                    body: "Visible".into(),
                },
                ai::lesson244::Document {
                    tenant_id: 2,
                    body: "Private".into(),
                },
            ];
            json!({"authorized_tenant":1,"bodies":ai::lesson244::visible(&docs,1)
                .iter().map(|d|d.body.as_str()).collect::<Vec<_>>()})
        }
        245 => json!({"requires":"PostgreSQL + pgvector","post":"/api/vector-schema", "dimensions":1536}),
        246 => json!({"top":ai::lesson246::top_k(vec![(1,0.2),(2,0.9),(3,0.5)],2)}),
        248 => json!({"valid":ai::lesson248::valid_citations(&["doc-1".into()], &["doc-1".into()]),
            "invalid":ai::lesson248::valid_citations(&["invented".into()], &["doc-1".into()])}),
        249 => {
            let docs = vec![
                ai::lesson249::IndexEntry {
                    framework_version: "0.2.0".into(),
                    text: "Current".into(),
                },
                ai::lesson249::IndexEntry {
                    framework_version: "0.1.0".into(),
                    text: "Old".into(),
                },
            ];
            json!({"matching_version":ai::lesson249::same_version(&docs,"0.2.0").len()})
        }
        250 => json!({"recall":ai::lesson250::recall(&[1,3], &[1,2])}),
        251 => ai::lookup_tool(),
        252 => ai::lesson252::demo().await?,
        253 => ai::lesson253::demo().await?,
        254 | 273 => ai::lookup(1),
        255 => json!({"wrong_owner":ai::lesson255::may_write(true,7,9),
            "not_approved":ai::lesson255::may_write(false,7,7)}),
        257 => {
            let mut budget = ai::lesson257::Budget::new(1);
            json!({"first":budget.spend(),"second":budget.spend()})
        }
        258 => ai::lesson258::demo().await?,
        260 => json!({"event_endpoint":"/api/agent-events","requires":"course bearer token"}),
        262 => json!({"decision":format!("{:?}",ai::lesson262::decide(false))}),
        263 => json!({"before":ai::lesson263::approval_current(99,100),
            "at_expiry":ai::lesson263::approval_current(100,100)}),
        264 => {
            let mut seen = std::collections::HashSet::new();
            json!({"first":ai::lesson264::first_attempt(&mut seen,"r1"),
                "duplicate":ai::lesson264::first_attempt(&mut seen,"r1")})
        }
        267 => {
            json!({"migration":"database/migrations/2026_12_08_000002_create_tool_outbox.rs", "unique_key":"request_id"})
        }
        268 => {
            let cancelled = std::sync::atomic::AtomicBool::new(true);
            json!({"may_continue":ai::lesson268::may_continue(&cancelled)})
        }
        269 => json!({"key":ai::lesson269::run_key(7,"2026-12-08")}),
        272 => {
            let case = ai::lesson272::fixture();
            json!({"question":case.question,
            "expected_tool":case.expected_tool,"expected_id":case.expected_id})
        }
        274 => json!({"rejected":ai::execute_tool("lookup_lesson",r#"{"id":301}"#).is_err()}),
        275 => json!({"rejected":ai::execute_tool("shell","{}").is_err()}),
        276 => json!({"p95":ai::lesson276::p95(vec![10,20,90])}),
        277 => {
            let mut rows = vec![ai::lesson277::Memory { expires_at: 10 }];
            ai::lesson277::expire(&mut rows, 10);
            json!({"remaining":rows.len()})
        }
        278 => json!({"unauthorized_rollout":ai::lesson278::enabled(false,true),
            "authorized_rollout":ai::lesson278::enabled(true,true)}),
        281 | 291 | 292 | 294 => json!({"environment":format!("{:?}",laravel::config().app.env),
            "debug":laravel::config().app.debug,"procedure":"See the mapped environment/deployment files."}),
        282..=290 | 293 | 295..=300 => json!({"mode":"terminal or integration procedure",
            "runbook":"LESSON_MAP.csv","lesson":id}),
        _ => laravel::abort!(404),
    };
    Ok(Json(json!({"lesson":id,"result":result})))
}
