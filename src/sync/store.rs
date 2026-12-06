use super::model::{
    ALL_JOBS, Issue, IssueStatus, Job, Mode, RetryTarget, Run, RunStatus, Scope, Source, Step,
    StepId, StepState, Target, build_plan, safe_message,
};
use crate::error::{ApiError, ApiResult};
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, QueryBuilder, Row, postgres::PgRow};
use std::collections::BTreeMap;
use uuid::Uuid;

const ISSUE_PREVIEW: i64 = 100;

pub(super) async fn insert_run(db: &PgPool, account: Uuid, run: &Run) -> ApiResult<()> {
    sqlx::query(
        "INSERT INTO sync_runs (id, account_id, source, status, jobs, scope, month, details,
                                revision, retry_of_run_id, created_at)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)",
    )
    .bind(run.id)
    .bind(account)
    .bind(run.source.name())
    .bind(run.status.name())
    .bind(json!(run.jobs))
    .bind(json!(run.scope))
    .bind(&run.month)
    .bind(details(run))
    .bind(run.revision)
    .bind(run.retry_of_run_id)
    .bind(run.created_at)
    .execute(db)
    .await?;
    Ok(())
}

fn details(run: &Run) -> Value {
    json!({
        "steps": run.steps,
        "progressPercent": run.progress_percent,
        "issueCount": run.issue_count,
    })
}

pub(super) async fn write_run(db: &PgPool, account: Uuid, run: &Run) -> Result<(), sqlx::Error> {
    let result = sqlx::query(
        "UPDATE sync_runs
         SET status=$3, revision=$4, details=$5, started_at=$6, finished_at=$7
         WHERE account_id=$1 AND id=$2 AND revision <= $4",
    )
    .bind(account)
    .bind(run.id)
    .bind(run.status.name())
    .bind(run.revision)
    .bind(details(run))
    .bind(run.started_at)
    .bind(run.finished_at)
    .execute(db)
    .await?;
    if result.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound);
    }
    Ok(())
}

pub(super) async fn write_issue(
    db: &PgPool,
    account: Uuid,
    key: &str,
    issue: &Issue,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sync_run_issues (id, account_id, run_id, step_id, operation, target_key,
                                      target, code, message, http_status, attempt, max_attempts,
                                      status, retryable, retry_at, first_occurred_at,
                                      last_occurred_at, resolved_at)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18)
         ON CONFLICT (account_id, run_id, step_id, operation, target_key)
         DO UPDATE SET target=EXCLUDED.target, code=EXCLUDED.code, message=EXCLUDED.message,
                       http_status=EXCLUDED.http_status, attempt=EXCLUDED.attempt,
                       max_attempts=EXCLUDED.max_attempts, status=EXCLUDED.status,
                       retryable=EXCLUDED.retryable, retry_at=EXCLUDED.retry_at,
                       last_occurred_at=EXCLUDED.last_occurred_at, resolved_at=EXCLUDED.resolved_at
         WHERE sync_run_issues.last_occurred_at <= EXCLUDED.last_occurred_at",
    )
    .bind(issue.id)
    .bind(account)
    .bind(issue.run_id)
    .bind(issue.step_id.name())
    .bind(&issue.operation)
    .bind(key)
    .bind(json!(issue.target))
    .bind(&issue.code)
    .bind(&issue.message)
    .bind(issue.http_status)
    .bind(issue.attempt)
    .bind(issue.max_attempts)
    .bind(issue.status.name())
    .bind(issue.retryable)
    .bind(issue.retry_at)
    .bind(issue.first_occurred_at)
    .bind(issue.last_occurred_at)
    .bind(issue.resolved_at)
    .execute(db)
    .await?;
    Ok(())
}

pub(super) async fn cooldown(db: &PgPool, account: Uuid) -> ApiResult<Option<DateTime<Utc>>> {
    Ok(sqlx::query_scalar(
        "SELECT MAX(retry_at) FROM sync_run_issues
         WHERE account_id=$1 AND code='RATE_LIMITED' AND retry_at > now()",
    )
    .bind(account)
    .fetch_one(db)
    .await?)
}

pub(super) async fn require_run(db: &PgPool, account: Uuid, id: Uuid) -> ApiResult<Run> {
    let row = sqlx::query("SELECT * FROM sync_runs WHERE account_id=$1 AND id=$2")
        .bind(account)
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or_else(|| ApiError::not_found("Không tìm thấy lượt đồng bộ."))?;
    hydrate(&row)
}

