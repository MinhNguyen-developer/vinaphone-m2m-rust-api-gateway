mod coordinator;
mod model;
mod store;
mod worker;

pub use coordinator::Runtime;

use crate::{
    AppState,
    auth::Account,
    error::{ApiError, ApiResult},
    query::Params,
};
use axum::{
    Json, Router,
    body::HttpBody,
    extract::{Path, Request, State},
    http::{HeaderMap, StatusCode, header},
    response::sse::{Event, Sse},
    routing::{get, post},
};
use chrono::Utc;
use coordinator::{NoticeKind, Origin, Started};
use futures_util::Stream;
use model::{
    IssueStatus, Job, Mode, RetryPlan, RetryTarget, Run, RunStatus, Source, StartInput, StepId,
    current_month, digits, filter_date, make_retry_plan,
};
use serde_json::{Value, json};
use std::{collections::HashSet, convert::Infallible, time::Duration};
use store::{Page, RunFilters};
use subtle::ConstantTimeEq;
use tokio::{
    sync::broadcast,
    time::{Instant, MissedTickBehavior, interval_at},
};
use uuid::Uuid;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/sync/status", get(status))
        .route("/sync/events", get(legacy_events))
        .route("/sync/sims", post(trigger_sims))
        .route("/sync/rating-plans", post(trigger_rating_plans))
        .route("/sync/group-sims", post(trigger_group_sims))
        .route("/sync/monthly-usage", post(trigger_monthly_usage))
        .route("/sync/runs", get(list_runs).post(start_run))
        .route("/sync/runs/events", get(run_events))
        .route("/sync/runs/{run_id}", get(run_detail))
        .route("/sync/runs/{run_id}/issues", get(run_issues))
        .route("/sync/runs/{run_id}/retry", post(retry_run))
}

pub fn public_routes() -> Router<AppState> {
    // Keep the existing POST endpoint and accept the GET method sent by Vercel Cron.
    Router::new().route("/sync/trigger", get(trigger_cron).post(trigger_cron))
}

pub async fn recover_interrupted(state: &AppState) -> ApiResult<()> {
    store::recover(&state.db).await
}

