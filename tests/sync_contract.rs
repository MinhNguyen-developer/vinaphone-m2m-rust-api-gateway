use axum::{
    Json, Router,
    body::{Body, to_bytes},
    extract::{Path, Query, State},
    http::{HeaderMap, Method, Request, StatusCode, header},
    response::IntoResponse,
    routing::{get, post},
};
use chrono::Utc;
use futures_util::StreamExt;
use gateway::{
    AppState,
    config::{BackupConfig, Config},
    router, sync,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::{
    collections::HashMap,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{net::TcpListener, sync::Notify, time::timeout};
use tower::ServiceExt;
use uuid::Uuid;

const MEMBER: u64 = 84_912_345_678;
const MEMBER_ALIAS: &str = "0912345678";
const MASTER: u64 = 84_900_012_345;
const UNSELECTED: u64 = 84_999_876_543;

struct Provider {
    db: PgPool,
    account: OnceLock<Uuid>,
    first_rating_page: AtomicBool,
    first_page_persisted: AtomicBool,
    release_first_page: Notify,
    member_month_calls: AtomicUsize,
}

async fn catalog(
    State(mock): State<Arc<Provider>>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Json<Value> {
    assert_provider_token(&headers);
    let index = query["page"].parse::<i32>().unwrap();
    if query["type"] == "groupSim" {
        return Json(json!({
            "content":[{"id":11,"name":"Group catalogue","groupKey":"fixture"}],
            "last":true
        }));
    }
    if index == 0 && !mock.first_rating_page.swap(true, Ordering::SeqCst) {
        mock.release_first_page.notified().await;
    }
    if index == 1 {
        let saved: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM rating_plans WHERE account_id=$1 AND rating_plan_id=1)",
        )
        .bind(mock.account.get().copied().unwrap())
        .fetch_one(&mock.db)
        .await
        .unwrap();
        mock.first_page_persisted.store(saved, Ordering::SeqCst);
    }
    let id = index + 1;
    Json(json!({
        "content":[{"id":id,"name":format!("Fixture {id}"),"code":format!("plan-{id}")}],
        "totalPages":2,"totalElements":2,"last":index==1
    }))
}

async fn quick_search(
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Json<Value> {
    assert_provider_token(&headers);
    let member = json!({
        "msisdn":MEMBER,"status":2,"imsi":452020123456789_u64,
        "ratingPlanId":1,"ratingPlanName":"Fixture 1","usagedData":"18675139",
        "sog":json!([{"id":"fixture-sog","ten_goi":"Shared","ma_goi":"shared","msisdn_chu_nhom":MASTER}]).to_string()
    });
    let master = json!({
        "msisdn":MASTER,"status":2,"ratingPlanId":1,"ratingPlanName":"Fixture 1","usagedData":null,
        "sog":json!([{"id":"fixture-sog","ten_goi":"Shared","ma_goi":"shared","msisdn_chu_nhom":null}]).to_string()
    });
    let content = match query["keySearch"].parse::<u64>().ok() {
        Some(MEMBER) => vec![
            member,
            json!({"msisdn":UNSELECTED,"status":2,"usagedData":0}),
        ],
        Some(MASTER) => vec![master],
        key => panic!("Unexpected quickSearch target {key:?}"),
    };
    Json(json!({"content":content,"last":true}))
}

async fn get_data_used(headers: HeaderMap, Json(phones): Json<Vec<u64>>) -> Json<Value> {
    assert_provider_token(&headers);
    assert_eq!(phones, [MASTER]);
    Json(json!([{"msisdn":MASTER,"usedData":0}]))
}

async fn members(headers: HeaderMap) -> Json<Value> {
    assert_provider_token(&headers);
    Json(json!({
        "content":[{"msisdn":MEMBER,"ratingPlanName":"Fixture 1","status":2},
                   {"msisdn":UNSELECTED,"ratingPlanName":"Fixture 1","status":2}],
        "totalElements":2,"last":true
    }))
}

async fn master_month(headers: HeaderMap, Json(phones): Json<Vec<u64>>) -> Json<Value> {
    assert_provider_token(&headers);
    assert_eq!(phones, [MASTER]);
    Json(json!([{"msisdn":MASTER,"dataUsed":"9619","totalData":307200}]))
}

async fn member_month(
    State(mock): State<Arc<Provider>>,
    headers: HeaderMap,
    Path(phone): Path<u64>,
) -> impl IntoResponse {
    assert_provider_token(&headers);
    assert_eq!(phone, MEMBER);
    match mock.member_month_calls.fetch_add(1, Ordering::SeqCst) {
        0 => (StatusCode::SERVICE_UNAVAILABLE, Json(json!({}))),
        1 => (
            StatusCode::OK,
            Json(json!({"dataUseInMonth":18675139,"limitDataUsage":null})),
        ),
        _ => (
            StatusCode::OK,
            Json(json!({"dataUseInMonth":18675139,"limitDataUsage":2048})),
        ),
    }
}

fn assert_provider_token(headers: &HeaderMap) {
    assert_eq!(
        headers[header::AUTHORIZATION],
        "Bearer fixture-upstream-token"
    );
}

#[tokio::test]
#[ignore = "requires a disposable migrated PostgreSQL database at SYNC_TEST_DATABASE_URL"]
async fn runs_selected_monthly_sync_and_a_linked_retry_against_postgres() {
    let url =
        std::env::var("SYNC_TEST_DATABASE_URL").expect("set a disposable localhost test database");
    let parsed = url::Url::parse(&url).unwrap();
    assert_eq!(parsed.host_str(), Some("127.0.0.1"));
    assert!(parsed.path().ends_with("_test"));
    let db = PgPool::connect(&url).await.unwrap();
    let upstream = Arc::new(Provider {
        db: db.clone(),
        account: OnceLock::new(),
        first_rating_page: AtomicBool::new(false),
        first_page_persisted: AtomicBool::new(false),
        release_first_page: Notify::new(),
        member_month_calls: AtomicUsize::new(0),
    });
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let provider_url = format!("http://{}", listener.local_addr().unwrap());
    let provider_router = Router::new()
        .route(
            "/auth/token",
            post(|| async {
                Json(json!({"id_token":"fixture-upstream-token","exp":Utc::now().timestamp()+3600}))
            }),
        )
        .route("/sim-mgmt/dropdown", get(catalog))
        .route("/sim-mgmt/quickSearch", get(quick_search))
        .route("/sim-mgmt/get-data-used", post(get_data_used))
        .route("/sim-mgmt/memberOfGr", get(members))
        .route("/sim-mgmt/searchSanLuongThueBao", post(master_month))
        .route("/sim-mgmt/detail-plan/{phone}", get(member_month))
        .with_state(upstream.clone());
    let provider = tokio::spawn(async move { axum::serve(listener, provider_router).await });

    let app_state = AppState::new(db.clone(), test_config(url, provider_url)).unwrap();
    let app = router(app_state.clone());
    let (account, token) = login(&app, &db).await;
    let (other, other_token) = login(&app, &db).await;
    upstream.account.set(account).unwrap();

    let member_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO sims(id,account_id,phone_number,product_code,status,note,master_sim_code,created_at)
         VALUES ($1,$2,$3,'manual-product',3,'keep note','fixture-master',CURRENT_DATE)",
    )
    .bind(member_id).bind(account).bind(MEMBER_ALIAS).execute(&db).await.unwrap();
    sqlx::query(
        "INSERT INTO master_sims(id,account_id,code,phone_number,package_name,package_capacity_mb)
         VALUES ($1,$2,'fixture-master',$3,'Manual package',100)",
    )
    .bind(Uuid::new_v4())
    .bind(account)
    .bind(MASTER.to_string())
    .execute(&db)
    .await
    .unwrap();
    let alert_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO alert_configs(id,account_id,label,threshold_mb,sim_id)
         VALUES ($1,$2,'Fixture alert',17,$3)",
    )
    .bind(alert_id)
    .bind(account)
    .bind(member_id)
    .execute(&db)
    .await
    .unwrap();

    let current_month = (Utc::now() + chrono::Duration::hours(7))
        .format("%Y-%m")
        .to_string();
    sqlx::query(
        "INSERT INTO monthly_data_usage(id,account_id,msisdn,month,data_used_mb,total_data)
         VALUES ($1,$2,$3,$4,12.34,1024)",
    )
    .bind(Uuid::new_v4())
    .bind(account)
    .bind(MEMBER_ALIAS)
    .bind(&current_month)
    .execute(&db)
    .await
    .unwrap();

    let mut own_feed = request(&app, Method::GET, "/sync/runs/events", Some(&token), None)
        .await
        .into_body()
        .into_data_stream();
    let mut other_feed = request(
        &app,
        Method::GET,
        "/sync/runs/events",
        Some(&other_token),
        None,
    )
    .await
    .into_body()
    .into_data_stream();
    assert!(
        String::from_utf8_lossy(&own_feed.next().await.unwrap().unwrap()).contains(r#""run":null"#)
    );
    assert!(
        String::from_utf8_lossy(&other_feed.next().await.unwrap().unwrap())
            .contains(r#""run":null"#)
    );

    let body = json!({
        "jobs":["groupSims","monthlyUsage"],
        "scope":{"mode":"selected","identifiers":[MEMBER_ALIAS,MEMBER.to_string()]}
    });
    let (status, accepted) = reply(
        &app,
        Method::POST,
        "/sync/runs",
        Some(&token),
        Some(body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{accepted}");
    let id = accepted["runId"].as_str().unwrap();
    let detail_path = format!("/sync/runs/{id}");
    let retry_path = format!("{detail_path}/retry");
    assert_eq!(
        accepted["run"]["scope"]["identifiers"],
        json!([MEMBER.to_string()])
    );
    assert_eq!(
        reply(&app, Method::POST, "/sync/runs", Some(&token), Some(body))
            .await
            .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        reply(&app, Method::GET, &detail_path, Some(&other_token), None)
            .await
            .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        reply(&app, Method::POST, &retry_path, Some(&other_token), None)
            .await
            .0,
        StatusCode::NOT_FOUND
    );
    assert!(
        timeout(Duration::from_millis(100), other_feed.next())
            .await
            .is_err()
    );
    upstream.release_first_page.notify_one();

    let first = await_terminal(&app, &token, &detail_path).await;
    assert_eq!(first["status"], "partial", "{first}");
    assert_eq!(first["retryPlan"]["canRetry"], true);
    assert_eq!(first["retryPlan"]["targetCount"], 1);
    assert!(upstream.first_page_persisted.load(Ordering::SeqCst));
    let mut saw_retry = false;
    while let Ok(Some(Ok(chunk))) = timeout(Duration::from_millis(100), own_feed.next()).await {
        let chunk = String::from_utf8_lossy(&chunk);
        if chunk.contains("event: sync-issue") && chunk.contains(r#""status":"retrying""#) {
            saw_retry = true;
            break;
        }
    }
    assert!(saw_retry);
    let (status, recovered) = reply(
        &app,
        Method::GET,
        &format!("{detail_path}/issues?stepId=simUsage&status=recovered&pageSize=1"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(recovered["total"], 1);
    assert_eq!(recovered["data"][0]["attempt"], 2);

    let metadata: (Uuid, f64, i32, String, String) = sqlx::query_as(
        "SELECT id,used_mb,status,note,product_code FROM sims WHERE account_id=$1 AND phone_number=$2",
    )
    .bind(account).bind(MEMBER_ALIAS).fetch_one(&db).await.unwrap();
    assert_eq!(
        metadata,
        (
            member_id,
            17.81,
            3,
            "keep note".into(),
            "manual-product".into()
        )
    );
    let sim_count: i64 = sqlx::query_scalar("SELECT count(*) FROM sims WHERE account_id=$1")
        .bind(account)
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(sim_count, 2);
    let history: f64 = sqlx::query_scalar(
        "SELECT used_mb FROM usage_history WHERE account_id=$1 AND sim_id=$2 AND month=$3",
    )
    .bind(account)
    .bind(member_id)
    .bind(&current_month)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(history, 17.81);
    let aggregate: f64 = sqlx::query_scalar(
        "SELECT used_mb FROM master_sims WHERE account_id=$1 AND code='fixture-master'",
    )
    .bind(account)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(aggregate, 17.81);
    let alerts: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM alert_checks WHERE account_id=$1 AND sim_id=$2 AND alert_id=$3 AND triggered_at IS NOT NULL",
    )
    .bind(account).bind(member_id).bind(alert_id).fetch_one(&db).await.unwrap();
    assert_eq!(alerts, 1);

    assert_eq!(
        monthly_pair(&db, account, &MASTER.to_string(), &current_month).await,
        (9619.0, 307200)
    );
    assert_eq!(
        monthly_pair(&db, account, MEMBER_ALIAS, &current_month).await,
        (12.34, 1024)
    );

    let (status, retry) = reply(&app, Method::POST, &retry_path, Some(&token), None).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{retry}");
    let retry_detail = format!("/sync/runs/{}", retry["runId"].as_str().unwrap());
    let terminal = await_terminal(&app, &token, &retry_detail).await;
    assert_eq!(terminal["status"], "completed", "{terminal}");
    assert_eq!(terminal["retryOfRunId"], id);
    assert_eq!(terminal["source"], "retry");
    assert_eq!(
        monthly_pair(&db, account, MEMBER_ALIAS, &current_month).await,
        (17.81, 2048)
    );
    assert_eq!(
        reply(&app, Method::GET, &detail_path, Some(&token), None)
            .await
            .1["status"],
        "partial"
    );
    let query_path =
        format!("/sync/runs?retryOfRunId={id}&job=monthlyUsage&status=completed&pageSize=1");
    let (_, page) = reply(&app, Method::GET, &query_path, Some(&token), None).await;
    assert_eq!(page["total"], 1);
    assert_eq!(page["data"][0]["id"], retry["runId"]);

    let interrupted_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO sync_runs(id,account_id,source,status,jobs,scope,month,details,revision)
         VALUES ($1,$2,'manual','running','[\"sims\"]','{\"mode\":\"all\"}',$3,'{}',1)",
    )
    .bind(interrupted_id)
    .bind(account)
    .bind(&current_month)
    .execute(&db)
    .await
    .unwrap();
    sync::recover_interrupted(&app_state).await.unwrap();
    let (_, recovered) = reply(
        &app,
        Method::GET,
        &format!("/sync/runs/{interrupted_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(recovered["status"], "interrupted");
    assert_eq!(recovered["revision"], 2);
    assert_eq!(recovered["retryPlan"]["canRetry"], true);
    assert_eq!(
        recovered["retryPlan"]["replaySteps"],
        json!(["ratingPlans", "sims", "members", "finalize"])
    );
    assert_eq!(
        reply(
            &app,
            Method::POST,
            "/sync/trigger",
            Some("wrong-secret"),
            None
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        reply(
            &app,
            Method::GET,
            "/sync/trigger",
            Some("wrong-secret"),
            None
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );

    sqlx::query("DELETE FROM accounts WHERE id IN ($1,$2)")
        .bind(account)
        .bind(other)
        .execute(&db)
        .await
        .unwrap();
    provider.abort();
}

async fn login(app: &Router, db: &PgPool) -> (Uuid, String) {
    let email = format!("sync-{}@example.test", Uuid::new_v4());
    let (status, reply) = reply(
        app,
        Method::POST,
        "/auth/login",
        None,
        Some(json!({"email":email,"password":"fixture-password"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{reply}");
    let id = sqlx::query_scalar("SELECT id FROM accounts WHERE email=$1")
        .bind(email)
        .fetch_one(db)
        .await
        .unwrap();
    (id, reply["access_token"].as_str().unwrap().to_owned())
}

async fn monthly_pair(db: &PgPool, account: Uuid, phone: &str, month: &str) -> (f64, i32) {
    sqlx::query_as("SELECT data_used_mb,total_data FROM monthly_data_usage WHERE account_id=$1 AND msisdn=$2 AND month=$3")
        .bind(account).bind(phone).bind(month).fetch_one(db).await.unwrap()
}

async fn await_terminal(app: &Router, token: &str, path: &str) -> Value {
    timeout(Duration::from_secs(20), async {
        loop {
            let (status, body) = reply(app, Method::GET, path, Some(token), None).await;
            assert_eq!(status, StatusCode::OK, "{body}");
            if !matches!(body["status"].as_str(), Some("queued" | "running")) {
                return body;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .expect("sync run timed out")
}

async fn request(
    app: &Router,
    method: Method,
    path: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> axum::response::Response {
    let mut builder = Request::builder().method(method).uri(path);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let body = if let Some(body) = body {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
        Body::from(body.to_string())
    } else {
        Body::empty()
    };
    app.clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap()
}

async fn reply(
    app: &Router,
    method: Method,
    path: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let response = request(app, method, path, token, body).await;
    let status = response.status();
    let body = to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}

fn test_config(database_url: String, provider_url: String) -> Config {
    Config {
        node_env: "production".into(),
        app_env: "test".into(),
        rust_log: "warn".into(),
        host: "127.0.0.1".parse().unwrap(),
        port: 0,
        api_prefix: String::new(),
        frontend_origin: "http://localhost:5173".parse().unwrap(),
        database_url,
        database_max_connections: 5,
        jwt_secret: "fixture-sync-gateway-key".into(),
        token_encryption_key: "11".repeat(32),
        vinaphone_base_url: provider_url.clone(),
        oneiot_base_url: provider_url,
        vinaphone_email: String::new(),
        upstream_timeout: Duration::from_secs(5),
        upstream_data_timeout: Duration::from_secs(5),
        sync_cron: "*/10 * * * *".into(),
        cron_secret: "sync-cron-fixture-key".into(),
        openai_api_key: String::new(),
        openai_model: String::new(),
        openai_base_url: String::new(),
        jobs_enabled: false,
        backup: BackupConfig {
            cron: "0 18 * * 1-6".into(),
            timezone: "Asia/Bangkok".into(),
            recipient: String::new(),
            artifact_prefix: "test".into(),
            temp_directory: None,
            smtp_host: String::new(),
            smtp_port: 587,
            smtp_secure: false,
            smtp_user: String::new(),
            smtp_password: String::new(),
            smtp_from: String::new(),
        },
    }
}
