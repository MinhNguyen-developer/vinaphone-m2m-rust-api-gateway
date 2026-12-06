use super::{
    model::{
        Issue, IssueStatus, Job, RetryTarget, Run, RunStatus, Scope, Source, StepId, StepState,
        Target, current_month, safe_message, truncate,
    },
    store, worker,
};
use crate::{
    AppState, auth,
    error::{ApiError, ApiResult},
};
use axum::http::StatusCode;
use chrono::{DateTime, Duration as ChronoDuration, Utc};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    future::Future,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tokio::{
    sync::{Mutex as AsyncMutex, broadcast},
    task::JoinHandle,
    time::sleep,
};
use uuid::Uuid;

const MAX_ATTEMPTS: i32 = 3;
const MAX_RETRY_WAIT: Duration = Duration::from_secs(60);

#[derive(Clone)]
pub struct Runtime(Arc<RuntimeInner>);

struct RuntimeInner {
    data: Mutex<RuntimeData>,
    updates: broadcast::Sender<Notice>,
}

#[derive(Default)]
struct RuntimeData {
    locks: HashSet<Uuid>,
    active: HashMap<Uuid, Run>,
    cooldowns: HashMap<Uuid, DateTime<Utc>>,
}

#[derive(Clone)]
pub(super) struct Notice {
    pub account: Uuid,
    pub kind: NoticeKind,
}

#[derive(Clone)]
pub(super) enum NoticeKind {
    Run(Arc<str>),
    Issue(Arc<str>),
    Legacy,
}

impl Default for Runtime {
    fn default() -> Self {
        let (updates, _) = broadcast::channel(128);
        Self(Arc::new(RuntimeInner {
            data: Mutex::new(RuntimeData::default()),
            updates,
        }))
    }
}

impl Runtime {
    pub(super) fn subscribe(&self) -> broadcast::Receiver<Notice> {
        self.0.updates.subscribe()
    }

    pub(super) fn active(&self, account: Uuid) -> Option<Run> {
        self.0.data.lock().unwrap().active.get(&account).cloned()
    }

    fn claim(&self, account: Uuid) -> ApiResult<Lease> {
        if !self.0.data.lock().unwrap().locks.insert(account) {
            return Err(ApiError::conflict("Tài khoản đang có một lượt đồng bộ."));
        }
        Ok(Lease {
            runtime: self.clone(),
            account,
        })
    }

    fn cooldown(&self, account: Uuid) -> Option<DateTime<Utc>> {
        let mut data = self.0.data.lock().unwrap();
        let cooldown = data.cooldowns.get(&account).copied();
        if cooldown.is_some_and(|until| until <= Utc::now()) {
            data.cooldowns.remove(&account);
            return None;
        }
        cooldown
    }

    fn extend_cooldown(&self, account: Uuid, until: DateTime<Utc>) {
        let mut data = self.0.data.lock().unwrap();
        data.cooldowns
            .entry(account)
            .and_modify(|previous| *previous = (*previous).max(until))
            .or_insert(until);
    }

    fn snapshot(&self, account: Uuid, run: &Run) {
        self.0
            .data
            .lock()
            .unwrap()
            .active
            .insert(account, run.clone());
    }

    fn send(&self, account: Uuid, kind: NoticeKind) {
        let _ = self.0.updates.send(Notice { account, kind });
    }
}

// The admission lock covers the queued row, every step, and final persistence.
struct Lease {
    runtime: Runtime,
    account: Uuid,
}

impl Drop for Lease {
    fn drop(&mut self) {
        let mut data = self.runtime.0.data.lock().unwrap();
        data.active.remove(&self.account);
        data.locks.remove(&self.account);
    }
}

pub(super) struct Started {
    pub run: Run,
    pub completion: JoinHandle<()>,
}

pub(super) enum Origin {
    Manual,
    Cron,
    Retry {
        previous_run: Uuid,
        targets: Vec<RetryTarget>,
        replay: Vec<StepId>,
    },
}

