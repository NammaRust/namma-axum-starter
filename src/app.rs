use axum::{routing::get, Router};
use tower_http::trace::TraceLayer;

use crate::{error::AppError, middleware::cors_layer, routes};

pub const SERVICE_NAME: &str = "namma-axum-starter";

#[derive(Clone, Debug)]
pub struct AppState {
    pub service_name: String,
}

pub fn create_app() -> Router {
    let state = AppState {
        service_name: SERVICE_NAME.to_string(),
    };

    Router::new()
        .merge(routes::routes())
        .fallback(get(not_found))
        .with_state(state)
        .layer(cors_layer())
        .layer(TraceLayer::new_for_http())
}

async fn not_found() -> AppError {
    AppError::NotFound
}