pub(super) async fn latest(db: &PgPool, account: Uuid) -> ApiResult<Option<Run>> {
    let row = sqlx::query(
        "SELECT * FROM sync_runs WHERE account_id=$1 ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(account)
    .fetch_optional(db)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let mut run = hydrate(&row)?;
    run.issues = issues(db, account, run.id, Page::preview(), None, None)
        .await?
        .data;
    run.issue_count = run.issue_count.max(run.issues.len());
    Ok(Some(run))
}

#[derive(Clone, Copy)]
pub(super) struct Page {
    pub page: i64,
    pub page_size: i64,
}

impl Page {
    pub(super) const fn preview() -> Self {
        Self {
            page: 1,
            page_size: ISSUE_PREVIEW,
        }
    }

    fn offset(self) -> i64 {
        (self.page - 1).saturating_mul(self.page_size)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Paged<T> {
    pub data: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
}

#[derive(Default)]
pub(super) struct RunFilters {
    pub retry_of_run_id: Option<Uuid>,
    pub status: Option<RunStatus>,
    pub source: Option<Source>,
    pub job: Option<Job>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
}

fn run_query<'a>(
    select: &'static str,
    account: Uuid,
    filters: &RunFilters,
) -> QueryBuilder<'a, Postgres> {
    let mut query = QueryBuilder::new(select);
    query
        .push(" FROM sync_runs WHERE account_id=")
        .push_bind(account);
    if let Some(parent) = filters.retry_of_run_id {
        query.push(" AND retry_of_run_id=").push_bind(parent);
    }
    if let Some(status) = filters.status {
        query.push(" AND status=").push_bind(status.name());
    }
    if let Some(source) = filters.source {
        query.push(" AND source=").push_bind(source.name());
    }
    if let Some(job) = filters.job {
        query.push(" AND jobs @> ").push_bind(json!([job.name()]));
    }
    if let Some(from) = filters.from {
        query.push(" AND created_at >= ").push_bind(from);
    }
    if let Some(to) = filters.to {
        query.push(" AND created_at <= ").push_bind(to);
    }
    query
}

pub(super) async fn list_runs(
    db: &PgPool,
    account: Uuid,
    page: Page,
    filters: RunFilters,
) -> ApiResult<Paged<Run>> {
    let mut tx = db.begin().await?;
    let rows = run_query("SELECT *", account, &filters)
        .push(" ORDER BY created_at DESC, id DESC LIMIT ")
        .push_bind(page.page_size)
        .push(" OFFSET ")
        .push_bind(page.offset())
        .build()
        .fetch_all(&mut *tx)
        .await?;
    let total = run_query("SELECT count(*)", account, &filters)
        .build_query_scalar()
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Paged {
        data: rows.iter().map(hydrate).collect::<ApiResult<_>>()?,
        total,
        page: page.page,
        page_size: page.page_size,
    })
}

fn issue_query<'a>(
    select: &'static str,
    account: Uuid,
    run_id: Uuid,
    step: Option<StepId>,
    status: Option<IssueStatus>,
) -> QueryBuilder<'a, Postgres> {
    let mut query = QueryBuilder::new(select);
    query
        .push(" FROM sync_run_issues WHERE account_id=")
        .push_bind(account)
        .push(" AND run_id=")
        .push_bind(run_id);
    if let Some(step) = step {
        query.push(" AND step_id=").push_bind(step.name());
    }
    if let Some(status) = status {
        query.push(" AND status=").push_bind(status.name());
    }
    query
}

pub(super) async fn issues(
    db: &PgPool,
    account: Uuid,
    run_id: Uuid,
    page: Page,
    step: Option<StepId>,
    status: Option<IssueStatus>,
) -> ApiResult<Paged<Issue>> {
    let mut tx = db.begin().await?;
    let rows = issue_query("SELECT *", account, run_id, step, status)
        .push(" ORDER BY last_occurred_at DESC, id DESC LIMIT ")
        .push_bind(page.page_size)
        .push(" OFFSET ")
        .push_bind(page.offset())
        .build()
        .fetch_all(&mut *tx)
        .await?;
    let total = issue_query("SELECT count(*)", account, run_id, step, status)
        .build_query_scalar()
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Paged {
        data: rows.iter().map(read_issue).collect::<ApiResult<_>>()?,
        total,
        page: page.page,
        page_size: page.page_size,
    })
}

