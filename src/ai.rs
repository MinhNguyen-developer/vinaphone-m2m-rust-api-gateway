//! Durable assistant routes. Business writes require a separate action confirmation.
mod actions;
mod agent;
mod domain;
mod imports;
mod query;
mod resources;

#[cfg(test)]
mod tests;

use std::{
    collections::{HashMap, HashSet},
    net::{IpAddr, SocketAddr},
    sync::{
        Arc, LazyLock, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use axum::{
    Json, Router,
    extract::{ConnectInfo, Extension, Path, State},
    http::{HeaderValue, StatusCode},
    response::{
        IntoResponse, Response, Sse,
        sse::{Event, KeepAlive},
    },
    routing::{get, post},
};
use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgConnection, Row};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::{
    AppState,
    auth::Account,
    error::{ApiError, ApiResult},
    query::Params,
};

use resources::{Lookup, Resolution, SelectedChoice};

const SAFE_FAILURE: &str = "Trợ lý hiện chưa thể xử lý yêu cầu. Vui lòng thử lại sau.";
const CONVERSATION_MISSING: &str = "Không tìm thấy hội thoại";
const PROCESSING: &str = "Hội thoại đang xử lý; vui lòng chờ hoàn tất";

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/ai/conversations", post(create).get(list))
        .route(
            "/ai/conversations/{id}",
            get(conversation).patch(archive).delete(remove),
        )
        .route("/ai/conversations/{id}/messages", post(send))
        .route("/ai/conversations/{id}/messages/stream", post(stream))
        .route(
            "/ai/conversations/{id}/messages/{message}/results/{result}",
            get(read_result),
        )
        .route(
            "/ai/conversations/{id}/imports",
            post(imports::create).get(imports::list),
        )
        .route("/ai/actions/{id}", get(actions::get))
        .route("/ai/actions/{id}/confirm", post(actions::confirm))
        .route("/ai/actions/{id}/cancel", post(actions::cancel))
        .route("/ai/actions/{id}/export", post(actions::export))
}

