use std::sync::Arc;

use axum::body::Body;
use governor::{clock::QuantaInstant, middleware::NoOpMiddleware};
use tower_governor::{
    GovernorError, GovernorLayer,
    governor::GovernorConfigBuilder,
    key_extractor::{KeyExtractor, PeerIpKeyExtractor},
};
use tracing::warn;

use crate::utils::Claims;

pub fn global_rate_limit() -> GovernorLayer<PeerIpKeyExtractor, NoOpMiddleware<QuantaInstant>, Body>
{
    let governor_cfg = GovernorConfigBuilder::default()
        .per_second(100)
        .burst_size(200)
        .key_extractor(PeerIpKeyExtractor)
        .finish()
        .expect("Failed to create governor config");

    GovernorLayer::new(Arc::new(governor_cfg))
}

#[derive(Clone)]
pub struct UserKeyExtractor;

impl KeyExtractor for UserKeyExtractor {
    type Key = i32;

    fn extract<T>(&self, req: &axum::http::Request<T>) -> Result<Self::Key, GovernorError> {
        let claims = req.extensions().get::<Claims>().cloned().ok_or_else(|| {
            warn!("UserKeyExtractor: unable to find Claims in request extensions");
            GovernorError::UnableToExtractKey
        })?;
        Ok(claims.sub)
    }
}

pub fn user_rate_limit() -> GovernorLayer<UserKeyExtractor, NoOpMiddleware<QuantaInstant>, Body> {
    let governor_cfg = GovernorConfigBuilder::default()
        .per_second(50)
        .burst_size(100)
        .key_extractor(UserKeyExtractor)
        .finish()
        .expect("Failed to create governor config");

    GovernorLayer::new(Arc::new(governor_cfg))
}

#[derive(Clone)]
pub struct InternalKeyExtractor;

impl KeyExtractor for InternalKeyExtractor {
    type Key = String;

    fn extract<T>(&self, req: &axum::http::Request<T>) -> Result<Self::Key, GovernorError> {
        let token = req
            .headers()
            .get("x-internal-token")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string())
            .ok_or_else(|| {
                warn!("InternalKeyExtractor: unable to find x-internal-token in request headers");
                GovernorError::UnableToExtractKey
            })?;
        Ok(token)
    }
}

pub fn internal_rate_limit()
-> GovernorLayer<InternalKeyExtractor, NoOpMiddleware<QuantaInstant>, Body> {
    let governor_cfg = GovernorConfigBuilder::default()
        .per_second(500)
        .burst_size(800)
        .key_extractor(InternalKeyExtractor)
        .finish()
        .expect("Failed to create governor config");

    GovernorLayer::new(Arc::new(governor_cfg))
}
