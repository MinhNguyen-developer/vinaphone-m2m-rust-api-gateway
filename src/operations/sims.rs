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
use chrono::Duration;
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

const ACTIVE: i32 = 2;
const CONFIRMED: i32 = 3;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/sims", get(list))
        .route("/sims/all", get(all_sims))
        .route("/sims/group/rating-plans", get(group_by_plan))
        .route("/sims/group-members/{groupId}", get(sog_members))
        .route("/sims/{id}", get(detail).patch(patch_sim))
        .route("/sims/{id}/status", patch(update_status))
        .route("/sims/batch-update-status", patch(batch_status))
        .route("/sims/bulk-cancel", post(bulk_cancel))
        .route("/sims/bulk-reset", post(bulk_reset))
        .route("/sims/bulk-lock", post(bulk_lock))
        .route("/sims/bulk-pending-cancel", post(bulk_pending_cancel))
        .route("/sims/bulk-pending-lock", post(bulk_pending_lock))
        .route("/sims/bulk-pending-revoke", post(bulk_pending_revoke))
        .route("/sims/{id}/note", patch(update_note))
        .route("/sims/{id}/first-used-at", patch(update_first_used_at))
}

fn missing_sim(id: &str) -> ApiError {
    ApiError::not_found(format!("SIM {id} không tồn tại"))
}

