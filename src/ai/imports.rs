use std::collections::HashSet;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use crate::{
    AppState,
    auth::Account,
    error::{ApiError, ApiResult},
    query::Params,
};

use super::{Page, Slot, ensure_conversation, iso, locked_conversation, touch, uuid};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ImportRow {
    row: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) phone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) imsi: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    internal_imsi: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Mapping {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    phone: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    imsi: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    internal_imsi: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Input {
    request_id: String,
    filename: String,
    sheet: String,
    mapping: Mapping,
    pub(super) rows: Vec<ImportRow>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct ResolvedRow {
    #[serde(flatten)]
    input: ImportRow,
    sim_id: Uuid,
}

pub(super) fn normalize_identifier(value: &str) -> String {
    value
        .chars()
        .filter(|&c| !c.is_whitespace() && !matches!(c, '(' | ')' | '.' | '-' | '\u{feff}'))
        .collect()
}

pub(super) fn phone_forms(value: &str) -> Vec<String> {
    let mut forms = vec![value.to_owned()];
    if let Some(local) = value
        .trim_start_matches('+')
        .strip_prefix("84")
        .filter(|n| digits(n, 9, 10))
    {
        forms.extend([
            format!("84{local}"),
            format!("+84{local}"),
            format!("0{local}"),
        ]);
    } else if let Some(local) = value.strip_prefix('0').filter(|n| digits(n, 9, 10)) {
        forms.extend([format!("84{local}"), format!("+84{local}")]);
    }
    forms.sort();
    forms.dedup();
    forms
}

fn digits(value: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&value.len()) && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn input_error(path: &str, error: impl Into<String>) -> ApiError {
    ApiError::bad("Dữ liệu nhập không hợp lệ")
        .with_field("issues", json!([{"path":path,"message":error.into()}]))
}

impl ImportRow {
    fn normalize(&mut self) -> bool {
        for value in [&mut self.phone, &mut self.imsi, &mut self.internal_imsi]
            .into_iter()
            .flatten()
        {
            *value = normalize_identifier(value);
        }
        (1..=1_048_576).contains(&self.row)
            && (self.phone.is_some() || self.imsi.is_some() || self.internal_imsi.is_some())
            && self
                .phone
                .as_ref()
                .is_none_or(|value| digits(value.strip_prefix('+').unwrap_or(value), 9, 15))
            && self.imsi.as_ref().is_none_or(|value| digits(value, 15, 15))
            && self
                .internal_imsi
                .as_ref()
                .is_none_or(|value| digits(value, 10, 10))
    }
}

fn reject_nulls(value: &Value, path: &str) -> ApiResult<()> {
    if let Some(object) = value.as_object() {
        for (key, value) in object {
            if value.is_null() {
                return Err(input_error(
                    &format!("{path}.{key}"),
                    "Định danh không hợp lệ",
                ));
            }
        }
    }
    Ok(())
}

pub(super) fn parse_input(value: Value) -> ApiResult<Input> {
    reject_nulls(&value["mapping"], "mapping")?;
    if let Some(rows) = value["rows"].as_array() {
        for (index, row) in rows.iter().enumerate() {
            reject_nulls(row, &format!("rows.{index}"))?;
        }
    }
    let mut input: Input =
        serde_json::from_value(value).map_err(|error| input_error("", error.to_string()))?;
    uuid(&input.request_id).map_err(|_| input_error("requestId", "Mã yêu cầu không hợp lệ"))?;
    input.filename = input.filename.trim().to_owned();
    input.sheet = input.sheet.trim().to_owned();
    if input.filename.is_empty()
        || input.filename.encode_utf16().count() > 255
        || input.filename.chars().any(|c| c < ' ')
        || !input
            .filename
            .rsplit_once('.')
            .is_some_and(|(_, extension)| {
                ["xlsx", "xls", "csv"].contains(&extension.to_ascii_lowercase().as_str())
            })
    {
        return Err(input_error(
            "filename",
            "Tên tệp Excel hoặc CSV không hợp lệ",
        ));
    }
    if input.sheet.is_empty() || input.sheet.encode_utf16().count() > 100 {
        return Err(input_error("sheet", "Tên trang tính không hợp lệ"));
    }
    let columns = [
        input.mapping.phone,
        input.mapping.imsi,
        input.mapping.internal_imsi,
    ];
    let mut indexes = HashSet::new();
    if columns.iter().all(Option::is_none)
        || columns
            .into_iter()
            .flatten()
            .any(|index| !(0..=16383).contains(&index) || !indexes.insert(index))
    {
        return Err(input_error(
            "mapping",
            "Cần chọn các cột định danh khác nhau",
        ));
    }
    let mut row_ids = HashSet::new();
    if input.rows.is_empty() || input.rows.len() > 500 {
        return Err(input_error("rows", "Gửi từ 1 đến 500 dòng"));
    }
    for (index, row) in input.rows.iter_mut().enumerate() {
        if !row.normalize() {
            return Err(input_error(
                &format!("rows.{index}"),
                "Dòng cần ít nhất một định danh hợp lệ",
            ));
        }
        if !row_ids.insert(row.row) {
            return Err(input_error("rows", "Số dòng bị trùng"));
        }
    }
    Ok(input)
}

type Identity = (Uuid, String, Option<String>, Option<String>);

async fn resolve(
    db: &mut PgConnection,
    account: Uuid,
    rows: Vec<ImportRow>,
) -> ApiResult<Vec<ResolvedRow>> {
    let phones: Vec<String> = rows
        .iter()
        .filter_map(|row| row.phone.as_deref())
        .flat_map(phone_forms)
        .collect();
    let imsis: Vec<&str> = rows.iter().filter_map(|row| row.imsi.as_deref()).collect();
    let internals: Vec<&str> = rows
        .iter()
        .filter_map(|row| row.internal_imsi.as_deref())
        .collect();
    let matches: Vec<Identity> = sqlx::query_as("SELECT id,phone_number,imsi,internal_imsi FROM sims
          WHERE account_id=$1 AND (phone_number=ANY($2) OR imsi=ANY($3) OR internal_imsi=ANY($4)) ORDER BY id LIMIT 1501")
        .bind(account).bind(phones).bind(imsis).bind(internals).fetch_all(db).await?;
    let mut issues = Vec::new();
    let mut resolved = Vec::new();
    for row in rows {
        let mut ids = Vec::new();
        if let Some(phone) = &row.phone {
            let forms = phone_forms(phone);
            ids.push(unique(matches.iter().filter(|sim| forms.contains(&sim.1))));
        }
        if let Some(imsi) = &row.imsi {
            ids.push(unique(
                matches.iter().filter(|sim| sim.2.as_ref() == Some(imsi)),
            ));
        }
        if let Some(imsi) = &row.internal_imsi {
            ids.push(unique(
                matches.iter().filter(|sim| sim.3.as_ref() == Some(imsi)),
            ));
        }
        if ids.is_empty() || ids.iter().any(Option::is_none) {
            issues.push(
                json!({"row":row.row,"message":"Định danh không tìm thấy hoặc khớp nhiều SIM"}),
            );
        } else if ids.iter().any(|id| *id != ids[0]) {
            issues.push(json!({"row":row.row,"message":"Các định danh trên cùng dòng không thuộc cùng một SIM"}));
        } else if let Some(sim_id) = ids[0] {
            resolved.push(ResolvedRow { input: row, sim_id });
        }
    }
    if !issues.is_empty() {
        return Err(ApiError::with_status(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Danh sách có lỗi; chưa nhập dòng nào",
        )
        .with_field("issues", json!(issues)));
    }
    Ok(resolved)
}

fn unique<'a>(mut matches: impl Iterator<Item = &'a Identity>) -> Option<Uuid> {
    let id = matches.next()?.0;
    matches.next().is_none().then_some(id)
}

pub(super) async fn source(
    db: &mut PgConnection,
    account: Uuid,
    conversation: Uuid,
    id: Uuid,
) -> ApiResult<(String, Vec<Uuid>, usize)> {
    let (name, stored): (String, Value) = sqlx::query_as(
        "SELECT filename,rows FROM ai_imports WHERE account_id=$1 AND conversation_id=$2 AND id=$3",
    )
    .bind(account)
    .bind(conversation)
    .bind(id)
    .fetch_optional(&mut *db)
    .await?
    .ok_or_else(|| ApiError::bad("Danh sách nhập không thuộc hội thoại hiện tại"))?;
    let original: Vec<ResolvedRow> =
        serde_json::from_value(stored).map_err(|_| ApiError::bad("Danh sách nhập không hợp lệ"))?;
    if original.is_empty()
        || original.len() > 500
        || original.iter().any(|item| !item.input.clone().normalize())
    {
        return Err(ApiError::bad("Danh sách nhập không hợp lệ"));
    }
    let current = resolve(
        db,
        account,
        original.iter().map(|row| row.input.clone()).collect(),
    )
    .await?;
    if current
        .iter()
        .zip(&original)
        .any(|(a, b)| a.sim_id != b.sim_id)
    {
        return Err(ApiError::bad(
            "Định danh trong danh sách đã thay đổi; cần nhập và duyệt lại",
        ));
    }
    let count = current.len();
    let mut ids: Vec<_> = current.into_iter().map(|row| row.sim_id).collect();
    ids.sort();
    ids.dedup();
    Ok((name, ids, count))
}

fn summary(row: &sqlx::postgres::PgRow) -> ApiResult<Value> {
    Ok(json!({"id":row.try_get::<Uuid,_>("id")?,
        "filename":row.try_get::<String,_>("filename")?,"sheet":row.try_get::<String,_>("sheet")?,
        "rowCount":row.try_get::<i32,_>("row_count")?,"simCount":row.try_get::<i32,_>("sim_count")?,
        "createdAt":iso(row.try_get("created_at")?)}))
}

pub(super) async fn create(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
    Json(data): Json<Value>,
) -> ApiResult<impl IntoResponse> {
    let id = uuid(&id)?;
    let input = parse_input(data)?;
    let request = uuid(&input.request_id)?;
    // Struct field order matches the original normalized workbook hash.
    let canonical =
        serde_json::to_vec(&input).map_err(|_| ApiError::bad("Dữ liệu nhập không hợp lệ"))?;
    let digest = hex::encode(Sha256::digest(canonical));
    let mut db = state.db.begin().await?;
    let conversation = locked_conversation(&mut db, account.id, id).await?;
    let existing = sqlx::query("SELECT id,filename,sheet,row_count,sim_count,payload_hash,created_at FROM ai_imports WHERE account_id=$1 AND conversation_id=$2 AND request_id=$3")
        .bind(account.id).bind(id).bind(request).fetch_optional(&mut *db).await?;
    if let Some(existing) = existing {
        if existing.try_get::<String, _>("payload_hash")? != digest {
            return Err(ApiError::conflict("Mã nhập đã được dùng cho dữ liệu khác"));
        }
        db.commit().await?;
        return Ok((StatusCode::CREATED, Json(summary(&existing)?)));
    }
    conversation.idle()?;
    let _slot = Slot::acquire(account.id)?;
    let rows = resolve(&mut db, account.id, input.rows).await?;
    let sim_count = rows
        .iter()
        .map(|entry| entry.sim_id)
        .collect::<HashSet<_>>()
        .len() as i32;
    let row = sqlx::query("INSERT INTO ai_imports(id,account_id,conversation_id,request_id,filename,sheet,mapping,rows,row_count,sim_count,payload_hash)
         VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11) RETURNING id,filename,sheet,row_count,sim_count,created_at")
        .bind(Uuid::new_v4()).bind(account.id).bind(id).bind(request).bind(input.filename).bind(input.sheet)
        .bind(json!(input.mapping)).bind(json!(rows)).bind(rows.len() as i32).bind(sim_count).bind(digest).fetch_one(&mut *db).await?;
    touch(&mut db, account.id, id).await?;
    db.commit().await?;
    Ok((StatusCode::CREATED, Json(summary(&row)?)))
}

pub(super) async fn list(
    State(state): State<AppState>,
    account: Account,
    Path(id): Path<String>,
    params: Params,
) -> ApiResult<Json<Value>> {
    let id = uuid(&id)?;
    let page = Page::read(&params, 20, false)?;
    let mut db = state.db.begin().await?;
    ensure_conversation(&mut db, account.id, id).await?;
    let total: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM ai_imports WHERE account_id=$1 AND conversation_id=$2",
    )
    .bind(account.id)
    .bind(id)
    .fetch_one(&mut *db)
    .await?;
    let rows = sqlx::query("SELECT id,filename,sheet,row_count,sim_count,created_at FROM ai_imports WHERE account_id=$1 AND conversation_id=$2 ORDER BY created_at DESC,id DESC LIMIT $3 OFFSET $4")
        .bind(account.id).bind(id).bind(page.size).bind(page.offset()).fetch_all(&mut *db).await?;
    db.commit().await?;
    Ok(Json(page.listing(
        rows.iter().map(summary).collect::<ApiResult<_>>()?,
        total,
    )))
}
