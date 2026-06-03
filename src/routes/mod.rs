pub mod health;
pub mod users;

use axum::{routing::get, Router};

use crate::app::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health::health_check))
        .route("/api/users", get(users::list_users))
}
