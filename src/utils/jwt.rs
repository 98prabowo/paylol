use chrono::{Duration, Utc};
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, TokenData, Validation, decode, encode,
};
use serde::{Deserialize, Serialize};

use crate::utils::Result;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: i32,
    pub exp: usize,
    pub iat: usize,
    pub iss: String,
}

impl Claims {
    pub fn new(user_id: i32, ttl_seconds: i64, issuer: &str) -> Self {
        Self {
            sub: user_id,
            exp: (Utc::now() + Duration::seconds(ttl_seconds)).timestamp() as usize,
            iat: Utc::now().timestamp() as usize,
            iss: issuer.to_string(),
        }
    }
}

pub trait JwtProvider: Send + Sync + 'static {
    fn sign(&self, user_id: i32, ttl_seconds: i64) -> Result<String>;
    fn verify(&self, token: &str) -> Result<Claims>;
}

#[derive(Debug, Clone)]
pub enum JwtManager {
    HS256(Hs256Jwt),
}

impl JwtManager {
    pub fn hs256(secret: impl AsRef<[u8]>, issuer: impl Into<String>) -> Self {
        let jwt = Hs256Jwt::new_from_secret(secret, issuer);
        Self::HS256(jwt)
    }
}

impl JwtProvider for JwtManager {
    fn sign(&self, user_id: i32, ttl_seconds: i64) -> Result<String> {
        match self {
            Self::HS256(jwt) => jwt.sign(user_id, ttl_seconds),
        }
    }

    fn verify(&self, token: &str) -> Result<Claims> {
        match self {
            Self::HS256(jwt) => jwt.verify(token),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Hs256Jwt {
    encoding: EncodingKey,
    decoding: DecodingKey,
    issuer: String,
}

impl Hs256Jwt {
    pub fn new_from_secret(secret: impl AsRef<[u8]>, issuer: impl Into<String>) -> Self {
        let secret_slice = secret.as_ref().to_vec().into_boxed_slice();
        let encoding = EncodingKey::from_secret(&secret_slice);
        let decoding = DecodingKey::from_secret(&secret_slice);
        Self {
            encoding,
            decoding,
            issuer: issuer.into(),
        }
    }
}

impl JwtProvider for Hs256Jwt {
    fn sign(&self, user_id: i32, ttl_seconds: i64) -> Result<String> {
        let claims = Claims::new(user_id, ttl_seconds, &self.issuer);
        let header = Header::default();
        encode(&header, &claims, &self.encoding).map_err(|e| e.into())
    }

    fn verify(&self, token: &str) -> Result<Claims> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = true;

        let token_data: TokenData<Claims> = decode::<Claims>(token, &self.decoding, &validation)?;
        Ok(token_data.claims)
    }
}