async fn list(
    State(state): State<AppState>,
    account: Account,
    query: Params,
) -> ApiResult<Json<Value>> {
    let page = Page::parse(&query, 50, None)?;
    let mut matched = common::matched("sims", "s", account.id);
    for (field, column) in [
        ("productCode", "s.product_code"),
        ("masterSimCode", "s.master_sim_code"),
        ("systemStatus", "s.system_status"),
        ("groupName", "s.group_name"),
    ] {
        if let Some(value) = common::query_string(&query, field)?.filter(|value| !value.is_empty())
        {
            matched
                .push(" AND ")
                .push(column)
                .push(" = ")
                .push_bind(value);
        }
    }
    for (field, column) in [
        ("imsi", "s.imsi"),
        ("internalImsi", "s.internal_imsi"),
        ("contractCode", "s.contract_code"),
    ] {
        if let Some(value) = common::query_string(&query, field)?.filter(|value| !value.is_empty())
        {
            matched
                .push(" AND ")
                .push(column)
                .push(" ILIKE ")
                .push_bind(common::like(value));
        }
    }
    if let Some(status) = common::query_int(&query, "status")? {
        validate_status(status)?;
        matched.push(" AND s.status = ").push_bind(status);
    }
    if let Some(status) = common::query_int(&query, "vinaphoneStatus")? {
        if !(2..=5).contains(&status) {
            return Err(ApiError::bad("vinaphoneStatus must be between 2 and 5"));
        }
        matched.push(" AND s.vinaphone_status = ").push_bind(status);
    }
    if let Some(plan) = common::query_int(&query, "ratingPlanId")?.filter(|plan| *plan != 0) {
        matched.push(" AND s.rating_plan_id = ").push_bind(plan);
    }
    if let Some(kind) = common::query_int(&query, "simType")? {
        matched.push(" AND s.sim_type = ").push_bind(kind);
    }
    if let Some(owner) = common::query_int(&query, "sogIsOwner")? {
        matched.push(" AND s.sog_is_owner = ").push_bind(owner != 0);
    }
    if let Some(search) = common::query_string(&query, "search")?.filter(|value| !value.is_empty())
    {
        let term = common::like(search);
        matched
            .push(" AND (s.phone_number ILIKE ")
            .push_bind(term.clone())
            .push(" OR s.imsi ILIKE ")
            .push_bind(term.clone())
            .push(" OR s.internal_imsi ILIKE ")
            .push_bind(term)
            .push(")");
    }
    let from = common::query_string(&query, "activeDateFrom")?.filter(|value| !value.is_empty());
    let to = common::query_string(&query, "activeDateTo")?.filter(|value| !value.is_empty());
    if let (Some(from), Some(to)) = (from, to) {
        matched
            .push(" AND s.vinaphone_activated_at >= ")
            .push_bind(common::activation_date(from)?)
            .push(" AND s.vinaphone_activated_at < ")
            .push_bind(common::activation_date(to)? + Duration::days(1));
    }
    let group_ids: Vec<_> = query
        .values("groupId")
        .chain(query.values("groupId[]"))
        .map(|id| common::uuid_v4(id, "groupId"))
        .collect::<ApiResult<_>>()?;
    if !group_ids.is_empty() {
        matched.push(" AND EXISTS (SELECT 1 FROM sim_groups sg WHERE sg.account_id = s.account_id AND sg.sim_id = s.id AND sg.group_id = ANY(")
            .push_bind(group_ids).push("))");
    }
    let code_ids: Vec<_> = query
        .values("simCode")
        .chain(query.values("simCode[]"))
        .map(common::path_uuid)
        .collect::<ApiResult<_>>()?;
    if !code_ids.is_empty() {
        matched.push(" AND EXISTS (SELECT 1 FROM sim_codes c WHERE c.account_id = s.account_id AND c.code = s.sim_code_id AND c.id = ANY(")
            .push_bind(code_ids).push("))");
    }
    let sort = common::query_string(&query, "sort")?;
    common::check_sort_shape(sort, false)?;
    let fields = [
        ("contractCode", "s.contract_code"),
        ("phoneNumber", "s.phone_number"),
        ("groupName", "s.group_name"),
        ("imsi", "s.imsi"),
        ("internalImsi", "s.internal_imsi"),
        ("ratingPlanName", "s.rating_plan_name"),
        ("usedMB", "s.used_mb"),
        ("firstUsedAt", "s.first_used_at"),
        ("vinaphoneActivatedAt", "s.vinaphone_activated_at"),
        ("vinaphoneStatus", "s.vinaphone_status"),
        ("sogIsOwner", "s.sog_is_owner"),
        ("status", "s.status"),
        ("note", "s.note"),
        ("sogMaster", "s.sog_master"),
        ("simCodeLabel", "s.sim_code_id"),
    ];
    let mut order = if sort.is_some_and(|sort| matches!(sort, "simGroups:asc" | "simGroups:desc")) {
        common::sort_parts(
            sort,
            &[(
                "simGroups",
                "(SELECT count(*) FROM sim_groups sg WHERE sg.account_id = s.account_id AND sg.sim_id = s.id)",
            )],
            &[],
        )
    } else {
        common::sort_parts(sort, &fields, &[])
    };
    if order.is_empty() {
        order.push("s.phone_number ASC".into());
    }
    order.push("s.id ASC".into());
    common::paginate(
        &state.db,
        matched,
        &views::formatted_sim("s", true),
        "s",
        &order.join(", "),
        page,
        true,
    )
    .await
}

async fn all_sims(
    State(state): State<AppState>,
    account: Account,
    query: Params,
) -> ApiResult<Json<Value>> {
    let projection = views::sim_picker("s");
    if query.get("page").is_none() && query.get("pageSize").is_none() {
        let sql = format!(
            "SELECT {projection} FROM sims s WHERE s.account_id = $1 ORDER BY s.phone_number ASC, s.id ASC"
        );
        let rows = sqlx::query_scalar::<_, Value>(&sql)
            .bind(account.id)
            .fetch_all(&state.db)
            .await?;
        return Ok(Json(json!(rows)));
    }
    let page = Page::parse(&query, 500, Some(1000))?;
    let matched = common::matched("sims", "s", account.id);
    common::paginate(
        &state.db,
        matched,
        &projection,
        "s",
        "s.phone_number ASC, s.id ASC",
        page,
        true,
    )
    .await
}

async fn get_sim(
    db: &PgPool,
    account: Uuid,
    id: Uuid,
    raw_id: &str,
    projection: &str,
) -> ApiResult<Value> {
    let sql = format!("SELECT {projection} FROM sims s WHERE s.account_id = $1 AND s.id = $2");
    sqlx::query_scalar(&sql)
        .bind(account)
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or_else(|| missing_sim(raw_id))
}

