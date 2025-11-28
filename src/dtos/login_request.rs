use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(length(min = 3, message = "Username must be at least 3 characters"))]
    pub username: String,

    #[validate(length(min = 6, message = "Password must be at least 6 characters"))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct LoginWalletRequest {
    #[validate(length(
        min = 32,
        max = 64,
        message = "Wallet address must be between 32 and 64 characters"
    ))]
    pub wallet_address: String,

    #[validate(length(min = 16, message = "Nonce must be at least 16 characters long"))]
    pub nonce: String,

    #[validate(length(min = 64, message = "Signature must be a valid base58 or hex string"))]
    pub signature: String,
}