fn iso(time: DateTime<Utc>) -> String {
    time.to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn uuid(text: &str) -> ApiResult<Uuid> {
    Uuid::parse_str(text)
        .ok()
        .filter(|id| id.hyphenated().to_string().eq_ignore_ascii_case(text))
        .ok_or_else(|| ApiError::bad("Validation failed (uuid is expected)"))
}

#[derive(Clone, Copy)]
struct Page {
    number: i64,
    size: i64,
}

impl Page {
    fn new(number: i64, size: i64, result: bool) -> ApiResult<Self> {
        if !(1..=100_000).contains(&number)
            || !(1..=100).contains(&size)
            || result && ![20, 50, 100].contains(&size)
        {
            return Err(ApiError::bad("Trang hoặc kích thước trang không hợp lệ"));
        }
        Ok(Self { number, size })
    }

    fn read(params: &Params, size: i64, result: bool) -> ApiResult<Self> {
        fn numeric(value: &str) -> ApiResult<i64> {
            let number = value
                .trim()
                .parse::<f64>()
                .map_err(|_| ApiError::bad("Trang hoặc kích thước trang không hợp lệ"))?;
            if !number.is_finite() || number.fract() != 0.0 {
                return Err(ApiError::bad("Trang hoặc kích thước trang không hợp lệ"));
            }
            Ok(number as i64)
        }
        Self::new(
            params.get("page").map(numeric).transpose()?.unwrap_or(1),
            params
                .get("pageSize")
                .map(numeric)
                .transpose()?
                .unwrap_or(size),
            result,
        )
    }

    fn offset(self) -> i64 {
        (self.number - 1) * self.size
    }

    fn listing(self, data: Vec<Value>, total: i64) -> Value {
        json!({"data":data,"total":total,"page":self.number,"pageSize":self.size})
    }
}

#[derive(Default)]
struct Limits {
    active: HashSet<Uuid>,
    turns: HashMap<Uuid, Vec<Instant>>,
    results: HashMap<ResultTracker, ResultWindow>,
}

static LIMITS: LazyLock<Mutex<Limits>> = LazyLock::new(|| Mutex::new(Limits::default()));

struct Slot(Uuid);

fn prune(entries: &mut HashMap<Uuid, Vec<Instant>>, now: Instant) {
    entries.retain(|_, times| {
        times.retain(|time| now.duration_since(*time) < Duration::from_secs(60));
        !times.is_empty()
    });
}

impl Slot {
    fn acquire(account: Uuid) -> ApiResult<Self> {
        let mut limits = LIMITS.lock().unwrap_or_else(|error| error.into_inner());
        let now = Instant::now();
        prune(&mut limits.turns, now);
        if limits.active.contains(&account)
            || limits.active.len() >= 4
            || limits
                .turns
                .get(&account)
                .is_some_and(|times| times.len() >= 10)
        {
            return Err(ApiError::with_status(
                StatusCode::TOO_MANY_REQUESTS,
                "Trợ lý đang bận hoặc bạn đã đạt giới hạn tin nhắn. Vui lòng thử lại sau.",
            ));
        }
        limits.turns.entry(account).or_default().push(now);
        limits.active.insert(account);
        Ok(Self(account))
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        LIMITS
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .active
            .remove(&self.0);
    }
}

#[derive(Eq, Hash, PartialEq)]
enum ResultTracker {
    Peer(IpAddr),
    Account(Uuid),
}

struct ResultWindow {
    hits: Vec<Instant>,
    resets: Instant,
    blocked_until: Option<Instant>,
}

enum Rate {
    Allowed { remaining: usize, reset: u64 },
    Blocked { retry_after: u64 },
}

fn remaining_seconds(until: Instant, now: Instant) -> u64 {
    let remaining = until.saturating_duration_since(now);
    remaining.as_secs() + u64::from(remaining.subsec_nanos() > 0)
}

fn limit_result(tracker: ResultTracker) -> Rate {
    let mut limits = LIMITS.lock().unwrap_or_else(|error| error.into_inner());
    let now = Instant::now();
    let ttl = Duration::from_secs(60);
    limits.results.retain(|_, window| {
        window.blocked_until.is_some_and(|until| until > now)
            || window
                .hits
                .last()
                .is_some_and(|hit| now.duration_since(*hit) < ttl)
    });
    let window = limits
        .results
        .entry(tracker)
        .or_insert_with(|| ResultWindow {
            hits: Vec::new(),
            resets: now + ttl,
            blocked_until: None,
        });
    if let Some(until) = window.blocked_until {
        if until > now {
            return Rate::Blocked {
                retry_after: remaining_seconds(until, now),
            };
        }
        window.blocked_until = None;
        window.hits.clear();
    }
    if window.resets <= now {
        window.resets = now + ttl;
    }
    window.hits.retain(|hit| now.duration_since(*hit) < ttl);
    if window.hits.len() >= 100 {
        window.blocked_until = Some(now + ttl);
        return Rate::Blocked {
            retry_after: ttl.as_secs(),
        };
    }
    window.hits.push(now);
    Rate::Allowed {
        remaining: 100 - window.hits.len(),
        reset: remaining_seconds(window.resets, now),
    }
}

const STREAM_BUFFER: usize = 65_536;
const FRAME_OVERHEAD: usize = 24;

struct StreamOutput {
    sender: mpsc::UnboundedSender<String>,
    buffered: Arc<AtomicUsize>,
    conversation_id: Uuid,
    request_id: Uuid,
    debug: bool,
}

#[derive(Clone, Default)]
struct Emitter(Option<Arc<Mutex<Option<StreamOutput>>>>);

fn stream_data(id: Uuid, request: Uuid, mut event: Value) -> String {
    event["conversationId"] = json!(id);
    event["requestId"] = json!(request);
    event.to_string()
}

impl Emitter {
    fn emit(&self, event: Value) {
        let Some(output) = &self.0 else {
            return;
        };
        let mut guard = output.lock().unwrap_or_else(|error| error.into_inner());
        let Some(output) = guard.as_ref() else {
            return;
        };
        if !output.debug && event["type"] == "activity" {
            return;
        }
        let data = stream_data(output.conversation_id, output.request_id, event);
        let size = data.len() + FRAME_OVERHEAD;
        let queued = output.buffered.fetch_add(size, Ordering::Relaxed);
        if queued + size > STREAM_BUFFER || output.sender.send(data).is_err() {
            // A disconnected or slow reader is detached. The durable turn continues.
            output.buffered.fetch_sub(size, Ordering::Relaxed);
            guard.take();
        }
    }
}

struct Conversation {
    id: Uuid,
    title: String,
    archived_at: Option<DateTime<Utc>>,
    updated_at: DateTime<Utc>,
    last_activity_at: DateTime<Utc>,
    active_turn_id: Option<Uuid>,
    lease_expires_at: Option<DateTime<Utc>>,
}

impl Conversation {
    fn from_row(row: &sqlx::postgres::PgRow) -> ApiResult<Self> {
        Ok(Self {
            id: row.try_get("id")?,
            title: row.try_get("title")?,
            archived_at: row.try_get("archived_at")?,
            updated_at: row.try_get("updated_at")?,
            last_activity_at: row.try_get("last_activity_at")?,
            active_turn_id: row.try_get("active_turn_id")?,
            lease_expires_at: row.try_get("lease_expires_at")?,
        })
    }

    fn view(&self) -> Value {
        json!({"id":self.id,"title":self.title,"updatedAt":iso(self.updated_at),
            "archivedAt":self.archived_at.map(iso),"lastActivityAt":iso(self.last_activity_at)})
    }

    fn idle(&self) -> ApiResult<()> {
        if self.active_turn_id.is_some()
            && self
                .lease_expires_at
                .is_some_and(|lease| lease > Utc::now())
        {
            return Err(ApiError::conflict(PROCESSING));
        }
        Ok(())
    }
}

async fn locked_conversation(
    db: &mut PgConnection,
    account: Uuid,
    id: Uuid,
) -> ApiResult<Conversation> {
    let row =
        sqlx::query("SELECT * FROM ai_conversations WHERE account_id=$1 AND id=$2 FOR UPDATE")
            .bind(account)
            .bind(id)
            .fetch_optional(db)
            .await?
            .ok_or_else(|| ApiError::not_found(CONVERSATION_MISSING))?;
    Conversation::from_row(&row)
}

async fn ensure_conversation(db: &mut PgConnection, account: Uuid, id: Uuid) -> ApiResult<()> {
    if sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM ai_conversations WHERE account_id=$1 AND id=$2)",
    )
    .bind(account)
    .bind(id)
    .fetch_one(db)
    .await?
    {
        return Ok(());
    }
    Err(ApiError::not_found(CONVERSATION_MISSING))
}

async fn touch(db: &mut PgConnection, account: Uuid, id: Uuid) -> ApiResult<()> {
    sqlx::query("UPDATE ai_conversations SET last_activity_at=clock_timestamp(), updated_at=clock_timestamp() WHERE account_id=$1 AND id=$2")
        .bind(account).bind(id).execute(db).await?;
    Ok(())
}

async fn create(State(state): State<AppState>, account: Account) -> ApiResult<impl IntoResponse> {
    let row = sqlx::query(
        "INSERT INTO ai_conversations(id,account_id,updated_at) VALUES($1,$2,now()) RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(account.id)
    .fetch_one(&state.db)
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(Conversation::from_row(&row)?.view()),
    ))
}

