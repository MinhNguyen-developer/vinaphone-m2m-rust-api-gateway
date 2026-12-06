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
    routing::{get, patch},
};
use serde_json::{Value, json};
use sqlx::PgConnection;
use std::collections::HashSet;
use uuid::Uuid;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/groups", get(list).post(create))
        .route("/groups/all", get(all_groups))
        .route("/groups/{id}/sims", get(sim_ids))
        .route("/groups/{id}", patch(update).delete(remove))
}

async fn list(
    State(state): State<AppState>,
    account: Account,
    query: Params,
) -> ApiResult<Json<Value>> {
    let page = Page::parse(&query, 50, Some(200))?;
    let mut matched = common::matched("groups", "g", account.id);
    if let Some(search) = common::query_string(&query, "search")?.filter(|value| !value.is_empty())
    {
        matched
            .push(" AND g.name ILIKE ")
            .push_bind(common::like(search));
    }
    let (field, direction) = common::single_sort(
        common::query_string(&query, "sort")?.unwrap_or_default(),
        "",
    );
    let order = match field {
        "name" => format!("g.name {direction}, g.id ASC"),
        "createdAt" => format!("g.created_at {direction}, g.id ASC"),
        "totalUsedMB" => format!("totals.total_used {direction}, g.id ASC"),
        _ => "g.created_at DESC, g.id ASC".into(),
    };
    let created = views::utc_timestamp("g.created_at");
    let projection = format!(
        "jsonb_build_object('id', g.id, 'name',g.name, 'description', coalesce(g.description, ''),
        'createdAt', {created}, 'simCount', totals.sim_count, 'totalUsedMB', totals.total_used)"
    );
    common::paginate(&state.db, matched, &projection,
        "g CROSS JOIN LATERAL (SELECT count(*) AS sim_count, coalesce(sum(s.used_mb), 0) AS total_used
            FROM sim_groups sg JOIN sims s ON s.account_id = sg.account_id AND s.id = sg.sim_id
            WHERE sg.account_id = g.account_id AND sg.group_id = g.id) totals",
        &order, page, true).await
}

async fn all_groups(State(state): State<AppState>, account: Account) -> ApiResult<Json<Value>> {
    let projection = views::group("g");
    let sql = format!("SELECT {projection} FROM groups g WHERE g.account_id = $1 ORDER BY g.id");
    let data = sqlx::query_scalar::<_, Value>(&sql)
        .bind(account.id)
        .fetch_all(&state.db)
        .await?;
    Ok(Json(json!({ "data": data })))
}

fn missing_group(id: &str) -> ApiError {
    ApiError::not_found(format!("Nhóm {id} không tồn tại"))
}

async fn sim_ids(
    State(state): State<AppState>,
    account: Account,
    Path(raw_id): Path<String>,
) -> ApiResult<Json<Value>> {
    let data = sqlx::query_scalar::<_, Vec<Uuid>>(
        "SELECT ARRAY(SELECT sg.sim_id FROM sim_groups sg
        WHERE sg.account_id = g.account_id AND sg.group_id = g.id ORDER BY sg.sim_id)
        FROM groups g WHERE g.account_id = $1 AND g.id = $2",
    )
    .bind(account.id)
    .bind(common::path_uuid(&raw_id)?)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| missing_group(&raw_id))?;
    Ok(Json(json!({ "data": data })))
}

async fn resolve_members(
    connection: &mut PgConnection,
    account: Uuid,
    body: &Body,
) -> ApiResult<Vec<Uuid>> {
    let requested = body.uuids("simIds")?;
    let mut seen = HashSet::new();
    let mut ids: Vec<_> = requested
        .into_iter()
        .filter(|id| seen.insert(*id))
        .collect();
    if !ids.is_empty() {
        let existing: HashSet<_> = sqlx::query_scalar::<_, Uuid>(
            "SELECT s.id FROM sims s WHERE s.account_id = $1 AND s.id = ANY($2) FOR KEY SHARE",
        )
        .bind(account)
        .bind(&ids)
        .fetch_all(&mut *connection)
        .await?
        .into_iter()
        .collect();
        let missing: Vec<_> = ids
            .iter()
            .filter(|id| !existing.contains(id))
            .map(Uuid::to_string)
            .collect();
        if !missing.is_empty() {
            return Err(ApiError::bad(format!(
                "Không tìm thấy SIM theo ID: {}",
                missing.join(", ")
            )));
        }
    }
    let mut unique = HashSet::new();
    let identifiers: Vec<_> = body
        .strings("simIdentifiers")?
        .unwrap_or_default()
        .into_iter()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty() && unique.insert(value.clone()))
        .collect();
    if !identifiers.is_empty() {
        let rows = sqlx::query_as::<_, (Uuid, String, Option<String>)>("SELECT s.id, s.phone_number, s.internal_imsi FROM sims s
            WHERE s.account_id = $1 AND (s.phone_number = ANY($2) OR s.internal_imsi = ANY($2)) FOR KEY SHARE")
            .bind(account).bind(&identifiers).fetch_all(&mut *connection).await?;
        let mut matched = HashSet::new();
        for (id, phone, imsi) in rows {
            matched.insert(phone);
            matched.extend(imsi);
            if seen.insert(id) {
                ids.push(id);
            }
        }
        let missing: Vec<_> = identifiers
            .iter()
            .filter(|value| !matched.contains(*value))
            .map(String::as_str)
            .collect();
        if !missing.is_empty() {
            return Err(ApiError::bad(format!(
                "Không tìm thấy SIM theo số điện thoại hoặc IMSI nội bộ: {}",
                missing.join(", ")
            )));
        }
    }
    Ok(ids)
}

