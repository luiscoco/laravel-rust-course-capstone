use laravel::http::client;
use laravel::prelude::*;
use serde_json::{Value, json};

pub fn model() -> laravel::Result<String> {
    laravel::config()
        .section::<crate::config::services::Tutor>()
        .model
        .clone()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| laravel::Error::msg("Set OPENAI_MODEL"))
}
pub fn key() -> laravel::Result<String> {
    laravel::config()
        .section::<crate::config::services::Tutor>()
        .key
        .clone()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| laravel::Error::msg("Set OPENAI_API_KEY privately"))
}
pub async fn post(path: &str, body: Value) -> laravel::Result<Value> {
    let response = client::post(format!("https://api.openai.com/v1{path}"))
        .token(&key()?)
        .json(body)
        .timeout(30.seconds())
        .ensure_successful()
        .await?;
    Ok(response.json()?)
}
pub async fn responses(mut body: Value) -> laravel::Result<Value> {
    if body.get("model").is_none() {
        body["model"] = model()?.into();
    }
    if body.get("store").is_none() {
        body["store"] = false.into();
    }
    post("/responses", body).await
}
pub fn text(response: &Value) -> String {
    response["output"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| item["type"] == "message")
        .flat_map(|item| item["content"].as_array().into_iter().flatten())
        .filter(|part| part["type"] == "output_text")
        .filter_map(|part| part["text"].as_str())
        .collect::<Vec<_>>()
        .join("")
}
pub async fn embed(text: &str) -> laravel::Result<Vec<f64>> {
    let model = laravel::config()
        .section::<crate::config::services::Tutor>()
        .embedding_model
        .clone()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| laravel::Error::msg("Set EMBEDDING_MODEL"))?;
    let response = post("/embeddings", json!({"model":model,"input":text})).await?;
    Ok(serde_json::from_value(response["data"][0]["embedding"].clone())?)
}
pub fn cosine(a: &[f64], b: &[f64]) -> Option<f64> {
    if a.len() != b.len() || a.is_empty() {
        return None;
    }
    let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let norm = a.iter().map(|x| x * x).sum::<f64>().sqrt() * b.iter().map(|x| x * x).sum::<f64>().sqrt();
    if norm == 0.0 {
        return None;
    }
    let value = dot / norm;
    value.is_finite().then_some(value)
}
pub fn lookup(id: u64) -> Value {
    static CATALOG: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    let catalog = CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!("../../resources/course-catalog.json"))
            .expect("The bundled course catalog is valid JSON")
    });
    catalog
        .as_array()
        .into_iter()
        .flatten()
        .find(|lesson| lesson["id"].as_u64() == Some(id))
        .cloned()
        .unwrap_or_else(|| json!({"error":"not_found"}))
}
pub fn lookup_tool() -> Value {
    json!({"type":"function","name":"lookup_lesson",
        "description":"Read the title of a lesson in the local demo catalog",
        "parameters":{"type":"object","properties":{
            "id":{"type":"integer","minimum":1,"maximum":300}},
            "required":["id"],"additionalProperties":false},"strict":true})
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LookupArgs {
    pub id: u64,
}
pub fn execute_tool(name: &str, arguments: &str) -> laravel::Result<Value> {
    if name != "lookup_lesson" {
        return Err(laravel::Error::msg("Unknown tool"));
    }
    let args: LookupArgs = serde_json::from_str(arguments)?;
    if !(1..=300).contains(&args.id) {
        return Err(laravel::Error::msg("ID out of range"));
    }
    Ok(lookup(args.id))
}
pub async fn agent(question: &str) -> laravel::Result<String> {
    let mut input = vec![json!({"role":"user","content":question})];
    for _ in 0..5 {
        let response = responses(json!({"input":input,"tools":[lookup_tool()],
            "max_output_tokens":512}))
        .await?;
        let output = response["output"]
            .as_array()
            .ok_or_else(|| laravel::Error::msg("Missing output"))?
            .clone();
        let calls: Vec<Value> = output
            .iter()
            .filter(|item| item["type"] == "function_call")
            .cloned()
            .collect();
        if calls.is_empty() {
            return Ok(text(&response));
        }
        if calls.len() > 3 {
            return Err(laravel::Error::msg("Too many tool calls"));
        }
        input.extend(output);
        for call in calls {
            let result = execute_tool(
                call["name"].as_str().unwrap_or(""),
                call["arguments"].as_str().unwrap_or(""),
            )?;
            input.push(json!({"type":"function_call_output", "call_id":call["call_id"],
                "output":serde_json::to_string(&result)?}));
        }
    }
    Err(laravel::Error::msg("Agent iteration limit reached"))
}

pub mod lesson221;
pub mod lesson222;
pub mod lesson223;
pub mod lesson224;
pub mod lesson225;
pub mod lesson226;
pub mod lesson227;
pub mod lesson228;
pub mod lesson229;
pub mod lesson230;
pub mod lesson231;
pub mod lesson232;
pub mod lesson233;
pub mod lesson234;
pub mod lesson235;
pub mod lesson236;
pub mod lesson237;
pub mod lesson238;
pub mod lesson239;
pub mod lesson240;
pub mod lesson241;
pub mod lesson242;
pub mod lesson243;
pub mod lesson244;
pub mod lesson245;
pub mod lesson246;
pub mod lesson247;
pub mod lesson248;
pub mod lesson249;
pub mod lesson250;
pub mod lesson251;
pub mod lesson252;
pub mod lesson253;
pub mod lesson254;
pub mod lesson255;
pub mod lesson256;
pub mod lesson257;
pub mod lesson258;
pub mod lesson259;
pub mod lesson260;
pub mod lesson261;
pub mod lesson262;
pub mod lesson263;
pub mod lesson264;
pub mod lesson265;
pub mod lesson266;
pub mod lesson267;
pub mod lesson268;
pub mod lesson269;
pub mod lesson270;
pub mod lesson271;
pub mod lesson272;
pub mod lesson273;
pub mod lesson274;
pub mod lesson275;
pub mod lesson276;
pub mod lesson277;
pub mod lesson278;
pub mod lesson279;
pub mod lesson280;