pub(super) async fn retry_targets(
    db: &PgPool,
    account: Uuid,
    run_id: Uuid,
) -> ApiResult<Vec<RetryTarget>> {
    let mut targets = Vec::new();
    let mut after: Option<Uuid> = None;
    loop {
        // The UI's issue preview does not limit the server-generated retry worklist.
        let rows = sqlx::query(
            "SELECT id, step_id, operation, target, code FROM sync_run_issues
             WHERE account_id=$1 AND run_id=$2 AND status IN ('failed', 'blocked')
               AND ($3::uuid IS NULL OR id>$3)
             ORDER BY id LIMIT 500",
        )
        .bind(account)
        .bind(run_id)
        .bind(after)
        .fetch_all(db)
        .await?;
        for row in &rows {
            let Some(step_id) = StepId::parse(row.try_get("step_id")?) else {
                continue;
            };
            if let Ok(target) = serde_json::from_value::<Target>(row.try_get("target")?) {
                targets.push(RetryTarget {
                    step_id,
                    operation: row.try_get("operation")?,
                    target: target.sanitized(),
                    code: row.try_get("code")?,
                });
            }
        }
        if rows.len() < 500 {
            break;
        }
        after = Some(rows.last().expect("full retry-target page").try_get("id")?);
    }
    Ok(targets)
}

fn hydrate(row: &PgRow) -> ApiResult<Run> {
    let source = Source::parse(row.try_get("source")?)
        .ok_or_else(|| ApiError::internal("Nguồn lượt đồng bộ không hợp lệ."))?;
    let status = RunStatus::parse(row.try_get("status")?)
        .ok_or_else(|| ApiError::internal("Trạng thái lượt đồng bộ không hợp lệ."))?;
    let jobs_value: Value = row.try_get("jobs")?;
    let jobs: Vec<_> = jobs_value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item.as_str().and_then(Job::parse))
        .collect();
    let raw_scope: Value = row.try_get("scope")?;
    let scope = raw_scope
        .get("mode")
        .and_then(|_| serde_json::from_value::<Scope>(raw_scope.clone()).ok())
        .unwrap_or(Scope {
            mode: Mode::Selected,
            ..Scope::default()
        });
    let details: Value = row.try_get("details")?;
    let mut steps = build_plan(&jobs);
    if let Some(stored) = details["steps"].as_array() {
        for step in &mut steps {
            let Some(value) = stored.iter().find(|item| item["id"] == step.id.name()) else {
                continue;
            };
            let Ok(mut restored) = serde_json::from_value::<Step>(value.clone()) else {
                continue;
            };
            let counters = [
                restored.processed,
                restored.saved,
                restored.failed,
                restored.skipped,
            ];
            if counters.iter().any(|count| *count < 0) {
                continue;
            }
            if step.id == StepId::Members && restored.state == StepState::Completed {
                restored.total = restored.total.map(|total| total.max(restored.processed));
            }
            *step = restored;
        }
    }
    let mut run = Run {
        id: row.try_get("id")?,
        source,
        status,
        jobs,
        scope,
        month: row.try_get("month")?,
        steps,
        progress_percent: details["progressPercent"]
            .as_i64()
            .unwrap_or(0)
            .clamp(0, 100) as i32,
        revision: row.try_get("revision")?,
        created_at: row.try_get("created_at")?,
        started_at: row.try_get("started_at")?,
        finished_at: row.try_get("finished_at")?,
        retry_of_run_id: row.try_get("retry_of_run_id")?,
        processed: 0,
        saved: 0,
        failed: 0,
        skipped: 0,
        issue_count: details["issueCount"].as_u64().unwrap_or(0) as usize,
        issues: Vec::new(),
        retry_plan: None,
    };
    run.recount();
    Ok(run)
}

