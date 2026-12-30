use crate::error::AppError;
use crate::models::{CreateLinkRequest, CreateLinkResponse, Link};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect};
use chrono::{Duration, Utc};
use nanoid::nanoid;
use serde_json::json;
use sqlx::{PgPool, query, query_as, query_scalar};
use tracing::error;
use url::Url;

const LINK_TTL_DAYS: i64 = 3;

/// Проверка живости сервиса и доступности БД.
pub async fn healthz(State(pool): State<PgPool>) -> impl IntoResponse {
    match query_scalar::<_, i32>("SELECT 1").fetch_one(&pool).await {
        Ok(_) => (StatusCode::OK, Json(json!({ "status": "ok" }))),
        Err(e) => {
            error!(error = %e, "healthz db error");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "status": "db unavailable" })),
            )
        }
    }
}

/// Создает короткую ссылку.
pub async fn create_link(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateLinkRequest>,
) -> Result<Json<CreateLinkResponse>, AppError> {
    let parsed =
        Url::parse(&payload.url).map_err(|_| AppError::Validation("invalid url".into()))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(AppError::Validation(
            "url must be \"http\" or \"https\"".into(),
        ));
    }

    let short_code = match payload.alias {
        Some(alias) => {
            let exists: bool = query_scalar(
                r#"
            SELECT EXISTS(
                SELECT 1
                FROM links
                WHERE short_code = $1)
            "#,
            )
            .bind(&alias)
            .fetch_one(&pool)
            .await?;

            if exists {
                return Err(AppError::Conflict("alias already taken".into()));
            }

            alias
        }
        None => nanoid!(6),
    };

    let expires_at = Utc::now() + Duration::days(LINK_TTL_DAYS);

    query(
        r#"
        INSERT INTO links (original_url, short_code, expires_at)
        VALUES ($1, $2, $3)
        "#,
    )
    .bind(&payload.url)
    .bind(&short_code)
    .bind(expires_at)
    .execute(&pool)
    .await?;

    Ok(Json(CreateLinkResponse { short_code }))
}

/// Возвращает все ссылки из БД.
pub async fn list_links(State(pool): State<PgPool>) -> Result<Json<Vec<Link>>, AppError> {
    let links = query_as(
        r#"
        SELECT *
        FROM links
        ORDER BY created_at DESC
        "#,
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(links))
}

/// Редирект по короткому коду, инкремент счетчика кликов.
pub async fn redirect(
    State(pool): State<PgPool>,
    Path(code): Path<String>,
) -> Result<Redirect, AppError> {
    let link: Option<Link> = query_as(
        r#"
    SELECT *
    FROM links
    WHERE short_code = $1 AND expires_at > now()
    "#,
    )
    .bind(&code)
    .fetch_optional(&pool)
    .await?;

    let link = link.ok_or(AppError::NotFound)?;

    query(
        r#"
    UPDATE links
    SET clicks = clicks + 1
    WHERE id = $1
    "#,
    )
    .bind(link.id)
    .execute(&pool)
    .await?;

    Ok(Redirect::temporary(&link.original_url))
}