pub(super) async fn admit(
    state: &AppState,
    account: Uuid,
    jobs: Vec<Job>,
    scope: Scope,
    origin: Origin,
) -> ApiResult<Started> {
    let lease = state.sync.claim(account)?;
    if auth::upstream_token(state, account).await?.is_none() {
        return Err(ApiError::unauthorized(
            "Token Vinaphone hết hạn; hãy đăng nhập lại.",
        ));
    }
    let in_memory = state.sync.cooldown(account);
    let persisted = store::cooldown(&state.db, account).await?;
    if let Some(until) = in_memory.max(persisted) {
        return Err(ApiError::with_status(
            StatusCode::TOO_MANY_REQUESTS,
            "Vinaphone đang giới hạn request; thử lại sau thời gian chờ.",
        )
        .with_field("retryAt", json!(super::model::timestamp(until))));
    }
    let (source, retry_of, targets, replay) = match origin {
        Origin::Manual => (Source::Manual, None, Vec::new(), Vec::new()),
        Origin::Cron => (Source::Cron, None, Vec::new(), Vec::new()),
        Origin::Retry {
            previous_run,
            targets,
            replay,
        } => (Source::Retry, Some(previous_run), targets, replay),
    };
    let run = Run::new(source, jobs, scope, retry_of);
    store::insert_run(&state.db, account, &run).await?;
    state.sync.snapshot(account, &run);
    let development = state.config.node_env == "development";
    if state.sync.0.updates.receiver_count() > 0 {
        state.sync.send(
            account,
            NoticeKind::Run(run_event(Some(run.visible(development)))),
        );
    }
    let session = Session {
        app: state.clone(),
        account,
        run_id: run.id,
        month: run.month.clone(),
        jobs: run.jobs.clone(),
        scope: run.scope.clone(),
        targets,
        replay,
        active: Mutex::new(Active {
            run: run.clone(),
            issue_counts: HashMap::new(),
            last_update: None,
            last_flush: None,
        }),
        snapshot_write: AsyncMutex::new(()),
        auth_blocked: AtomicBool::new(false),
        db_blocked: AtomicBool::new(false),
        development,
    };
    let completion = tokio::spawn(async move {
        let final_run = session.execute().await;
        drop(lease);
        if session.app.sync.0.updates.receiver_count() > 0 {
            session.app.sync.send(
                account,
                NoticeKind::Run(run_event(Some(final_run.visible(development)))),
            );
        }
    });
    Ok(Started { run, completion })
}

pub(super) fn run_event(run: Option<Run>) -> Arc<str> {
    json!({"type":"sync-run", "run":run}).to_string().into()
}

pub(super) async fn dispatch(state: AppState) {
    let accounts = match auth::eligible_accounts(&state).await {
        Ok(accounts) => accounts,
        Err(error) => {
            tracing::warn!(status = %error.status, "Could not list eligible sync accounts");
            return;
        }
    };
    for account in accounts {
        match admit(
            &state,
            account,
            vec![Job::RatingPlans, Job::GroupSims, Job::Sims],
            Scope::default(),
            Origin::Cron,
        )
        .await
        {
            Ok(started) => {
                if let Err(error) = started.completion.await {
                    tracing::error!(%account, %error, "Scheduled sync task exited");
                }
            }
            Err(error) => {
                tracing::warn!(%account, status = %error.status, "Scheduled sync admission failed");
            }
        }
    }
}

struct Active {
    run: Run,
    issue_counts: HashMap<(StepId, String, String), IssueCount>,
    last_update: Option<Instant>,
    last_flush: Option<Instant>,
}

struct IssueCount {
    id: Uuid,
    first_occurrence: DateTime<Utc>,
    status: IssueStatus,
    count: i64,
}

