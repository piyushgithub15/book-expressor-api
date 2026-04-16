use axum::{routing::post, Json, Router};
use reqwest::Client;
use serde_json::{json, Value};

use crate::models::message::ExtractRequest;

pub fn router() -> Router {
    Router::new().route("/extract", post(extract_handler))
}

async fn extract_handler(Json(req): Json<ExtractRequest>) -> Result<Json<Value>, String> {
    let api_key = std::env::var("OPENAI_API_KEY").map_err(|_| "OPENAI_API_KEY not set")?;
    let client = Client::new();

    let prompt = format!(
        "Analyze this chapter from a novel. Extract:\n\
        1. Characters (name, physical description, personality, key relationships)\n\
        2. Scenes (setting, who is present, what happens)\n\
        3. Dialogue lines (who said what, with emotion)\n\n\
        Return valid JSON with this structure:\n\
        {{\n\
          \"characters\": [{{\"name\": \"\", \"description\": \"\", \"personality\": \"\"}}],\n\
          \"scenes\": [{{\"setting\": \"\", \"characters_present\": [], \"summary\": \"\"}}],\n\
          \"lines\": [{{\"character\": \"\", \"text\": \"\", \"emotion\": \"\"}}]\n\
        }}\n\n\
        Chapter text:\n{text}",
        text = &req.chapter_text[..req.chapter_text.len().min(8000)]
    );

    let body = json!({
        "model": "gpt-4o",
        "messages": [
            {"role": "system", "content": "You are a literary analysis assistant. Return only valid JSON."},
            {"role": "user", "content": prompt}
        ],
        "temperature": 0.3,
        "response_format": {"type": "json_object"}
    });

    let res = client
        .post("https://api.openai.com/v1/chat/completions")
        .bearer_auth(&api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("OpenAI request failed: {}", e))?;

    let response: Value = res
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    let content = response["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("{}");

    let extracted: Value =
        serde_json::from_str(content).map_err(|e| format!("Invalid JSON from AI: {}", e))?;

    Ok(Json(extracted))
}
