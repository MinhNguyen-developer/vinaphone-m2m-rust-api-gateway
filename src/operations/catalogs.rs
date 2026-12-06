use super::{
    common::{self, Page},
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
    response::{IntoResponse, Response},
    routing::get,
};
use chrono::{Duration, Utc};
use serde_json::{Value, json};
use sqlx::QueryBuilder;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/master-sims", get(master_sims))
        .route("/master-sims/{code}/members", get(master_members))
        .route("/sims/{phoneNumber}/usage-history", get(usage_history))
        .route("/rating-plans", get(rating_plans))
        .route("/rating-plans/{id}", get(rating_plan))
        .route("/sim-group", get(sim_group_catalog))
        .route("/contracts", get(contracts))
        .route("/contracts/{id}", get(contract))
        .route("/statistics/overview", get(overview))
}

async fn master_sims(
    State(state): State<AppState>,
    account: Account,
    query: Params,
) -> ApiResult<Json<Value>> {
    let page = Page::parse(&query, 50, Some(200))?;
    let month = common::query_string(&query, "month")?
        .map(str::to_owned)
        .unwrap_or_else(|| {
            (Utc::now() + Duration::hours(7))
                .format("%Y-%m")
                .to_string()
        });
    if !common::month_valid(&month) {
        return Err(ApiError::bad("month must be in format YYYY-MM"));
    }
    let mut matched = QueryBuilder::new("WITH ordering_month AS (SELECT ");
    matched.push_bind(month).push("::char(7) AS month), matched AS NOT MATERIALIZED (SELECT s.* FROM sims s WHERE s.account_id = ")
        .push_bind(account.id).push(" AND s.sog_is_owner = true");
    if let Some(id) = common::query_int(&query, "ratingPlanId")?.filter(|id| *id != 0) {
        matched.push(" AND s.rating_plan_id = ").push_bind(id);
    }
    for (field, column) in [
        ("msisdn", "s.phone_number"),
        ("imsi", "s.imsi"),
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
    if let Some(term) = common::query_string(&query, "search")?.filter(|value| !value.is_empty()) {
        let term = common::like(term);
        matched
            .push(" AND (s.phone_number ILIKE ")
            .push_bind(term.clone())
            .push(" OR s.imsi ILIKE ")
            .push_bind(term.clone())
            .push(" OR s.internal_imsi ILIKE ")
            .push_bind(term)
            .push(")");
    }
    let group_id = common::query_string(&query, "groupId")?
        .map(|value| common::uuid_v4(value, "groupId"))
        .transpose()?;
    let group_name = common::query_string(&query, "groupName")?.filter(|value| !value.is_empty());
    if group_id.is_some() || group_name.is_some() {
        matched.push(" AND EXISTS (SELECT 1 FROM sim_groups sg JOIN groups g ON g.account_id = sg.account_id AND g.id = sg.group_id
            WHERE sg.account_id = s.account_id AND sg.sim_id = s.id");
        if let Some(id) = group_id {
            matched.push(" AND g.id = ").push_bind(id);
        }
        if let Some(name) = group_name {
            matched
                .push(" AND g.name ILIKE ")
                .push_bind(common::like(name));
        }
        matched.push(")");
    }
    // Missing or invalid monthly usage/quota must sort after known values in both directions.
    let valid_quota = "u.data_used_mb >= 0 AND u.data_used_mb < 'Infinity'::double precision AND u.total_data >= 0";
    let current_used = format!("CASE WHEN {valid_quota} THEN u.data_used_mb END");
    let remaining = format!(
        "CASE WHEN {valid_quota} THEN round((u.total_data - u.data_used_mb)::numeric, 2) END"
    );
    let fields = [
        ("phoneNumber", "s.phone_number"),
        ("imsi", "s.imsi"),
        ("internalImsi", "s.internal_imsi"),
        ("ratingPlanName", "s.rating_plan_name"),
        ("usedMB", "s.used_mb"),
        ("contractCode", "s.contract_code"),
        (
            "simGroups",
            "(SELECT count(*) FROM sim_groups sg WHERE sg.account_id = s.account_id AND sg.sim_id = s.id)",
        ),
        ("currentUsedMB", &current_used),
        ("remainingMB", &remaining),
    ];
    let mut order = common::sort_parts(
        common::query_string(&query, "sort")?,
        &fields,
        &["currentUsedMB", "remainingMB"],
    );
    order.push("s.phone_number ASC, s.id ASC".to_owned());
    let sim = views::raw_sim("s");
    let usage = views::usage_for_sim("s", true);
    let groups = views::sim_groups("s", true);
    let projection =
        format!("{sim} || jsonb_build_object('monthlyDataUsages', {usage}, 'simGroups', {groups})");
    common::paginate(&state.db, matched, &projection,
        "s LEFT JOIN monthly_data_usage u ON u.account_id = s.account_id AND u.msisdn = s.phone_number AND u.month = (SELECT month FROM ordering_month)",
        &order.join(", "), page, true).await
}

async fn master_members(
    State(state): State<AppState>,
    account: Account,
    Path(code): Path<String>,
    query: Params,
) -> ApiResult<Json<Value>> {
    let found = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM master_sims m WHERE m.account_id = $1 AND m.code = $2)",
    )
    .bind(account.id)
    .bind(&code)
    .fetch_one(&state.db)
    .await?;
    if !found {
        return Err(ApiError::not_found(format!("SIM chủ {code} không tồn tại")));
    }
    let page = Page::parse(&query, 50, None)?;
    let mut matched = common::matched("sims", "s", account.id);
    matched.push(" AND s.master_sim_code = ").push_bind(code);
    common::paginate(
        &state.db,
        matched,
        &views::raw_sim("s"),
        "s",
        "s.id ASC",
        page,
        true,
    )
    .await
}

