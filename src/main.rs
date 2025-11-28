use std::net::SocketAddr;

use dotenvy::dotenv;
use redis::aio::ConnectionManager;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

use crate::{app::create_app, state::AppState, utils::{shutdown_signal, AppConfig, HashManager, JwtManager}};

mod app;
mod dtos;
mod error;
mod handlers;
mod middlewares;
mod models;
mod repositories;
mod services;
mod state;
mod utils;

#[tokio::main]
async fn main() -> error::Result<()> {
    if dotenv().is_err() {
        let msg = ".env file not found, using system environment".to_string();
        return Err(error::Error::Custom(msg));
    }

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(false)
        .compact()
        .init();

    let config= AppConfig::from_env();

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await?;

    let redis_client = redis::Client::open(config.redis_url.as_str())?;
    let redis = ConnectionManager::new(redis_client).await?;

    let jwt_manager = JwtManager::hs256(&config.jwt_secret, &config.jwt_issuer);

    let hash_manager = HashManager::new();

    let addr = config.socket_addr()?;
    let listener = TcpListener::bind(addr).await?;

    let state = AppState {
        config,
        pool,
        redis,
        jwt_manager,
        hash_manager,
    };

    let app= create_app(state);

    tracing::info!("Server running at http://{addr}");

    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    
    Ok(())
}
