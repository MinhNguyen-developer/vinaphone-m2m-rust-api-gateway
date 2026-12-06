use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, SecondsFormat, TimeZone, Utc};
use regex::Regex;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::Value;
use std::{collections::HashSet, sync::OnceLock};
use uuid::Uuid;

macro_rules! wire_enum {
    ($name:ident { $($variant:ident => $value:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
        pub(super) enum $name {
            $(#[serde(rename = $value)] $variant),+
        }

        impl $name {
            pub(super) const fn name(self) -> &'static str {
                match self { $(Self::$variant => $value),+ }
            }

            pub(super) fn parse(value: &str) -> Option<Self> {
                match value { $($value => Some(Self::$variant),)+ _ => None }
            }
        }
    };
}

wire_enum!(Job {
    RatingPlans => "ratingPlans",
    GroupSims => "groupSims",
    Sims => "sims",
    MonthlyUsage => "monthlyUsage",
});
wire_enum!(StepId {
    RatingPlans => "ratingPlans",
    GroupSims => "groupSims",
    Sims => "sims",
    Members => "members",
    MasterUsage => "masterUsage",
    SimUsage => "simUsage",
    Finalize => "finalize",
});
wire_enum!(RunStatus {
    Queued => "queued",
    Running => "running",
    Completed => "completed",
    Partial => "partial",
    Failed => "failed",
    Interrupted => "interrupted",
});
wire_enum!(Source { Manual => "manual", Cron => "cron", Retry => "retry" });
wire_enum!(IssueStatus {
    Retrying => "retrying",
    Recovered => "recovered",
    Failed => "failed",
    Blocked => "blocked",
});

pub(super) const ALL_JOBS: [Job; 4] = [
    Job::RatingPlans,
    Job::GroupSims,
    Job::Sims,
    Job::MonthlyUsage,
];

impl Job {
    pub(super) const fn legacy(self) -> &'static str {
        match self {
            Self::RatingPlans => "syncRatingPlans",
            Self::GroupSims => "syncGroupSims",
            Self::Sims => "syncSims",
            Self::MonthlyUsage => "syncMonthlyUsage",
        }
    }
}

impl StepId {
    pub(super) const fn title(self) -> &'static str {
        match self {
            Self::RatingPlans => "Gói cước",
            Self::GroupSims => "Nhóm thuê bao",
            Self::Sims => "SIM",
            Self::Members => "Thành viên nhóm",
            Self::MasterUsage => "Dung lượng SIM chủ",
            Self::SimUsage => "Dung lượng tháng SIM thường",
            Self::Finalize => "Cảnh báo và tổng hợp",
        }
    }

    pub(super) const fn job(self) -> Job {
        match self {
            Self::RatingPlans => Job::RatingPlans,
            Self::GroupSims => Job::GroupSims,
            Self::MasterUsage | Self::SimUsage => Job::MonthlyUsage,
            Self::Sims | Self::Members | Self::Finalize => Job::Sims,
        }
    }

    pub(super) const fn is_monthly(self) -> bool {
        matches!(self, Self::MasterUsage | Self::SimUsage)
    }
}