pub(super) struct Session {
    pub app: AppState,
    pub account: Uuid,
    pub run_id: Uuid,
    pub month: String,
    pub jobs: Vec<Job>,
    pub scope: Scope,
    pub targets: Vec<RetryTarget>,
    pub replay: Vec<StepId>,
    active: Mutex<Active>,
    snapshot_write: AsyncMutex<()>,
    auth_blocked: AtomicBool,
    db_blocked: AtomicBool,
    development: bool,
}

#[derive(Default)]
pub(super) struct Advance {
    pub processed: usize,
    pub saved: usize,
    pub skipped: usize,
    pub total: Option<usize>,
    pub progress: Option<String>,
}

#[derive(Clone, Copy)]
pub(super) struct Policy {
    http: bool,
    monthly: bool,
    count: usize,
}

impl Policy {
    pub(super) const HTTP: Self = Self {
        http: true,
        monthly: false,
        count: 1,
    };
    pub(super) const DB: Self = Self {
        http: false,
        monthly: false,
        count: 1,
    };

    pub(super) const fn count(self, count: usize) -> Self {
        Self { count, ..self }
    }

    pub(super) const fn monthly(self, monthly: bool) -> Self {
        Self { monthly, ..self }
    }
}

#[derive(Clone)]
pub(super) struct Failure {
    code: &'static str,
    message: String,
    status: Option<i32>,
    retryable: bool,
    retry_after: Duration,
    fatal_db: bool,
}

impl Failure {
    pub(super) fn domain(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            status: None,
            retryable: false,
            retry_after: Duration::ZERO,
            fatal_db: false,
        }
    }

    pub(super) fn http(
        status: Option<StatusCode>,
        retry_after: Option<&str>,
        message: impl Into<String>,
    ) -> Self {
        let code = match status {
            Some(StatusCode::UNAUTHORIZED) => "TOKEN_EXPIRED",
            Some(StatusCode::TOO_MANY_REQUESTS) => "RATE_LIMITED",
            Some(StatusCode::FORBIDDEN) => "UPSTREAM_FORBIDDEN",
            Some(StatusCode::NOT_FOUND) => "NOT_FOUND",
            Some(status) if status.as_u16() < 500 => "INVALID_REQUEST",
            _ => "UPSTREAM_UNAVAILABLE",
        };
        Self {
            status: status.map(|status| i32::from(status.as_u16())),
            retryable: status
                .is_none_or(|s| s.is_server_error() || s == StatusCode::TOO_MANY_REQUESTS),
            retry_after: retry_after.map(retry_delay).unwrap_or_default(),
            ..Self::domain(code, message)
        }
    }

    pub(super) fn api(error: ApiError) -> Self {
        let status = error.status;
        if status == StatusCode::UNAUTHORIZED {
            return Self::http(
                Some(status),
                None,
                "Token Vinaphone đã hết hạn; đăng nhập lại.",
            );
        }
        Self {
            retryable: status.is_server_error(),
            fatal_db: status.is_server_error(),
            ..Self::domain(
                "PERSISTENCE_ERROR",
                error
                    .message()
                    .as_str()
                    .unwrap_or("Không thể truy cập dữ liệu."),
            )
        }
    }

    pub(super) fn month_changed() -> Self {
        Self::domain(
            "MONTH_CHANGED",
            "Tháng dữ liệu đã thay đổi; giữ nguyên dữ liệu cũ.",
        )
    }
}

impl From<sqlx::Error> for Failure {
    fn from(error: sqlx::Error) -> Self {
        let code = error.as_database_error().and_then(|error| error.code());
        let connection = matches!(
            error,
            sqlx::Error::Io(_)
                | sqlx::Error::Tls(_)
                | sqlx::Error::Protocol(_)
                | sqlx::Error::PoolTimedOut
                | sqlx::Error::PoolClosed
        ) || code.as_deref().is_some_and(|code| code.starts_with("08"));
        let retryable =
            connection || matches!(code.as_deref(), Some("40001" | "40P01" | "57P01" | "53300"));
        let fatal_db = connection || matches!(code.as_deref(), Some("57P01" | "42P01" | "42703"));
        let message = code
            .map(|code| format!("Không thể lưu dữ liệu (PostgreSQL {code})."))
            .unwrap_or_else(|| "Không thể lưu dữ liệu đồng bộ.".into());
        Self {
            retryable,
            fatal_db,
            ..Self::domain("PERSISTENCE_ERROR", message)
        }
    }
}

