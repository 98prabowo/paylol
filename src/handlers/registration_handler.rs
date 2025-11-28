use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use validator::Validate;

use crate::{dtos::{ApiResponse, ErrorDetail, ErrorResponse, IntoErrorResponse, RegistrationRequest}, state::AppState};

pub async fn register_user_handler(
    State(state): State<AppState>,
    Json(body): Json<RegistrationRequest>,
) -> impl IntoResponse {
    if let Err(errors) = body.validate() {
        let error_response = errors.into_error_response();
        return (StatusCode::BAD_REQUEST, Json(error_response)).into_response();
    }

    let service = state.services().registration;

    match service.register_user_with_wallet(&body.username, body.email.as_deref(), body.password.as_deref(), &body.wallet_address).await {
        Ok(response) => {
            let respponse = ApiResponse::success(response, "User registered successfully");
            (StatusCode::OK, Json(respponse)).into_response()
        }
        Err(err) => {
            let (status, message) = err.client_message();
            let error_details = vec![ErrorDetail::without_field(message)];
            let error_response = ErrorResponse::new(error_details);
            (status, Json(error_response)).into_response()
        }
    }
}