async fn list(
    State(state): State<AppState>,
    account: Account,
    params: Params,
) -> ApiResult<Json<Value>> {
    let page = Page::read(&params, 20, false)?;
    let archived = match params.get("archived") {
        None | Some("false") => false,
        Some("true") => true,
        _ => return Err(ApiError::bad("archived must be a boolean value")),
    };
    let mut db = state.db.begin().await?;
    expire_abandoned(&mut db, account.id, None, Utc::now()).await?;
    let total = sqlx::query_scalar::<_, i64>("SELECT count(*) FROM ai_conversations WHERE account_id=$1 AND (archived_at IS NOT NULL)=$2")
        .bind(account.id).bind(archived).fetch_one(&mut *db).await?;
    let rows = sqlx::query("SELECT * FROM ai_conversations WHERE account_id=$1 AND (archived_at IS NOT NULL)=$2 ORDER BY last_activity_at DESC, id DESC LIMIT $3 OFFSET $4")
        .bind(account.id).bind(archived).bind(page.size).bind(page.offset()).fetch_all(&mut *db).await?;
    db.commit().await?;
    let data = rows
        .iter()
        .map(|row| Ok(Conversation::from_row(row)?.view()))
        .collect::<ApiResult<Vec<_>>>()?;
    Ok(Json(page.listing(data, total)))
}

async fn conversation(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
    params: Params,
) -> ApiResult<Json<Value>> {
    let id = uuid(&id)?;
    let page = Page::read(&params, 50, false)?;
    let mut db = state.db.begin().await?;
    let row = sqlx::query("SELECT * FROM ai_conversations WHERE account_id=$1 AND id=$2")
        .bind(account.id)
        .bind(id)
        .fetch_optional(&mut *db)
        .await?
        .ok_or_else(|| ApiError::not_found(CONVERSATION_MISSING))?;
    let row = Conversation::from_row(&row)?;
    expire_abandoned(&mut db, account.id, Some(id), Utc::now()).await?;
    let total = sqlx::query_scalar::<_, i64>("SELECT count(*) FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND role IN ('user','assistant')")
        .bind(account.id).bind(id).fetch_one(&mut *db).await?;
    let messages = sqlx::query("SELECT * FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND role IN ('user','assistant') ORDER BY created_at DESC,id DESC LIMIT $3 OFFSET $4")
        .bind(account.id).bind(id).bind(page.size).bind(page.offset()).fetch_all(&mut *db).await?;
    let messages = messages
        .iter()
        .rev()
        .map(message_view)
        .collect::<ApiResult<Vec<_>>>()?;
    let action_ids = messages
        .iter()
        .filter_map(|message| message["actionId"].as_str()?.parse().ok())
        .collect::<Vec<Uuid>>();
    let actions = actions::for_messages(&mut db, account.id, id, &action_ids).await?;
    db.commit().await?;
    Ok(Json(
        json!({"id":id,"title":row.title,"archivedAt":row.archived_at.map(iso),
        "total":total,"page":page.number,"pageSize":page.size,"messages":messages,"actions":actions}),
    ))
}

#[derive(Default, Serialize, Deserialize)]
struct ReadEnvelope {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    queries: Vec<query::StoredQuery>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    resolution: Option<Resolution>,
}

fn read_envelope(payload: &Value) -> ApiResult<ReadEnvelope> {
    let envelope = Value::Object(
        ["queries", "resolution"]
            .into_iter()
            .filter_map(|key| {
                payload
                    .get(key)
                    .map(|value| (key.to_string(), value.clone()))
            })
            .collect(),
    );
    if envelope.to_string().len() > 65536 {
        return Err(invalid_reads());
    }
    let envelope: ReadEnvelope = serde_json::from_value(envelope).map_err(|_| invalid_reads())?;
    let mut ids = HashSet::new();
    if envelope.queries.len() > 8
        || envelope
            .queries
            .iter()
            .any(|query| !ids.insert(query.id) || query.validate().is_err())
        || envelope
            .resolution
            .as_ref()
            .is_some_and(|resolution| resolution.validate().is_err())
    {
        return Err(invalid_reads());
    }
    Ok(envelope)
}

fn invalid_reads() -> ApiError {
    ApiError::bad("Kết quả truy vấn không hợp lệ hoặc vượt giới hạn 8 truy vấn / 64 KiB")
}

fn message_view(row: &sqlx::postgres::PgRow) -> ApiResult<Value> {
    let role: String = row.try_get("role")?;
    let status: String = row.try_get("status")?;
    let payload: Option<Value> = row.try_get("payload")?;
    let payload = payload.unwrap_or_default();
    let mut value = json!({"id":row.try_get::<Uuid,_>("id")?, "requestId":row.try_get::<Uuid,_>("request_id")?,
        "role":role,"content":row.try_get::<String,_>("content")?,"status":status,
        "createdAt":iso(row.try_get("created_at")?)});
    if payload["importId"].is_string() {
        for key in ["importId", "importName", "importTotal"] {
            if let Some(item) = payload.get(key) {
                value[key] = item.clone();
            }
        }
    }
    if payload["actionId"].is_string() {
        value["actionId"] = payload["actionId"].clone();
    }
    if payload["exportColumns"].is_array() {
        value["exportColumns"] = payload["exportColumns"].clone();
    }
    if role == "assistant" && status == "completed" {
        let reads = read_envelope(&payload)?;
        if !reads.queries.is_empty() {
            value["queryResults"] = json!(
                reads
                    .queries
                    .into_iter()
                    .map(|query| query.initial)
                    .collect::<Vec<_>>()
            );
        }
        if let Some(resolution) = reads.resolution {
            value["resolution"] = resolution.public();
        }
    }
    Ok(value)
}

