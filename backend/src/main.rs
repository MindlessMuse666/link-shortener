use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::env::var;
use std::error::Error;
use std::net::SocketAddr;

const DB_MAX_CONNECTIONS: u32 = 5;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv().ok();

    let db_url = var("DATABASE_URL")?;

    let pool = PgPoolOptions::new()
        .max_connections(DB_MAX_CONNECTIONS)
        .connect(&db_url)
        .await?;

    let app = Router::new()
        .route("/healthz", get(healthz))
        .with_state(pool);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    println!("backend address: {addr}");
    axum::serve(listener, app).await?;

    Ok(())
}

async fn healthz(State(pool): State<PgPool>) -> impl IntoResponse {
    match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&pool)
        .await
    {
        Ok(_) => (
            StatusCode::OK,
            Json(json!(
                {"status": "ok"}
            )),
        ),
        Err(e) => {
            eprintln!("healthz db error: {e}");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!(
                    {"status": "db unavailable"}
                )),
            )
        }
    }
}
