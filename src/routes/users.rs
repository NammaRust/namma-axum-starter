use axum::Json;
use serde::Serialize;

use crate::{error::AppResult, response::ApiResponse};

#[derive(Debug, Serialize)]
pub struct User {
    pub id: u64,
    pub name: &'static str,
    pub email: &'static str,
}

pub async fn list_users() -> AppResult<Json<ApiResponse<Vec<User>>>> {
    let users = vec![
        User {
            id: 1,
            name: "Ananya",
            email: "ananya@example.com",
        },
        User {
            id: 2,
            name: "Rahul",
            email: "rahul@example.com",
        },
    ];

    Ok(Json(ApiResponse::new(users)))
}
