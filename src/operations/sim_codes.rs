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
    routing::get,
};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/sim-codes", get(list).post(create))
        .route("/sim-codes/{id}", get(detail).patch(update).delete(remove))
        .route("/sim-codes/{id}/sims", get(sim_ids))
        .route("/sim-codes/{id}/sims-detail", get(sim_details))
}

const SIM_COUNT: &str =
    "(SELECT count(*) FROM sims s WHERE s.account_id = c.account_id AND s.sim_code_id = c.code)";

fn view_with_count() -> String {
    let fields = views::sim_code("c");
    format!("{fields} || jsonb_build_object('_count', jsonb_build_object('sims', {SIM_COUNT}))")
}

fn missing_code(id: &str) -> ApiError {
    ApiError::not_found(format!("SimCode {id} không tồn tại"))
}

fn check_duplicate(error: sqlx::Error, code: &str) -> ApiError {
    if error
        .as_database_error()
        .is_some_and(|error| error.is_unique_violation())
    {
        ApiError::conflict(format!("Mã SIM \"{code}\" đã tồn tại"))
    } else {
        error.into()
    }
}

async fn list(
    State(state): State<AppState>,
    account: Account,
    query: Params,
) -> ApiResult<Json<Value>> {
    let page = Page::parse(&query, 50, None)?;
    let mut matched = common::matched("sim_codes", "c", account.id);
    if let Some(search) = common::query_string(&query, "search")?.filter(|value| !value.is_empty())
    {
        matched
            .push(" AND c.code ILIKE ")
            .push_bind(common::like(search));
    }
    let (field, direction) = common::single_sort(
        common::query_string(&query, "sort")?.unwrap_or_default(),
        "code",
    );
    let order = match field {
        "simCount" => SIM_COUNT,
        "createdAt" => "c.created_at",
        _ => "c.code",
    };
    common::paginate(
        &state.db,
        matched,
        &view_with_count(),
        "c",
        &format!("{order} {direction}, c.id ASC"),
        page,
        true,
    )
    .await
}

async fn detail(
    State(state): State<AppState>,
    account: Account,
    Path(raw_id): Path<String>,
) -> ApiResult<Json<Value>> {
    let projection = view_with_count();
    let sql = format!("SELECT {projection} FROM sim_codes c WHERE c.account_id = $1 AND c.id = $2");
    let value = sqlx::query_scalar(&sql)
        .bind(account.id)
        .bind(common::path_uuid(&raw_id)?)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| missing_code(&raw_id))?;
    Ok(Json(value))
}

async fn sim_ids(
    State(state): State<AppState>,
    account: Account,
    Path(raw_id): Path<String>,
) -> ApiResult<Json<Value>> {
    let ids = sqlx::query_scalar::<_, Vec<Uuid>>("SELECT ARRAY(SELECT s.id FROM sims s WHERE s.account_id = c.account_id AND s.sim_code_id = c.code ORDER BY s.id)
        FROM sim_codes c WHERE c.account_id = $1 AND c.id = $2")
        .bind(account.id).bind(common::path_uuid(&raw_id)?).fetch_optional(&state.db).await?.ok_or_else(|| missing_code(&raw_id))?;
    Ok(Json(json!({ "data": ids })))
}

async fn sim_details(
    State(state): State<AppState>,
    account: Account,
    Path(raw_id): Path<String>,
    query: Params,
) -> ApiResult<Json<Value>> {
    let code = sqlx::query_scalar::<_, String>(
        "SELECT c.code FROM sim_codes c WHERE c.account_id = $1 AND c.id = $2",
    )
    .bind(account.id)
    .bind(common::path_uuid(&raw_id)?)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| missing_code(&raw_id))?;
    let page = Page::parse(&query, 20, None)?;
    let mut matched = common::matched("sims", "s", account.id);
    matched.push(" AND s.sim_code_id = ").push_bind(code);
    let (field, direction) = common::single_sort(
        common::query_string(&query, "sort")?.unwrap_or_default(),
        "phoneNumber",
    );
    let order = match field {
        "usedMB" => "s.used_mb",
        "status" => "s.status",
        "firstUsedAt" => "s.first_used_at",
        _ => "s.phone_number",
    };
    let projection = views::object(
        "s",
        &[
            ("id", "id"),
            ("phoneNumber", "phone_number"),
            ("usedMB", "used_mb"),
            ("status", "status"),
            ("ratingPlanName", "rating_plan_name"),
        ],
        &[("firstUsedAt", "first_used_at")],
    );
    common::paginate(
        &state.db,
        matched,
        &projection,
        "s",
        &format!("{order} {direction}, s.id ASC"),
        page,
        true,
    )
    .await
}