fn retry_delay(value: &str) -> Duration {
    if let Ok(seconds) = value.trim().parse::<f64>() {
        return Duration::try_from_secs_f64(seconds).unwrap_or_default();
    }
    DateTime::parse_from_rfc2822(value)
        .ok()
        .and_then(|at| (at.to_utc() - Utc::now()).to_std().ok())
        .unwrap_or_default()
}

fn retry_at(delay: Duration) -> DateTime<Utc> {
    let delay = ChronoDuration::from_std(delay).unwrap_or(ChronoDuration::MAX);
    Utc::now()
        .checked_add_signed(delay)
        .unwrap_or(DateTime::<Utc>::MAX_UTC)
}

fn backoff(attempt: i32) -> Duration {
    Duration::from_millis(2000_u64 << (attempt - 1))
}

impl Session {
    async fn execute(&self) -> Run {
        self.edit(true, |run| {
            run.status = RunStatus::Running;
            run.started_at = Some(Utc::now());
        });
        self.flush(true).await;
        tracing::info!(account = %self.account, run_id = %self.run_id, "Sync run started");
        let mut worker = worker::Worker::default();
        let ids: Vec<_> = self
            .active
            .lock()
            .unwrap()
            .run
            .steps
            .iter()
            .map(|step| step.id)
            .collect();
        for id in ids {
            self.edit(true, |run| {
                let step = run.steps.iter_mut().find(|step| step.id == id).unwrap();
                step.state = StepState::Running;
                step.started_at = Some(Utc::now());
                step.progress = format!("Đang đồng bộ {}...", step.title.to_lowercase());
            });
            self.flush(true).await;
            self.legacy(id, true).await;
            tracing::info!(account = %self.account, run_id = %self.run_id, step = id.name(), "Sync step started");

            if let Some(error) = self.dependency_failure(true) {
                self.report(
                    id,
                    "dependency",
                    Target::step(id),
                    error,
                    IssueStatus::Blocked,
                    1,
                    1,
                    None,
                )
                .await;
            } else {
                worker.step(self, id).await;
            }

            self.edit(true, |run| {
                let step = run.steps.iter_mut().find(|step| step.id == id).unwrap();
                step.finished_at = Some(Utc::now());
                step.state = match (step.failed > 0, step.skipped > 0, step.saved > 0) {
                    (true, _, true) | (_, true, true) => StepState::Partial,
                    (true, _, false) => StepState::Failed,
                    (false, true, false) => StepState::Skipped,
                    _ => StepState::Completed,
                };
                step.progress = format!(
                    "{}: đã lưu {}, lỗi {}, bỏ qua {}.",
                    step.title, step.saved, step.failed, step.skipped
                );
            });
            self.flush(true).await;
            self.legacy(id, false).await;
        }
        {
            let mut active = self.active.lock().unwrap();
            let run = &mut active.run;
            let has_failure = run.steps.iter().any(|step| {
                matches!(
                    step.state,
                    StepState::Failed | StepState::Partial | StepState::Skipped
                )
            });
            let requested_saved = run
                .steps
                .iter()
                .any(|step| step.saved > 0 && run.jobs.contains(&step.id.job()));
            run.status = match (has_failure, requested_saved) {
                (false, _) => RunStatus::Completed,
                (true, true) => RunStatus::Partial,
                (true, false) => RunStatus::Failed,
            };
            run.finished_at = Some(Utc::now());
            run.recount();
            run.revision += 1;
        }
        self.flush(true).await;
        let run = self.active.lock().unwrap().run.clone();
        tracing::info!(
            account = %self.account, run_id = %self.run_id, status = run.status.name(),
            saved = run.saved, failed = run.failed, skipped = run.skipped, "Sync run finished"
        );
        run
    }