#[derive(Deserialize)]
struct ArchiveBody {
    archived: bool,
}

async fn archive(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
    Json(input): Json<Value>,
) -> ApiResult<Json<Value>> {
    let id = uuid(&id)?;
    let input: ArchiveBody = serde_json::from_value(input)
        .map_err(|_| ApiError::bad("archived must be a boolean value"))?;
    let mut db = state.db.begin().await?;
    let row = locked_conversation(&mut db, account.id, id).await?;
    row.idle()?;
    let view = if row.archived_at.is_some() == input.archived {
        row.view()
    } else {
        let row = sqlx::query("UPDATE ai_conversations SET archived_at=CASE WHEN $3 THEN now() END,last_activity_at=now(),updated_at=now() WHERE account_id=$1 AND id=$2 RETURNING *")
            .bind(account.id).bind(id).bind(input.archived).fetch_one(&mut *db).await?;
        Conversation::from_row(&row)?.view()
    };
    db.commit().await?;
    Ok(Json(view))
}

async fn remove(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let id = uuid(&id)?;
    let mut db = state.db.begin().await?;
    locked_conversation(&mut db, account.id, id).await?.idle()?;
    sqlx::query("DELETE FROM ai_conversations WHERE account_id=$1 AND id=$2")
        .bind(account.id)
        .bind(id)
        .execute(&mut *db)
        .await?;
    db.commit().await?;
    Ok(Json(json!({"id":id,"deleted":true})))
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Selection {
    source_message_id: Uuid,
    resolution_id: Uuid,
    candidate_id: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MessageInput {
    request_id: Uuid,
    content: String,
    import_id: Option<Uuid>,
    selection: Option<Selection>,
}

impl MessageInput {
    fn parse(input: Value) -> ApiResult<Self> {
        if input.get("selection").is_some_and(Value::is_null) {
            return Err(ApiError::bad("Lựa chọn tài nguyên không hợp lệ"));
        }
        let mut input: Self = serde_json::from_value(input)
            .map_err(|_| ApiError::bad("Nội dung yêu cầu không hợp lệ"))?;
        input.content = input.content.trim().to_owned();
        if input.content.is_empty() || input.content.encode_utf16().count() > 6000 {
            return Err(ApiError::bad("Nội dung phải từ 1 đến 6000 ký tự"));
        }
        let uuid_v4 =
            |id: Uuid| id.get_version_num() == 4 && id.get_variant() == uuid::Variant::RFC4122;
        if !uuid_v4(input.request_id)
            || input.import_id.is_some_and(|id| !uuid_v4(id))
            || input.selection.as_ref().is_some_and(|choice| {
                [
                    choice.source_message_id,
                    choice.resolution_id,
                    choice.candidate_id,
                ]
                .into_iter()
                .any(|id| !uuid_v4(id))
            })
        {
            return Err(ApiError::bad("Validation failed (uuid v4 is expected)"));
        }
        Ok(input)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TurnOutcome {
    conversation_id: Uuid,
    request_id: Uuid,
    status: String,
}

impl TurnOutcome {
    fn new(conversation_id: Uuid, request_id: Uuid, status: impl Into<String>) -> Self {
        Self {
            conversation_id,
            request_id,
            status: status.into(),
        }
    }
}

async fn send(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
    Json(input): Json<Value>,
) -> ApiResult<impl IntoResponse> {
    let id = uuid(&id)?;
    let input = MessageInput::parse(input)?;
    let outcome = tokio::spawn(run_turn(state, account.id, id, input, Emitter::default()))
        .await
        .map_err(|_| ApiError::internal(SAFE_FAILURE))??;
    Ok((StatusCode::CREATED, Json(outcome)))
}

async fn stream(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
    Json(input): Json<Value>,
) -> ApiResult<Response> {
    let id = uuid(&id)?;
    let input = MessageInput::parse(input)?;
    let request = input.request_id;
    let debug = matches!(
        state.config.app_env.as_str(),
        "development" | "local" | "staging"
    );
    let (sender, mut receiver) = mpsc::unbounded_channel();
    let buffered = Arc::new(AtomicUsize::new(0));
    let observer = Emitter(Some(Arc::new(Mutex::new(Some(StreamOutput {
        sender,
        buffered: buffered.clone(),
        conversation_id: id,
        request_id: request,
        debug,
    })))));
    tokio::spawn(async move {
        let result = run_turn(state, account.id, id, input, observer.clone()).await;
        match result {
            Ok(result) => {
                let mut value = json!({"type":"result","status":result.status});
                if result.request_id != request {
                    value["canonicalRequestId"] = json!(result.request_id);
                }
                observer.emit(value);
            }
            Err(error) => {
                let status = error.status.as_u16();
                let message = if status < 500 {
                    error.message().as_str().unwrap_or(SAFE_FAILURE)
                } else {
                    SAFE_FAILURE
                };
                observer.emit(json!({"type":"error","status":status,"message":message}));
            }
        }
    });
    fn frame(data: String) -> Result<Event, std::convert::Infallible> {
        Ok(Event::default().event("turn").data(data))
    }
    let events = async_stream::stream! {
        yield frame(stream_data(id, request, json!({"type":"ready","debug":debug})));
        while let Some(data) = receiver.recv().await {
            buffered.fetch_sub(data.len() + FRAME_OVERHEAD, Ordering::Relaxed);
            yield frame(data);
        }
    };
    let mut response = Sse::new(events)
        .keep_alive(
            KeepAlive::new()
                .interval(Duration::from_secs(10))
                .text("ping"),
        )
        .into_response();
    response.headers_mut().insert(
        "cache-control",
        HeaderValue::from_static("no-cache, no-transform"),
    );
    response
        .headers_mut()
        .insert("x-accel-buffering", HeaderValue::from_static("no"));
    Ok(response)
}

struct Context {
    conversation: Uuid,
    lookup: Lookup,
    import_id: Option<Uuid>,
    import_total: Option<i32>,
    query_text: Option<String>,
    month_source: Option<Uuid>,
}

struct NewTurn {
    message_id: Uuid,
    history: Vec<Value>,
    context: Context,
    resolution: Option<Resolution>,
}

enum Claim {
    Existing(TurnOutcome),
    New(Box<NewTurn>),
}

async fn lock_account(db: &mut PgConnection, account: Uuid) -> ApiResult<()> {
    sqlx::query("SELECT id FROM accounts WHERE id=$1 FOR UPDATE")
        .bind(account)
        .execute(db)
        .await?;
    Ok(())
}

async fn claim(state: &AppState, account: Uuid, id: Uuid, input: MessageInput) -> ApiResult<Claim> {
    let mut db = state.db.begin().await?;
    sqlx::query("SET LOCAL statement_timeout = '10s'")
        .execute(&mut *db)
        .await?;
    // The account row serializes claims across conversations and gateway processes.
    lock_account(&mut db, account).await?;
    let now = Utc::now();
    expire_abandoned(&mut db, account, None, now).await?;
    let conversation = locked_conversation(&mut db, account, id).await?;
    if conversation.archived_at.is_some() {
        return Err(ApiError::conflict(
            "Hội thoại đã lưu trữ; hãy khôi phục trước khi gửi",
        ));
    }
    let request = input.request_id;
    let existing: Option<(String, String, Option<Value>)> = sqlx::query_as(
        "SELECT status,content,payload FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND request_id=$3 AND role='user'")
        .bind(account).bind(id).bind(request).fetch_optional(&mut *db).await?;
    if let Some((status, content, payload)) = existing {
        let payload = payload.unwrap_or_default();
        let selection = payload
            .get("selection")
            .and_then(|item| serde_json::from_value::<Selection>(item.clone()).ok());
        let stored_import = payload["importId"]
            .as_str()
            .and_then(|value| value.parse::<Uuid>().ok());
        if input.selection.is_some() || selection.is_some() {
            if input.selection != selection
                || input.import_id.is_some() && input.import_id != stored_import
            {
                return Err(ApiError::conflict(
                    "Mã yêu cầu đã được dùng cho lựa chọn khác",
                ));
            }
        } else if content != input.content || input.import_id != stored_import {
            return Err(ApiError::conflict(
                "Mã yêu cầu đã được dùng cho nội dung khác",
            ));
        }
        db.commit().await?;
        return Ok(Claim::Existing(TurnOutcome::new(id, request, status)));
    }
    let (content, import_id, resolution) = match input.selection.as_ref() {
        Some(selection) => {
            match claim_choice(&mut db, account, id, request, selection, input.import_id).await? {
                Choice::Existing(outcome) => {
                    db.commit().await?;
                    return Ok(Claim::Existing(outcome));
                }
                Choice::New(content, resolution) => {
                    (content, resolution.import_id, Some(*resolution))
                }
            }
        }
        None => (input.content, input.import_id, None),
    };
    if sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM ai_conversations WHERE account_id=$1 AND active_turn_id IS NOT NULL AND lease_expires_at>$2)")
        .bind(account).bind(now).fetch_one(&mut *db).await?
    {
        return Err(ApiError::conflict("Tài khoản đang có yêu cầu được xử lý. Vui lòng chờ hoàn tất."));
    }
    let import = if let Some(import_id) = import_id {
        let (name, total) = sqlx::query_as::<_, (String, i32)>("SELECT filename,sim_count FROM ai_imports WHERE account_id=$1 AND conversation_id=$2 AND id=$3")
            .bind(account).bind(id).bind(import_id).fetch_optional(&mut *db).await?
            .ok_or_else(|| ApiError::not_found("Danh sách nhập không thuộc hội thoại"))?;
        Some((import_id, name, total))
    } else {
        None
    };
    let (query_text, month_source) = if resolution.is_none() && agent::month_only(&content) {
        month_context(&mut db, account, id).await?
    } else {
        (None, None)
    };
    let proposed_title = content
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(100)
        .collect::<String>();
    let lock = sqlx::query("UPDATE ai_conversations c SET active_turn_id=$3,lease_expires_at=$4,last_activity_at=$5,updated_at=$5,
        title=CASE WHEN EXISTS(SELECT 1 FROM ai_messages m WHERE m.account_id=$1 AND m.conversation_id=$2 AND m.role='user') THEN c.title ELSE $6 END
        WHERE c.account_id=$1 AND c.id=$2 AND c.active_turn_id IS NULL")
        .bind(account).bind(id).bind(request).bind(now + chrono::Duration::seconds(60)).bind(now).bind(proposed_title)
        .execute(&mut *db).await?;
    if lock.rows_affected() != 1 {
        return Err(ApiError::conflict(
            "Hội thoại đang xử lý yêu cầu khác. Vui lòng thử lại sau.",
        ));
    }
    let mut payload = json!({});
    if let Some(selection) = input.selection {
        payload["selection"] = json!(selection);
    }
    if let Some((import, name, total)) = &import {
        payload["importId"] = json!(import);
        payload["importName"] = json!(name);
        payload["importTotal"] = json!(total);
    }
    let message_id = Uuid::new_v4();
    sqlx::query("INSERT INTO ai_messages(id,account_id,conversation_id,request_id,role,status,content,payload) VALUES($1,$2,$3,$4,'user','processing',$5,$6)")
        .bind(message_id).bind(account).bind(id).bind(request).bind(&content).bind(payload).execute(&mut *db).await?;
    let history: Vec<(String, String)> = sqlx::query_as("SELECT role,content FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND status='completed' AND role IN ('user','assistant') ORDER BY created_at DESC,id DESC LIMIT 23")
        .bind(account).bind(id).fetch_all(&mut *db).await?;
    db.commit().await?;
    let mut history: Vec<Value> = history
        .into_iter()
        .rev()
        .map(|(role, content)| json!({"role":role,"content":cap_text(&content, 6000)}))
        .collect();
    history.push(json!({"role":"user","content":content}));
    let lookup = resolution
        .as_ref()
        .map(|r| r.context.clone())
        .unwrap_or(Lookup {
            user_text: content,
            bindings: Vec::new(),
        });
    Ok(Claim::New(Box::new(NewTurn {
        message_id,
        history,
        resolution,
        context: Context {
            conversation: id,
            lookup,
            import_id,
            import_total: import.map(|(_, _, total)| total),
            query_text,
            month_source,
        },
    })))
}

fn cap_text(input: &str, max_units: usize) -> &str {
    let mut units = 0;
    for (index, character) in input.char_indices() {
        units += character.len_utf16();
        if units > max_units {
            return &input[..index];
        }
    }
    input
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct MonthClarification {
    version: u8,
    source_message_id: Uuid,
}

async fn month_context(
    db: &mut PgConnection,
    account: Uuid,
    conversation: Uuid,
) -> ApiResult<(Option<String>, Option<Uuid>)> {
    let previous: Option<(String, String, Option<Value>)> = sqlx::query_as(
        "SELECT role,status,payload FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND role IN ('user','assistant') ORDER BY created_at DESC,id DESC LIMIT 1")
        .bind(account).bind(conversation).fetch_optional(&mut *db).await?;
    let Some((role, status, Some(payload))) = previous else {
        return Ok((None, None));
    };
    if role != "assistant" || status != "completed" {
        return Ok((None, None));
    }
    let Ok(marker) =
        serde_json::from_value::<MonthClarification>(payload["monthClarification"].clone())
    else {
        return Ok((None, None));
    };
    if marker.version != 1 {
        return Ok((None, None));
    }
    let original: Option<String> = sqlx::query_scalar("SELECT content FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND id=$3 AND role='user' AND status='completed'")
        .bind(account).bind(conversation).bind(marker.source_message_id).fetch_optional(db).await?;
    let source = original.as_ref().map(|_| marker.source_message_id);
    Ok((original, source))
}

enum Choice {
    Existing(TurnOutcome),
    New(String, Box<Resolution>),
}

async fn claim_choice(
    db: &mut PgConnection,
    account: Uuid,
    id: Uuid,
    request: Uuid,
    choice: &Selection,
    import: Option<Uuid>,
) -> ApiResult<Choice> {
    let source: Option<Value> = sqlx::query_scalar::<_, Option<Value>>("SELECT payload FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND id=$3 AND role='assistant' AND status='completed' FOR UPDATE")
        .bind(account).bind(id).bind(choice.source_message_id).fetch_optional(&mut *db).await?.flatten();
    let Some(mut payload) = source else {
        return Err(ApiError::not_found("Không tìm thấy yêu cầu lựa chọn"));
    };
    let mut resolution = read_envelope(&payload)?
        .resolution
        .filter(|r| r.id == choice.resolution_id)
        .ok_or_else(|| ApiError::not_found("Không tìm thấy yêu cầu lựa chọn"))?;
    if import.is_some() && import != resolution.import_id {
        return Err(ApiError::conflict(
            "Không thể đổi danh sách của yêu cầu đã lưu",
        ));
    }
    if let Some(previous) = &resolution.selection {
        if previous.candidate_id != choice.candidate_id {
            return Err(ApiError::conflict(
                "Lựa chọn đã được dùng cho tài nguyên khác",
            ));
        }
        let status: String = sqlx::query_scalar("SELECT status FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND request_id=$3 AND role='user'")
            .bind(account).bind(id).bind(previous.request_id).fetch_optional(db).await?
            .ok_or_else(|| ApiError::conflict("Lựa chọn không còn khả dụng"))?;
        return Ok(Choice::Existing(TurnOutcome::new(
            id,
            previous.request_id,
            status,
        )));
    }
    let binding = resources::verify_choice(db, account, &resolution, choice.candidate_id).await?;
    resolution.status = "selected".to_string();
    resolution.selected_id = Some(binding.id);
    resolution.selection = Some(SelectedChoice {
        candidate_id: binding.id,
        request_id: request,
    });
    payload["resolution"] = json!(resolution);
    read_envelope(&payload)?;
    sqlx::query("UPDATE ai_messages SET payload=$4 WHERE account_id=$1 AND conversation_id=$2 AND id=$3 AND role='assistant' AND status='completed'")
        .bind(account).bind(id).bind(choice.source_message_id).bind(payload).execute(db).await?;
    let content = format!(
        "Chọn {}: {}",
        if resolution.resource == resources::Resource::Groups {
            "nhóm"
        } else {
            "mã SIM"
        },
        binding.label
    );
    resolution.context.set(binding);
    Ok(Choice::New(content, Box::new(resolution)))
}

async fn run_turn(
    state: AppState,
    account: Uuid,
    id: Uuid,
    input: MessageInput,
    emit: Emitter,
) -> ApiResult<TurnOutcome> {
    let request = input.request_id;
    let turn = match claim(&state, account, id, input).await? {
        Claim::Existing(result) => return Ok(result),
        Claim::New(turn) => turn,
    };
    emit.emit(json!({"type":"accepted"}));
    let started = Instant::now();
    let result = async {
        let _slot = Slot::acquire(account)?;
        let result = tokio::time::timeout(
            Duration::from_secs(45),
            agent::run(
                &state,
                account,
                &turn.context,
                turn.history,
                turn.resolution,
                &emit,
            ),
        )
        .await
        .map_err(|_| ApiError::with_status(StatusCode::BAD_GATEWAY, SAFE_FAILURE))?;
        let result = result?;
        finish(&state, account, id, request, turn.message_id, result).await
    }
    .await;
    match result {
        Ok(outcome) => {
            tracing::info!(%account, conversation_id=%id, request_id=%request, status=%outcome.status, elapsed_ms=started.elapsed().as_millis(), "ai_turn_completed");
            Ok(outcome)
        }
        Err(error) => {
            tracing::warn!(%account, conversation_id=%id, request_id=%request, status=%error.status, elapsed_ms=started.elapsed().as_millis(), "ai_turn_failed");
            fail(&state, account, id, request).await?;
            if [
                StatusCode::TOO_MANY_REQUESTS,
                StatusCode::SERVICE_UNAVAILABLE,
            ]
            .contains(&error.status)
            {
                return Err(ApiError::with_status(error.status, SAFE_FAILURE));
            }
            Ok(TurnOutcome::new(id, request, "failed"))
        }
    }
}

async fn read_result(
    State(state): State<AppState>,
    account: Account,
    peer: Option<Extension<ConnectInfo<SocketAddr>>>,
    Path(ids): Path<(String, String, String)>,
    params: Params,
) -> Response {
    let tracker = peer.map_or(
        ResultTracker::Account(account.id),
        |Extension(ConnectInfo(address))| ResultTracker::Peer(address.ip()),
    );
    let (remaining, reset) = match limit_result(tracker) {
        Rate::Allowed { remaining, reset } => (remaining, reset),
        Rate::Blocked { retry_after } => {
            let mut response = ApiError::with_status(
                StatusCode::TOO_MANY_REQUESTS,
                "ThrottlerException: Too Many Requests",
            )
            .into_response();
            response
                .headers_mut()
                .insert("retry-after", HeaderValue::from(retry_after));
            return response;
        }
    };
    let mut response = read_result_body(&state, account.id, ids, &params)
        .await
        .into_response();
    let headers = response.headers_mut();
    headers.insert("x-ratelimit-limit", HeaderValue::from_static("100"));
    headers.insert("x-ratelimit-remaining", HeaderValue::from(remaining));
    headers.insert("x-ratelimit-reset", HeaderValue::from(reset));
    response
}

async fn read_result_body(
    state: &AppState,
    account: Uuid,
    (id, message, result): (String, String, String),
    params: &Params,
) -> ApiResult<Json<Value>> {
    let (id, message, result) = (uuid(&id)?, uuid(&message)?, uuid(&result)?);
    let page = Page::read(params, 20, true)?;
    let mut db = state.db.begin().await?;
    ensure_conversation(&mut db, account, id).await?;
    let payload: Option<Value> = sqlx::query_scalar::<_, Option<Value>>("SELECT payload FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND id=$3 AND role='assistant' AND status='completed'")
        .bind(account).bind(id).bind(message).fetch_optional(&mut *db).await?.flatten();
    let stored = read_envelope(&payload.unwrap_or_default())?
        .queries
        .into_iter()
        .find(|stored| stored.id == result)
        .ok_or_else(|| ApiError::not_found("Không tìm thấy kết quả"))?;
    db.commit().await?;
    Ok(Json(query::hydrate(state, account, stored, page).await?))
}

async fn release_lease(
    db: &mut PgConnection,
    account: Uuid,
    id: Uuid,
    request: Uuid,
) -> ApiResult<bool> {
    // Ownership and expiration are checked before either durable write.
    let result = sqlx::query("UPDATE ai_conversations SET active_turn_id=NULL,lease_expires_at=NULL,last_activity_at=clock_timestamp(),updated_at=clock_timestamp() WHERE account_id=$1 AND id=$2 AND active_turn_id=$3 AND lease_expires_at > clock_timestamp()")
        .bind(account).bind(id).bind(request).execute(db).await?;
    Ok(result.rows_affected() == 1)
}

async fn finish(
    state: &AppState,
    account: Uuid,
    id: Uuid,
    request: Uuid,
    message: Uuid,
    result: agent::Outcome,
) -> ApiResult<TurnOutcome> {
    let mut db = state.db.begin().await?;
    if !release_lease(&mut db, account, id, request).await? {
        expire_abandoned(&mut db, account, Some(id), Utc::now()).await?;
        db.commit().await?;
        return Ok(TurnOutcome::new(id, request, "failed"));
    }
    let mut payload = serde_json::to_value(ReadEnvelope {
        queries: result.queries,
        resolution: result.resolution,
    })
    .map_err(|_| invalid_reads())?;
    read_envelope(&payload)?;
    if let Some(prepared) = result.prepared {
        if payload.get("resolution").is_some() {
            return Err(ApiError::conflict(
                "Không thể vừa chọn tài nguyên vừa chuẩn bị thao tác",
            ));
        }
        payload =
            json!({"actionId":actions::insert(&mut db, account, id, message, prepared).await?});
    }
    sqlx::query("UPDATE ai_messages SET status='completed' WHERE account_id=$1 AND conversation_id=$2 AND request_id=$3 AND id=$4 AND role='user' AND status='processing'")
        .bind(account).bind(id).bind(request).bind(message).execute(&mut *db).await?;
    if let Some(source) = result.month_source {
        let source_message_id = source.unwrap_or(message);
        let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND id=$3 AND role='user' AND status='completed')")
            .bind(account).bind(id).bind(source_message_id).fetch_one(&mut *db).await?;
        if !exists {
            return Err(ApiError::conflict(
                "Yêu cầu gốc để chọn tháng không còn khả dụng",
            ));
        }
        payload["monthClarification"] = json!(MonthClarification {
            version: 1,
            source_message_id
        });
    }
    if let Some(columns) = result.export_columns {
        payload["exportColumns"] = columns;
    }
    sqlx::query("INSERT INTO ai_messages(id,account_id,conversation_id,request_id,role,status,content,payload) VALUES($1,$2,$3,$4,'assistant','completed',$5,$6)")
        .bind(Uuid::new_v4()).bind(account).bind(id).bind(request).bind(cap_text(&result.content, 6000)).bind(payload).execute(&mut *db).await?;
    db.commit().await?;
    Ok(TurnOutcome::new(id, request, "completed"))
}

async fn fail(state: &AppState, account: Uuid, id: Uuid, request: Uuid) -> ApiResult<()> {
    let mut db = state.db.begin().await?;
    if !release_lease(&mut db, account, id, request).await? {
        expire_abandoned(&mut db, account, Some(id), Utc::now()).await?;
    } else {
        sqlx::query("UPDATE ai_messages SET status='failed' WHERE account_id=$1 AND conversation_id=$2 AND request_id=$3 AND role='user' AND status='processing'")
            .bind(account).bind(id).bind(request).execute(&mut *db).await?;
        sqlx::query("INSERT INTO ai_messages(id,account_id,conversation_id,request_id,role,status,content) VALUES($1,$2,$3,$4,'assistant','failed',$5)")
            .bind(Uuid::new_v4()).bind(account).bind(id).bind(request).bind(SAFE_FAILURE).execute(&mut *db).await?;
    }
    db.commit().await?;
    Ok(())
}

async fn expire_abandoned(
    db: &mut PgConnection,
    account: Uuid,
    id: Option<Uuid>,
    now: DateTime<Utc>,
) -> ApiResult<()> {
    sqlx::query("WITH expired AS MATERIALIZED (
          SELECT id,active_turn_id FROM ai_conversations
          WHERE account_id=$1 AND ($2::uuid IS NULL OR id=$2) AND active_turn_id IS NOT NULL
            AND (lease_expires_at<=$3 OR lease_expires_at IS NULL)
          ORDER BY id LIMIT 100 FOR UPDATE
        ), released AS (
          UPDATE ai_conversations c SET active_turn_id=NULL,lease_expires_at=NULL,updated_at=$3
          FROM expired x WHERE c.account_id=$1 AND c.id=x.id AND c.active_turn_id=x.active_turn_id
          RETURNING c.id,x.active_turn_id
        )
        UPDATE ai_messages m SET status='failed' FROM released r WHERE m.account_id=$1 AND m.conversation_id=r.id
          AND m.request_id=r.active_turn_id AND m.role='user' AND m.status='processing'")
        .bind(account).bind(id).bind(now).execute(db).await?;
    Ok(())
}

pub fn start_background(state: AppState) {
    if !state.config.jobs_enabled {
        return;
    }
    tokio::spawn(async move {
        let elapsed = Utc::now().timestamp().rem_euclid(3600) as u64;
        let next_hour = tokio::time::Instant::now() + Duration::from_secs(3600 - elapsed);
        let mut ticks = tokio::time::interval_at(next_hour, Duration::from_secs(3600));
        ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            ticks.tick().await;
            match cleanup(&state, Utc::now()).await {
                Ok(deleted) => tracing::info!(deleted, "ai_cleanup"),
                Err(error) => tracing::warn!(status=%error.status, "ai_cleanup_failed"),
            }
        }
    });
}

async fn cleanup(state: &AppState, now: DateTime<Utc>) -> ApiResult<u64> {
    let cutoff = now - chrono::Duration::hours(72);
    let mut cursor = None::<Uuid>;
    let mut deleted = 0;
    loop {
        let accounts: Vec<Uuid> = sqlx::query_scalar(
            "SELECT id FROM accounts WHERE ($1::uuid IS NULL OR id>$1) ORDER BY id LIMIT 100",
        )
        .bind(cursor)
        .fetch_all(&state.db)
        .await?;
        for &account in &accounts {
            match cleanup_account(state, account, now, cutoff).await {
                Ok(count) => deleted += count,
                Err(error) => {
                    tracing::warn!(%account, status=%error.status, "ai_cleanup_account_failed")
                }
            }
        }
        if accounts.len() < 100 {
            return Ok(deleted);
        }
        cursor = accounts.last().copied();
    }
}

async fn cleanup_account(
    state: &AppState,
    account: Uuid,
    now: DateTime<Utc>,
    cutoff: DateTime<Utc>,
) -> ApiResult<u64> {
    let mut deleted = 0;
    loop {
        let mut db = state.db.begin().await?;
        lock_account(&mut db, account).await?;
        expire_abandoned(&mut db, account, None, now).await?;
        let count = sqlx::query("WITH candidates AS (
            SELECT id FROM ai_conversations WHERE account_id=$1 AND archived_at IS NULL
              AND last_activity_at<=$2 AND active_turn_id IS NULL ORDER BY id LIMIT 100 FOR UPDATE
            )
            DELETE FROM ai_conversations c USING candidates WHERE c.account_id=$1 AND c.id=candidates.id")
            .bind(account).bind(cutoff).execute(&mut *db).await?.rows_affected();
        db.commit().await?;
        deleted += count;
        if count < 100 {
            return Ok(deleted);
        }
    }
}
