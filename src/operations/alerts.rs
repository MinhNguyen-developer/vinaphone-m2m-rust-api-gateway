use super::{
    common::{self, Body, Page},
    views,
};
use crate::{
    AppState,
    auth::Account,
    error::{ApiError, ApiResult},
    query::Params,
};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, patch, post},
};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder};
use std::collections::HashSet;
use uuid::Uuid;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/alerts", get(list).post(create))
        .route("/alerts/{id}", patch(update).delete(remove))
        .route("/alerts/{id}/toggle-active", patch(toggle))
        .route("/alerts/bulk-check-status", post(bulk_check_status))
        .route("/alerts/triggered", get(triggered))
        .route("/alerts/triggered/bulk-check", post(bulk_check))
        .route(
            "/alerts/triggered/{simId}/{alertId}/check",
            patch(update_check),
        )
}

fn missing_alert(id: &str) -> ApiError {
    ApiError::not_found(format!("AlertConfig {id} không tồn tại"))
}

fn alert_targets(error: sqlx::Error) -> ApiError {
    let constraint = error
        .as_database_error()
        .and_then(|error| error.constraint());
    match constraint {
        Some("alert_configs_account_id_sim_id_fkey") => ApiError::bad("SIM không tồn tại"),
        Some("alert_configs_account_id_group_id_fkey") => ApiError::bad("Nhóm không tồn tại"),
        _ => error.into(),
    }
}

fn status_value(status: Option<i32>) -> ApiResult<Option<i32>> {
    if status.is_some_and(|status| !(1..=2).contains(&status)) {
        return Err(ApiError::bad("status must be 1 or 2"));
    }
    Ok(status)
}

async fn list(
    State(state): State<AppState>,
    account: Account,
    query: Params,
) -> ApiResult<Json<Value>> {
    let page = Page::parse(&query, 20, None)?;
    let mut matched = common::matched("alert_configs", "a", account.id);
    if let Some(label) = common::query_string(&query, "label")?.filter(|value| !value.is_empty()) {
        matched
            .push(" AND a.label ILIKE ")
            .push_bind(common::like(label));
    }
    if let Some(status) = status_value(common::query_int(&query, "status")?)? {
        matched.push(" AND a.status = ").push_bind(status);
    }
    let projection = views::alert("a", false);
    common::paginate(
        &state.db,
        matched,
        &projection,
        "a",
        "a.created_at DESC, a.id ASC",
        page,
        false,
    )
    .await
}

async fn create(
    State(state): State<AppState>,
    account: Account,
    body: Body,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let label = body.required_string("label", Some(200))?;
    let threshold = body
        .int("thresholdMB")?
        .filter(|value| *value >= 1)
        .ok_or_else(|| ApiError::bad("thresholdMB must be a positive integer"))?;
    let projection = views::alert("a", true);
    let sql = format!("INSERT INTO alert_configs AS a (id, account_id, label, threshold_mb, sim_id, group_id, product_code, rating_plan_id, sim_code_label, status)
        VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) RETURNING {projection}");
    let result = sqlx::query_scalar(&sql)
        .bind(Uuid::new_v4())
        .bind(account.id)
        .bind(label)
        .bind(threshold)
        .bind(body.uuid("simId")?)
        .bind(body.uuid("groupId")?)
        .bind(body.string("productCode", Some(50))?)
        .bind(body.int("ratingPlanId")?)
        .bind(body.string("simCodeLabel", Some(50))?)
        .bind(status_value(body.int("status")?)?.unwrap_or(1))
        .fetch_one(&state.db)
        .await
        .map_err(alert_targets)?;
    Ok((StatusCode::CREATED, Json(result)))
}