    fn edit(&self, force_emit: bool, update: impl FnOnce(&mut Run)) {
        let mut active = self.active.lock().unwrap();
        update(&mut active.run);
        active.run.recount();
        active.run.revision += 1;
        if force_emit
            || active
                .last_update
                .is_none_or(|at| at.elapsed() >= Duration::from_millis(250))
        {
            active.last_update = Some(Instant::now());
            self.publish(&active.run, None);
        }
    }

    fn publish(&self, run: &Run, issue: Option<&Issue>) {
        self.app.sync.snapshot(self.account, run);
        if self.app.sync.0.updates.receiver_count() == 0 {
            return;
        }
        let visible = run.visible(self.development);
        match issue {
            Some(issue) => {
                let payload = json!({
                    "type":"sync-issue", "run":visible, "issue":issue.visible(self.development)
                });
                self.app
                    .sync
                    .send(self.account, NoticeKind::Issue(payload.to_string().into()));
            }
            None => self
                .app
                .sync
                .send(self.account, NoticeKind::Run(run_event(Some(visible)))),
        }
    }

    async fn legacy(&self, id: StepId, running: bool) {
        let run = self.active.lock().unwrap().run.clone();
        let Some(step) = run.steps.iter().find(|item| item.id == id) else {
            return;
        };
        let siblings = || run.steps.iter().filter(|item| item.id.job() == id.job());
        let state = if running {
            "running"
        } else if step.state != StepState::Completed {
            "failed"
        } else if siblings().any(|item| !item.state.terminal()) {
            "running"
        } else if siblings().all(|item| item.state == StepState::Completed) {
            "completed"
        } else {
            "failed"
        };
        match store::write_legacy(
            &self.app.db,
            self.account,
            id.job(),
            state,
            &step.progress,
            run.progress_percent,
        )
        .await
        {
            Ok(()) => self.app.sync.send(self.account, NoticeKind::Legacy),
            Err(error) => {
                tracing::warn!(run_id = %self.run_id, code = Failure::from(error).code, "Could not save legacy sync status")
            }
        }
    }

    pub(super) fn month_current(&self) -> bool {
        current_month() == self.month
    }

    pub(super) fn provider_available(&self) -> bool {
        !self.auth_blocked.load(Ordering::Relaxed) && !self.db_blocked.load(Ordering::Relaxed)
    }

    pub(super) fn dependency_failure(&self, http: bool) -> Option<Failure> {
        if self.db_blocked.load(Ordering::Relaxed) {
            Some(Failure::domain(
                "PERSISTENCE_ERROR",
                "Không thể ghi DB an toàn sau retry.",
            ))
        } else if http && self.auth_blocked.load(Ordering::Relaxed) {
            Some(Failure::domain(
                "TOKEN_EXPIRED",
                "Token Vinaphone đã hết hạn.",
            ))
        } else {
            None
        }
    }

    pub(super) async fn advance(&self, step_id: StepId, change: Advance) {
        self.edit(false, |run| {
            let step = run
                .steps
                .iter_mut()
                .find(|step| step.id == step_id)
                .unwrap();
            step.processed += change.processed as i64;
            step.saved += change.saved as i64;
            step.skipped += change.skipped as i64;
            if let Some(total) = change.total {
                step.total = Some(total as i64);
            }
            if let Some(progress) = change.progress {
                step.progress = progress;
            }
        });
        self.flush(false).await;
    }

