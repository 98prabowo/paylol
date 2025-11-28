use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub data: T,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T, message: impl Into<String>) -> Self {
        Self {
            data,
            message: message.into(),
            metadata: None,
        }
    }

    pub fn with_pagination(data: T, message: impl Into<String>, metadata: Metadata) -> Self {
        Self {
            data,
            message: message.into(),
            metadata: Some(metadata),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Metadata {
    pub page: u32,
    pub size: u32,
    pub total_count: u32,
}

impl Metadata {
    pub fn new(page: u32, size: u32, total_count: u32) -> Self {
        Self {
            page,
            size,
            total_count,
        }
    }
}
