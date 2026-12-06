pub mod ai;
pub mod auth;
pub mod backup;
mod body;
pub mod config;
pub mod database;
pub mod error;
mod openapi;
pub mod operations;
pub mod query;
pub mod schedule;
pub mod sync;

use std::sync::Arc;

use axum::{
    Router,
    extract::{DefaultBodyLimit, MatchedPath, Request},
    http::{Method, StatusCode, Uri, header::CONTENT_TYPE},
    middleware,
    response::{IntoResponse, Response},
};
use sqlx::PgPool;
use tower_http::{
    cors::{AllowHeaders, CorsLayer},
    trace::TraceLayer,
};

use config::Config;
use error::ApiError;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub http: reqwest::Client,
    pub config: Arc<Config>,
    pub sync: sync::Runtime,
}

impl AppState {
    pub fn new(db: PgPool, config: Config) -> anyhow::Result<Self> {
        let http = reqwest::Client::builder()
            .connect_timeout(config.upstream_timeout)
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self {
            db,
            http,
            config: Arc::new(config),
            sync: sync::Runtime::default(),
        })
    }
}

pub fn router(state: AppState) -> Router {
    let authenticated = Router::new()
        .merge(operations::routes())
        .merge(sync::routes())
        .merge(ai::routes())
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_account,
        ));
    let api = authenticated
        .merge(auth::routes())
        .merge(sync::public_routes());
    let mut app = if state.config.api_prefix.is_empty() {
        api
    } else {
        Router::new().nest(&format!("/{}", state.config.api_prefix), api)
    };
    if state.config.node_env != "production" {
        app = app.merge(openapi::routes());
    }
    let cors = CorsLayer::new()
        .allow_origin(state.config.frontend_origin.clone())
        .allow_headers(AllowHeaders::mirror_request())
        .allow_methods([
            Method::GET,
            Method::HEAD,
            Method::PUT,
            Method::PATCH,
            Method::POST,
            Method::DELETE,
        ]);

    app.fallback(missing_route)
        .method_not_allowed_fallback(missing_route)
        .layer(middleware::map_response(normalize_rejection))
        .layer(DefaultBodyLimit::max(10 * 1024 * 1024))
        .layer(cors)
        .layer(
            TraceLayer::new_for_http().make_span_with(|request: &Request| {
                let route = request
                    .extensions()
                    .get::<MatchedPath>()
                    .map_or("", MatchedPath::as_str);
                tracing::debug_span!("http", method = %request.method(), %route)
            }),
        )
        .with_state(state)
}

async fn missing_route(method: Method, uri: Uri) -> ApiError {
    ApiError::not_found(format!("Cannot {method} {}", uri.path()))
}

async fn normalize_rejection(response: Response) -> Response {
    let status = response.status();
    let json = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|content| content.starts_with("application/json"));
    if json {
        return response;
    }
    match status {
        StatusCode::UNPROCESSABLE_ENTITY
        | StatusCode::UNSUPPORTED_MEDIA_TYPE
        | StatusCode::BAD_REQUEST => {
            ApiError::bad("Invalid request body or parameters").into_response()
        }
        StatusCode::PAYLOAD_TOO_LARGE => {
            ApiError::with_status(status, "request entity too large").into_response()
        }
        _ => response,
    }
}

#[cfg(test)]
mod tests;