    pub(super) async fn issue(
        &self,
        step: StepId,
        operation: &str,
        target: Target,
        code: &'static str,
        message: impl Into<String>,
    ) {
        self.report(
            step,
            operation,
            target,
            Failure::domain(code, message),
            IssueStatus::Failed,
            1,
            1,
            None,
        )
        .await;
    }

    pub(super) async fn ensure_month(&self, step: StepId, target: Target, count: usize) -> bool {
        if self.month_current() {
            return true;
        }
        self.report(
            step,
            "validate-month",
            target,
            Failure::month_changed(),
            IssueStatus::Blocked,
            1,
            count,
            None,
        )
        .await;
        false
    }

    pub(super) async fn attempt<T, F, Fut>(
        &self,
        step: StepId,
        operation: &str,
        target: Target,
        policy: Policy,
        work: F,
    ) -> Option<T>
    where
        F: Fn() -> Fut,
        Fut: Future<Output = Result<T, Failure>>,
    {
        let target = target.sanitized();
        let mut waited = Duration::ZERO;
        let mut last_failure: Option<Failure> = None;
        for attempt in 1..=MAX_ATTEMPTS {
            let dependency = if policy.monthly && !self.month_current() {
                Some(Failure::month_changed())
            } else {
                self.dependency_failure(policy.http)
            };
            if let Some(failure) = dependency {
                self.report(
                    step,
                    operation,
                    target,
                    failure,
                    IssueStatus::Blocked,
                    attempt,
                    policy.count,
                    None,
                )
                .await;
                return None;
            }
            let cooldown = policy
                .http
                .then(|| self.app.sync.cooldown(self.account))
                .flatten();
            if let Some(until) = cooldown {
                let waiting = (until - Utc::now()).to_std().unwrap_or_default();
                if waited.saturating_add(waiting) > MAX_RETRY_WAIT {
                    let failure = Failure::http(
                        Some(StatusCode::TOO_MANY_REQUESTS),
                        None,
                        "Đang chờ Vinaphone cho phép request trở lại.",
                    );
                    self.report(
                        step,
                        operation,
                        target,
                        failure,
                        IssueStatus::Blocked,
                        attempt,
                        policy.count,
                        Some(until),
                    )
                    .await;
                    return None;
                }
                sleep(waiting).await;
                waited += waiting;
            }
            let dependency = if policy.monthly && !self.month_current() {
                Some(Failure::month_changed())
            } else {
                self.dependency_failure(policy.http)
            };
            if let Some(failure) = dependency {
                self.report(
                    step,
                    operation,
                    target,
                    failure,
                    IssueStatus::Blocked,
                    attempt,
                    policy.count,
                    None,
                )
                .await;
                return None;
            }

            match work().await {
                Ok(value) => {
                    if let Some(mut failure) = last_failure.take() {
                        failure.message = "Đã thử lại thành công.".into();
                        self.report(
                            step,
                            operation,
                            target,
                            failure,
                            IssueStatus::Recovered,
                            attempt,
                            0,
                            None,
                        )
                        .await;
                    }
                    return Some(value);
                }
                Err(failure) => {
                    if failure.status == Some(401) {
                        self.auth_blocked.store(true, Ordering::Relaxed);
                    }
                    if failure.code == "RATE_LIMITED" && !failure.retry_after.is_zero() {
                        self.app
                            .sync
                            .extend_cooldown(self.account, retry_at(failure.retry_after));
                    }
                    let jitter = Duration::from_millis((Uuid::new_v4().as_u128() % 200) as u64);
                    let delay = failure.retry_after.max(backoff(attempt) + jitter);
                    let retry = failure.retryable
                        && attempt < MAX_ATTEMPTS
                        && waited.saturating_add(delay) <= MAX_RETRY_WAIT;
                    let status = if retry {
                        IssueStatus::Retrying
                    } else if failure.code == "MONTH_CHANGED"
                        || waited.saturating_add(failure.retry_after) > MAX_RETRY_WAIT
                    {
                        IssueStatus::Blocked
                    } else {
                        IssueStatus::Failed
                    };
                    if failure.fatal_db && !retry {
                        self.db_blocked.store(true, Ordering::Relaxed);
                    }
                    let until = (retry || !failure.retry_after.is_zero()).then(|| retry_at(delay));
                    last_failure = retry.then(|| failure.clone());
                    self.report(
                        step,
                        operation,
                        target.clone(),
                        failure,
                        status,
                        attempt,
                        policy.count,
                        until,
                    )
                    .await;
                    if !retry {
                        return None;
                    }
                    sleep(delay).await;
                    waited += delay;
                }
            }
        }
        None
    }

