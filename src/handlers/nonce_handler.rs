use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};

use crate::{
    dtos::{ApiResponse, ErrorDetail, ErrorResponse},
    state::AppState,
};

pub async fn nonce_handler(
    State(state): State<AppState>,
    Path(wallet_address): Path<String>,
) -> impl IntoResponse {
    let service = state.services().nonce;

    match service
        .create_nonce(&wallet_address, state.config.nonce_durations)
        .await
    {
        Ok(response) => {
            let response = ApiResponse::success(response, "Nonce created successfully");
            (StatusCode::OK, Json(response)).into_response()
        }
        Err(err) => {
            let (status, message) = err.client_message();
            let error_details = vec![ErrorDetail::without_field(message)];
            let error_response = ErrorResponse::new(error_details);
            (status, Json(error_response)).into_response()
        }
    }
}
