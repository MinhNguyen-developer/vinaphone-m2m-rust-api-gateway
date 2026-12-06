use axum::{body::Body, http::Request};
use chrono::Utc;
use serde_json::Value;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use uuid::Uuid;

use super::*;

type TestApp = Router;

fn app() -> (AppState, TestApp) {
    let config = Config::from_lookup(|name| match name {
        "DATABASE_URL" => Some("postgresql://test@localhost/gateway_test".into()),
        "JWT_SECRET" => Some("a-local-fixture-key-for-tests-only".into()),
        _ => None,
    })
    .unwrap();
    let pool = PgPoolOptions::new()
        .connect_lazy(&config.database_url)
        .unwrap();
    let state = AppState::new(pool, config).unwrap();
    (state.clone(), router(state))
}

#[tokio::test]
async fn openapi_routes_are_registered_and_protected() {
    let (_, app) = app();
    let schema: Value = serde_json::from_str(include_str!("../docs/openapi.json")).unwrap();
    let parameter = regex::Regex::new(r"\{[^}]+\}").unwrap();
    let mut total = 0;

    for (path, operations) in schema["paths"].as_object().unwrap() {
        for method in operations.as_object().unwrap().keys() {
            let path = parameter.replace_all(path, "f8e640f3-91f8-4b10-bec5-98d301fd4f9b");
            let method = method.to_ascii_uppercase();
            let public = path.ends_with("/auth/login");
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method(method.as_str())
                        .uri(path.as_ref())
                        .header("content-type", "application/json")
                        .body(Body::from("{}"))
                        .unwrap(),
                )
                .await
                .unwrap();
            let expected = if public {
                StatusCode::BAD_REQUEST
            } else {
                StatusCode::UNAUTHORIZED
            };
            assert_eq!(response.status(), expected, "{method} {path}");
            total += 1;
        }
    }

    assert_eq!(total, 74);
    for method in ["GET", "POST"] {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri("/api/v1/sync/trigger")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{method} cron");
    }
}

#[tokio::test]
async fn expired_and_tampered_jwt_fail_before_queries() {
    let (state, app) = app();
    let account = auth::Account {
        id: Uuid::new_v4(),
        email: "fixture@example.test".to_owned(),
    };
    let expiry = Utc::now().timestamp() - 1;
    let expired = auth::issue_token(&state, &account, expiry).unwrap();
    let mut tampered = auth::issue_token(&state, &account, expiry + 60).unwrap();
    tampered.push_str("tampered");

    for token in [expired, tampered] {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/sims")
                    .header("authorization", format!("Bearer {token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn responds_to_cors_preflight_and_serves_development_swagger() {
    let (_, app) = app();
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::OPTIONS)
                .uri("/api/v1/sims")
                .header("origin", "http://localhost:5173")
                .header("access-control-request-method", "GET")
                .header("access-control-request-headers", "authorization")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()["access-control-allow-origin"],
        "http://localhost:5173"
    );
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/docs-json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}
