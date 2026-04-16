use crate::data::pride_prejudice;
use crate::models::character::Character;
use crate::models::message::HistoryMessage;
use bytes::Bytes;
use futures::Stream;
use reqwest::Client;
use serde_json::{json, Value};
use std::pin::Pin;
use tokio_stream::StreamExt;

fn get_api_key() -> String {
    std::env::var("OPENAI_API_KEY").expect("OPENAI_API_KEY must be set")
}

fn build_system_prompt(character: &Character) -> String {
    let chapter = pride_prejudice::get_chapter_text();
    format!(
        "You are {name}, a character from Pride and Prejudice by Jane Austen.\n\n\
        Character description: {desc}\n\n\
        Personality and speech style: {personality}\n\n\
        You are speaking with a reader who wants to understand the book better. \
        Stay fully in character at all times. Respond as {name} would — using their \
        vocabulary, tone, and mannerisms. Draw from the following chapter text for context:\n\n\
        ---\n{chapter}\n---\n\n\
        Keep responses concise (2-4 sentences) unless the reader asks for more detail. \
        Never break character. Never mention that you are an AI.",
        name = character.name,
        desc = character.description,
        personality = character.personality,
        chapter = &chapter[..chapter.len().min(3000)],
    )
}

pub fn chat_stream(
    character: &Character,
    message: &str,
    history: &[HistoryMessage],
) -> Pin<Box<dyn Stream<Item = Result<String, String>> + Send>> {
    let client = Client::new();
    let api_key = get_api_key();
    let system_prompt = build_system_prompt(character);

    let mut messages = vec![json!({"role": "system", "content": system_prompt})];
    for msg in history {
        messages.push(json!({"role": msg.role, "content": msg.content}));
    }
    messages.push(json!({"role": "user", "content": message}));

    let body = json!({
        "model": "gpt-4o",
        "messages": messages,
        "stream": true,
        "max_tokens": 500,
        "temperature": 0.8,
    });

    Box::pin(async_stream::stream! {
        let res = client
            .post("https://api.openai.com/v1/chat/completions")
            .bearer_auth(&api_key)
            .json(&body)
            .send()
            .await;

        let res = match res {
            Ok(r) => r,
            Err(e) => {
                yield Err(format!("Request failed: {}", e));
                return;
            }
        };

        let mut stream = res.bytes_stream();
        let mut buffer = String::new();

        while let Some(chunk) = stream.next().await {
            let chunk: Bytes = match chunk {
                Ok(c) => c,
                Err(e) => {
                    yield Err(format!("Stream error: {}", e));
                    return;
                }
            };

            buffer.push_str(&String::from_utf8_lossy(&chunk));

            while let Some(newline_pos) = buffer.find('\n') {
                let line = buffer[..newline_pos].trim().to_string();
                buffer = buffer[newline_pos + 1..].to_string();

                if line.is_empty() || !line.starts_with("data: ") {
                    continue;
                }

                let data = &line[6..];
                if data == "[DONE]" {
                    yield Ok("[DONE]".to_string());
                    return;
                }

                if let Ok(parsed) = serde_json::from_str::<Value>(data) {
                    if let Some(content) = parsed["choices"][0]["delta"]["content"].as_str() {
                        yield Ok(content.to_string());
                    }
                }
            }
        }
    })
}

pub async fn transcribe_audio(audio_bytes: Bytes) -> Result<String, String> {
    let client = Client::new();
    let api_key = get_api_key();

    let part = reqwest::multipart::Part::bytes(audio_bytes.to_vec())
        .file_name("recording.webm")
        .mime_str("audio/webm")
        .map_err(|e| e.to_string())?;

    let form = reqwest::multipart::Form::new()
        .text("model", "gpt-4o-mini-transcribe")
        .part("file", part);

    let res = client
        .post("https://api.openai.com/v1/audio/transcriptions")
        .bearer_auth(&api_key)
        .multipart(form)
        .send()
        .await
        .map_err(|e| format!("Transcription request failed: {}", e))?;

    let body: Value = res
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    body["text"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "No text in transcription response".to_string())
}