async fn update(
    State(state): State<AppState>,
    account: Account,
    Path(raw_id): Path<String>,
    body: Body,
) -> ApiResult<Json<Value>> {
    let id = common::path_uuid(&raw_id)?;
    let label = body.string("label", Some(200))?;
    let threshold = body.int("thresholdMB")?;
    let status = status_value(body.int("status")?)?;
    if body.has("label") && label.is_none() {
        return Err(ApiError::bad("label must be a string"));
    }
    if body.has("thresholdMB") && threshold.is_none_or(|value| value < 1) {
        return Err(ApiError::bad("thresholdMB must be a positive integer"));
    }
    if body.has("status") && status.is_none() {
        return Err(ApiError::bad("status must be 1 or 2"));
    }
    let projection = views::alert("a", true);
    let sql = format!("UPDATE alert_configs a SET label = coalesce($3, a.label), threshold_mb = coalesce($4, a.threshold_mb),
        sim_id = CASE WHEN $5 THEN $6 ELSE a.sim_id END, group_id = CASE WHEN $7 THEN $8 ELSE a.group_id END,
        product_code = CASE WHEN $9 THEN $10 ELSE a.product_code END, rating_plan_id = CASE WHEN $11 THEN $12 ELSE a.rating_plan_id END,
        sim_code_label = CASE WHEN $13 THEN $14 ELSE a.sim_code_label END, status = coalesce($15, a.status)
        WHERE a.account_id = $1 AND a.id = $2 RETURNING {projection}");
    let result = sqlx::query_scalar(&sql)
        .bind(account.id)
        .bind(id)
        .bind(label)
        .bind(threshold)
        .bind(body.has("simId"))
        .bind(body.uuid("simId")?)
        .bind(body.has("groupId"))
        .bind(body.uuid("groupId")?)
        .bind(body.has("productCode"))
        .bind(body.string("productCode", Some(50))?)
        .bind(body.has("ratingPlanId"))
        .bind(body.int("ratingPlanId")?)
        .bind(body.has("simCodeLabel"))
        .bind(body.string("simCodeLabel", Some(50))?)
        .bind(status)
        .fetch_optional(&state.db)
        .await
        .map_err(alert_targets)?
        .ok_or_else(|| missing_alert(&raw_id))?;
    Ok(Json(result))
}

async fn remove(
    State(state): State<AppState>,
    account: Account,
    Path(raw_id): Path<String>,
) -> ApiResult<StatusCode> {
    let result = sqlx::query("DELETE FROM alert_configs WHERE account_id = $1 AND id = $2")
        .bind(account.id)
        .bind(common::path_uuid(&raw_id)?)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(missing_alert(&raw_id));
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn toggle(
    State(state): State<AppState>,
    account: Account,
    Path(raw_id): Path<String>,
) -> ApiResult<Json<Value>> {
    let projection = views::alert("a", true);
    let sql = format!(
        "UPDATE alert_configs a SET status = CASE WHEN a.status = 1 THEN 2 ELSE 1 END
        WHERE a.account_id = $1 AND a.id = $2 RETURNING {projection}"
    );
    let result = sqlx::query_scalar(&sql)
        .bind(account.id)
        .bind(common::path_uuid(&raw_id)?)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| missing_alert(&raw_id))?;
    Ok(Json(result))
}

async fn bulk_check_status(
    State(state): State<AppState>,
    account: Account,
    body: Body,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let values = body.required_strings("ids")?;
    if values.is_empty() {
        return Err(ApiError::bad("ids should not be empty"));
    }
    let ids: Vec<_> = values
        .iter()
        .map(|value| common::path_uuid(value))
        .collect::<ApiResult<_>>()?;
    let result = sqlx::query(
        "UPDATE alert_configs SET status = 2 WHERE account_id = $1 AND id = ANY($2) AND status = 1",
    )
    .bind(account.id)
    .bind(&ids)
    .execute(&state.db)
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "checked": result.rows_affected(), "requested": ids.len() })),
    ))
}

#[derive(Default)]
struct TriggerFilter<'a> {
    sim_ids: Option<&'a [Uuid]>,
    alert_label: Option<&'a str>,
    group: Option<Uuid>,
    sim_code: Option<&'a str>,
}

fn trigger_candidates<'a>(
    query: &mut QueryBuilder<'a, Postgres>,
    account: Uuid,
    filter: &TriggerFilter<'a>,
) {
    query
        .push(
            " FROM sims s JOIN alert_configs a ON a.account_id = s.account_id AND a.status = 1
        WHERE s.account_id = ",
        )
        .push_bind(account)
        .push(
            " AND s.used_mb >= a.threshold_mb
        AND (a.sim_id IS NULL OR a.sim_id = s.id)
        AND (nullif(a.product_code, '') IS NULL OR a.product_code = s.product_code)
        AND (nullif(a.rating_plan_id, 0) IS NULL OR a.rating_plan_id = s.rating_plan_id)
        AND (nullif(a.sim_code_label, '') IS NULL OR a.sim_code_label = s.sim_code_id)
        AND (a.group_id IS NULL OR EXISTS (SELECT 1 FROM sim_groups sg
            WHERE sg.account_id = s.account_id AND sg.sim_id = s.id AND sg.group_id = a.group_id))",
        );
    if let Some(ids) = filter.sim_ids {
        query.push(" AND s.id = ANY(").push_bind(ids).push(")");
    }
    if let Some(label) = filter.alert_label {
        query
            .push(" AND a.label ILIKE ")
            .push_bind(common::like(label));
    }
    if let Some(id) = filter.group {
        query.push(" AND EXISTS (SELECT 1 FROM sim_groups sg WHERE sg.account_id = s.account_id AND sg.sim_id = s.id AND sg.group_id = ")
            .push_bind(id).push(")");
    }
    if let Some(code) = filter.sim_code {
        query.push(" AND s.sim_code_id = ").push_bind(code);
    }
}

