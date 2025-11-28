use axum::{Json, http::StatusCode, response::IntoResponse};

use crate::dtos::ApiResponse;

pub async fn health_check_handler() -> impl IntoResponse {
    let response = ApiResponse::success((), "Server is healthy");
    (StatusCode::OK, Json(response))
}