async fn usage_history(
    State(state): State<AppState>,
    account: Account,
    Path(phone): Path<String>,
    query: Params,
) -> ApiResult<Json<Value>> {
    // Each boundary is optional and contributes its own comparison.
    let from = common::query_string(&query, "fromMonth")?.filter(|value| !value.is_empty());
    let to = common::query_string(&query, "toMonth")?.filter(|value| !value.is_empty());
    let usage = views::usage("u", true);
    let sql = format!("SELECT jsonb_build_object('phoneNumber', s.phone_number, 'imsi', s.imsi,
        'history', ARRAY(SELECT {usage} FROM monthly_data_usage u WHERE u.account_id = s.account_id AND u.msisdn = s.phone_number
            AND ($3::text IS NULL OR u.month >= $3) AND ($4::text IS NULL OR u.month <= $4) ORDER BY u.month))
        FROM sims s WHERE s.account_id = $1 AND s.phone_number = $2");
    let result = sqlx::query_scalar(&sql)
        .bind(account.id)
        .bind(&phone)
        .bind(from)
        .bind(to)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| ApiError::not_found(format!("SIM {phone} không tồn tại")))?;
    Ok(Json(result))
}

fn rating_plan_projection() -> String {
    views::object(
        "p",
        &[
            ("id", "id"),
            ("accountId", "account_id"),
            ("ratingPlanId", "rating_plan_id"),
            ("code", "code"),
            ("name", "name"),
        ],
        &[("syncedAt", "synced_at")],
    )
}

async fn rating_plans(
    State(state): State<AppState>,
    account: Account,
    query: Params,
) -> ApiResult<Json<Value>> {
    let page = Page::parse(&query, 50, Some(1000))?;
    let mut matched = common::matched("rating_plans", "p", account.id);
    if let Some(search) = common::query_string(&query, "search")?.filter(|value| !value.is_empty())
    {
        matched
            .push(" AND p.name ILIKE ")
            .push_bind(common::like(search));
    }
    common::paginate(
        &state.db,
        matched,
        &rating_plan_projection(),
        "p",
        "p.id ASC",
        page,
        true,
    )
    .await
}

async fn rating_plan(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
) -> ApiResult<Response> {
    let id = id
        .parse::<i32>()
        .map_err(|_| ApiError::bad("id must be an integer"))?;
    let projection = rating_plan_projection();
    let sql = format!(
        "SELECT {projection} FROM rating_plans p WHERE p.account_id = $1 AND p.rating_plan_id = $2"
    );
    let result = sqlx::query_scalar::<_, Value>(&sql)
        .bind(account.id)
        .bind(id)
        .fetch_optional(&state.db)
        .await?;
    Ok(match result {
        Some(plan) => Json(plan).into_response(),
        None => StatusCode::OK.into_response(),
    })
}