async fn create(
    State(state): State<AppState>,
    account: Account,
    body: Body,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let code = body.required_string("code", Some(50))?;
    if code.is_empty() {
        return Err(ApiError::bad("code should not be empty"));
    }
    let description = body.string("description", None)?;
    let ids = body.uuids("simIds")?;
    let sql = format!(
        "INSERT INTO sim_codes AS c(id, account_id, code, description) VALUES ($1, $2, $3, $4) RETURNING {}",
        views::sim_code("c")
    );
    let mut transaction = state.db.begin().await?;
    let result = sqlx::query_scalar(&sql)
        .bind(Uuid::new_v4())
        .bind(account.id)
        .bind(code)
        .bind(description)
        .fetch_one(&mut *transaction)
        .await
        .map_err(|error| check_duplicate(error, code))?;
    if !ids.is_empty() {
        sqlx::query("UPDATE sims SET sim_code_id = $2 WHERE account_id = $1 AND id = ANY($3)")
            .bind(account.id)
            .bind(code)
            .bind(&ids)
            .execute(&mut *transaction)
            .await?;
    }
    transaction.commit().await?;
    Ok((StatusCode::CREATED, Json(result)))
}

async fn lock_code(
    connection: &mut PgConnection,
    account: Uuid,
    id: Uuid,
    raw_id: &str,
) -> ApiResult<String> {
    sqlx::query_scalar(
        "SELECT c.code FROM sim_codes c WHERE c.account_id = $1 AND c.id = $2 FOR UPDATE",
    )
    .bind(account)
    .bind(id)
    .fetch_optional(connection)
    .await?
    .ok_or_else(|| missing_code(raw_id))
}

async fn update(
    State(state): State<AppState>,
    account: Account,
    Path(raw_id): Path<String>,
    body: Body,
) -> ApiResult<Json<Value>> {
    let id = common::path_uuid(&raw_id)?;
    let renamed = body
        .string("code", Some(50))?
        .filter(|code| !code.is_empty());
    let description = body.string("description", None)?;
    let ids = if body.has("simIds") {
        let ids = body.required_strings("simIds")?;
        Some(
            ids.iter()
                .map(|id| common::uuid_v4(id, "simIds"))
                .collect::<ApiResult<Vec<_>>>()?,
        )
    } else {
        None
    };
    let mut transaction = state.db.begin().await?;
    let original = lock_code(&mut transaction, account.id, id, &raw_id).await?;
    let code = renamed.unwrap_or(&original);
    let sql = format!("UPDATE sim_codes c SET code = $3, description = CASE WHEN $4 THEN $5 ELSE c.description END
        WHERE c.account_id = $1 AND c.id = $2 RETURNING {}", views::sim_code("c"));
    let result = sqlx::query_scalar(&sql)
        .bind(account.id)
        .bind(id)
        .bind(code)
        .bind(body.has("description"))
        .bind(description)
        .fetch_one(&mut *transaction)
        .await
        .map_err(|error| check_duplicate(error, code))?;
    if let Some(ids) = ids {
        // The composite FK cascades code renames. Replace membership using the current code.
        sqlx::query(
            "UPDATE sims SET sim_code_id = CASE WHEN id = ANY($3) THEN $2 ELSE NULL END
            WHERE account_id = $1 AND (sim_code_id = $2 OR id = ANY($3))",
        )
        .bind(account.id)
        .bind(code)
        .bind(&ids)
        .execute(&mut *transaction)
        .await?;
    }
    transaction.commit().await?;
    Ok(Json(result))
}

async fn remove(
    State(state): State<AppState>,
    account: Account,
    Path(raw_id): Path<String>,
) -> ApiResult<StatusCode> {
    let id = common::path_uuid(&raw_id)?;
    let mut transaction = state.db.begin().await?;
    let code = lock_code(&mut transaction, account.id, id, &raw_id).await?;
    sqlx::query("UPDATE sims SET sim_code_id = NULL WHERE account_id = $1 AND sim_code_id = $2")
        .bind(account.id)
        .bind(&code)
        .execute(&mut *transaction)
        .await?;
    sqlx::query("DELETE FROM sim_codes WHERE account_id = $1 AND id = $2")
        .bind(account.id)
        .bind(id)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
