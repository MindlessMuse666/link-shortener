mod error;
mod models;
mod routes;

use axum::Router;
use axum::routing::{get};
use sqlx::postgres::PgPoolOptions;
use std::error::Error;
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{EnvFilter, fmt};

use crate::routes::{create_link, healthz, list_links, redirect};

const DB_MAX_CONNECTIONS: u32 = 5;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // setup env
    dotenvy::dotenv().ok();

    // setup logger
    setup_logger();

    // setup db
    let db_url = std::env::var("DATABASE_URL")?;
    let pool = PgPoolOptions::new()
        .max_connections(DB_MAX_CONNECTIONS)
        .connect(&db_url)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;

    // setup routes
    let app = Router::new()
        .route("/healthz", get(healthz))
        .route("/api/links", get(list_links).post(create_link))
        .route("/{code}", get(redirect))
        .with_state(pool)
        .layer(TraceLayer::new_for_http());

    // init app
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    println!("backend listening on: {addr}");
    axum::serve(listener, app).await?;

    Ok(())
}

fn setup_logger() {
    fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();
}
