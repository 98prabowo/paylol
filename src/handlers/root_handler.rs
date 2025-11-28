use axum::{Json, http::StatusCode, response::IntoResponse};

use crate::dtos::ApiResponse;

pub async fn root_handler() -> impl IntoResponse {
    let response = ApiResponse::success((), "Ok");
    (StatusCode::OK, Json(response))
}