async fn trigger_cron(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Json<Value>> {
    let secret = &state.config.cron_secret;
    let expected = format!("Bearer {secret}");
    let authorized = headers
        .get(header::AUTHORIZATION)
        .is_some_and(|value| bool::from(value.as_bytes().ct_eq(expected.as_bytes())));
    if secret.is_empty() || !authorized {
        return Err(ApiError::unauthorized("Invalid cron secret"));
    }
    tokio::spawn(coordinator::dispatch(state));
    Ok(Json(
        json!({"triggered":true,"timestamp":model::timestamp(Utc::now())}),
    ))
}

async fn start_run(
    State(state): State<AppState>,
    account: Account,
    request: Request,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let input: StartInput = if request.body().size_hint().exact() == Some(0) {
        StartInput::default()
    } else {
        crate::body::read(request, &state).await?
    };
    let (jobs, scope) = input.validate().map_err(ApiError::bad)?;
    let started = coordinator::admit(&state, account.id, jobs, scope, Origin::Manual).await?;
    Ok(accepted(started))
}

fn accepted(started: Started) -> (StatusCode, Json<Value>) {
    (
        StatusCode::ACCEPTED,
        Json(json!({"runId":started.run.id, "run":started.run})),
    )
}

async fn trigger_sims(State(state): State<AppState>, account: Account) -> ApiResult<Json<Value>> {
    legacy_trigger(&state, account.id, Job::Sims).await
}

async fn trigger_rating_plans(
    State(state): State<AppState>,
    account: Account,
) -> ApiResult<Json<Value>> {
    legacy_trigger(&state, account.id, Job::RatingPlans).await
}

async fn trigger_group_sims(
    State(state): State<AppState>,
    account: Account,
) -> ApiResult<Json<Value>> {
    legacy_trigger(&state, account.id, Job::GroupSims).await
}

async fn trigger_monthly_usage(
    State(state): State<AppState>,
    account: Account,
) -> ApiResult<Json<Value>> {
    legacy_trigger(&state, account.id, Job::MonthlyUsage).await
}

async fn legacy_trigger(state: &AppState, account: Uuid, job: Job) -> ApiResult<Json<Value>> {
    let started = coordinator::admit(
        state,
        account,
        vec![job],
        Default::default(),
        Origin::Manual,
    )
    .await?;
    Ok(Json(json!({
        "runId":started.run.id, "triggered":true, "job":job.legacy(), "timestamp":model::timestamp(Utc::now())
    })))
}

async fn status(State(state): State<AppState>, account: Account) -> ApiResult<Json<Value>> {
    Ok(Json(json!(
        store::legacy_status(&state.db, account.id).await?
    )))
}

async fn list_runs(
    State(state): State<AppState>,
    account: Account,
    params: Params,
) -> ApiResult<Json<store::Paged<Run>>> {
    let page = page_params(&params)?;
    let filters = RunFilters {
        retry_of_run_id: optional(&params, "retryOfRunId", parse_uuid)?,
        status: optional(&params, "status", RunStatus::parse)?,
        source: optional(&params, "source", Source::parse)?,
        job: optional(&params, "job", Job::parse)?,
        from: optional(&params, "from", |value| filter_date(value, false))?,
        to: optional(&params, "to", |value| filter_date(value, true))?,
    };
    Ok(Json(
        store::list_runs(&state.db, account.id, page, filters).await?,
    ))
}

async fn run_detail(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
) -> ApiResult<Json<Run>> {
    let id = run_id(&id)?;
    let stored = store::require_run(&state.db, account.id, id).await?;
    let mut run = match state.sync.active(account.id).filter(|run| run.id == id) {
        Some(active) => active,
        None => {
            let mut run = stored;
            let issues =
                store::issues(&state.db, account.id, id, Page::preview(), None, None).await?;
            run.issues = issues.data;
            run.issue_count = run.issue_count.max(issues.total as usize);
            run
        }
    };
    let targets = store::retry_targets(&state.db, account.id, id).await?;
    run.retry_plan = Some(retry_plan(&state, account.id, &run, &targets).await?);
    Ok(Json(run.visible(state.config.node_env == "development")))
}

async fn run_issues(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
    params: Params,
) -> ApiResult<Json<Value>> {
    let id = run_id(&id)?;
    let page = page_params(&params)?;
    let step = optional(&params, "stepId", StepId::parse)?;
    let status = optional(&params, "status", IssueStatus::parse)?;
    store::require_run(&state.db, account.id, id).await?;
    let mut result = store::issues(&state.db, account.id, id, page, step, status).await?;
    let development = state.config.node_env == "development";
    result.data = result
        .data
        .iter()
        .map(|issue| issue.visible(development))
        .collect();
    Ok(Json(json!(result)))
}

async fn retry_run(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let id = run_id(&id)?;
    let run = store::require_run(&state.db, account.id, id).await?;
    if !run.status.terminal() {
        return Err(ApiError::conflict("Lượt này vẫn đang chạy."));
    }
    let mut targets = store::retry_targets(&state.db, account.id, id).await?;
    let plan = retry_plan(&state, account.id, &run, &targets).await?;
    if !plan.can_retry {
        return Err(ApiError::bad(plan.blocked_reasons.join(" ")));
    }
    targets.retain(|target| target.usable(run.month != plan.month));
    let started = coordinator::admit(
        &state,
        account.id,
        plan.jobs,
        plan.scope,
        Origin::Retry {
            previous_run: id,
            targets,
            replay: plan.replay_steps,
        },
    )
    .await?;
    Ok(accepted(started))
}

async fn retry_plan(
    state: &AppState,
    account: Uuid,
    run: &Run,
    targets: &[RetryTarget],
) -> ApiResult<RetryPlan> {
    let mut plan = make_retry_plan(run, targets, current_month());
    let mut root = run.clone();
    let mut seen = HashSet::new();
    while root.scope.mode == Mode::Retry && root.scope.identifiers.is_empty() {
        let Some(previous) = root.retry_of_run_id.filter(|_| seen.insert(root.id)) else {
            break;
        };
        root = store::require_run(&state.db, account, previous).await?;
    }
    if (root.scope.mode != Mode::All && root.scope.identifiers.is_empty())
        || root.scope.identifiers.iter().any(|id| !digits(id, 10, 15))
    {
        plan.can_retry = false;
        plan.blocked_reasons
            .push("Phạm vi gốc không hợp lệ; hãy tạo lượt đồng bộ mới.".into());
        return Ok(plan);
    }
    plan.scope.identifiers = root.scope.identifiers;
    if !plan.replay_steps.is_empty() {
        let reason = if root.scope.mode == Mode::All {
            "Phạm vi replay: tất cả SIM trong tài khoản.".into()
        } else {
            format!(
                "Phạm vi replay: {} SIM/định danh đã chọn.",
                plan.scope.identifiers.len()
            )
        };
        plan.reasons.push(reason);
        let replay_count = run
            .steps
            .iter()
            .filter(|step| plan.replay_steps.contains(&step.id))
            .map(|step| step.total.unwrap_or(step.processed).max(0) as usize)
            .max()
            .unwrap_or_default();
        plan.target_count = plan.target_count.max(replay_count);
        plan.scope.target_count = Some(plan.target_count);
    }
    Ok(plan)
}

fn optional<T>(
    params: &Params,
    key: &str,
    parse: impl FnOnce(&str) -> Option<T>,
) -> ApiResult<Option<T>> {
    params
        .get(key)
        .map(|value| parse(value).ok_or_else(|| ApiError::bad(format!("{key} không hợp lệ."))))
        .transpose()
}

fn parse_uuid(value: &str) -> Option<Uuid> {
    (value.len() == 36)
        .then(|| Uuid::parse_str(value).ok())
        .flatten()
}

fn run_id(value: &str) -> ApiResult<Uuid> {
    parse_uuid(value).ok_or_else(|| ApiError::bad("Validation failed (uuid is expected)"))
}

fn page_params(params: &Params) -> ApiResult<Page> {
    let number = |value: &str| {
        let value: f64 = value.trim().parse().ok()?;
        (value.fract() == 0.0 && (1.0..=9_007_199_254_740_991.0).contains(&value))
            .then_some(value as i64)
    };
    let page = optional(params, "page", number)?.unwrap_or(1);
    let page_size = optional(params, "pageSize", |value| {
        number(value).filter(|number| *number <= 100)
    })?
    .unwrap_or(20);
    Ok(Page { page, page_size })
}

#[derive(Clone, Copy)]
enum Feed {
    Legacy,
    Runs,
}

async fn legacy_events(
    State(state): State<AppState>,
    account: Account,
) -> ApiResult<Sse<impl Stream<Item = Result<Event, Infallible>>>> {
    events(state, account.id, Feed::Legacy).await
}

async fn run_events(
    State(state): State<AppState>,
    account: Account,
) -> ApiResult<Sse<impl Stream<Item = Result<Event, Infallible>>>> {
    events(state, account.id, Feed::Runs).await
}

async fn events(
    state: AppState,
    account: Uuid,
    feed: Feed,
) -> ApiResult<Sse<impl Stream<Item = Result<Event, Infallible>>>> {
    // Subscribe before loading the snapshot so revisions can resolve events during reconnect.
    let mut receiver = state.sync.subscribe();
    let first = snapshot(&state, account, feed).await?;
    let stream = async_stream::stream! {
        yield Ok(first);
        let interval = Duration::from_secs(15);
        let mut heartbeat = interval_at(Instant::now() + interval, interval);
        heartbeat.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _ = heartbeat.tick() => yield Ok(Event::default().event("ping").data("keepalive")),
                notice = receiver.recv() => match notice {
                    Ok(notice) if notice.account == account => {
                        match (feed, notice.kind) {
                            (Feed::Runs, NoticeKind::Run(payload)) => {
                                yield Ok(Event::default().event("sync-run").data(payload.as_ref()));
                            }
                            (Feed::Runs, NoticeKind::Issue(payload)) => {
                                yield Ok(Event::default().event("sync-issue").data(payload.as_ref()));
                            }
                            (Feed::Legacy, NoticeKind::Legacy) => {
                                if let Ok(event) = snapshot(&state, account, feed).await {
                                    yield Ok(event);
                                }
                            }
                            _ => {}
                        }
                    }
                    Ok(_) => {}
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        if let Ok(event) = snapshot(&state, account, feed).await {
                            yield Ok(event);
                        }
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        }
    };
    Ok(Sse::new(stream))
}

async fn snapshot(state: &AppState, account: Uuid, feed: Feed) -> ApiResult<Event> {
    match feed {
        Feed::Legacy => {
            let status = store::legacy_status(&state.db, account).await?;
            Ok(Event::default()
                .event("sync-status")
                .data(json!(status).to_string()))
        }
        Feed::Runs => {
            let run = match state.sync.active(account) {
                Some(run) => Some(run),
                None => store::latest(&state.db, account).await?,
            };
            let visible = run.map(|run| run.visible(state.config.node_env == "development"));
            let payload = coordinator::run_event(visible);
            Ok(Event::default().event("sync-run").data(payload.as_ref()))
        }
    }
}