async fn detail(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    Ok(Json(
        get_sim(
            &state.db,
            account.id,
            common::path_uuid(&id)?,
            &id,
            &views::formatted_sim("s", false),
        )
        .await?,
    ))
}

async fn group_by_plan(State(state): State<AppState>, account: Account) -> ApiResult<Json<Value>> {
    let rows = sqlx::query_scalar::<_, Value>("SELECT jsonb_build_object('ratingPlanId', s.rating_plan_id, 'ratingPlanName', s.rating_plan_name,
        '_count', jsonb_build_object('_all', count(*)), '_sum', jsonb_build_object('usedMB', sum(s.used_mb)))
        FROM sims s WHERE s.account_id = $1 GROUP BY s.rating_plan_id, s.rating_plan_name ORDER BY s.rating_plan_name ASC, s.rating_plan_id ASC")
        .bind(account.id).fetch_all(&state.db).await?;
    Ok(Json(json!(rows)))
}

async fn sog_members(
    State(state): State<AppState>,
    account: Account,
    Path(group_id): Path<String>,
    query: Params,
) -> ApiResult<Json<Value>> {
    let page = Page::parse(&query, 50, Some(200))?;
    let mut matched = common::matched("sims", "s", account.id);
    matched
        .push(" AND s.sog_group_id = ")
        .push_bind(group_id)
        .push(" AND s.sog_is_owner = false");
    let mut filters = Vec::new();
    for (field, column) in [
        ("msisdn", "s.phone_number"),
        ("internalImsi", "s.internal_imsi"),
    ] {
        if let Some(value) = common::query_string(&query, field)?.filter(|value| !value.is_empty())
        {
            filters.push((column, common::like(value)));
        }
    }
    if !filters.is_empty() {
        matched.push(" AND (");
        for (index, (column, value)) in filters.into_iter().enumerate() {
            if index > 0 {
                matched.push(" OR ");
            }
            matched.push(column).push(" ILIKE ").push_bind(value);
        }
        matched.push(")");
    }
    let fields = [
        ("usedMB", "s.used_mb"),
        ("phoneNumber", "s.phone_number"),
        ("imsi", "s.imsi"),
        ("internalImsi", "s.internal_imsi"),
        ("note", "s.note"),
        ("simCodeLabel", "s.sim_code_id"),
        ("status", "s.status"),
    ];
    let mut order = common::sort_parts(common::query_string(&query, "sort")?, &fields, &[]);
    order.push("s.phone_number ASC, s.id ASC".into());
    common::paginate(
        &state.db,
        matched,
        &views::sim_sog_member("s"),
        "s",
        &order.join(", "),
        page,
        true,
    )
    .await
}

fn validate_status(status: i32) -> ApiResult<()> {
    if (1..=8).contains(&status) {
        Ok(())
    } else {
        Err(ApiError::bad("Trạng thái nội bộ không hợp lệ"))
    }
}

#[derive(Clone, Copy)]
enum StatusAction {
    Confirm,
    Reset,
    Cancel,
    Lock,
    PendingCancel,
    PendingLock,
    PendingRevoke,
}

impl StatusAction {
    fn parse(value: &str) -> ApiResult<Self> {
        match value {
            "confirm" => Ok(Self::Confirm),
            "reset" => Ok(Self::Reset),
            "cancel" => Ok(Self::Cancel),
            "lock" => Ok(Self::Lock),
            "pending_cancel" => Ok(Self::PendingCancel),
            "pending_lock" => Ok(Self::PendingLock),
            "pending_revoke" => Ok(Self::PendingRevoke),
            _ => Err(ApiError::bad("Invalid action")),
        }
    }