async fn sim_group_catalog(
    State(state): State<AppState>,
    account: Account,
    query: Params,
) -> ApiResult<Json<Value>> {
    let page = Page::parse(&query, 50, Some(200))?;
    let mut matched = common::matched(r#""GroupSim""#, "g", account.id);
    if let Some(search) = common::query_string(&query, "search")?.filter(|value| !value.is_empty())
    {
        matched
            .push(" AND g.name ILIKE ")
            .push_bind(common::like(search));
    }
    let projection = views::object(
        "g",
        &[
            ("id", "id"),
            ("accountId", "account_id"),
            ("groupId", "group_id"),
            ("name", "name"),
            ("groupKey", "group_key"),
        ],
        &[],
    );
    common::paginate(
        &state.db,
        matched,
        &projection,
        "g",
        "g.id ASC",
        page,
        false,
    )
    .await
}

const CONTRACT_FIELDS: &[(&str, &str)] = &[
    ("id", "id"),
    ("accountId", "account_id"),
    ("contractId", "contract_id"),
    ("contractCode", "contract_code"),
    ("contractor", "contractor"),
    ("customerName", "customer_name"),
    ("centerCode", "center_code"),
    ("customerCode", "customer_code"),
    ("contactPhone", "contact_phone"),
    ("contactAddress", "contact_address"),
    ("paymentName", "payment_name"),
    ("paymentAddress", "payment_address"),
    ("routeCode", "route_code"),
];
const CONTRACT_DATES: &[(&str, &str)] = &[
    ("contractDate", "contract_date"),
    ("syncedAt", "synced_at"),
    ("birthday", "birthday"),
];

fn contract_projection(populate: &[&str]) -> ApiResult<String> {
    if populate.is_empty() {
        return Ok(views::object("c", CONTRACT_FIELDS, CONTRACT_DATES));
    }
    let mut expressions = Vec::new();
    for field in populate {
        if let Some((key, column)) = CONTRACT_FIELDS.iter().find(|(key, _)| key == field) {
            expressions.push(format!("'{key}', c.{column}"));
        } else if let Some((key, column)) = CONTRACT_DATES.iter().find(|(key, _)| key == field) {
            expressions.push(format!(
                "'{key}', {}",
                views::utc_timestamp(&format!("c.{column}"))
            ));
        } else {
            match *field {
                "sims" => {
                    // This Prisma junction has no account_id column. Verify the tenant on both ends.
                    let sim = views::raw_sim("s");
                    expressions.push(format!(
                        r#"'sims', ARRAY(SELECT {sim} FROM "_ContractSims" link
                        JOIN sims s ON s.id = link."B" AND s.account_id = c.account_id
                        WHERE link."A" = c.id ORDER BY s.id)"#
                    ));
                }
                "customer" => {
                    let customer = views::object(
                        "customer",
                        &[
                            ("id", "id"),
                            ("accountId", "account_id"),
                            ("customerName", "customer_name"),
                            ("customerCode", "customer_code"),
                        ],
                        &[("syncedAt", "synced_at")],
                    );
                    expressions.push(format!("'customer', (SELECT {customer} FROM customers customer
                        WHERE customer.account_id = c.account_id AND customer.customer_code = c.customer_code)"));
                }
                _ => return Err(ApiError::bad("Unknown contract populate field")),
            }
        }
    }
    Ok(format!("jsonb_build_object({})", expressions.join(", ")))
}

async fn contracts(
    State(state): State<AppState>,
    account: Account,
    query: Params,
) -> ApiResult<Json<Value>> {
    let page = Page::parse(&query, 50, Some(200))?;
    let mut matched = common::matched("contracts", "c", account.id);
    if let Some(code) = common::query_string(&query, "contractCode")? {
        matched
            .push(" AND c.contract_code ILIKE ")
            .push_bind(common::like(code));
    }
    let sort = common::query_string(&query, "sort")?;
    common::check_sort_shape(sort, true)?;
    let mut order = common::sort_parts(sort, &[("contractCode", "c.contract_code")], &[]);
    order.push("c.id ASC".to_owned());
    let populate: Vec<_> = query
        .values("populate")
        .chain(query.values("populate[]"))
        .collect();
    common::paginate(
        &state.db,
        matched,
        &contract_projection(&populate)?,
        "c",
        &order.join(", "),
        page,
        true,
    )
    .await
}

async fn contract(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let projection = contract_projection(&[])?;
    let sql = format!("SELECT {projection} FROM contracts c WHERE c.account_id = $1 AND c.id = $2");
    let result = sqlx::query_scalar::<_, Value>(&sql)
        .bind(account.id)
        .bind(common::path_uuid(&id)?)
        .fetch_optional(&state.db)
        .await?;
    Ok(Json(json!({ "data": result })))
}

async fn overview(State(state): State<AppState>, account: Account) -> ApiResult<Json<Value>> {
    // Each target set is unique so overlapping rules cannot multiply SIMs in the counts.
    let result = sqlx::query_scalar::<_, Value>(
        r"
        WITH active_alerts AS (
            SELECT sim_id, group_id, product_code
            FROM alert_configs
            WHERE account_id = $1 AND status = 1
        ),
        alerted_sim_ids AS (
            SELECT sim_id FROM active_alerts WHERE sim_id IS NOT NULL
            UNION
            SELECT sg.sim_id
            FROM sim_groups sg
            JOIN active_alerts a ON a.group_id = sg.group_id
            WHERE sg.account_id = $1
        ),
        alerted_products AS (
            SELECT DISTINCT product_code
            FROM active_alerts
            WHERE product_code IS NOT NULL
        )
        SELECT jsonb_build_object(
            'totalSims', count(*),
            'newSims', count(*) FILTER (WHERE s.status = 1),
            'needConfirmationSims', count(*) FILTER (WHERE s.status = 2),
            'confirmedSims', count(*) FILTER (WHERE s.status = 3),
            'simsWithAlert', count(*) FILTER (
                WHERE a.sim_id IS NOT NULL OR p.product_code IS NOT NULL
            )
        )
        FROM sims s
        LEFT JOIN alerted_sim_ids a ON a.sim_id = s.id
        LEFT JOIN alerted_products p ON p.product_code = s.product_code
        WHERE s.account_id = $1
        ",
    )
    .bind(account.id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(result))
}
