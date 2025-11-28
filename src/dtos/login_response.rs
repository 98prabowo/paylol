use serde::Serialize;

use crate::{
    dtos::UserResponse,
    models::{token::TokenType, user::User},
};

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub token_type: TokenType,
    pub user: UserResponse,
}

impl LoginResponse {
    pub fn new_bearer_token(access_token: String, user: User) -> Self {
        Self {
            access_token,
            token_type: TokenType::Bearer,
            user: user.into(),
        }
    }
}
