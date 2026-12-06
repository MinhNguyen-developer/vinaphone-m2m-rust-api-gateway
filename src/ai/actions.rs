use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use crate::{
    AppState,
    auth::Account,
    error::{ApiError, ApiResult},
    query::Params,
};

use super::{
    Page,
    domain::{self, Operation, Prepared, Resolved},
    iso, touch, uuid,
};

enum Action {
    Confirm,
    Cancel,
    Export,
}

pub(super) enum ActionError {
    Api(ApiError),
    Sql(sqlx::Error),
}

impl From<ApiError> for ActionError {
    fn from(error: ApiError) -> Self {
        Self::Api(error)
    }
}
impl From<sqlx::Error> for ActionError {
    fn from(error: sqlx::Error) -> Self {
        Self::Sql(error)
    }
}
impl ActionError {
    fn retryable(&self) -> bool {
        matches!(self, Self::Sql(sqlx::Error::Database(error)) if
            error.code().as_deref().is_some_and(|code| ["40001","40P01","23505"].contains(&code)))
    }

    fn api(self) -> ApiError {
        match self {
            Self::Api(error) => error,
            Self::Sql(error) => error.into(),
        }
    }
}

struct Stored {
    id: Uuid,
    conversation: Uuid,
    operation: String,
    status: String,
    command: Value,
    preview: Value,
    snapshot: String,
    result: Option<Value>,
    created: DateTime<Utc>,
    expires: DateTime<Utc>,
}

impl Stored {
    fn from_row(row: &sqlx::postgres::PgRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            conversation: row.try_get("conversation_id")?,
            operation: row.try_get("operation")?,
            status: row.try_get("status")?,
            command: row.try_get("command")?,
            preview: row.try_get("preview")?,
            snapshot: row.try_get("snapshot")?,
            result: row.try_get("result")?,
            created: row.try_get("created_at")?,
            expires: row.try_get("expires_at")?,
        })
    }

    fn expired(&self) -> bool {
        self.status == "pending" && self.expires <= Utc::now()
    }

    fn view(&self, page: Page) -> Value {
        let mut preview = self.preview.clone();
        let rows = preview["rows"]
            .as_array()
            .into_iter()
            .flatten()
            .skip(page.offset() as usize)
            .take(page.size as usize)
            .cloned()
            .collect::<Vec<_>>();
        preview["rows"] = json!(rows);
        let mut view = json!({"id":self.id,"conversationId":self.conversation,"operation":self.operation,
            "status":if self.expired() {"expired"} else {&self.status},"expiresAt":iso(self.expires),
            "createdAt":iso(self.created),"preview":preview,"page":page.number,"pageSize":page.size});
        if let Some(result) = &self.result {
            view["result"] = result.clone();
        }
        view
    }

    async fn set_status(
        &mut self,
        db: &mut PgConnection,
        account: Uuid,
        status: &str,
        result: Option<Value>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE ai_actions SET status=$4,result=coalesce($5,result),updated_at=clock_timestamp()
            WHERE account_id=$1 AND conversation_id=$2 AND id=$3")
            .bind(account).bind(self.conversation).bind(self.id).bind(status).bind(&result).execute(db).await?;
        self.status = status.to_owned();
        if result.is_some() {
            self.result = result;
        }
        Ok(())
    }
}

const DEFAULT_PAGE: Page = Page {
    number: 1,
    size: 50,
};
const MISSING: &str = "Không tìm thấy đề xuất";

pub(super) async fn get(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
    params: Params,
) -> ApiResult<Json<Value>> {
    let page = Page::read(&params, 50, false)?;
    let row = sqlx::query("SELECT * FROM ai_actions WHERE account_id=$1 AND id=$2")
        .bind(account.id)
        .bind(uuid(&id)?)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| ApiError::not_found(MISSING))?;
    Ok(Json(Stored::from_row(&row)?.view(page)))
}

pub(super) async fn for_messages(
    db: &mut PgConnection,
    account: Uuid,
    conversation: Uuid,
    ids: &[Uuid],
) -> ApiResult<Vec<Value>> {
    let rows = sqlx::query("SELECT * FROM ai_actions WHERE account_id=$1 AND conversation_id=$2 AND id=ANY($3) ORDER BY created_at,id LIMIT 100")
        .bind(account).bind(conversation).bind(ids).fetch_all(db).await?;
    rows.iter()
        .map(|row| Ok(Stored::from_row(row)?.view(DEFAULT_PAGE)))
        .collect()
}