async fn refresh_triggers(
    connection: &mut PgConnection,
    account: Uuid,
    filter: &TriggerFilter<'_>,
) -> ApiResult<u64> {
    let mut query = QueryBuilder::new(
        "WITH candidates AS MATERIALIZED (SELECT s.account_id, s.id AS sim_id, a.id AS alert_id",
    );
    trigger_candidates(&mut query, account, filter);
    // Inserts fill missing pairs. The update handles only unchecked legacy rows without a trigger timestamp.
    query.push("), created AS (INSERT INTO alert_checks(id, account_id, sim_id, alert_id, triggered_at)
        SELECT gen_random_uuid(), t.account_id, t.sim_id, t.alert_id, statement_timestamp() AT TIME ZONE 'UTC' FROM candidates t
        ON CONFLICT (account_id, sim_id, alert_id) DO NOTHING RETURNING id),
        backfilled AS (UPDATE alert_checks c SET triggered_at = statement_timestamp() AT TIME ZONE 'UTC' FROM candidates t
        WHERE c.account_id = t.account_id AND c.sim_id = t.sim_id AND c.alert_id = t.alert_id AND NOT c.checked AND c.triggered_at IS NULL RETURNING c.id)
        SELECT count(*) FROM created");
    let created = query
        .build_query_scalar::<i64>()
        .fetch_one(connection)
        .await?;
    Ok(created as u64)
}

/// Reconcile newly synced SIM usage with active alerts for the same account.
pub async fn sync_triggered_alerts_by_sim_ids(
    db: &PgPool,
    account: Uuid,
    sim_ids: &[Uuid],
) -> ApiResult<u64> {
    if sim_ids.is_empty() {
        return Ok(0);
    }
    let mut connection = db.acquire().await?;
    refresh_triggers(
        &mut connection,
        account,
        &TriggerFilter {
            sim_ids: Some(sim_ids),
            ..TriggerFilter::default()
        },
    )
    .await
}

