use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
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

struct Fixture {
    app: Router,
    db: PgPool,
    account: Uuid,
    other: Uuid,
    ours: [Uuid; 2],
    theirs: Uuid,
    token: String,
}

impl Fixture {
    async fn new() -> Self {
        let database = std::env::var("OPERATIONS_TEST_DATABASE_URL")
            .expect("point OPERATIONS_TEST_DATABASE_URL at a disposable migrated database");
        let options = database.parse::<PgConnectOptions>().unwrap();
        assert!(matches!(
            options.get_host(),
            "localhost" | "127.0.0.1" | "::1"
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
        config.api_prefix = "api/v1".into();
        let state = AppState::new(db.clone(), config).unwrap();
        let account = Uuid::new_v4();
        let other = Uuid::new_v4();
        let ours = [Uuid::new_v4(), Uuid::new_v4()];
        let theirs = Uuid::new_v4();
        let email = format!("{account}@fixture.invalid");
        for (id, address) in [
            (account, email.clone()),
            (other, format!("{other}@fixture.invalid")),
        ] {
            sqlx::query("INSERT INTO accounts (id,email,updated_at) VALUES ($1,$2,now())")
                .bind(id)
                .bind(address)
                .execute(&db)
                .await
                .unwrap();
        }
        for (id, tenant, phone, data) in [
            (ours[0], account, "841000000001", 10.75),
            (ours[1], account, "841000000002", 11.5),
            (theirs, other, "841000000001", 49.25),
        ] {
            sqlx::query("INSERT INTO sims (id,account_id,phone_number,imsi,product_code,used_mb,status,sog_is_owner,created_at) VALUES ($1,$2,$3,'12345' || right($3,10),'TEST',$4,2,true,CURRENT_DATE)")
                .bind(id).bind(tenant).bind(phone).bind(data).execute(&db).await.unwrap();
        }
        let token = issue_token(
            &state,
            &Account { id: account, email },
            Utc::now().timestamp() + 300,
        )
        .unwrap();
        Self {
            app: router(state),
            db,
            account,
            other,
            ours,
            theirs,
            token,
        }
    }

    async fn call(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
        expected: StatusCode,
    ) -> Value {
        let body = body
            .map(|value| Body::from(value.to_string()))
            .unwrap_or_default();
        self.call_payload(method, path, "application/json", body, expected)
            .await
    }

    async fn call_payload(
        &self,
        method: Method,
        path: &str,
        media_type: &str,
        body: Body,
        expected: StatusCode,
    ) -> Value {
        let request = Request::builder()
            .method(method)
            .uri(format!("/api/v1{path}"))
            .header("authorization", format!("Bearer {}", self.token))
            .header("content-type", media_type)
            .body(body)
            .unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        assert_eq!(
            status,
            expected,
            "{path}: {}",
            String::from_utf8_lossy(&bytes)
        );
        if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        }
    }

    async fn cleanup(self) {
        let accounts = vec![self.account, self.other];
        sqlx::query("DELETE FROM sims WHERE account_id = ANY($1)")
            .bind(&accounts)
            .execute(&self.db)
            .await
            .unwrap();
        sqlx::query("DELETE FROM accounts WHERE id = ANY($1)")
            .bind(&accounts)
            .execute(&self.db)
            .await
            .unwrap();
    }
}

#[tokio::test]
#[ignore = "requires OPERATIONS_TEST_DATABASE_URL and DATABASE_URL for a disposable migrated PostgreSQL"]
async fn operations_fractional_quota_usage_and_reset() {
    let fixture = Fixture::new().await;
    for (account, phone, month, usage) in [
        (fixture.account, "841000000001", "2026-08", 2.5),
        (fixture.account, "841000000001", "2026-09", 3.25),
        (fixture.account, "841000000001", "2026-10", 4.125),
        (fixture.account, "841000000001", "2026-11", 0.125),
        (fixture.account, "841000000002", "2026-09", 3.5),
        (fixture.other, "841000000001", "2026-09", 9.75),
    ] {
        sqlx::query("INSERT INTO monthly_data_usage(id,account_id,msisdn,month,data_used_mb,total_data) VALUES ($1,$2,$3,$4,$5,20)")
            .bind(Uuid::new_v4()).bind(account).bind(phone).bind(month).bind(usage)
            .execute(&fixture.db).await.unwrap();
    }
    let page = fixture
        .call(
            Method::GET,
            "/master-sims?month=2026-09&sort=currentUsedMB:desc&pageSize=1",
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(page["total"], 2);
    assert_eq!(page["data"][0]["phoneNumber"], "841000000002");
    assert_eq!(page["data"][0]["monthlyDataUsages"][0]["dataUsedMB"], 3.5);
    let page = fixture
        .call(
            Method::GET,
            "/master-sims?month=2026-09&page=10",
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(page["data"], json!([]));
    assert_eq!(page["total"], 2);
    let history = fixture
        .call(
            Method::GET,
            "/sims/841000000001/usage-history?fromMonth=2026-09&toMonth=2026-10",
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(history["history"].as_array().unwrap().len(), 2);
    assert_eq!(history["history"][0]["dataUsedMB"], 3.25);
    assert_eq!(history["history"][1]["dataUsedMB"], 4.125);
    let patched = fixture
        .call(
            Method::PATCH,
            &format!("/sims/{}", fixture.ours[0]),
            Some(json!({"usedMB": 0.25})),
            StatusCode::OK,
        )
        .await;
    assert_eq!(patched["usedMB"], 0.25);
    fixture
        .call(
            Method::PATCH,
            &format!("/sims/{}", fixture.ours[0]),
            Some(json!({"usedMB": 0.125})),
            StatusCode::BAD_REQUEST,
        )
        .await;
    for (account, sim) in [
        (fixture.account, fixture.ours[0]),
        (fixture.other, fixture.theirs),
    ] {
        sqlx::query("INSERT INTO usage_history(id,account_id,sim_id,month,used_mb) VALUES ($1,$2,$3,'2026-10',0.75)")
            .bind(Uuid::new_v4()).bind(account).bind(sim).execute(&fixture.db).await.unwrap();
    }
    let reset = fixture
        .call(
            Method::POST,
            "/sims/bulk-reset",
            Some(json!({"imsis": ["1000000001"]})),
            StatusCode::CREATED,
        )
        .await;
    assert_eq!(reset, json!({"reset":1,"requested":1,"notFound":0}));
    let history = fixture
        .call(
            Method::GET,
            "/sims/841000000001/usage-history",
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(history["history"], json!([]));
    let other_usage: f64 = sqlx::query_scalar(
        "SELECT data_used_mb FROM monthly_data_usage WHERE account_id=$1 AND msisdn='841000000001'",
    )
    .bind(fixture.other)
    .fetch_one(&fixture.db)
    .await
    .unwrap();
    assert_eq!(other_usage, 9.75);
    let retained: Vec<Uuid> =
        sqlx::query_scalar("SELECT account_id FROM usage_history WHERE account_id = ANY($1)")
            .bind([fixture.account, fixture.other].as_slice())
            .fetch_all(&fixture.db)
            .await
            .unwrap();
    assert_eq!(retained, vec![fixture.other]);
    fixture.cleanup().await;
}

#[tokio::test]
#[ignore = "requires OPERATIONS_TEST_DATABASE_URL and DATABASE_URL for a disposable migrated PostgreSQL"]
async fn operations_group_code_and_alerts_remain_tenant_scoped() {
    let fixture = Fixture::new().await;
    let group = fixture
        .call(
            Method::POST,
            "/groups",
            Some(json!({"name":"Fleet","simIdentifiers":["841000000001"]})),
            StatusCode::CREATED,
        )
        .await;
    let group_id = group["id"].as_str().unwrap();
    assert_eq!(group["simCount"], 1);
    fixture
        .call(
            Method::PATCH,
            &format!("/groups/{group_id}"),
            Some(json!({"name":"Wrong","simIds":[fixture.theirs]})),
            StatusCode::BAD_REQUEST,
        )
        .await;
    let groups = fixture
        .call(
            Method::GET,
            "/groups?sort=totalUsedMB:desc",
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(groups["data"][0]["name"], "Fleet");
    assert_eq!(groups["data"][0]["totalUsedMB"], 10.75);
    let own_code = fixture
        .call(
            Method::POST,
            "/sim-codes",
            Some(json!({"code":"CLASS","simIds":[fixture.ours[0], fixture.theirs]})),
            StatusCode::CREATED,
        )
        .await;
    let code_id = own_code["id"].as_str().unwrap();
    let own_sim_ids = fixture
        .call(
            Method::GET,
            &format!("/sim-codes/{code_id}/sims"),
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(own_sim_ids["data"], json!([fixture.ours[0]]));
    fixture
        .call(
            Method::PATCH,
            &format!("/sim-codes/{code_id}"),
            Some(json!({"code":"CLASS-NEW","simIds":[fixture.ours[1]]})),
            StatusCode::OK,
        )
        .await;
    let updated_ids = fixture
        .call(
            Method::GET,
            &format!("/sim-codes/{code_id}/sims"),
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(updated_ids["data"], json!([fixture.ours[1]]));
    let alert = fixture
        .call(
            Method::POST,
            "/alerts",
            Some(json!({"label":"Quota","thresholdMB":10,"groupId":group_id})),
            StatusCode::CREATED,
        )
        .await;
    let alert_id = alert["id"].as_str().unwrap();
    let new_checks = gateway::operations::sync_triggered_alerts_by_sim_ids(
        &fixture.db,
        fixture.account,
        &[fixture.ours[0], fixture.theirs],
    )
    .await
    .unwrap();
    assert_eq!(new_checks, 1);
    let new_checks = gateway::operations::sync_triggered_alerts_by_sim_ids(
        &fixture.db,
        fixture.account,
        &[fixture.ours[0]],
    )
    .await
    .unwrap();
    assert_eq!(new_checks, 0);
    let triggered = fixture
        .call(
            Method::GET,
            "/alerts/triggered?sort=usedMB:desc",
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(triggered["total"], 1);
    assert_eq!(triggered["data"][0]["sim"]["id"], json!(fixture.ours[0]));
    assert!(triggered["data"][0]["triggeredAt"].is_string());
    let checked = fixture
        .call(
            Method::POST,
            "/alerts/triggered/bulk-check",
            Some(json!({"phoneNumbers":["841000000001","absent"]})),
            StatusCode::CREATED,
        )
        .await;
    assert_eq!(checked["checked"], 1);
    assert_eq!(checked["notFoundPhones"], json!(["absent"]));
    assert_eq!(checked["results"][0]["groupNames"], json!(["Fleet"]));
    let triggered = fixture
        .call(Method::GET, "/alerts/triggered", None, StatusCode::OK)
        .await;
    assert_eq!(triggered["total"], 0);
    fixture
        .call(
            Method::PATCH,
            &format!("/alerts/triggered/{}/{alert_id}/check", fixture.theirs),
            Some(json!({"checked":false})),
            StatusCode::NOT_FOUND,
        )
        .await;
    fixture
        .call(
            Method::DELETE,
            &format!("/groups/{group_id}"),
            None,
            StatusCode::NO_CONTENT,
        )
        .await;
    fixture
        .call(
            Method::DELETE,
            &format!("/sim-codes/{code_id}"),
            None,
            StatusCode::NO_CONTENT,
        )
        .await;
    fixture.cleanup().await;
}

#[tokio::test]
#[ignore = "requires OPERATIONS_TEST_DATABASE_URL and DATABASE_URL for a disposable migrated PostgreSQL"]
async fn operations_catalogs_filters_and_legacy_views() {
    let f = Fixture::new().await;
    let contract_id = Uuid::new_v4();
    let external_contract = Uuid::new_v4();
    for (tenant, id, name) in [
        (f.account, contract_id, "Ours"),
        (f.other, external_contract, "Theirs"),
    ] {
        sqlx::query("INSERT INTO contracts(id,account_id,contract_id,contract_code,customer_name) VALUES ($1,$2,77,'SHARED-CONTRACT',$3)")
            .bind(id).bind(tenant).bind(name).execute(&f.db).await.unwrap();
        sqlx::query("INSERT INTO rating_plans(id,account_id,rating_plan_id,code,name) VALUES ($1,$2,77,'SHARED-PLAN',$3)")
            .bind(Uuid::new_v4()).bind(tenant).bind(name).execute(&f.db).await.unwrap();
        sqlx::query(r#"INSERT INTO "GroupSim"(id,account_id,group_id,group_key,name) VALUES ($1,$2,77,'SHARED-GROUP',$3)"#)
            .bind(Uuid::new_v4()).bind(tenant).bind(name).execute(&f.db).await.unwrap();
    }
    for id in [f.ours[0], f.theirs] {
        sqlx::query(r#"INSERT INTO "_ContractSims"("A","B") VALUES ($1,$2)"#)
            .bind(contract_id)
            .bind(id)
            .execute(&f.db)
            .await
            .unwrap();
    }
    let result = f.call(Method::GET, "/contracts?contractCode=shared&populate=contractCode&populate=sims&sort=contractCode:desc", None, StatusCode::OK).await;
    assert_eq!(result["total"], 1);
    assert_eq!(result["data"][0]["contractCode"], "SHARED-CONTRACT");
    assert!(result["data"][0].get("customerName").is_none());
    assert_eq!(result["data"][0]["sims"].as_array().unwrap().len(), 1);
    assert_eq!(result["data"][0]["sims"][0]["id"], json!(f.ours[0]));
    let foreign_contract = f
        .call(
            Method::GET,
            &format!("/contracts/{external_contract}"),
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(foreign_contract, json!({"data": null}));
    let catalog = f
        .call(Method::GET, "/sim-group?search=ours", None, StatusCode::OK)
        .await;
    assert_eq!(catalog["total"], 1);
    assert_eq!(catalog["data"][0]["groupId"], 77);
    assert!(catalog.get("page").is_none());
    let plan = f
        .call(Method::GET, "/rating-plans/77", None, StatusCode::OK)
        .await;
    assert_eq!(plan["name"], "Ours");
    let missing_plan = f
        .call(Method::GET, "/rating-plans/999", None, StatusCode::OK)
        .await;
    assert_eq!(missing_plan, Value::Null);
    let plans = f
        .call(
            Method::GET,
            "/rating-plans?search=ours&pageSize=1",
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(plans["total"], 1);
    assert_eq!(plans["pageSize"], 1);
    for tenant in [f.account, f.other] {
        sqlx::query("INSERT INTO master_sims(id,account_id,code,phone_number,package_name,package_capacity_mb) VALUES ($1,$2,'SHARED-MASTER','841000000001','Test',100)")
            .bind(Uuid::new_v4()).bind(tenant).execute(&f.db).await.unwrap();
    }
    sqlx::query("UPDATE sims SET imsi='123451234567890', master_sim_code='SHARED-MASTER', sog_group_id='sog-1',
        sog_is_owner=false, vinaphone_activated_at=timestamp '2026-10-31 18:00:00' WHERE account_id=$1 AND id=$2")
        .bind(f.account).bind(f.ours[0]).execute(&f.db).await.unwrap();
    let members = f
        .call(
            Method::GET,
            "/master-sims/SHARED-MASTER/members",
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(members["total"], 1);
    let sog = f
        .call(
            Method::GET,
            "/sims/group-members/sog-1?msisdn=841000&sort=usedMB:desc",
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(sog["total"], 1);
    let first_use = f
        .call(
            Method::PATCH,
            &format!("/sims/{}/first-used-at", f.ours[0]),
            Some(json!({"firstUsedAt": "2026-11-01 01:15"})),
            StatusCode::OK,
        )
        .await;
    assert_eq!(first_use["firstUsedAt"], "2026-10-31T18:15:00.000Z");
    let filtered = f
        .call(
            Method::GET,
            "/sims?activeDateFrom=2026-11-01&activeDateTo=2026-11-01&sort=usedMB:desc",
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(filtered["total"], 1);
    assert_eq!(filtered["data"][0]["internalImsi"], "1234567890");
    assert_eq!(filtered["data"][0]["firstUsedAt"], "2026-11-01 01:15");
    assert_eq!(
        filtered["data"][0]["vinaphoneActivatedAt"],
        "2026-11-01 01:00"
    );
    let picker = f.call(Method::GET, "/sims/all", None, StatusCode::OK).await;
    assert_eq!(picker.as_array().unwrap().len(), 2);
    let picker = f
        .call(Method::GET, "/sims/all?pageSize=1", None, StatusCode::OK)
        .await;
    assert_eq!(picker["total"], 2);
    assert_eq!(picker["data"].as_array().unwrap().len(), 1);
    let overview = f
        .call(Method::GET, "/statistics/overview", None, StatusCode::OK)
        .await;
    assert_eq!(overview["totalSims"], 2);
    assert_eq!(overview["needConfirmationSims"], 2);
    f.cleanup().await;
}

#[tokio::test]
#[ignore = "requires OPERATIONS_TEST_DATABASE_URL and DATABASE_URL for a disposable migrated PostgreSQL"]
async fn operations_status_routes_and_related_list_shapes() {
    let f = Fixture::new().await;
    let sim = format!("/sims/{}", f.ours[0]);
    let status_path = format!("{sim}/status");
    let confirmed = f
        .call(
            Method::PATCH,
            &status_path,
            Some(json!({"action":"confirm"})),
            StatusCode::OK,
        )
        .await;
    assert_eq!(confirmed["status"], 3);
    assert!(confirmed["confirmedAt"].is_string());
    f.call(
        Method::PATCH,
        &status_path,
        Some(json!({"action":"confirm"})),
        StatusCode::BAD_REQUEST,
    )
    .await;
    let batched = f
        .call(
            Method::PATCH,
            "/sims/batch-update-status",
            Some(json!({"ids":[f.ours[0],f.theirs],"status":2})),
            StatusCode::OK,
        )
        .await;
    assert_eq!(batched, json!({"count":1}));
    let note = f
        .call(
            Method::PATCH,
            &format!("{sim}/note"),
            Some(json!({"note":"Port fixture"})),
            StatusCode::OK,
        )
        .await;
    assert_eq!(note["note"], "Port fixture");
    for (endpoint, count_key, status) in [
        ("bulk-cancel", "cancelled", 4),
        ("bulk-lock", "locked", 5),
        ("bulk-pending-cancel", "pendingCancelled", 6),
        ("bulk-pending-lock", "pendingLocked", 8),
        ("bulk-pending-revoke", "pendingRevoked", 7),
    ] {
        let bulk = f
            .call(
                Method::POST,
                &format!("/sims/{endpoint}"),
                Some(json!({"numbers":841000000001_f64})),
                StatusCode::CREATED,
            )
            .await;
        assert_eq!(bulk[count_key], 1);
        let detail = f.call(Method::GET, &sim, None, StatusCode::OK).await;
        assert_eq!(detail["status"], status);
    }
    for data in [
        "numbers=841000000001&numbers=missing",
        "numbers%5B%5D=841000000001&numbers%5B%5D=missing",
        "numbers%5B0%5D=841000000001&numbers%5B1%5D=missing",
    ] {
        let urlencoded = f
            .call_payload(
                Method::POST,
                "/sims/bulk-lock",
                "application/x-www-form-urlencoded",
                Body::from(data),
                StatusCode::CREATED,
            )
            .await;
        assert_eq!(urlencoded, json!({"locked":1, "requested":2, "notFound":1}));
    }
    let external_status: i32 =
        sqlx::query_scalar("SELECT status FROM sims WHERE account_id=$1 AND id=$2")
            .bind(f.other)
            .bind(f.theirs)
            .fetch_one(&f.db)
            .await
            .unwrap();
    assert_eq!(external_status, 2);
    f.call(
        Method::GET,
        &format!("/sims/{}", f.theirs),
        None,
        StatusCode::NOT_FOUND,
    )
    .await;
    let plans = f
        .call(
            Method::GET,
            "/sims/group/rating-plans",
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(plans[0]["_sum"]["usedMB"], 22.25);
    let group = f
        .call(
            Method::POST,
            "/groups",
            Some(json!({"name":"Fleet","simIds":[f.ours[0]]})),
            StatusCode::CREATED,
        )
        .await;
    let group_id = group["id"].as_str().unwrap();
    let groups = f
        .call(Method::GET, "/groups/all", None, StatusCode::OK)
        .await;
    assert_eq!(groups["data"][0]["id"], group_id);
    let group_sims = f
        .call(
            Method::GET,
            &format!("/groups/{group_id}/sims"),
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(group_sims["data"], json!([f.ours[0]]));
    let code = f
        .call(
            Method::POST,
            "/sim-codes",
            Some(json!({"code":"SMOKE","simIds":[f.ours[0]]})),
            StatusCode::CREATED,
        )
        .await;
    let code_id = code["id"].as_str().unwrap();
    f.call(
        Method::POST,
        "/sim-codes",
        Some(json!({"code":"SMOKE"})),
        StatusCode::CONFLICT,
    )
    .await;
    let codes = f
        .call(
            Method::GET,
            "/sim-codes?sort=simCount:desc",
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(codes["data"][0]["_count"]["sims"], 1);
    let code = f
        .call(
            Method::GET,
            &format!("/sim-codes/{code_id}"),
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(code["_count"]["sims"], 1);
    let members = f
        .call(
            Method::GET,
            &format!("/sim-codes/{code_id}/sims-detail?sort=usedMB:desc"),
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(members["data"][0]["usedMB"], 10.75);
    let detail = f.call(Method::GET, &format!("/sims?groupId={}&groupId={group_id}&simCode={}&simCode={code_id}&sort=simGroups:desc", Uuid::new_v4(), Uuid::new_v4()), None, StatusCode::OK).await;
    assert_eq!(detail["data"][0]["simCode"]["id"], code_id);
    assert_eq!(detail["total"], 1);
    let alert = f
        .call(
            Method::POST,
            "/alerts",
            Some(json!({"label":"Fleet quota","thresholdMB":10,"groupId":group_id})),
            StatusCode::CREATED,
        )
        .await;
    let alert_id = alert["id"].as_str().unwrap();
    let checked = f
        .call(
            Method::PATCH,
            &format!("/alerts/triggered/{}/{alert_id}/check", f.ours[0]),
            Some(json!({"checked":true})),
            StatusCode::OK,
        )
        .await;
    assert_eq!(checked["checked"], true);
    let toggled = f
        .call(
            Method::PATCH,
            &format!("/alerts/{alert_id}/toggle-active"),
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(toggled["status"], 2);
    let alerts = f
        .call(
            Method::GET,
            "/alerts?status=2&label=quota",
            None,
            StatusCode::OK,
        )
        .await;
    assert_eq!(alerts["total"], 1);
    assert!(alerts.get("page").is_none());
    let changed = f
        .call(
            Method::PATCH,
            &format!("/alerts/{alert_id}"),
            Some(json!({"status":1,"label":"Updated","groupId":null})),
            StatusCode::OK,
        )
        .await;
    assert_eq!(changed["groupId"], Value::Null);
    assert_eq!(changed["label"], "Updated");
    let checked = f
        .call(
            Method::POST,
            "/alerts/bulk-check-status",
            Some(json!({"ids":[alert_id, alert_id]})),
            StatusCode::CREATED,
        )
        .await;
    assert_eq!(checked, json!({"checked":1,"requested":2}));
    f.call(
        Method::DELETE,
        &format!("/alerts/{alert_id}"),
        None,
        StatusCode::NO_CONTENT,
    )
    .await;
    f.cleanup().await;
}

#[tokio::test]
#[ignore = "requires OPERATIONS_TEST_DATABASE_URL and DATABASE_URL for a disposable migrated PostgreSQL"]
async fn statistics_overview_counts_each_matching_sim_once() {
    let f = Fixture::new().await;
    sqlx::query("UPDATE sims SET status = 1 WHERE account_id = $1 AND id = $2")
        .bind(f.account)
        .bind(f.ours[0])
        .execute(&f.db)
        .await
        .unwrap();
    sqlx::query("UPDATE sims SET product_code = 'EXCLUDED' WHERE account_id = $1 AND id = $2")
        .bind(f.account)
        .bind(f.ours[1])
        .execute(&f.db)
        .await
        .unwrap();

    let only_product = Uuid::new_v4();
    let only_group = Uuid::new_v4();
    let only_direct = Uuid::new_v4();
    for (id, phone, product, status) in [
        (only_product, "841000000003", "TEST", 3),
        (only_group, "841000000004", "GROUP", 4),
        (only_direct, "841000000005", "DIRECT", 2),
    ] {
        sqlx::query(
            "INSERT INTO sims (id,account_id,phone_number,product_code,status,created_at)
            VALUES ($1,$2,$3,$4,$5,CURRENT_DATE)",
        )
        .bind(id)
        .bind(f.account)
        .bind(phone)
        .bind(product)
        .bind(status)
        .execute(&f.db)
        .await
        .unwrap();
    }
    let group = f
        .call(
            Method::POST,
            "/groups",
            Some(json!({"name":"Overview group","simIds":[f.ours[0],only_group]})),
            StatusCode::CREATED,
        )
        .await;
    let group_id = Uuid::parse_str(group["id"].as_str().unwrap()).unwrap();
    for (tenant, sim, group, product, status) in [
        (f.account, Some(f.ours[0]), Some(group_id), Some("TEST"), 1),
        (f.account, None, None, Some("TEST"), 1),
        (f.account, Some(only_direct), None, None, 1),
        (f.account, Some(f.ours[1]), None, Some("EXCLUDED"), 2),
        (f.other, None, None, Some("EXCLUDED"), 1),
    ] {
        sqlx::query(
            "INSERT INTO alert_configs
            (id,account_id,label,threshold_mb,sim_id,group_id,product_code,status)
            VALUES ($1,$2,'Overview test',999999,$3,$4,$5,$6)",
        )
        .bind(Uuid::new_v4())
        .bind(tenant)
        .bind(sim)
        .bind(group)
        .bind(product)
        .bind(status)
        .execute(&f.db)
        .await
        .unwrap();
    }

    let overview = f
        .call(Method::GET, "/statistics/overview", None, StatusCode::OK)
        .await;
    assert_eq!(
        overview,
        json!({"totalSims":5,"newSims":1,"needConfirmationSims":2,"confirmedSims":1,"simsWithAlert":4})
    );

    sqlx::query("DELETE FROM sims WHERE account_id = $1")
        .bind(f.account)
        .execute(&f.db)
        .await
        .unwrap();
    let empty = f
        .call(Method::GET, "/statistics/overview", None, StatusCode::OK)
        .await;
    assert_eq!(
        empty,
        json!({"totalSims":0,"newSims":0,"needConfirmationSims":0,"confirmedSims":0,"simsWithAlert":0})
    );
    f.cleanup().await;
}