pub(super) async fn insert(
    db: &mut PgConnection,
    account: Uuid,
    conversation: Uuid,
    source: Uuid,
    prepared: Prepared,
) -> ApiResult<Uuid> {
    let id = Uuid::new_v4();
    let operation = prepared.command.operation.key();
    let command = serde_json::to_value(prepared.command)
        .map_err(|_| ApiError::bad("Đề xuất không hợp lệ"))?;
    sqlx::query("UPDATE ai_actions SET status='cancelled',updated_at=clock_timestamp() WHERE account_id=$1 AND conversation_id=$2 AND status='pending'")
        .bind(account).bind(conversation).execute(&mut *db).await?;
    sqlx::query("INSERT INTO ai_actions(id,account_id,conversation_id,source_message_id,operation,command,preview,snapshot,expires_at,updated_at)
        VALUES($1,$2,$3,$4,$5,$6,$7,$8,clock_timestamp()+interval '15 minutes',clock_timestamp())")
        .bind(id).bind(account).bind(conversation).bind(source).bind(operation).bind(command)
        .bind(prepared.preview).bind(prepared.snapshot).execute(db).await?;
    Ok(id)
}

pub(super) async fn confirm(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let id = uuid(&id)?;
    let (row, _) = retry(&state, account.id, id, Action::Confirm).await?;
    tracing::info!(account_id=%account.id, action_id=%id, operation=%row.operation, status=%row.status, "ai_action_result");
    if row.status != "succeeded" {
        return Err(ApiError::conflict(
            "Đề xuất đã hết hạn, bị hủy hoặc dữ liệu đã thay đổi. Hãy chuẩn bị đề xuất mới.",
        )
        .with_field("actionId", json!(id))
        .with_field("status", json!(row.status)));
    }
    Ok((StatusCode::CREATED, Json(row.view(DEFAULT_PAGE))))
}

pub(super) async fn cancel(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let (row, _) = retry(&state, account.id, uuid(&id)?, Action::Cancel).await?;
    Ok((StatusCode::CREATED, Json(row.view(DEFAULT_PAGE))))
}

pub(super) async fn export(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let (row, data) = retry(&state, account.id, uuid(&id)?, Action::Export).await?;
    let data = data.ok_or_else(|| {
        ApiError::conflict("Đề xuất export không còn hợp lệ; hãy chuẩn bị lại.")
            .with_field("status", json!(row.status))
    })?;
    Ok((StatusCode::CREATED, Json(data)))
}

async fn retry(
    state: &AppState,
    account: Uuid,
    id: Uuid,
    action: Action,
) -> ApiResult<(Stored, Option<Value>)> {
    for attempt in 0..3 {
        match locked(state, account, id, &action).await {
            Ok(outcome) => return Ok(outcome),
            Err(error) if error.retryable() && attempt < 2 => continue,
            Err(error) => return Err(error.api()),
        }
    }
    unreachable!("last attempt returns its outcome")
}

async fn locked(
    state: &AppState,
    account: Uuid,
    id: Uuid,
    action: &Action,
) -> Result<(Stored, Option<Value>), ActionError> {
    let mut db = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL SERIALIZABLE")
        .execute(&mut *db)
        .await?;
    sqlx::query("SET LOCAL statement_timeout = '20s'")
        .execute(&mut *db)
        .await?;
    let parent: Uuid =
        sqlx::query_scalar("SELECT conversation_id FROM ai_actions WHERE account_id=$1 AND id=$2")
            .bind(account)
            .bind(id)
            .fetch_optional(&mut *db)
            .await?
            .ok_or_else(|| ApiError::not_found(MISSING))?;
    sqlx::query("SELECT id FROM ai_conversations WHERE account_id=$1 AND id=$2 FOR UPDATE")
        .bind(account)
        .bind(parent)
        .fetch_optional(&mut *db)
        .await?
        .ok_or_else(|| ApiError::not_found(super::CONVERSATION_MISSING))?;
    let row = sqlx::query(
        "SELECT * FROM ai_actions WHERE account_id=$1 AND conversation_id=$2 AND id=$3 FOR UPDATE",
    )
    .bind(account)
    .bind(parent)
    .bind(id)
    .fetch_optional(&mut *db)
    .await?
    .ok_or_else(|| ApiError::not_found(MISSING))?;
    let mut row = Stored::from_row(&row)?;
    let export = row.operation == Operation::ExportSims.key();
    match action {
        Action::Confirm if export => return Err(ApiError::bad("Hãy dùng nút Xuất Excel").into()),
        Action::Export if !export => {
            return Err(ApiError::bad("Đề xuất này không phải export").into());
        }
        _ => {}
    }
    if row.expired() {
        row.set_status(&mut db, account, "expired", None).await?;
    }
    if row.status != "pending" {
        db.commit().await?;
        return Ok((row, None));
    }
    if matches!(action, Action::Cancel) {
        touch(&mut db, account, parent).await?;
        row.set_status(&mut db, account, "cancelled", None).await?;
        db.commit().await?;
        return Ok((row, None));
    }

    let command: Resolved = serde_json::from_value(row.command.clone())
        .map_err(|_| ApiError::bad("Đề xuất không hợp lệ"))?;
    if command.operation.key() != row.operation {
        return Err(ApiError::bad("Đề xuất không hợp lệ").into());
    }
    let review = domain::review(&mut db, account, parent, &command).await;
    let matches_snapshot = match review {
        Ok((_, snapshot)) => snapshot == row.snapshot,
        Err(error)
            if [
                StatusCode::BAD_REQUEST,
                StatusCode::NOT_FOUND,
                StatusCode::CONFLICT,
                StatusCode::UNPROCESSABLE_ENTITY,
            ]
            .contains(&error.status) =>
        {
            false
        }
        Err(error) => return Err(error.into()),
    };
    if !matches_snapshot {
        let result =
            (!export).then(|| json!({"message":"Dữ liệu đã thay đổi; hãy chuẩn bị lại đề xuất."}));
        row.set_status(&mut db, account, "stale", result).await?;
        db.commit().await?;
        return Ok((row, None));
    }
    // Review, write and action-state transition share the same serializable transaction.
    let data = match action {
        Action::Export => {
            let data = domain::export(&mut db, account, &command).await?;
            let result = json!({"message":"Đã chuẩn bị dữ liệu export","affected":data["total"],"exportedAt":data["exportedAt"]});
            row.set_status(&mut db, account, "pending", Some(result))
                .await?;
            Some(data)
        }
        Action::Confirm => {
            let result = domain::execute(&mut db, account, &command).await?;
            row.set_status(&mut db, account, "succeeded", Some(result))
                .await?;
            None
        }
        Action::Cancel => unreachable!("cancel returns before review"),
    };
    touch(&mut db, account, parent).await?;
    db.commit().await?;
    Ok((row, data))
}
