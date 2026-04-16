mod chat;
mod extract;
mod health;
mod transcribe;

use axum::Router;

pub fn api_router() -> Router {
    Router::new()
        .merge(health::router())
        .merge(chat::router())
        .merge(transcribe::router())
        .merge(extract::router())
}
