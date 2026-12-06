use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use axum::{
    Json, Router,
    body::{Body, Bytes, to_bytes},
    extract::State,
    http::{Method, Request, StatusCode, header::CONTENT_TYPE},
    response::IntoResponse,
    routing::post,
};
use chrono::Utc;
use gateway::{
    AppState,
    auth::{Account, issue_token},
    config::Config,
    router,
};
use serde_json::{Value, json};
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use tower::ServiceExt;
use uuid::Uuid;

async fn mock_provider(
    State(calls): State<Arc<AtomicUsize>>,
    Json(request): Json<Value>,
) -> impl IntoResponse {
    calls.fetch_add(1, Ordering::SeqCst);
    assert_eq!(request["max_output_tokens"], 2000);
    assert_eq!(request["stream"], true);
    assert!(request.get("max_tokens").is_none());
    let tools = request["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 4);
    assert!(tools.iter().all(|tool| !matches!(
        tool["name"].as_str(),
        Some("confirm" | "execute" | "select")
    )));
    let input = request["input"].as_array().unwrap();
    let frames = if input.last().unwrap()["type"] == "function_call_output" {
        vec![
            json!({"type":"response.output_text.delta","delta":"Đã xử lý."}),
            json!({"type":"response.completed","response":{"status":"completed","output":[]}}),
        ]
    } else {
        let user = input
            .iter()
            .rev()
            .find(|item| item["role"] == "user")
            .unwrap()["content"]
            .as_str()
            .unwrap();
        let (tool, args) = if user.contains("VN37") {
            (
                "search_resources",
                json!({"resource":"groups","query":"VN37"}),
            )
        } else if user.contains("thống kê") {
            (
                "query_statistics",
                json!({"resource":"sims","metric":"monthlyUsage","month":"2026-11","groupBy":"group",
                "filters":{"groups":["VN38"],"groupMatch":"all"},"sort":{"field":"ownerSum","direction":"desc"}}),
            )
        } else if user.contains("danh sách đã nhập") {
            let selected = input
                .iter()
                .filter_map(|message| message["content"].as_str())
                .find_map(|message| message.strip_prefix("Danh sách user đang chọn: "))
                .unwrap();
            let selected: Value = serde_json::from_str(selected).unwrap();
            (
                "prepare_action",
                json!({"command":{"operation":"export_sims","columns":["phone"],
                "scope":{"type":"import","importId":selected["importId"]}}}),
            )
        } else if user.starts_with("Xuất") {
            (
                "prepare_action",
                json!({"command":{"operation":"export_sims","columns":["phone","simGroups"],
                "scope":{"type":"group","target":"VN38"}}}),
            )
        } else {
            (
                "prepare_action",
                json!({"command":{"operation":"set_sim_status","identifiers":["0912345678"],"status":1}}),
            )
        };
        let args = args.to_string();
        let split = args.char_indices().nth(20).map_or(args.len(), |(i, _)| i);
        let cid = format!("call_{}", Uuid::new_v4().simple());
        vec![
            json!({"type":"response.reasoning_summary_text.delta","delta":"private reasoning"}),
            json!({"type":"response.output_text.delta","delta":"Đang kiểm tra."}),
            json!({"type":"response.output_item.added","output_index":1,"item":{"type":"function_call","call_id":cid,"name":tool,"arguments":""}}),
            json!({"type":"response.function_call_arguments.delta","output_index":1,"delta":&args[..split]}),
            json!({"type":"response.function_call_arguments.delta","output_index":1,"delta":&args[split..]}),
            json!({"type":"response.completed","response":{"status":"completed","output":[]}}),
        ]
    };
    let bytes = frames
        .iter()
        .map(|frame| format!("event: response\r\ndata: {frame}\r\n\r\n"))
        .collect::<String>()
        .into_bytes();
    let chunks = bytes
        .chunks(17)
        .map(Bytes::copy_from_slice)
        .collect::<Vec<_>>();
    let stream =
        futures_util::stream::iter(chunks.into_iter().map(Ok::<_, std::convert::Infallible>));
    (
        [(CONTENT_TYPE, "text/event-stream")],
        Body::from_stream(stream),
    )
        .into_response()
}

struct Fixture {
    app: Router,
    db: PgPool,
    account: Uuid,
    other: Uuid,
    member: Uuid,
    group: Uuid,
    token: String,
    other_token: String,
}

impl Fixture {
    async fn new(provider: String) -> Self {
        let url = std::env::var("AI_TEST_DATABASE_URL")
            .expect("set the disposable migrated PostgreSQL URL");
        let options = url.parse::<PgConnectOptions>().unwrap();
        assert!(matches!(
            options.get_host(),
            "127.0.0.1" | "localhost" | "::1"
        ));
        assert!(
            options
                .get_database()
                .is_some_and(|name| name.ends_with("_test"))
        );
        let db = PgPoolOptions::new()
            .max_connections(4)
            .connect_with(options)
            .await
            .unwrap();
        let mut config = Config::from_env().unwrap();
        config.api_prefix = "api/v1".to_owned();
        config.app_env = "staging".to_owned();
        config.openai_api_key = "local-fixture-key".to_owned();
        config.openai_model = "local-fixture-model".to_owned();
        config.openai_base_url = provider;
        let state = AppState::new(db.clone(), config).unwrap();
        let (account, other, member, owner, foreign, group) = (
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
        );
        for id in [account, other] {
            sqlx::query("INSERT INTO accounts(id,email,updated_at) VALUES($1,$2,now())")
                .bind(id)
                .bind(format!("{id}@assistant.example"))
                .execute(&db)
                .await
                .unwrap();
        }
        sqlx::query("INSERT INTO groups(id,account_id,name) VALUES($1,$2,'VN38')")
            .bind(group)
            .bind(account)
            .execute(&db)
            .await
            .unwrap();
        for (id, tenant, phone, imsi, number, is_owner, data) in [
            (
                member,
                account,
                "0912345678",
                "001234567890123",
                "4567890123",
                false,
                10.75,
            ),
            (
                owner,
                account,
                "0912345679",
                "001234567890124",
                "4567890124",
                true,
                50.50,
            ),
            (
                foreign,
                other,
                "0912345678",
                "001234567890123",
                "4567890123",
                false,
                99.75,
            ),
        ] {
            sqlx::query("INSERT INTO sims(id,account_id,phone_number,imsi,internal_imsi,product_code,status,sog_is_owner,created_at)
                VALUES($1,$2,$3,$4,$5,'TEST',2,$6,CURRENT_DATE)").bind(id).bind(tenant).bind(phone).bind(imsi).bind(number).bind(is_owner)
                .execute(&db).await.unwrap();
            sqlx::query("INSERT INTO monthly_data_usage(id,account_id,msisdn,month,data_used_mb) VALUES($1,$2,$3,'2026-11',$4)")
                .bind(Uuid::new_v4()).bind(tenant).bind(phone).bind(data).execute(&db).await.unwrap();
            if tenant == account {
                sqlx::query("INSERT INTO sim_groups(account_id,sim_id,group_id) VALUES($1,$2,$3)")
                    .bind(account)
                    .bind(id)
                    .bind(group)
                    .execute(&db)
                    .await
                    .unwrap();
            }
        }
        let token = |id| {
            issue_token(
                &state,
                &Account {
                    id,
                    email: format!("{id}@assistant.example"),
                },
                Utc::now().timestamp() + 120,
            )
            .unwrap()
        };
        Self {
            app: router(state.clone()),
            db,
            account,
            other,
            member,
            group,
            token: token(account),
            other_token: token(other),
        }
    }

    async fn request(
        &self,
        method: Method,
        path: &str,
        data: Option<Value>,
        status: StatusCode,
        other: bool,
    ) -> (String, String) {
        let request = Request::builder()
            .method(method)
            .uri(format!("/api/v1{path}"))
            .header(
                "authorization",
                format!(
                    "Bearer {}",
                    if other {
                        &self.other_token
                    } else {
                        &self.token
                    }
                ),
            )
            .header(CONTENT_TYPE, "application/json")
            .body(data.map_or_else(Body::empty, |value| Body::from(value.to_string())))
            .unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        let observed = response.status();
        let content_type = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        let body = String::from_utf8(
            to_bytes(response.into_body(), 2_097_152)
                .await
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        assert_eq!(observed, status, "{path} {body}");
        (content_type, body)
    }

    async fn json(
        &self,
        method: Method,
        path: &str,
        data: Option<Value>,
        status: StatusCode,
    ) -> Value {
        serde_json::from_str(&self.request(method, path, data, status, false).await.1).unwrap()
    }
    async fn detail(&self, path: &str) -> Value {
        self.json(Method::GET, path, None, StatusCode::OK).await
    }
    async fn message(&self, path: &str, content: &str) -> Value {
        self.json(
            Method::POST,
            &format!("{path}/messages"),
            Some(json!({"requestId":Uuid::new_v4(),"content":content})),
            StatusCode::CREATED,
        )
        .await
    }
    async fn sim_status(&self) -> i32 {
        sqlx::query_scalar("SELECT status FROM sims WHERE account_id=$1 AND id=$2")
            .bind(self.account)
            .bind(self.member)
            .fetch_one(&self.db)
            .await
            .unwrap()
    }
}

fn latest_assistant(detail: &Value) -> &Value {
    detail["messages"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .find(|message| message["role"] == "assistant")
        .unwrap()
}

#[tokio::test]
#[ignore = "requires a disposable migrated PostgreSQL at AI_TEST_DATABASE_URL and a local provider mock"]
async fn assistant_stream_confirm_import_export_and_hydrate() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let provider = Router::new()
        .route("/v1/responses", post(mock_provider))
        .with_state(calls.clone());
    let server = tokio::spawn(async move {
        axum::serve(listener, provider).await.unwrap();
    });
    let fixture = Fixture::new(format!("http://{address}/v1")).await;
    let conversation = fixture
        .json(Method::POST, "/ai/conversations", None, StatusCode::CREATED)
        .await;
    let c = format!("/ai/conversations/{}", conversation["id"].as_str().unwrap());
    fixture
        .request(Method::GET, &c, None, StatusCode::NOT_FOUND, true)
        .await;
    let workbook = json!({"requestId":Uuid::new_v4(),"filename":"SIM.xlsx","sheet":"Sheet 1",
        "mapping":{"phone":0,"imsi":1,"internalImsi":2},
        "rows":[{"row":2,"phone":"(091) 234-5678","imsi":"001234567890123","internalImsi":"4567890123"}]});
    let info = fixture
        .json(
            Method::POST,
            &format!("{c}/imports"),
            Some(workbook.clone()),
            StatusCode::CREATED,
        )
        .await;
    assert_eq!(info["simCount"], 1);
    let replay = fixture
        .json(
            Method::POST,
            &format!("{c}/imports"),
            Some(workbook.clone()),
            StatusCode::CREATED,
        )
        .await;
    assert_eq!(replay["id"], info["id"]);
    let mut invalid = workbook;
    invalid["requestId"] = json!(Uuid::new_v4());
    invalid["rows"][0]["imsi"] = json!("001234567890124");
    let issues = fixture
        .json(
            Method::POST,
            &format!("{c}/imports"),
            Some(invalid),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await;
    assert_eq!(issues["issues"][0]["row"], 2);

    let request = json!({"requestId":Uuid::new_v4(),"content":"Đặt 0912345678 về Mới"});
    let (headers, body) = fixture
        .request(
            Method::POST,
            &format!("{c}/messages/stream"),
            Some(request.clone()),
            StatusCode::OK,
            false,
        )
        .await;
    assert!(headers.starts_with("text/event-stream"));
    assert!(!body.contains("private reasoning"));
    assert!(!body.contains("Đã xử lý."));
    let packets: Vec<Value> = body
        .lines()
        .filter_map(|line| line.strip_prefix("data: "))
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(packets[0]["type"], "ready");
    assert!(
        packets
            .iter()
            .any(|event| event["type"] == "text" && event["text"] == "Đang kiểm tra.")
    );
    assert!(packets.iter().any(|event| event["type"] == "reset"));
    assert_eq!(packets.last().unwrap()["status"], "completed");
    let action = fixture.detail(&c).await["actions"][0].clone();
    let action_id = action["id"].as_str().unwrap();
    assert_eq!(action["status"], "pending");
    assert_eq!(fixture.sim_status().await, 2);
    fixture
        .request(
            Method::POST,
            &format!("/ai/actions/{action_id}/confirm"),
            None,
            StatusCode::NOT_FOUND,
            true,
        )
        .await;
    let confirm_path = format!("/ai/actions/{action_id}/confirm");
    let (first, second) = tokio::join!(
        fixture.json(Method::POST, &confirm_path, None, StatusCode::CREATED),
        fixture.json(Method::POST, &confirm_path, None, StatusCode::CREATED),
    );
    for confirmed in [first, second] {
        assert_eq!(confirmed["status"], "succeeded");
        assert_eq!(confirmed["result"]["affected"], 1);
    }
    assert_eq!(fixture.sim_status().await, 1);
    let prior = calls.load(Ordering::SeqCst);
    let saved = fixture
        .json(
            Method::POST,
            &format!("{c}/messages"),
            Some(request),
            StatusCode::CREATED,
        )
        .await;
    assert_eq!(saved["status"], "completed");
    assert_eq!(calls.load(Ordering::SeqCst), prior);

    let outcome = fixture.message(&c, "Đặt 0912345678 về Mới lần 2").await;
    assert_eq!(outcome["status"], "completed");
    let current = fixture.detail(&c).await;
    let stale = latest_assistant(&current)["actionId"].as_str().unwrap();
    sqlx::query("UPDATE sims SET status=6 WHERE account_id=$1 AND id=$2")
        .bind(fixture.account)
        .bind(fixture.member)
        .execute(&fixture.db)
        .await
        .unwrap();
    assert_eq!(
        fixture
            .json(
                Method::POST,
                &format!("/ai/actions/{stale}/confirm"),
                None,
                StatusCode::CONFLICT
            )
            .await["status"],
        "stale"
    );
    assert_eq!(fixture.sim_status().await, 6);

    let query = fixture
        .message(&c, "Hãy thống kê dung lượng tháng 2026-11 của nhóm VN38")
        .await;
    assert_eq!(query["status"], "completed");
    let detail = fixture.detail(&c).await;
    let message = latest_assistant(&detail);
    let result = message["queryResults"][0]["id"].as_str().unwrap();
    let summary = message["queryResults"][0]["summary"].as_array().unwrap();
    assert_eq!(
        summary.iter().find(|item| item["key"] == "sum").unwrap()["value"],
        10.75
    );
    assert_eq!(
        summary
            .iter()
            .find(|item| item["key"] == "ownerSum")
            .unwrap()["value"],
        50.5
    );
    let results_path = format!(
        "{c}/messages/{}/results/{result}?pageSize=20",
        message["id"].as_str().unwrap()
    );
    let hydrated = fixture.detail(&results_path).await;
    assert_eq!(hydrated["id"], result);
    assert_eq!(hydrated["rows"][0]["label"], "VN38");
    assert_eq!(hydrated["rows"][0]["ownerSum"], 50.5);
    fixture
        .request(
            Method::GET,
            &results_path,
            None,
            StatusCode::NOT_FOUND,
            true,
        )
        .await;

    assert_eq!(
        fixture.message(&c, "Tìm nhóm VN37").await["status"],
        "completed"
    );
    let detail = fixture.detail(&c).await;
    let choice = latest_assistant(&detail);
    let resolution = &choice["resolution"];
    assert_eq!(resolution["candidates"][0]["id"], json!(fixture.group));
    assert!(resolution.get("context").is_none());
    let choice = json!({"sourceMessageId":choice["id"],"resolutionId":resolution["id"],"candidateId":fixture.group});
    let prior = calls.load(Ordering::SeqCst);
    let result = fixture
        .json(
            Method::POST,
            &format!("{c}/messages"),
            Some(json!({"requestId":Uuid::new_v4(),"content":"Chọn nhóm","selection":choice})),
            StatusCode::CREATED,
        )
        .await;
    assert_eq!(result["status"], "completed");
    assert_eq!(calls.load(Ordering::SeqCst), prior);

    assert_eq!(
        fixture
            .message(&c, "Xuất phone và nhóm nội bộ của VN38")
            .await["status"],
        "completed"
    );
    let detail = fixture.detail(&c).await;
    let export = latest_assistant(&detail)["actionId"].as_str().unwrap();
    let data = fixture
        .json(
            Method::POST,
            &format!("/ai/actions/{export}/export"),
            None,
            StatusCode::CREATED,
        )
        .await;
    assert_eq!(data["total"], 2);
    assert_eq!(data["rows"][0]["simGroups"], "VN38");
    fixture
        .json(
            Method::POST,
            &format!("/ai/actions/{export}/cancel"),
            None,
            StatusCode::CREATED,
        )
        .await;
    fixture
        .json(
            Method::POST,
            &format!("/ai/actions/{export}/export"),
            None,
            StatusCode::CONFLICT,
        )
        .await;
    let imported_action = fixture.json(Method::POST, &format!("{c}/messages"), Some(json!({
        "requestId":Uuid::new_v4(),"content":"Xuất phone của danh sách đã nhập","importId":info["id"],
    })), StatusCode::CREATED).await;
    assert_eq!(imported_action["status"], "completed");
    let detail = fixture.detail(&c).await;
    let export = latest_assistant(&detail)["actionId"].as_str().unwrap();
    let from_import = fixture
        .json(
            Method::POST,
            &format!("/ai/actions/{export}/export"),
            None,
            StatusCode::CREATED,
        )
        .await;
    assert_eq!(from_import["rows"], json!([{"phone":"0912345678"}]));

    fixture
        .json(
            Method::PATCH,
            &c,
            Some(json!({"archived":true})),
            StatusCode::OK,
        )
        .await;
    assert_eq!(
        fixture.detail("/ai/conversations?archived=true").await["total"],
        1
    );

    let expired = fixture
        .json(Method::POST, "/ai/conversations", None, StatusCode::CREATED)
        .await;
    let expired_id: Uuid = expired["id"].as_str().unwrap().parse().unwrap();
    let expired_request = Uuid::new_v4();
    sqlx::query("UPDATE ai_conversations SET active_turn_id=$3,lease_expires_at=now()-interval '1 minute' WHERE account_id=$1 AND id=$2")
        .bind(fixture.account).bind(expired_id).bind(expired_request).execute(&fixture.db).await.unwrap();
    sqlx::query(
        "INSERT INTO ai_messages(id,account_id,conversation_id,request_id,role,status,content)
        VALUES($1,$2,$3,$4,'user','processing','Lượt bị gián đoạn')",
    )
    .bind(Uuid::new_v4())
    .bind(fixture.account)
    .bind(expired_id)
    .bind(expired_request)
    .execute(&fixture.db)
    .await
    .unwrap();
    let recovered = fixture
        .detail(&format!("/ai/conversations/{expired_id}"))
        .await;
    assert_eq!(recovered["messages"][0]["status"], "failed");

    sqlx::query("DELETE FROM accounts WHERE id=ANY($1)")
        .bind([fixture.account, fixture.other].as_slice())
        .execute(&fixture.db)
        .await
        .unwrap();
    server.abort();
}