impl RunStatus {
    pub(super) const fn terminal(self) -> bool {
        !matches!(self, Self::Queued | Self::Running)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum StepState {
    Queued,
    Running,
    Completed,
    Partial,
    Failed,
    Skipped,
}

impl StepState {
    pub(super) const fn terminal(self) -> bool {
        !matches!(self, Self::Queued | Self::Running)
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Mode {
    #[default]
    All,
    Selected,
    Retry,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Scope {
    #[serde(default)]
    pub mode: Mode,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub identifiers: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_run_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_count: Option<usize>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct StartInput {
    pub jobs: Option<Vec<Job>>,
    pub scope: Option<StartScope>,
}

#[derive(Deserialize)]
pub(super) struct StartScope {
    #[serde(default)]
    mode: Mode,
    identifiers: Option<Vec<String>>,
}

impl StartInput {
    pub(super) fn validate(self) -> Result<(Vec<Job>, Scope), &'static str> {
        let mut jobs = self.jobs.unwrap_or_else(|| ALL_JOBS.to_vec());
        if jobs.is_empty() || jobs.len() > ALL_JOBS.len() {
            return Err("Danh sách tác vụ không hợp lệ.");
        }
        let mut seen = HashSet::new();
        jobs.retain(|job| seen.insert(*job));

        let Some(input) = self.scope else {
            return Ok((jobs, Scope::default()));
        };
        let mut identifiers = input.identifiers.unwrap_or_default();
        match input.mode {
            Mode::All if identifiers.is_empty() => return Ok((jobs, Scope::default())),
            Mode::All => return Err("Định danh SIM cần phạm vi được chọn."),
            Mode::Retry => return Err("Phạm vi đồng bộ không hợp lệ."),
            Mode::Selected => {}
        }
        if identifiers.is_empty()
            || identifiers.len() > 100
            || identifiers
                .iter()
                .any(|id| !digits(id.strip_prefix('+').unwrap_or(id), 10, 15))
        {
            return Err("Chọn từ 1 đến 100 SĐT/IMSI hợp lệ.");
        }
        for identifier in &mut identifiers {
            *identifier = normalize_identifier(identifier);
        }
        let mut seen = HashSet::new();
        identifiers.retain(|identifier| seen.insert(identifier.clone()));
        Ok((
            jobs,
            Scope {
                mode: Mode::Selected,
                identifiers,
                ..Scope::default()
            },
        ))
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Step {
    pub id: StepId,
    pub title: String,
    pub state: StepState,
    pub processed: i64,
    pub saved: i64,
    pub failed: i64,
    pub skipped: i64,
    pub total: Option<i64>,
    pub progress: String,
    #[serde(serialize_with = "serialize_optional_at")]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(serialize_with = "serialize_optional_at")]
    pub finished_at: Option<DateTime<Utc>>,
}

pub(super) fn build_plan(jobs: &[Job]) -> Vec<Step> {
    use StepId::*;
    let sims = jobs.contains(&Job::Sims) || jobs.contains(&Job::MonthlyUsage);
    let steps = [
        (RatingPlans, sims || jobs.contains(&Job::RatingPlans)),
        (GroupSims, jobs.contains(&Job::GroupSims)),
        (Sims, sims),
        (Members, sims),
        (MasterUsage, jobs.contains(&Job::MonthlyUsage)),
        (SimUsage, jobs.contains(&Job::MonthlyUsage)),
        (Finalize, sims),
    ];
    steps
        .into_iter()
        .filter(|(_, include)| *include)
        .map(|(id, _)| Step {
            id,
            title: id.title().into(),
            state: StepState::Queued,
            processed: 0,
            saved: 0,
            failed: 0,
            skipped: 0,
            total: None,
            progress: "Đang chờ".into(),
            started_at: None,
            finished_at: None,
        })
        .collect()
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum TargetKind {
    Sim,
    Identifier,
    Group,
    Page,
    Step,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Target {
    pub kind: TargetKind,
    pub key: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub identifiers: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub msisdns: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u64>,
}

impl Target {
    pub(super) fn new(kind: TargetKind, key: impl Into<String>) -> Self {
        Self {
            kind,
            key: key.into(),
            identifiers: Vec::new(),
            msisdns: Vec::new(),
            group_id: None,
            endpoint: None,
            page: None,
        }
    }

    pub(super) fn step(step: StepId) -> Self {
        Self::new(TargetKind::Step, step.name())
    }

    pub(super) fn sim(phone: &str) -> Self {
        Self::new(TargetKind::Sim, phone)
    }

    pub(super) fn sanitized(mut self) -> Self {
        self.key = truncate(&safe_message(&self.key), 256);
        self.identifiers
            .retain(|id| digits(id.strip_prefix('+').unwrap_or(id), 10, 15));
        self.msisdns.retain(|phone| digits(phone, 10, 15));
        self.group_id = self.group_id.map(|id| truncate(&safe_message(&id), 100));
        self.endpoint = self
            .endpoint
            .map(|url| truncate(&safe_message(url.split('?').next().unwrap_or("")), 120));
        self
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Issue {
    pub id: Uuid,
    pub run_id: Uuid,
    pub step_id: StepId,
    pub operation: String,
    pub target: Target,
    pub code: String,
    pub message: String,
    pub http_status: Option<i32>,
    pub attempt: i32,
    pub max_attempts: i32,
    pub status: IssueStatus,
    pub retryable: bool,
    #[serde(serialize_with = "serialize_optional_at")]
    pub retry_at: Option<DateTime<Utc>>,
    #[serde(serialize_with = "serialize_at")]
    pub first_occurred_at: DateTime<Utc>,
    #[serde(serialize_with = "serialize_at")]
    pub last_occurred_at: DateTime<Utc>,
    #[serde(serialize_with = "serialize_optional_at")]
    pub resolved_at: Option<DateTime<Utc>>,
}

impl Issue {
    pub(super) fn visible(&self, development: bool) -> Self {
        let source = match self.code.as_str() {
            "MONTH_CHANGED" | "INVALID_INPUT" | "AMBIGUOUS_IDENTIFIER" | "IDENTIFIER_AMBIGUOUS" => {
                "Điều kiện đồng bộ"
            }
            "DATA_MISSING" | "SOG_UNVERIFIED" => "Dữ liệu Vinaphone",
            "NOT_FOUND" if self.http_status.is_none() => "Dữ liệu Vinaphone",
            "UPSTREAM_UNAVAILABLE"
            | "UPSTREAM_FORBIDDEN"
            | "INVALID_REQUEST"
            | "NOT_FOUND"
            | "RATE_LIMITED"
            | "TOKEN_EXPIRED" => "API Vinaphone",
            _ => "Server",
        };
        let detail = if development {
            safe_message(&self.message)
        } else if self.status == IssueStatus::Recovered {
            "Đã thử lại thành công.".into()
        } else {
            format!("Đồng bộ gặp lỗi ({}).", self.code)
        };
        Self {
            message: format!("{source}: {detail}"),
            ..self.clone()
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct RetryTarget {
    pub step_id: StepId,
    pub operation: String,
    pub target: Target,
    pub code: String,
}

impl RetryTarget {
    pub(super) fn usable(&self, old_month: bool) -> bool {
        !matches!(
            self.code.as_str(),
            "INVALID_INPUT" | "AMBIGUOUS_IDENTIFIER" | "IDENTIFIER_AMBIGUOUS"
        ) && (!old_month || !self.step_id.is_monthly())
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RetryPlan {
    pub can_retry: bool,
    pub jobs: Vec<Job>,
    pub scope: Scope,
    pub target_count: usize,
    pub replay_steps: Vec<StepId>,
    pub reasons: Vec<String>,
    pub month: String,
    pub blocked_reasons: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Run {
    pub id: Uuid,
    pub source: Source,
    pub status: RunStatus,
    pub jobs: Vec<Job>,
    pub scope: Scope,
    pub month: String,
    pub steps: Vec<Step>,
    pub progress_percent: i32,
    pub revision: i32,
    #[serde(serialize_with = "serialize_at")]
    pub created_at: DateTime<Utc>,
    #[serde(serialize_with = "serialize_optional_at")]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(serialize_with = "serialize_optional_at")]
    pub finished_at: Option<DateTime<Utc>>,
    pub retry_of_run_id: Option<Uuid>,
    pub processed: i64,
    pub saved: i64,
    pub failed: i64,
    pub skipped: i64,
    pub issue_count: usize,
    pub issues: Vec<Issue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_plan: Option<RetryPlan>,
}

impl Run {
    pub(super) fn new(
        source: Source,
        jobs: Vec<Job>,
        scope: Scope,
        retry_of: Option<Uuid>,
    ) -> Self {
        let created_at = Utc::now();
        Self {
            id: Uuid::new_v4(),
            source,
            status: RunStatus::Queued,
            steps: build_plan(&jobs),
            jobs,
            scope,
            month: month_at(created_at),
            progress_percent: 0,
            revision: 1,
            created_at,
            started_at: None,
            finished_at: None,
            retry_of_run_id: retry_of,
            processed: 0,
            saved: 0,
            failed: 0,
            skipped: 0,
            issue_count: 0,
            issues: Vec::new(),
            retry_plan: None,
        }
    }

    pub(super) fn recount(&mut self) {
        self.processed = self.steps.iter().map(|step| step.processed).sum();
        self.saved = self.steps.iter().map(|step| step.saved).sum();
        self.failed = self.steps.iter().map(|step| step.failed).sum();
        self.skipped = self.steps.iter().map(|step| step.skipped).sum();
        let complete = self
            .steps
            .iter()
            .filter(|step| step.state.terminal())
            .count();
        let fraction = self
            .steps
            .iter()
            .find(|step| step.state == StepState::Running)
            .and_then(|step| {
                step.total
                    .filter(|total| *total > 0)
                    .map(|total| (step.processed as f64 / total as f64).min(0.99))
            })
            .unwrap_or(0.0);
        self.progress_percent = if self.status.terminal() {
            100
        } else {
            self.progress_percent
                .max((100.0 * (complete as f64 + fraction) / self.steps.len().max(1) as f64) as i32)
                .min(99)
        };
    }

    pub(super) fn visible(&self, development: bool) -> Self {
        Self {
            issues: self
                .issues
                .iter()
                .map(|issue| issue.visible(development))
                .collect(),
            ..self.clone()
        }
    }
}

pub(super) fn make_retry_plan(run: &Run, targets: &[RetryTarget], month: String) -> RetryPlan {
    let mut blocked_reasons = Vec::new();
    let mut reasons = Vec::new();
    let mut replay_steps = Vec::new();
    let mut jobs = Vec::new();
    let old_month = run.month != month;
    let usable: Vec<_> = targets
        .iter()
        .filter(|target| target.usable(old_month))
        .collect();
    if old_month && run.jobs.contains(&Job::MonthlyUsage) {
        blocked_reasons.push(format!(
            "Không thể lấy lại dung lượng tháng {}; lượt mới chỉ có dữ liệu tháng {}.",
            run.month, month
        ));
    }
    for target in &usable {
        push_unique(&mut jobs, target.step_id.job());
        if matches!(target.target.kind, TargetKind::Page | TargetKind::Step) {
            push_unique(&mut replay_steps, target.step_id);
        }
    }
    if !old_month
        && run.jobs.contains(&Job::MonthlyUsage)
        && usable
            .iter()
            .any(|target| matches!(target.step_id, StepId::Sims | StepId::Members))
    {
        push_unique(&mut jobs, Job::MonthlyUsage);
    }
    if run.status == RunStatus::Interrupted {
        for step in &run.steps {
            if step.state != StepState::Completed && (!old_month || !step.id.is_monthly()) {
                push_unique(&mut replay_steps, step.id);
                push_unique(&mut jobs, step.id.job());
            }
        }
    }
    if !replay_steps.is_empty() {
        reasons.push("Chạy lại các bước chưa hoàn tất trong phạm vi gốc; một số bản ghi đã lưu có thể được cập nhật lại từ nguồn mới.".into());
    }
    if old_month && jobs.contains(&Job::Sims) {
        reasons.push(format!(
            "Lịch sử dung lượng mới của bước SIM thuộc tháng {month}, không thay đổi lịch sử tháng cũ."
        ));
    }
    if !run.status.terminal() {
        blocked_reasons.push("Lượt này vẫn đang chạy.".into());
    }
    if jobs.is_empty() {
        blocked_reasons.push("Không có phần lỗi phù hợp để thử lại.".into());
    }
    let target_count = usable.len();
    RetryPlan {
        can_retry: !jobs.is_empty() && run.status.terminal(),
        jobs,
        scope: Scope {
            mode: Mode::Retry,
            source_run_id: Some(run.id),
            target_count: Some(target_count),
            ..Scope::default()
        },
        target_count,
        replay_steps,
        reasons,
        month,
        blocked_reasons,
    }
}

pub(super) fn push_unique<T: PartialEq>(values: &mut Vec<T>, value: T) {
    if !values.contains(&value) {
        values.push(value);
    }
}

pub(super) fn digits(value: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&value.len()) && value.bytes().all(|byte| byte.is_ascii_digit())
}

pub(super) fn normalize_identifier(value: &str) -> String {
    let raw = value.trim().trim_start_matches('+');
    if let Some(suffix) = raw.strip_prefix('0').filter(|suffix| digits(suffix, 9, 10)) {
        format!("84{suffix}")
    } else {
        raw.into()
    }
}

fn vietnam_offset() -> FixedOffset {
    FixedOffset::east_opt(7 * 3600).expect("UTC+07 is a valid offset")
}

pub(super) fn month_at(at: DateTime<Utc>) -> String {
    at.with_timezone(&vietnam_offset())
        .format("%Y-%m")
        .to_string()
}

pub(super) fn current_month() -> String {
    month_at(Utc::now())
}

pub(super) fn filter_date(value: &str, end: bool) -> Option<DateTime<Utc>> {
    if value.len() == 10
        && let Ok(date) = NaiveDate::parse_from_str(value, "%Y-%m-%d")
    {
        let local = if end {
            date.and_hms_milli_opt(23, 59, 59, 999)?
        } else {
            date.and_hms_opt(0, 0, 0)?
        };
        return vietnam_offset()
            .from_local_datetime(&local)
            .single()
            .map(|at| at.to_utc());
    }
    DateTime::parse_from_rfc3339(value)
        .map(|at| at.to_utc())
        .ok()
        .or_else(|| value.parse::<NaiveDateTime>().ok().map(|at| at.and_utc()))
}

pub(super) fn timestamp(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Millis, true)
}

pub(super) fn serialize_at<S: Serializer>(
    at: &DateTime<Utc>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&timestamp(*at))
}

pub(super) fn serialize_optional_at<S: Serializer>(
    at: &Option<DateTime<Utc>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    at.map(timestamp).serialize(serializer)
}

pub(super) fn truncate(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}

pub(super) fn safe_message(value: &str) -> String {
    static FILTERS: OnceLock<[Regex; 3]> = OnceLock::new();
    let [bearer, token, assignment] = FILTERS.get_or_init(|| {
        [
            Regex::new(r#"(?i)Bearer\s+[^\s"',;]+"#).unwrap(),
            Regex::new(r"\beyJ[\w-]+\.[\w-]+\.[\w-]+\b").unwrap(),
            Regex::new(r#"(?i)((?:password|secret|api[_-]?key|access[_-]?token|id[_-]?token|refresh[_-]?token|token|authorization)["']?\s*[:=]\s*["']?)[^\s"',;&]+"#).unwrap(),
        ]
    });
    let value = bearer.replace_all(value, "Bearer [redacted]");
    let value = token.replace_all(&value, "[redacted]");
    truncate(&assignment.replace_all(&value, "1[redacted]"), 1000)
}

pub(super) fn bytes_to_mb(value: &Value) -> Option<f64> {
    let bytes = match value {
        Value::Number(number) => number.as_f64()?,
        Value::String(text) if digits(text.trim(), 1, usize::MAX) => text.trim().parse().ok()?,
        _ => return None,
    };
    if !(0.0..=9_007_199_254_740_991.0).contains(&bytes) || bytes.fract() != 0.0 {
        return None;
    }
    Some(((bytes / 1_048_576.0) * 100.0).round() / 100.0)
}

pub(super) fn valid_mb(value: &Value) -> Option<f64> {
    let mb = match value {
        Value::Number(number) => number.as_f64()?,
        Value::String(text) => {
            let text = text.trim();
            let (whole, decimals) = text.split_once('.').unwrap_or((text, "0"));
            if !digits(whole, 1, usize::MAX) || !digits(decimals, 1, usize::MAX) {
                return None;
            }
            text.parse().ok()?
        }
        _ => return None,
    };
    let rounded = (mb * 100.0).round() / 100.0;
    (rounded.is_finite() && mb >= 0.0).then_some(rounded)
}