async fn triggered(
    State(state): State<AppState>,
    account: Account,
    query: Params,
) -> ApiResult<Json<Value>> {
    let filter = TriggerFilter {
        group: common::query_string(&query, "groupId")?
            .map(|id| common::uuid_v4(id, "groupId"))
            .transpose()?,
        sim_code: common::query_string(&query, "simCodeLabel")?.filter(|value| !value.is_empty()),
        alert_label: common::query_string(&query, "alertLabel")?.filter(|value| !value.is_empty()),
        sim_ids: None,
    };
    let mut transaction = state.db.begin().await?;
    refresh_triggers(&mut transaction, account.id, &filter).await?;
    let sim = views::raw_sim("s");
    let groups = views::sim_groups("s", true);
    let code = views::sim_code_for_sim("s");
    let alert = views::alert("a", true);
    let triggered_at = views::utc_timestamp("c.triggered_at");
    let mut query_builder = QueryBuilder::new(format!(
        "WITH candidates AS (SELECT s.*, a.id AS selected_alert_id, {alert} AS alert"
    ));
    trigger_candidates(&mut query_builder, account.id, &filter);
    query_builder.push(format!(") SELECT jsonb_build_object('sim', {sim} || jsonb_build_object('simGroups', {groups}, 'simCode', {code}),
        'alert', s.alert, 'checked', false, 'triggeredAt', {triggered_at}) FROM candidates s
        JOIN alert_checks c ON c.account_id = s.account_id AND c.sim_id = s.id AND c.alert_id = s.selected_alert_id
        WHERE NOT c.checked ORDER BY "));
    let mut sort = common::query_string(&query, "sort")?
        .unwrap_or_default()
        .split(':');
    if sort.next() == Some("usedMB") {
        let direction = if sort.next() == Some("asc") {
            "ASC"
        } else {
            "DESC"
        };
        query_builder.push("s.used_mb ").push(direction).push(", ");
    }
    query_builder.push("s.selected_alert_id ASC, s.id ASC");
    let rows = query_builder
        .build_query_scalar::<Value>()
        .fetch_all(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(Json(json!({ "total": rows.len(), "data": rows })))
}

async fn bulk_check(
    State(state): State<AppState>,
    account: Account,
    body: Body,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let phone_numbers: Vec<_> = body
        .required_strings("phoneNumbers")?
        .into_iter()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .collect();
    // The bulk endpoint keeps its legacy OR matching across direct, group, product and plan scopes.
    let sql = "WITH found AS MATERIALIZED (SELECT s.* FROM sims s WHERE s.account_id = $1 AND s.phone_number = ANY($2)),
        candidates AS MATERIALIZED (SELECT s.account_id, s.id AS sim_id, s.phone_number, s.used_mb, a.id AS alert_id, a.label, a.threshold_mb,
            ARRAY(SELECT g.name FROM sim_groups sg JOIN groups g ON g.account_id = sg.account_id AND g.id = sg.group_id
                WHERE sg.account_id = s.account_id AND sg.sim_id = s.id AND g.name <> '' ORDER BY g.id) AS group_names
            FROM found s JOIN alert_configs a ON a.account_id = s.account_id AND a.status = 1
            WHERE s.used_mb >= a.threshold_mb AND (
                (a.sim_id IS NULL AND a.group_id IS NULL AND nullif(a.product_code, '') IS NULL AND nullif(a.rating_plan_id, 0) IS NULL)
                OR a.sim_id = s.id OR nullif(a.product_code, '') = s.product_code OR nullif(a.rating_plan_id, 0) = s.rating_plan_id
                OR EXISTS (SELECT 1 FROM sim_groups sg WHERE sg.account_id = s.account_id AND sg.sim_id = s.id AND sg.group_id = a.group_id))),
        saved AS (INSERT INTO alert_checks(id, account_id, sim_id, alert_id, checked, triggered_at, checked_at, checked_by)
            SELECT gen_random_uuid(), t.account_id, t.sim_id, t.alert_id, true, statement_timestamp() AT TIME ZONE 'UTC', statement_timestamp() AT TIME ZONE 'UTC', $3
            FROM candidates t ORDER BY t.sim_id, t.alert_id
            ON CONFLICT (account_id, sim_id, alert_id) DO UPDATE SET checked = true, checked_at = excluded.checked_at, checked_by = excluded.checked_by
            RETURNING account_id, sim_id, alert_id)
        SELECT ARRAY(SELECT c.phone_number FROM found c), ARRAY(SELECT jsonb_build_object(
            'phoneNumber',t.phone_number,'usedMB',t.used_mb,'alertLabel',t.label,'thresholdMB',t.threshold_mb,'groupNames',t.group_names)
            FROM candidates t JOIN saved c ON c.account_id = t.account_id AND c.sim_id = t.sim_id AND c.alert_id = t.alert_id
            ORDER BY t.sim_id, t.alert_id)";
    let (found, results) = sqlx::query_as::<_, (Vec<String>, Vec<Value>)>(sql)
        .bind(account.id)
        .bind(&phone_numbers)
        .bind(&account.email)
        .fetch_one(&state.db)
        .await?;
    let found: HashSet<_> = found.into_iter().collect();
    let missing: Vec<_> = phone_numbers
        .into_iter()
        .filter(|phone| !found.contains(phone))
        .collect();
    Ok((
        StatusCode::CREATED,
        Json(
            json!({ "checked": results.len(), "notFound": missing.len(), "notFoundPhones": missing, "results": results }),
        ),
    ))
}

async fn update_check(
    State(state): State<AppState>,
    account: Account,
    Path((raw_sim, raw_alert)): Path<(String, String)>,
    body: Body,
) -> ApiResult<Json<Value>> {
    let sim_id = common::path_uuid(&raw_sim)?;
    let alert_id = common::path_uuid(&raw_alert)?;
    let checked = body.required_bool("checked")?;
    let mut transaction = state.db.begin().await?;
    sqlx::query_scalar::<_, Uuid>(
        "SELECT s.id FROM sims s WHERE s.account_id = $1 AND s.id = $2 FOR KEY SHARE",
    )
    .bind(account.id)
    .bind(sim_id)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or_else(|| ApiError::not_found(format!("SIM {raw_sim} không tồn tại")))?;
    sqlx::query_scalar::<_, Uuid>(
        "SELECT a.id FROM alert_configs a WHERE a.account_id = $1 AND a.id = $2 FOR KEY SHARE",
    )
    .bind(account.id)
    .bind(alert_id)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or_else(|| missing_alert(&raw_alert))?;
    let projection = views::alert_check("c");
    let sql = format!("INSERT INTO alert_checks AS c(id, account_id, sim_id, alert_id, checked, triggered_at, checked_at, checked_by)
        VALUES ($1,$2,$3,$4,$5,statement_timestamp() AT TIME ZONE 'UTC',
            CASE WHEN $5 THEN statement_timestamp() AT TIME ZONE 'UTC' ELSE NULL END, $6)
        ON CONFLICT (account_id, sim_id, alert_id) DO UPDATE SET checked = excluded.checked,
            checked_at = excluded.checked_at, checked_by = excluded.checked_by RETURNING {projection}");
    let result = sqlx::query_scalar(&sql)
        .bind(Uuid::new_v4())
        .bind(account.id)
        .bind(sim_id)
        .bind(alert_id)
        .bind(checked)
        .bind(checked.then_some(account.email))
        .fetch_one(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(Json(result))
}