    fn status(self) -> i32 {
        match self {
            Self::Confirm => CONFIRMED,
            Self::Reset => 1,
            Self::Cancel => 4,
            Self::Lock => 5,
            Self::PendingCancel => 6,
            Self::PendingRevoke => 7,
            Self::PendingLock => 8,
        }
    }
}

async fn reset_sims(
    connection: &mut PgConnection,
    account: Uuid,
    ids: &[Uuid],
    phones: &[String],
    imsis: &[String],
) -> ApiResult<()> {
    // Both monthly tables and the SIM update commit in the same transaction.
    sqlx::query("DELETE FROM usage_history WHERE account_id = $1 AND sim_id = ANY($2)")
        .bind(account)
        .bind(ids)
        .execute(&mut *connection)
        .await?;
    sqlx::query("DELETE FROM monthly_data_usage u WHERE u.account_id = $1 AND (u.msisdn = ANY($2) OR EXISTS (
        SELECT 1 FROM sims s WHERE s.account_id = u.account_id AND s.phone_number = u.msisdn AND lower(s.imsi) = ANY($3)))")
        .bind(account).bind(phones).bind(imsis).execute(&mut *connection).await?;
    sqlx::query("UPDATE sims SET status = 1, used_mb = 0, first_used_at = NULL, confirmed_at = NULL, note = NULL,
        reset_date = statement_timestamp() AT TIME ZONE 'UTC' WHERE account_id = $1 AND id = ANY($2)")
        .bind(account).bind(ids).execute(connection).await?;
    Ok(())
}

