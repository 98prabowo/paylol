use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use validator::Validate;

use crate::{dtos::{ApiResponse, ErrorDetail, ErrorResponse, IntoErrorResponse, LoginRequest}, state::AppState};

pub async fn login_user_handler(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> impl IntoResponse {
    if let Err(errors) = body.validate() {
        let error_response = errors.into_error_response();
        return (StatusCode::BAD_REQUEST, Json(error_response)).into_response();
    }

    let service = state.services().login;

    match service.login(&body.username, &body.password).await {
        Ok(response) => {
            let response = ApiResponse::success(response, "Login successfully");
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