    #[allow(clippy::too_many_arguments)]
    async fn report(
        &self,
        step: StepId,
        operation: &str,
        target: Target,
        failure: Failure,
        status: IssueStatus,
        attempt: i32,
        count: usize,
        until: Option<DateTime<Utc>>,
    ) {
        // Publish the issue before attempting to store it so retries remain observable during a DB outage.
        let (key, issue) = self.add_issue(
            step, operation, target, failure, status, attempt, count, until,
        );
        if self.write_issue(&key, &issue).await {
            self.flush(true).await;
        } else {
            self.db_blocked.store(true, Ordering::Relaxed);
            self.add_issue(
                step,
                "persist-issue",
                Target::step(step),
                Failure::domain(
                    "PERSISTENCE_ERROR",
                    "Không thể lưu trạng thái lỗi; các phần ghi DB còn lại bị chặn.",
                ),
                IssueStatus::Blocked,
                1,
                1,
                None,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn add_issue(
        &self,
        step: StepId,
        operation: &str,
        target: Target,
        failure: Failure,
        status: IssueStatus,
        attempt: i32,
        count: usize,
        until: Option<DateTime<Utc>>,
    ) -> (String, Issue) {
        let target = target.sanitized();
        let key = hex::encode(Sha256::digest(target.key.as_bytes()));
        let issue_key = (step, operation.to_owned(), key.clone());
        let mut active = self.active.lock().unwrap();
        let now = Utc::now();
        let mut id = Uuid::new_v4();
        let mut first_occurrence = now;
        let item = active
            .run
            .steps
            .iter_mut()
            .find(|item| item.id == step)
            .unwrap();
        let count = if matches!(status, IssueStatus::Failed | IssueStatus::Blocked) {
            count as i64
        } else {
            0
        };
        // Retry attempts for one target replace its counters instead of counting as new failures.
        if status == IssueStatus::Failed {
            item.failed += count;
        } else if status == IssueStatus::Blocked {
            item.skipped += count;
        }
        if let Some(previous) = active.issue_counts.remove(&issue_key) {
            let item = active
                .run
                .steps
                .iter_mut()
                .find(|item| item.id == step)
                .unwrap();
            if previous.status == IssueStatus::Blocked {
                item.skipped -= previous.count;
            } else if previous.status == IssueStatus::Failed {
                item.failed -= previous.count;
            }
            id = previous.id;
            first_occurrence = previous.first_occurrence;
        }
        active.issue_counts.insert(
            issue_key,
            IssueCount {
                id,
                first_occurrence,
                status,
                count,
            },
        );
        let issue = Issue {
            id,
            run_id: self.run_id,
            step_id: step,
            operation: truncate(operation, 120),
            target,
            code: failure.code.into(),
            message: safe_message(&failure.message),
            http_status: failure.status,
            attempt,
            max_attempts: MAX_ATTEMPTS,
            status,
            retryable: failure.retryable,
            retry_at: until,
            first_occurred_at: first_occurrence,
            last_occurred_at: now,
            resolved_at: (status == IssueStatus::Recovered).then_some(now),
        };
        active.run.issues.retain(|previous| previous.id != id);
        active.run.issues.insert(0, issue.clone());
        if active.run.issues.len() > 100 {
            let last = active
                .run
                .issues
                .iter()
                .rposition(|item| item.status != IssueStatus::Retrying)
                .unwrap_or(100);
            active.run.issues.remove(last.max(1));
        }
        active.run.issue_count = active.issue_counts.len();
        active.run.revision += 1;
        active.run.recount();
        self.publish(&active.run, Some(&issue));
        tracing::warn!(
            account = %self.account, run_id = %self.run_id, issue_id = %issue.id,
            step = step.name(), operation, code = issue.code, status = status.name(), attempt,
            message = issue.message, "Sync issue"
        );
        (key, issue)
    }

    async fn write_issue(&self, key: &str, issue: &Issue) -> bool {
        for attempt in 1..=MAX_ATTEMPTS {
            match store::write_issue(&self.app.db, self.account, key, issue).await {
                Ok(()) => return true,
                Err(error) => {
                    if attempt == MAX_ATTEMPTS || !Failure::from(error).retryable {
                        return false;
                    }
                }
            }
            sleep(backoff(attempt)).await;
        }
        false
    }

    async fn flush(&self, force: bool) {
        if !force
            && self
                .active
                .lock()
                .unwrap()
                .last_flush
                .is_some_and(|at| at.elapsed() < Duration::from_secs(1))
        {
            return;
        }
        let _writer = self.snapshot_write.lock().await;
        let initial = {
            let mut active = self.active.lock().unwrap();
            if !force
                && active
                    .last_flush
                    .is_some_and(|at| at.elapsed() < Duration::from_secs(1))
            {
                return;
            }
            active.last_flush = Some(Instant::now());
            active.run.clone()
        };
        let Some(step) = initial
            .steps
            .iter()
            .find(|item| item.state == StepState::Running)
            .or_else(|| initial.steps.last())
            .map(|step| step.id)
        else {
            return;
        };
        for attempt in 1..=MAX_ATTEMPTS {
            let run = if attempt == 1 {
                initial.clone()
            } else {
                self.active.lock().unwrap().run.clone()
            };
            match store::write_run(&self.app.db, self.account, &run).await {
                Ok(()) => {
                    if attempt > 1 {
                        let mut recovered = Failure::domain(
                            "PERSISTENCE_ERROR",
                            "Kết nối DB đã phục hồi; trạng thái được lưu.",
                        );
                        recovered.retryable = true;
                        let (key, issue) = self.add_issue(
                            step,
                            "persist-run",
                            Target::step(step),
                            recovered,
                            IssueStatus::Recovered,
                            attempt,
                            0,
                            None,
                        );
                        let _ = self.write_issue(&key, &issue).await;
                        let final_snapshot = self.active.lock().unwrap().run.clone();
                        if let Err(error) =
                            store::write_run(&self.app.db, self.account, &final_snapshot).await
                        {
                            tracing::warn!(run_id = %self.run_id, code = Failure::from(error).code, "Could not persist recovered sync snapshot");
                        }
                    }
                    return;
                }
                Err(error) => {
                    let failure = Failure::from(error);
                    let retry = failure.retryable && attempt < MAX_ATTEMPTS;
                    let delay = backoff(attempt);
                    if !retry {
                        self.db_blocked.store(true, Ordering::Relaxed);
                        let mut active = self.active.lock().unwrap();
                        if active.run.status.terminal() {
                            active.run.status = if active.run.saved > 0 {
                                RunStatus::Partial
                            } else {
                                RunStatus::Failed
                            };
                        }
                    }
                    self.add_issue(
                        step,
                        "persist-run",
                        Target::step(step),
                        failure,
                        if retry {
                            IssueStatus::Retrying
                        } else {
                            IssueStatus::Blocked
                        },
                        attempt,
                        1,
                        retry.then(|| retry_at(delay)),
                    );
                    if !retry {
                        return;
                    }
                    sleep(delay).await;
                }
            }
        }
    }
}
