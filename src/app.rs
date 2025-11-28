use std::time::Duration;

use axum::{
    Router,
    error_handling::HandleErrorLayer,
    http::{
        HeaderValue, Method,
        header::{STRICT_TRANSPORT_SECURITY, X_CONTENT_TYPE_OPTIONS, X_FRAME_OPTIONS},
    },
    routing::{get, post},
};
use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    limit::RequestBodyLimitLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    set_header::SetResponseHeaderLayer,
    trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer},
};
use tracing::Level;

use crate::{
    handlers::{
        health_check_handler, login_user_handler, nonce_handler, register_user_handler,
        root_handler,
    },
    middlewares::{global_rate_limit, handle_timeout_error},
    state::AppState,
};

pub fn create_app(state: AppState) -> Router {
    let request_id_layers = ServiceBuilder::new()
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(PropagateRequestIdLayer::x_request_id());

    let trace_layer = TraceLayer::new_for_http()
        .make_span_with(DefaultMakeSpan::new().include_headers(true))
        .on_response(DefaultOnResponse::new().level(Level::INFO));

    let body_limit_layer = RequestBodyLimitLayer::new(1024 * 1024);

    let cors_layer = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_origin(Any)
        .allow_headers(Any);

    let security_headers = ServiceBuilder::new()
        .layer(SetResponseHeaderLayer::if_not_present(
            STRICT_TRANSPORT_SECURITY,
            "max-age=63072000; includeSubDomains; preload"
                .parse::<HeaderValue>()
                .expect("Invalid value for Strict-Transport-Security header"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            X_FRAME_OPTIONS,
            "DENY"
                .parse::<HeaderValue>()
                .expect("Invalid value for X-Frame-Options header"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            X_CONTENT_TYPE_OPTIONS,
            "nosniff"
                .parse::<HeaderValue>()
                .expect("Invalid value for X-Content-Type-Options header"),
        ));

    let compression_layer = CompressionLayer::new();

    let middleware_stack = ServiceBuilder::new()
        .layer(HandleErrorLayer::new(handle_timeout_error))
        .timeout(Duration::from_secs(10))
        .layer(request_id_layers)
        .layer(trace_layer)
        .layer(body_limit_layer)
        .layer(cors_layer)
        .layer(security_headers)
        .layer(compression_layer);

    let auth_routes = Router::new()
        .route("/nonce/:wallet_address", get(nonce_handler))
        .route("/register", post(register_user_handler))
        .route("/login", post(login_user_handler))
        .layer(global_rate_limit());

    let v1_routes = Router::new().nest("/auth", auth_routes);

    Router::new()
        .nest("/v1", v1_routes)
        .route("/checkhealth", get(health_check_handler))
        .route("/", get(root_handler))
        .with_state(state)
        .layer(middleware_stack)
}