async fn insert_members(
    connection: &mut PgConnection,
    account: Uuid,
    group_id: Uuid,
    ids: &[Uuid],
) -> ApiResult<()> {
    sqlx::query(
        "INSERT INTO sim_groups(account_id, group_id, sim_id)
        SELECT $1, $2, s.id FROM sims s WHERE s.account_id = $1 AND s.id = ANY($3)
        ON CONFLICT (account_id, sim_id, group_id) DO NOTHING",
    )
    .bind(account)
    .bind(group_id)
    .bind(ids)
    .execute(connection)
    .await?;
    Ok(())
}

async fn saved_group(connection: &mut PgConnection, account: Uuid, id: Uuid) -> ApiResult<Value> {
    let created = views::utc_timestamp("g.created_at");
    let sql = format!("SELECT jsonb_build_object('id', g.id, 'name', g.name, 'description', coalesce(g.description, ''),
        'createdAt', {created}, 'simCount', (SELECT count(*) FROM sim_groups sg WHERE sg.account_id = g.account_id AND sg.group_id = g.id))
        FROM groups g WHERE g.account_id = $1 AND g.id = $2");
    Ok(sqlx::query_scalar(&sql)
        .bind(account)
        .bind(id)
        .fetch_one(connection)
        .await?)
}

async fn create(
    State(state): State<AppState>,
    account: Account,
    body: Body,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let name = body.required_string("name", Some(100))?;
    let description = body.string("description", None)?;
    let mut transaction = state.db.begin().await?;
    let ids = resolve_members(&mut transaction, account.id, &body).await?;
    let group_id = Uuid::new_v4();
    sqlx::query("INSERT INTO groups(id, account_id, name, description) VALUES ($1, $2, $3, $4)")
        .bind(group_id)
        .bind(account.id)
        .bind(name)
        .bind(description)
        .execute(&mut *transaction)
        .await?;
    if !ids.is_empty() {
        insert_members(&mut transaction, account.id, group_id, &ids).await?;
    }
    let result = saved_group(&mut transaction, account.id, group_id).await?;
    transaction.commit().await?;
    Ok((StatusCode::CREATED, Json(result)))
}

async fn update(
    State(state): State<AppState>,
    account: Account,
    Path(raw_id): Path<String>,
    body: Body,
) -> ApiResult<Json<Value>> {
    let group_id = common::path_uuid(&raw_id)?;
    let name = body.string("name", Some(100))?;
    let description = body.string("description", None)?;
    if body.has("name") && name.is_none() {
        return Err(ApiError::bad("name must be a string"));
    }
    let mut transaction = state.db.begin().await?;
    // Lock the group for the entire membership replacement, including empty lists.
    let updated = sqlx::query(
        "UPDATE groups SET name = coalesce($3, name),
        description = CASE WHEN $4 THEN $5 ELSE description END WHERE account_id = $1 AND id = $2",
    )
    .bind(account.id)
    .bind(group_id)
    .bind(name)
    .bind(body.has("description"))
    .bind(description)
    .execute(&mut *transaction)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(missing_group(&raw_id));
    }
    if body.has("simIds") || body.has("simIdentifiers") {
        let ids = resolve_members(&mut transaction, account.id, &body).await?;
        sqlx::query("DELETE FROM sim_groups WHERE account_id = $1 AND group_id = $2")
            .bind(account.id)
            .bind(group_id)
            .execute(&mut *transaction)
            .await?;
        if !ids.is_empty() {
            insert_members(&mut transaction, account.id, group_id, &ids).await?;
        }
    }
    let result = saved_group(&mut transaction, account.id, group_id).await?;
    transaction.commit().await?;
    Ok(Json(result))
}

async fn remove(
    State(state): State<AppState>,
    account: Account,
    Path(raw_id): Path<String>,
) -> ApiResult<StatusCode> {
    let result = sqlx::query("DELETE FROM groups WHERE account_id = $1 AND id = $2")
        .bind(account.id)
        .bind(common::path_uuid(&raw_id)?)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(missing_group(&raw_id));
    }
    Ok(StatusCode::NO_CONTENT)
}
