use axum::{
    Json, Router,
    extract::State,
    http::header::CONTENT_TYPE,
    response::{Html, IntoResponse},
    routing::get,
};
use serde_json::{Map, Value};

use crate::{
    AppState,
    error::{ApiError, ApiResult},
};

const DOC: &str = include_str!("../docs/openapi.json");
const UI_JS: &str = include_str!("../docs/swagger-ui/swagger-ui-bundle.js");
const UI_CSS: &str = include_str!("../docs/swagger-ui/swagger-ui.css");

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/docs", get(ui))
        .route("/api/docs/", get(ui))
        .route(
            "/api/docs/swagger-ui-bundle.js",
            get(|| async { ([(CONTENT_TYPE, "text/javascript; charset=utf-8")], UI_JS) }),
        )
        .route(
            "/api/docs/swagger-ui.css",
            get(|| async { ([(CONTENT_TYPE, "text/css; charset=utf-8")], UI_CSS) }),
        )
        .route("/api/docs-json", get(json_document))
        .route("/api/docs-yaml", get(yaml_document))
}

async fn ui() -> Html<&'static str> {
    Html(
        r##"<!doctype html>
<html lang="vi">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <link rel="stylesheet" href="/api/docs/swagger-ui.css">
  <title>Vinaphone M2M API</title>
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="/api/docs/swagger-ui-bundle.js"></script>
  <script>SwaggerUIBundle({url: "/api/docs-json", dom_id: "#swagger-ui", deepLinking: true});</script>
</body>
</html>"##,
    )
}

fn document(state: &AppState) -> ApiResult<Value> {
    let mut contract: Value = serde_json::from_str(DOC)
        .map_err(|_| ApiError::internal("OpenAPI document unavailable"))?;
    let paths = contract["paths"]
        .as_object_mut()
        .ok_or_else(|| ApiError::internal("OpenAPI paths unavailable"))?;
    let replacement: Map<String, Value> = std::mem::take(paths)
        .into_iter()
        .map(|(path, operations)| {
            let suffix = path.strip_prefix("/api/v1").unwrap_or(&path);
            let path = match (state.config.api_prefix.as_str(), suffix) {
                ("", "") => "/".to_owned(),
                ("", suffix) => suffix.to_owned(),
                (prefix, suffix) => format!("/{prefix}{suffix}"),
            };
            (path, operations)
        })
        .collect();
    *paths = replacement;
    Ok(contract)
}

async fn json_document(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    document(&state).map(Json)
}

async fn yaml_document(State(state): State<AppState>) -> ApiResult<impl IntoResponse> {
    // JSON syntax is also a valid YAML 1.2 document.
    let body = serde_json::to_string_pretty(&document(&state)?)
        .map_err(|_| ApiError::internal("OpenAPI document unavailable"))?;
    Ok(([(CONTENT_TYPE, "application/yaml; charset=utf-8")], body))
}
