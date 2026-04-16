use axum::response::sse::{Event, KeepAlive, Sse};
use axum::{routing::post, Json, Router};
use futures::Stream;
use std::convert::Infallible;
use tokio_stream::StreamExt;

use crate::data::pride_prejudice;
use crate::models::message::ChatRequest;
use crate::services::openai;

pub fn router() -> Router {
    Router::new().route("/chat", post(chat_handler))
}

async fn chat_handler(
    Json(req): Json<ChatRequest>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let characters = pride_prejudice::get_characters();
    let character = characters
        .iter()
        .find(|c| c.id == req.character_id)
        .cloned()
        .unwrap_or_else(|| characters[0].clone());

    let stream = openai::chat_stream(&character, &req.message, &req.history);

    let sse_stream = stream.map(|result| {
        Ok::<_, Infallible>(match result {
            Ok(text) if text == "[DONE]" => Event::default().data("[DONE]"),
            Ok(text) => Event::default().data(text),
            Err(e) => Event::default().data(format!("Error: {}", e)),
        })
    });

    Sse::new(sse_stream).keep_alive(KeepAlive::default())
}
