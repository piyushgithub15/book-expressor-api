use axum::extract::Multipart;
use axum::{routing::post, Json, Router};
use bytes::BytesMut;

use crate::models::message::TranscribeResponse;
use crate::services::openai;

pub fn router() -> Router {
    Router::new().route("/transcribe", post(transcribe_handler))
}

async fn transcribe_handler(mut multipart: Multipart) -> Result<Json<TranscribeResponse>, String> {
    let mut audio_bytes = BytesMut::new();

    while let Some(field) = multipart.next_field().await.map_err(|e| e.to_string())? {
        if field.name() == Some("audio") {
            let data = field.bytes().await.map_err(|e| e.to_string())?;
            audio_bytes.extend_from_slice(&data);
        }
    }

    if audio_bytes.is_empty() {
        return Err("No audio data received".to_string());
    }

    let text = openai::transcribe_audio(audio_bytes.freeze()).await?;
    Ok(Json(TranscribeResponse { text }))
}
