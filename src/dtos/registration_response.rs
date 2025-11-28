use serde::Serialize;

use crate::models::{TokenType, User};

#[derive(Debug, Serialize)]
pub struct RegistrationResponse {
    pub access_token: String,
    pub token_type: TokenType,
    pub user: User,
}

impl RegistrationResponse {
    pub fn new_bearer_token(access_token: String, user: User) -> Self {
        Self {
            access_token,
            token_type: TokenType::Bearer,
            user,
        }
    }
}
