use serde::Deserialize;

#[derive(Deserialize)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}
