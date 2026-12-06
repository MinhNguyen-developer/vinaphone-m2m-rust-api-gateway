use axum::{
    Json, Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    routing::post,
};
use chrono::Utc;
use gateway::{AppState, auth, backup, config::Config, database, router};
use serde_json::{Value, json};
use tokio::{net::TcpListener, process::Command};
use tower::ServiceExt;
use uuid::Uuid;

async fn fixture_state() -> AppState {
    let uri = std::env::var("GATEWAY_TEST_DATABASE_URL").expect("set the disposable test DB URL");
    let target = url::Url::parse(&uri).unwrap();
    assert!(matches!(
        target.host_str(),
        Some("127.0.0.1" | "localhost" | "[::1]")
    ));
    assert!(target.path().ends_with("_test"));
    let mut config = Config::from_env().unwrap();
    config.database_url = uri;
    config.jobs_enabled = false;
    config.token_encryption_key = "11".repeat(32);
    config.vinaphone_email = "legacy@example.test".to_owned();

    let db = database::connect(&config).await.unwrap();
    AppState::new(db, config).unwrap()
}

#[tokio::test]
#[ignore = "requires a disposable migrated PostgreSQL database and localhost HTTP permissions"]
async fn login_keeps_legacy_account_and_encrypts_the_upstream_token() {
    let mut state = fixture_state().await;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let expiry = Utc::now().timestamp() + 3600;
    let upstream = Router::new().route(
        "/auth/token",
        post(move |Json(body): Json<Value>| async move {
            if body["password"] == "demo-vina-pass" && body["rememberMe"] == true {
                (
                    StatusCode::OK,
                    Json(json!({ "id_token": "fake-vinaphone-token", "exp": expiry.to_string() })),
                )
            } else {
                (StatusCode::UNAUTHORIZED, Json(json!({})))
            }
        }),
    );
    let handle = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });
    std::sync::Arc::get_mut(&mut state.config)
        .unwrap()
        .vinaphone_base_url = format!("http://{address}");

    let app = router(state.clone());
    let reply = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/login")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from(
                    "email=+Legacy%40Example.test+&password=demo-vina-pass",
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reply.status(), StatusCode::OK);
    let bytes = to_bytes(reply.into_body(), 1024 * 1024).await.unwrap();
    assert!(!String::from_utf8_lossy(&bytes).contains("fake-vinaphone-token"));
    let payload: Value = serde_json::from_slice(&bytes).unwrap();
    let token = payload["access_token"].as_str().unwrap();

    let stored: (Uuid, String, String) = sqlx::query_as(
        "SELECT id, password_hash, vinaphone_token_ciphertext FROM accounts WHERE email = $1",
    )
    .bind("legacy@example.test")
    .fetch_one(&state.db)
    .await
    .unwrap();
    assert_eq!(stored.0, auth::LEGACY_ACCOUNT_ID);
    assert!(stored.1.starts_with("scrypt$"));
    assert_ne!(stored.2, "fake-vinaphone-token");
    assert_eq!(
        auth::upstream_token(&state, stored.0)
            .await
            .unwrap()
            .as_deref(),
        Some("fake-vinaphone-token")
    );
    assert!(
        auth::upstream_token(&state, Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );

    let protected = app
        .clone()
        .oneshot(
            Request::get("/api/v1/statistics/overview")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(protected.status(), StatusCode::OK);

    let denied = app
        .oneshot(
            Request::post("/api/v1/auth/login")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"email":"legacy@example.test","password":"wrong"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(denied.status(), StatusCode::UNAUTHORIZED);
    let still_stored: String =
        sqlx::query_scalar("SELECT vinaphone_token_ciphertext FROM accounts WHERE id = $1")
            .bind(stored.0)
            .fetch_one(&state.db)
            .await
            .unwrap();
    assert_eq!(still_stored, stored.2);
    handle.abort();
}

#[tokio::test]
#[ignore = "requires a disposable migrated PostgreSQL database, pg_dump, and pg_restore"]
async fn can_read_the_backup_artifact_with_pg_restore() {
    let state = fixture_state().await;
    let fixture = tempfile::tempdir().unwrap();
    let dump = fixture.path().join("gateway-fixture.dump");
    backup::create_dump(&state.config.database_url, &dump)
        .await
        .unwrap();
    let catalog = Command::new("pg_restore")
        .arg("--list")
        .arg(dump)
        .output()
        .await
        .unwrap();
    assert!(catalog.status.success());
    let catalog = String::from_utf8(catalog.stdout).unwrap();
    assert!(catalog.contains("TABLE public sims"));
    assert!(catalog.contains("TABLE DATA public accounts"));
}
