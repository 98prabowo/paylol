use serde::Serialize;
use validator::ValidationErrors;

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub errors: Vec<ErrorDetail>,
}

impl ErrorResponse {
    pub fn new(errors: Vec<ErrorDetail>) -> Self {
        Self { errors }
    }
}

#[derive(Debug, Serialize)]
pub struct ErrorDetail {
    pub message: String,
    pub field: Option<String>,
}

impl ErrorDetail {
    pub fn with_field(message: String, field: String) -> Self {
        Self {
            message,
            field: Some(field),
        }
    }

    pub fn without_field(message: String) -> Self {
        Self {
            message,
            field: None,
        }
    }
}

pub trait IntoErrorResponse {
    fn into_error_response(self) -> ErrorResponse;
}

impl IntoErrorResponse for ValidationErrors {
    fn into_error_response(self) -> ErrorResponse {
        let errors: Vec<ErrorDetail> = self
            .field_errors()
            .iter()
            .map(|(field, errors)| {
                let message = errors
                    .first()
                    .and_then(|e| e.message.clone())
                    .unwrap_or_else(|| "Invalid field".into());
                ErrorDetail::with_field(message.to_string(), field.to_string())
            })
            .collect();
        
        ErrorResponse::new(errors)
    }
}