async fn update_status(
    State(state): State<AppState>,
    account: Account,
    Path(raw_id): Path<String>,
    body: Body,
) -> ApiResult<Json<Value>> {
    let id = common::path_uuid(&raw_id)?;
    let action = StatusAction::parse(body.required_string("action", None)?)?;
    let mut transaction = state.db.begin().await?;
    let (current, phone) = sqlx::query_as::<_, (i32, String)>(
        "SELECT s.status, s.phone_number FROM sims s
        WHERE s.account_id = $1 AND s.id = $2 FOR UPDATE",
    )
    .bind(account.id)
    .bind(id)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or_else(|| missing_sim(&raw_id))?;
    let projection = views::raw_sim("s");
    let result = if matches!(action, StatusAction::Reset) {
        reset_sims(&mut transaction, account.id, &[id], &[phone], &[]).await?;
        let sql = format!("SELECT {projection} FROM sims s WHERE s.account_id = $1 AND s.id = $2");
        sqlx::query_scalar(&sql)
            .bind(account.id)
            .bind(id)
            .fetch_one(&mut *transaction)
            .await?
    } else {
        if matches!(action, StatusAction::Confirm) && current != ACTIVE {
            return Err(ApiError::bad(
                "Chỉ có thể xác nhận SIM đang ở trạng thái \"Chờ xác nhận\"",
            ));
        }
        let sql = format!("UPDATE sims s SET status = $3, confirmed_at = CASE WHEN $3 = 3 THEN statement_timestamp() AT TIME ZONE 'UTC' ELSE s.confirmed_at END
            WHERE s.account_id = $1 AND s.id = $2 RETURNING {projection}");
        sqlx::query_scalar(&sql)
            .bind(account.id)
            .bind(id)
            .bind(action.status())
            .fetch_one(&mut *transaction)
            .await?
    };
    transaction.commit().await?;
    Ok(Json(result))
}

async fn batch_status(
    State(state): State<AppState>,
    account: Account,
    body: Body,
) -> ApiResult<Json<Value>> {
    let status = body
        .int("status")?
        .ok_or_else(|| ApiError::bad("status must be an integer"))?;
    validate_status(status)?;
    let values = body.required_strings("ids")?;
    let ids: Vec<_> = values
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(common::path_uuid)
        .collect::<ApiResult<_>>()?;
    if ids.is_empty() {
        return Err(ApiError::bad("Danh sách SIM không được rỗng"));
    }
    let result = sqlx::query("UPDATE sims SET status = $3, confirmed_at = CASE WHEN $3 = 3 THEN statement_timestamp() AT TIME ZONE 'UTC' ELSE confirmed_at END
        WHERE account_id = $1 AND id = ANY($2)")
        .bind(account.id).bind(&ids).bind(status).execute(&state.db).await?;
    Ok(Json(json!({ "count": result.rows_affected() })))
}

async fn bulk_status(
    state: AppState,
    account: Account,
    body: Body,
    action: StatusAction,
    response_key: &str,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let mut identifiers = body.bulk_identifiers("numbers")?;
    identifiers.extend(body.bulk_identifiers("imsis")?);
    if identifiers.is_empty() {
        return Err(ApiError::bad(
            "Danh sách số điện thoại/IMSI nội bộ không được rỗng",
        ));
    }
    let requested = identifiers.len() as u64;
    let lower: Vec<_> = identifiers
        .iter()
        .map(|value| value.to_lowercase())
        .collect();
    let changed = if matches!(action, StatusAction::Reset) {
        let mut transaction = state.db.begin().await?;
        let rows = sqlx::query_as::<_, (Uuid, String, Option<String>)>("SELECT s.id, s.phone_number, s.imsi FROM sims s
            WHERE s.account_id = $1 AND (s.phone_number = ANY($2) OR lower(s.internal_imsi) = ANY($3)) ORDER BY s.id FOR UPDATE")
            .bind(account.id).bind(&identifiers).bind(&lower).fetch_all(&mut *transaction).await?;
        if !rows.is_empty() {
            let ids: Vec<_> = rows.iter().map(|row| row.0).collect();
            let phones: Vec<_> = rows.iter().map(|row| row.1.clone()).collect();
            let imsis: Vec<_> = rows
                .iter()
                .filter_map(|row| row.2.as_ref())
                .map(|value| value.to_lowercase())
                .collect();
            reset_sims(&mut transaction, account.id, &ids, &phones, &imsis).await?;
        }
        transaction.commit().await?;
        rows.len() as u64
    } else {
        sqlx::query("UPDATE sims SET status = $4 WHERE account_id = $1 AND (phone_number = ANY($2) OR lower(internal_imsi) = ANY($3))")
            .bind(account.id).bind(&identifiers).bind(&lower).bind(action.status()).execute(&state.db).await?.rows_affected()
    };
    Ok((
        StatusCode::CREATED,
        Json(json!({ (response_key): changed, "requested": requested,
        "notFound": requested.saturating_sub(changed) })),
    ))
}

async fn bulk_cancel(
    State(state): State<AppState>,
    account: Account,
    body: Body,
) -> ApiResult<(StatusCode, Json<Value>)> {
    bulk_status(state, account, body, StatusAction::Cancel, "cancelled").await
}
async fn bulk_reset(
    State(state): State<AppState>,
    account: Account,
    body: Body,
) -> ApiResult<(StatusCode, Json<Value>)> {
    bulk_status(state, account, body, StatusAction::Reset, "reset").await
}
async fn bulk_lock(
    State(state): State<AppState>,
    account: Account,
    body: Body,
) -> ApiResult<(StatusCode, Json<Value>)> {
    bulk_status(state, account, body, StatusAction::Lock, "locked").await
}
async fn bulk_pending_cancel(
    State(state): State<AppState>,
    account: Account,
    body: Body,
) -> ApiResult<(StatusCode, Json<Value>)> {
    bulk_status(
        state,
        account,
        body,
        StatusAction::PendingCancel,
        "pendingCancelled",
    )
    .await
}
async fn bulk_pending_lock(
    State(state): State<AppState>,
    account: Account,
    body: Body,
) -> ApiResult<(StatusCode, Json<Value>)> {
    bulk_status(
        state,
        account,
        body,
        StatusAction::PendingLock,
        "pendingLocked",
    )
    .await
}
async fn bulk_pending_revoke(
    State(state): State<AppState>,
    account: Account,
    body: Body,
) -> ApiResult<(StatusCode, Json<Value>)> {
    bulk_status(
        state,
        account,
        body,
        StatusAction::PendingRevoke,
        "pendingRevoked",
    )
    .await
}

async fn update_note(
    State(state): State<AppState>,
    account: Account,
    Path(raw_id): Path<String>,
    body: Body,
) -> ApiResult<Json<Value>> {
    let id = common::path_uuid(&raw_id)?;
    let note = body.string("note", Some(500))?;
    let projection = views::raw_sim("s");
    let sql = format!(
        "UPDATE sims s SET note = $3 WHERE s.account_id = $1 AND s.id = $2 RETURNING {projection}"
    );
    let value = sqlx::query_scalar(&sql)
        .bind(account.id)
        .bind(id)
        .bind(note)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| missing_sim(&raw_id))?;
    Ok(Json(value))
}

async fn update_first_used_at(
    State(state): State<AppState>,
    account: Account,
    Path(raw_id): Path<String>,
    body: Body,
) -> ApiResult<Json<Value>> {
    let id = common::path_uuid(&raw_id)?;
    let first = common::first_used_at(body.required_string("firstUsedAt", None)?, true)?;
    let projection = views::raw_sim("s");
    let sql = format!(
        "UPDATE sims s SET first_used_at = $3 WHERE s.account_id = $1 AND s.id = $2 RETURNING {projection}"
    );
    let value = sqlx::query_scalar(&sql)
        .bind(account.id)
        .bind(id)
        .bind(first)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| missing_sim(&raw_id))?;
    Ok(Json(value))
}

async fn patch_sim(
    State(state): State<AppState>,
    account: Account,
    Path(raw_id): Path<String>,
    body: Body,
) -> ApiResult<Json<Value>> {
    let id = common::path_uuid(&raw_id)?;
    let status = body.int("status")?;
    let used = body.number("usedMB")?;
    if body.has("usedMB")
        && used.is_none_or(|value| {
            value < 0.0
                || value
                    .to_string()
                    .split_once('.')
                    .is_some_and(|(_, decimal)| decimal.len() > 2)
        })
    {
        return Err(ApiError::bad(
            "usedMB must be nonnegative with at most two decimal places",
        ));
    }
    if body.has("status") && status.is_none() {
        return Err(ApiError::bad("status must be an integer"));
    }
    let note = body.string("note", None)?;
    let code = body.string("simCodeLabel", Some(50))?;
    let first = body
        .string("firstUsedAt", None)?
        .map(|value| common::first_used_at(value, false))
        .transpose()?;
    let projection = views::raw_sim("s");
    if !["status", "usedMB", "note", "simCodeLabel", "firstUsedAt"]
        .iter()
        .any(|field| body.has(field))
    {
        return Ok(Json(
            get_sim(&state.db, account.id, id, &raw_id, &projection).await?,
        ));
    }
    let sql = format!(
        "UPDATE sims s SET status = coalesce($3, s.status), used_mb = coalesce($4, s.used_mb),
        note = CASE WHEN $5 THEN $6 ELSE s.note END,
        sim_code_id = CASE WHEN $7 THEN $8 ELSE s.sim_code_id END,
        first_used_at = CASE WHEN $9 THEN $10 ELSE s.first_used_at END
        WHERE s.account_id = $1 AND s.id = $2 RETURNING {projection}"
    );
    let value = sqlx::query_scalar(&sql)
        .bind(account.id)
        .bind(id)
        .bind(status)
        .bind(used)
        .bind(body.has("note"))
        .bind(note)
        .bind(body.has("simCodeLabel"))
        .bind(code)
        .bind(body.has("firstUsedAt"))
        .bind(first)
        .fetch_optional(&state.db)
        .await
        .map_err(|error| {
            if error
                .as_database_error()
                .is_some_and(|error| error.constraint() == Some("sims_account_id_sim_code_id_fkey"))
            {
                ApiError::bad("Mã SIM không tồn tại")
            } else {
                error.into()
            }
        })?
        .ok_or_else(|| missing_sim(&raw_id))?;
    Ok(Json(value))
}