fn read_issue(row: &PgRow) -> ApiResult<Issue> {
    let step_id = StepId::parse(row.try_get("step_id")?)
        .ok_or_else(|| ApiError::internal("Bước đồng bộ không hợp lệ."))?;
    let status = IssueStatus::parse(row.try_get("status")?)
        .ok_or_else(|| ApiError::internal("Trạng thái lỗi đồng bộ không hợp lệ."))?;
    let target: Value = row.try_get("target")?;
    let target = serde_json::from_value::<Target>(target)
        .map(Target::sanitized)
        .unwrap_or_else(|_| Target::step(step_id));
    Ok(Issue {
        id: row.try_get("id")?,
        run_id: row.try_get("run_id")?,
        step_id,
        operation: row.try_get("operation")?,
        target,
        code: row.try_get("code")?,
        message: row.try_get("message")?,
        http_status: row.try_get("http_status")?,
        attempt: row.try_get("attempt")?,
        max_attempts: row.try_get("max_attempts")?,
        status,
        retryable: row.try_get("retryable")?,
        retry_at: row.try_get("retry_at")?,
        first_occurred_at: row.try_get("first_occurred_at")?,
        last_occurred_at: row.try_get("last_occurred_at")?,
        resolved_at: row.try_get("resolved_at")?,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LegacyStatus {
    state: String,
    progress: String,
    progress_percent: i32,
    #[serde(serialize_with = "super::model::serialize_at")]
    updated_at: DateTime<Utc>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "super::model::serialize_optional_at"
    )]
    last_synced_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

pub(super) async fn legacy_status(
    db: &PgPool,
    account: Uuid,
) -> ApiResult<BTreeMap<&'static str, LegacyStatus>> {
    let now = Utc::now();
    let mut jobs = BTreeMap::from_iter(ALL_JOBS.map(|job| {
        (
            job.legacy(),
            LegacyStatus {
                state: "idle".into(),
                progress: String::new(),
                progress_percent: 0,
                updated_at: now,
                last_synced_at: None,
                error: None,
            },
        )
    }));
    let rows = sqlx::query("SELECT * FROM sync_job_states WHERE account_id=$1")
        .bind(account)
        .fetch_all(db)
        .await?;
    for row in rows {
        let name: &str = row.try_get("job")?;
        if let Some(status) = jobs.get_mut(name) {
            *status = LegacyStatus {
                state: row.try_get("state")?,
                progress: row.try_get("progress")?,
                progress_percent: row.try_get("progress_percent")?,
                updated_at: row.try_get("updated_at")?,
                last_synced_at: row.try_get("last_synced_at")?,
                error: row
                    .try_get::<Option<String>, _>("error")?
                    .filter(|error| !error.is_empty())
                    .map(|error| safe_message(&error)),
            };
        }
    }
    Ok(jobs)
}

pub(super) async fn write_legacy(
    db: &PgPool,
    account: Uuid,
    job: Job,
    status: &str,
    progress: &str,
    percent: i32,
) -> Result<(), sqlx::Error> {
    let completed = status == "completed";
    sqlx::query(
        "INSERT INTO sync_job_states (account_id,job,state,progress,progress_percent,updated_at,last_synced_at)
         VALUES ($1,$2,$3,$4,$5,now(),CASE WHEN $6 THEN now() ELSE NULL END)
         ON CONFLICT (account_id,job)
         DO UPDATE SET state=EXCLUDED.state, progress=EXCLUDED.progress,
                       progress_percent=EXCLUDED.progress_percent, updated_at=EXCLUDED.updated_at,
                       last_synced_at=COALESCE(EXCLUDED.last_synced_at,sync_job_states.last_synced_at),
                       error=NULL",
    )
    .bind(account)
    .bind(job.legacy())
    .bind(status)
    .bind(progress)
    .bind(if completed { 100 } else { percent })
    .bind(completed)
    .execute(db)
    .await?;
    Ok(())
}

pub(super) async fn recover(db: &PgPool) -> ApiResult<()> {
    // Startup recovery assumes the same single API instance as sync admission.
    let stale = sqlx::query("SELECT * FROM sync_runs WHERE status IN ('queued','running')")
        .fetch_all(db)
        .await?;
    for row in stale {
        let account: Uuid = row.try_get("account_id")?;
        let mut run = hydrate(&row)?;
        let interrupted = "Lượt đồng bộ bị gián đoạn khi API khởi động lại.";
        let finished = Utc::now();
        let mut jobs = Vec::new();
        for step in &mut run.steps {
            if !step.state.terminal() {
                step.state = if step.state == StepState::Running {
                    StepState::Failed
                } else {
                    StepState::Skipped
                };
                step.progress = interrupted.into();
                step.finished_at = Some(finished);
                jobs.push(step.id.job().legacy());
            }
        }
        run.status = RunStatus::Interrupted;
        run.finished_at = Some(finished);
        run.progress_percent = 100;
        let mut tx = db.begin().await?;
        let updated = sqlx::query(
            "UPDATE sync_runs
             SET status='interrupted', revision=revision+1, finished_at=$3, details=$4
             WHERE account_id=$1 AND id=$2 AND revision=$5 AND status IN ('queued','running')",
        )
        .bind(account)
        .bind(run.id)
        .bind(finished)
        .bind(details(&run))
        .bind(run.revision)
        .execute(&mut *tx)
        .await?;
        if updated.rows_affected() == 1 && !jobs.is_empty() {
            sqlx::query(
                "UPDATE sync_job_states SET state='failed', progress=$3, updated_at=$4
                 WHERE account_id=$1 AND job=ANY($2) AND state='running'",
            )
            .bind(account)
            .bind(&jobs)
            .bind(interrupted)
            .bind(finished)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
    }
    Ok(())
}
