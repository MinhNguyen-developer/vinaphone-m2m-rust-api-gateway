use std::{
    collections::{BTreeSet, HashSet},
    sync::LazyLock,
};

use axum::http::StatusCode;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, Postgres, QueryBuilder, Row};
use uuid::Uuid;

use super::{
    Context, imports, iso,
    resources::{self, Resource, Work},
};
use crate::{
    AppState,
    error::{ApiError, ApiResult},
};

const WRITE_LIMIT: usize = 500;
const EXPORT_LIMIT: usize = 10_000;

const ID_COLUMNS: &[(&str, &str)] = &[
    ("phoneNumber", "Số điện thoại"),
    ("imsi", "IMSI"),
    ("internalImsi", "IMSI nội bộ"),
];

pub(super) const EXPORT_COLUMNS: &[(&str, &str)] = &[
    ("phone", "Số điện thoại"),
    ("imsi", "IMSI"),
    ("internalImsi", "IMSI nội bộ"),
    ("simCode", "Mã SIM"),
    ("groupName", "Nhóm thuê bao"),
    ("simGroups", "Nhóm nội bộ"),
    ("contract", "Mã hợp đồng"),
    ("ratingPlan", "Gói cước"),
    ("usedMB", "Dung lượng đã dùng (MB)"),
    ("activated", "Ngày sử dụng đầu tiên"),
    ("vinaphoneActivatedAt", "Ngày kích hoạt Vinaphone"),
    ("vinaphoneStatus", "Trạng thái Vinaphone"),
    ("status", "Trạng thái nội bộ"),
    ("sogMembership", "Loại gói cước"),
    ("sogMembers", "Thuê bao thành viên"),
    ("note", "Ghi chú"),
];

pub(super) fn columns(items: &[(&str, &str)]) -> Value {
    Value::Array(
        items
            .iter()
            .map(|(key, label)| json!({"key":key,"label":label}))
            .collect(),
    )
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Operation {
    CreateGroup,
    UpdateGroup,
    DeleteGroup,
    AddGroupSims,
    RemoveGroupSims,
    CreateSimCode,
    UpdateSimCode,
    DeleteSimCode,
    AssignSimCode,
    UnassignSimCode,
    SetSimStatus,
    ExportSims,
}

impl Operation {
    pub(super) fn key(self) -> &'static str {
        use Operation::*;
        match self {
            CreateGroup => "create_group",
            UpdateGroup => "update_group",
            DeleteGroup => "delete_group",
            AddGroupSims => "add_group_sims",
            RemoveGroupSims => "remove_group_sims",
            CreateSimCode => "create_sim_code",
            UpdateSimCode => "update_sim_code",
            DeleteSimCode => "delete_sim_code",
            AssignSimCode => "assign_sim_code",
            UnassignSimCode => "unassign_sim_code",
            SetSimStatus => "set_sim_status",
            ExportSims => "export_sims",
        }
    }

    fn title(self) -> &'static str {
        use Operation::*;
        match self {
            CreateGroup => "Tạo nhóm nội bộ",
            UpdateGroup => "Sửa nhóm nội bộ",
            DeleteGroup => "Xóa nhóm nội bộ",
            AddGroupSims => "Thêm SIM vào nhóm",
            RemoveGroupSims => "Gỡ SIM khỏi nhóm",
            CreateSimCode => "Tạo mã SIM",
            UpdateSimCode => "Sửa mã SIM",
            DeleteSimCode => "Xóa mã SIM",
            AssignSimCode => "Gán mã SIM",
            UnassignSimCode => "Gỡ mã SIM",
            SetSimStatus => "Đổi trạng thái quản lý nội bộ",
            ExportSims => "Xuất Excel",
        }
    }

    fn group(self) -> bool {
        matches!(
            self,
            Self::CreateGroup
                | Self::UpdateGroup
                | Self::DeleteGroup
                | Self::AddGroupSims
                | Self::RemoveGroupSims
        )
    }

    fn resource(self) -> Resource {
        if self.group() {
            Resource::Groups
        } else {
            Resource::SimCodes
        }
    }
    fn create(self) -> bool {
        matches!(self, Self::CreateGroup | Self::CreateSimCode)
    }
    fn update(self) -> bool {
        matches!(self, Self::UpdateGroup | Self::UpdateSimCode)
    }
    fn needs_target(self) -> bool {
        !self.create() && !matches!(self, Self::SetSimStatus | Self::ExportSims)
    }
    fn needs_sims(self) -> bool {
        matches!(
            self,
            Self::AddGroupSims
                | Self::RemoveGroupSims
                | Self::AssignSimCode
                | Self::UnassignSimCode
                | Self::SetSimStatus
        )
    }
    fn code_state(self) -> bool {
        matches!(
            self,
            Self::AssignSimCode
                | Self::UnassignSimCode
                | Self::CreateSimCode
                | Self::UpdateSimCode
                | Self::DeleteSimCode
        )
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Scope {
    All,
    Group { target: String },
    SimCode { target: String },
    Identifiers { identifiers: Vec<String> },
    Filters { filters: ExportFilters },
    Import { import_id: Uuid },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Selection {
    Group { target: String },
    Import { import_id: Uuid },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExportFilters {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    status: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    vinaphone_status: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    product_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    contract_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rating_plan_id: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sim_type: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    system_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sog_is_owner: Option<bool>,
}

impl ExportFilters {
    fn valid(&self) -> bool {
        self.status.is_none_or(|status| (1..=8).contains(&status))
            && self
                .vinaphone_status
                .is_none_or(|status| (0..=100).contains(&status))
            && self
                .sim_type
                .is_none_or(|sim_type| [0, 1].contains(&sim_type))
            && self.rating_plan_id.is_none_or(|id| id > 0)
            && [&self.product_code, &self.contract_code, &self.system_status]
                .into_iter()
                .flatten()
                .all(|text| valid_text(text, 200))
            && json!(self)
                .as_object()
                .is_some_and(|value| !value.is_empty())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Command {
    pub(super) operation: Operation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) target: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    identifiers: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    selection: Option<Selection>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    status: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scope: Option<Scope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    columns: Option<Vec<String>>,
}

fn valid_text(value: &str, max: usize) -> bool {
    !value.trim().is_empty() && value.encode_utf16().count() <= max
}

fn identifiers_valid(data: &[String], max: usize) -> bool {
    !data.is_empty() && data.len() <= max && data.iter().all(|value| valid_text(value, 50))
}

pub(super) fn reject_null_fields(value: &Value) -> ApiResult<()> {
    if let Some(fields) = value.as_object() {
        for value in fields.values() {
            if value.is_null() {
                return Err(ApiError::bad("Tham số không được để trống"));
            }
            reject_null_fields(value)?;
        }
    }
    if let Some(items) = value.as_array() {
        for value in items {
            reject_null_fields(value)?;
        }
    }
    Ok(())
}

impl Command {
    pub(super) fn parse(value: Value) -> ApiResult<Self> {
        reject_null_fields(&value)?;
        let mut command: Self = serde_json::from_value(value).map_err(|_| invalid_command())?;
        for value in [&mut command.name, &mut command.target]
            .into_iter()
            .flatten()
        {
            *value = value.trim().to_owned();
        }
        if let Some(identifiers) = &mut command.identifiers {
            identifiers
                .iter_mut()
                .for_each(|text| *text = text.trim().to_owned());
        }
        if let Some(Selection::Group { target }) = &mut command.selection {
            *target = target.trim().to_owned();
        }
        match &mut command.scope {
            Some(Scope::Group { target } | Scope::SimCode { target }) => {
                *target = target.trim().to_owned()
            }
            Some(Scope::Identifiers { identifiers }) => identifiers
                .iter_mut()
                .for_each(|text| *text = text.trim().to_owned()),
            Some(Scope::Filters { filters }) => {
                for text in [
                    &mut filters.product_code,
                    &mut filters.contract_code,
                    &mut filters.system_status,
                ]
                .into_iter()
                .flatten()
                {
                    *text = text.trim().to_owned();
                }
            }
            _ => {}
        }
        command.validate()?;
        Ok(command)
    }

    pub(super) fn validate(&self) -> ApiResult<()> {
        let op = self.operation;
        if self.target.is_some() != op.needs_target()
            || self
                .target
                .as_ref()
                .is_some_and(|target| !valid_text(target, 200))
            || self.name.as_ref().is_some_and(|name| {
                !(op.create() || op.update())
                    || !valid_text(name, if op.group() { 100 } else { 50 })
            })
            || self.description.as_ref().is_some_and(|description| {
                !(op.create() || op.update()) || description.encode_utf16().count() > 4000
            })
            || op.create() && self.name.is_none()
            || op.update() && self.name.is_none() && self.description.is_none()
            || self.status.is_some() != (op == Operation::SetSimStatus)
            || self.status.is_some_and(|status| !(1..=8).contains(&status))
            || self.selection.is_some() && self.identifiers.is_some()
            || op.needs_sims() && self.selection.is_none() && self.identifiers.is_none()
            || !(op.needs_sims() || op.create())
                && (self.selection.is_some() || self.identifiers.is_some())
            || self
                .identifiers
                .as_ref()
                .is_some_and(|ids| !identifiers_valid(ids, 1000))
            || matches!(&self.selection, Some(Selection::Group { target }) if !valid_text(target, 200))
            || self.columns.is_some() != (op == Operation::ExportSims)
            || self.scope.is_some() != (op == Operation::ExportSims)
        {
            return Err(invalid_command());
        }
        if let Some(keys) = &self.columns {
            export_columns(keys)?;
        }
        let scope_valid = match &self.scope {
            Some(Scope::Group { target } | Scope::SimCode { target }) => valid_text(target, 200),
            Some(Scope::Identifiers { identifiers }) => {
                identifiers_valid(identifiers, EXPORT_LIMIT)
            }
            Some(Scope::Filters { filters }) => filters.valid(),
            _ => true,
        };
        if !scope_valid {
            return Err(invalid_command());
        }
        Ok(())
    }
}

fn invalid_command() -> ApiError {
    ApiError::bad("Lệnh không hợp lệ hoặc yêu cầu sửa trường không được phép. Hãy làm rõ yêu cầu.")
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Resolved {
    pub(super) operation: Operation,
    sim_ids: Vec<Uuid>,
    input_count: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    target_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    status: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    columns: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scope_description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source_group_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source_import_id: Option<Uuid>,
}

impl Resolved {
    fn validate(&self) -> ApiResult<()> {
        let op = self.operation;
        if self.target_id.is_some() != op.needs_target()
            || self.name.as_ref().is_some_and(|name| {
                !(op.create() || op.update())
                    || !valid_text(name, if op.group() { 100 } else { 50 })
            })
            || self.description.as_ref().is_some_and(|description| {
                !(op.create() || op.update()) || description.encode_utf16().count() > 4000
            })
            || op.create() && self.name.is_none()
            || op.update() && self.name.is_none() && self.description.is_none()
            || self.status.is_some() != (op == Operation::SetSimStatus)
            || self.status.is_some_and(|status| !(1..=8).contains(&status))
            || self.columns.is_some() != (op == Operation::ExportSims)
            || self.sim_ids.len()
                > if op == Operation::ExportSims {
                    EXPORT_LIMIT
                } else {
                    WRITE_LIMIT
                }
            || self.sim_ids.windows(2).any(|pair| pair[0] >= pair[1])
            || op.needs_sims() && self.sim_ids.is_empty()
            || self.source_group_id.is_some() && !(op.create() || op.needs_sims())
            || self.source_import_id.is_some()
                && !(op.create() || op.needs_sims() || op == Operation::ExportSims)
            || self.source_group_id.is_some() && self.source_import_id.is_some()
        {
            return Err(invalid_command());
        }
        if let Some(keys) = &self.columns {
            export_columns(keys)?;
        }
        Ok(())
    }
}

pub(super) struct Prepared {
    pub(super) command: Resolved,
    pub(super) preview: Value,
    pub(super) snapshot: String,
}

fn numeric_tokens(user: &str) -> Vec<String> {
    static SPAN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\+?[0-9][0-9().\t\p{Zs}-]*").unwrap());
    fn word(c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }
    SPAN.find_iter(user)
        .flat_map(|m| {
            if user[..m.start()].chars().next_back().is_some_and(word)
                || (user[m.end()..].chars().next().is_some_and(word)
                    && !m
                        .as_str()
                        .chars()
                        .next_back()
                        .is_some_and(char::is_whitespace))
            {
                return vec![];
            }
            let span = m.as_str().trim();
            let tokens: Vec<_> = span
                .split_whitespace()
                .map(imports::normalize_identifier)
                .collect();
            if tokens.len() > 1
                && tokens.iter().all(|part| {
                    let digits = part.strip_prefix('+').unwrap_or(part);
                    (10..=16).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit())
                })
            {
                tokens
            } else {
                vec![imports::normalize_identifier(span)]
            }
        })
        .collect()
}

#[cfg(test)]
pub(super) fn identifier_evidence(user: &str, identifier: &str) -> bool {
    evidence_with_tokens(user, &numeric_tokens(user), identifier)
}

fn evidence_with_tokens(user: &str, tokens: &[String], identifier: &str) -> bool {
    let normalized = imports::normalize_identifier(identifier);
    let digits = normalized.strip_prefix('+').unwrap_or(&normalized);
    if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
        tokens
            .iter()
            .any(|token| imports::phone_forms(token).contains(&normalized))
    } else {
        resources::has_literal(user, identifier)
    }
}

async fn scoped_ids(
    db: &mut PgConnection,
    account: Uuid,
    limit: usize,
    group: Option<Uuid>,
    code: Option<&str>,
    filters: Option<&ExportFilters>,
) -> ApiResult<Vec<Uuid>> {
    let mut query = QueryBuilder::<Postgres>::new("SELECT s.id FROM sims s WHERE s.account_id=");
    query.push_bind(account);
    if let Some(group) = group {
        query.push(" AND EXISTS(SELECT 1 FROM sim_groups sg WHERE sg.account_id=s.account_id AND sg.sim_id=s.id AND sg.group_id=").push_bind(group).push(")");
    }
    if let Some(code) = code {
        query.push(" AND s.sim_code_id=").push_bind(code);
    }
    if let Some(filters) = filters {
        for (column, value) in [
            ("status", filters.status),
            ("vinaphone_status", filters.vinaphone_status),
            ("rating_plan_id", filters.rating_plan_id),
            ("sim_type", filters.sim_type),
        ] {
            if let Some(value) = value {
                query
                    .push(" AND s.")
                    .push(column)
                    .push("=")
                    .push_bind(value);
            }
        }
        for (column, value) in [
            ("product_code", &filters.product_code),
            ("contract_code", &filters.contract_code),
            ("system_status", &filters.system_status),
        ] {
            if let Some(value) = value {
                query
                    .push(" AND s.")
                    .push(column)
                    .push("=")
                    .push_bind(value);
            }
        }
        if let Some(value) = filters.sog_is_owner {
            query.push(" AND s.sog_is_owner=").push_bind(value);
        }
    }
    query
        .push(" ORDER BY s.id LIMIT ")
        .push_bind((limit + 1) as i64);
    let ids = query.build_query_scalar::<Uuid>().fetch_all(db).await?;
    if ids.len() > limit {
        return Err(ApiError::bad(format!(
            "Phạm vi SIM vượt giới hạn {limit}; cần thu hẹp phạm vi"
        )));
    }
    Ok(ids)
}

async fn group_members(db: &mut PgConnection, account: Uuid, group: Uuid) -> ApiResult<Vec<Uuid>> {
    let result = sqlx::query_scalar("SELECT sim_id FROM sim_groups WHERE account_id=$1 AND group_id=$2 ORDER BY sim_id LIMIT 501")
        .bind(account).bind(group).fetch_all(db).await?;
    if result.len() > WRITE_LIMIT {
        return Err(ApiError::bad(
            "Nhóm có quá 500 SIM; cần thu hẹp thao tác trước khi xóa",
        ));
    }
    Ok(result)
}

async fn resolve_ids(
    db: &mut PgConnection,
    account: Uuid,
    inputs: &[String],
    limit: usize,
) -> ApiResult<Vec<Uuid>> {
    let values: BTreeSet<_> = inputs
        .iter()
        .map(|text| imports::normalize_identifier(text))
        .collect();
    let phones: Vec<String> = values
        .iter()
        .flat_map(|value| imports::phone_forms(value))
        .collect();
    let ids: Vec<&str> = values.iter().map(String::as_str).collect();
    let rows: Vec<(Uuid, String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT id,phone_number,imsi,internal_imsi FROM sims
        WHERE account_id=$1 AND (phone_number=ANY($2) OR imsi=ANY($3) OR internal_imsi=ANY($3))
        ORDER BY id LIMIT 10001",
    )
    .bind(account)
    .bind(phones)
    .bind(ids)
    .fetch_all(db)
    .await?;
    if rows.len() > EXPORT_LIMIT {
        return Err(ApiError::bad(
            "Quá nhiều SIM khớp định danh; cần thu hẹp phạm vi",
        ));
    }
    let mut index = std::collections::HashMap::<&str, Vec<usize>>::new();
    for (i, row) in rows.iter().enumerate() {
        for value in [Some(row.1.as_str()), row.2.as_deref(), row.3.as_deref()]
            .into_iter()
            .flatten()
        {
            index.entry(value).or_default().push(i);
        }
    }
    let mut resolved = BTreeSet::new();
    let mut missing = Vec::new();
    let mut ambiguous = Vec::new();
    for value in values {
        let forms = imports::phone_forms(&value);
        let candidates: BTreeSet<_> = forms
            .iter()
            .flat_map(|form| index.get(form.as_str()).into_iter().flatten().copied())
            .collect();
        let found: Vec<_> = candidates
            .into_iter()
            .map(|index| &rows[index])
            .filter(|row| {
                forms.contains(&row.1)
                    || row.2.as_ref() == Some(&value)
                    || row.3.as_ref() == Some(&value)
            })
            .collect();
        match found.as_slice() {
            [] => missing.push(value),
            [sim] => {
                resolved.insert(sim.0);
            }
            _ => ambiguous.push(format!(
                "{value} ({})",
                found
                    .iter()
                    .map(|sim| format!(
                        "{} / {}",
                        sim.1,
                        sim.2.as_deref().unwrap_or("Chưa có IMSI")
                    ))
                    .collect::<Vec<_>>()
                    .join("; ")
            )),
        }
    }
    let mut errors = Vec::new();
    if !missing.is_empty() {
        errors.push(format!("Không tìm thấy SIM: {}", missing.join(", ")));
    }
    if !ambiguous.is_empty() {
        errors.push(format!(
            "Định danh trùng nhiều SIM, cần làm rõ: {}",
            ambiguous.join(", ")
        ));
    }
    if !errors.is_empty() {
        return Err(ApiError::bad(errors.join(". ")));
    }
    if resolved.len() > limit {
        return Err(ApiError::bad(format!(
            "Tối đa {limit} SIM cho một thao tác; cần thu hẹp phạm vi"
        )));
    }
    Ok(resolved.into_iter().collect())
}

async fn use_import(
    db: &mut PgConnection,
    account: Uuid,
    context: &Context,
    command: &mut Resolved,
    id: Uuid,
) -> ApiResult<()> {
    if context.import_id != Some(id) {
        return Err(ApiError::bad(
            "Hãy chọn danh sách nhập cho lượt yêu cầu này",
        ));
    }
    let (name, ids, count) = imports::source(db, account, context.conversation, id).await?;
    command.source_import_id = Some(id);
    command.scope_description = Some(format!("Danh sách nhập: {name}"));
    command.sim_ids = ids;
    command.input_count = count;
    Ok(())
}

pub(super) async fn prepare(
    state: &AppState,
    account: Uuid,
    input: &Command,
    context: &Context,
) -> Work<Prepared> {
    input.validate()?;
    let ids = input.identifiers.as_deref().or(match &input.scope {
        Some(Scope::Identifiers { identifiers }) => Some(identifiers.as_slice()),
        _ => None,
    });
    if let Some(ids) = ids {
        let tokens = numeric_tokens(&context.lookup.user_text);
        if ids
            .iter()
            .any(|id| !evidence_with_tokens(&context.lookup.user_text, &tokens, id))
        {
            return Err(ApiError::bad("Định danh đầy đủ không có trong yêu cầu hiện tại; hãy nhập rõ từng SIM hoặc chọn nhóm/danh sách").into());
        }
    }
    let mut db = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .execute(&mut *db)
        .await?;
    sqlx::query("SET LOCAL statement_timeout = '10s'")
        .execute(&mut *db)
        .await?;
    let mut command = Resolved {
        operation: input.operation,
        sim_ids: Vec::new(),
        input_count: 0,
        target_id: None,
        name: input.name.clone(),
        description: input.description.clone(),
        status: input.status,
        columns: input.columns.clone(),
        scope_description: None,
        source_group_id: None,
        source_import_id: None,
    };
    if let Some(target) = &input.target {
        command.target_id = Some(
            resources::resolve(
                &mut db,
                account,
                input.operation.resource(),
                target,
                "target",
                &context.lookup,
            )
            .await?
            .id,
        );
    }
    if let Some(ids) = &input.identifiers {
        command.input_count = ids.len();
        command.sim_ids = resolve_ids(&mut db, account, ids, WRITE_LIMIT).await?;
    }
    match &input.selection {
        Some(Selection::Group { target }) => {
            let group = resources::resolve(
                &mut db,
                account,
                Resource::Groups,
                target,
                "selection.target",
                &context.lookup,
            )
            .await?;
            command.source_group_id = Some(group.id);
            command.sim_ids = group_members(&mut db, account, group.id).await?;
            command.scope_description = Some(format!("Toàn bộ nhóm {}", group.label));
            if command.sim_ids.is_empty() {
                return Err(ApiError::bad("Nhóm nguồn trống, không có SIM để thao tác").into());
            }
        }
        Some(Selection::Import { import_id }) => {
            use_import(&mut db, account, context, &mut command, *import_id).await?
        }
        None => {}
    }
    if let Some(scope) = &input.scope {
        if let Some(columns) = &mut command.columns {
            let mut seen = HashSet::new();
            columns.retain(|key| seen.insert(key.clone()));
        }
        match scope {
            Scope::All => {
                command.scope_description = Some("Toàn bộ SIM trong tài khoản".to_owned());
                command.sim_ids =
                    scoped_ids(&mut db, account, EXPORT_LIMIT, None, None, None).await?;
            }
            Scope::Group { target } => {
                let group = resources::resolve(
                    &mut db,
                    account,
                    Resource::Groups,
                    target,
                    "scope.target",
                    &context.lookup,
                )
                .await?;
                command.scope_description = Some(format!("Nhóm: {}", group.label));
                command.sim_ids =
                    scoped_ids(&mut db, account, EXPORT_LIMIT, Some(group.id), None, None).await?;
            }
            Scope::SimCode { target } => {
                let code = resources::resolve(
                    &mut db,
                    account,
                    Resource::SimCodes,
                    target,
                    "scope.target",
                    &context.lookup,
                )
                .await?;
                command.scope_description = Some(format!("Mã SIM: {}", code.label));
                command.sim_ids = scoped_ids(
                    &mut db,
                    account,
                    EXPORT_LIMIT,
                    None,
                    Some(&code.label),
                    None,
                )
                .await?;
            }
            Scope::Identifiers { identifiers } => {
                command.scope_description = Some("Các SIM được chỉ định".to_owned());
                command.input_count = identifiers.len();
                command.sim_ids = resolve_ids(&mut db, account, identifiers, EXPORT_LIMIT).await?;
            }
            Scope::Filters { filters } => {
                command.scope_description = Some(format!("Bộ lọc: {}", json!(filters)));
                command.sim_ids =
                    scoped_ids(&mut db, account, EXPORT_LIMIT, None, None, Some(filters)).await?;
            }
            Scope::Import { import_id } => {
                use_import(&mut db, account, context, &mut command, *import_id).await?
            }
        }
    } else if command.operation == Operation::DeleteGroup {
        command.sim_ids = group_members(&mut db, account, required_target(&command)?).await?;
    } else if code_membership(&command) {
        let (name, _) = target(&mut db, account, &command)
            .await?
            .ok_or_else(invalid_command)?;
        command.sim_ids =
            scoped_ids(&mut db, account, WRITE_LIMIT, None, Some(&name), None).await?;
    }
    command.sim_ids.sort_unstable();
    let (preview, snapshot) = review(&mut db, account, context.conversation, &command).await?;
    db.commit().await?;
    Ok(Prepared {
        command,
        preview,
        snapshot,
    })
}

fn required_target(command: &Resolved) -> ApiResult<Uuid> {
    command.target_id.ok_or_else(invalid_command)
}
fn code_membership(command: &Resolved) -> bool {
    command.operation == Operation::DeleteSimCode
        || command.operation == Operation::UpdateSimCode && command.name.is_some()
}

async fn target(
    db: &mut PgConnection,
    account: Uuid,
    command: &Resolved,
) -> ApiResult<Option<(String, Option<String>)>> {
    match command.target_id {
        Some(id) => resources::by_id(db, account, command.operation.resource(), id)
            .await?
            .map(Some)
            .ok_or_else(|| ApiError::bad("Đối tượng đã bị xóa hoặc không thuộc tài khoản")),
        None => Ok(None),
    }
}

type SimInfo = (
    Uuid,
    String,
    Option<String>,
    Option<String>,
    i32,
    Option<String>,
);

async fn sims(db: &mut PgConnection, account: Uuid, ids: &[Uuid]) -> ApiResult<Vec<SimInfo>> {
    let sims = sqlx::query_as(
        "SELECT id,phone_number,imsi,internal_imsi,status,sim_code_id FROM sims
        WHERE account_id=$1 AND id=ANY($2) ORDER BY id",
    )
    .bind(account)
    .bind(ids)
    .fetch_all(db)
    .await?;
    if sims.len() != ids.len() {
        return Err(ApiError::conflict(
            "Có SIM đã bị xóa hoặc không thuộc tài khoản; vui lòng chuẩn bị lại",
        ));
    }
    Ok(sims)
}

fn display_identity(sim: &SimInfo) -> Value {
    json!({"phoneNumber":sim.1,"imsi":sim.2.as_deref().unwrap_or("Chưa có IMSI"),
        "internalImsi":sim.3.as_deref().unwrap_or("Chưa có IMSI nội bộ")})
}

fn status_label(status: i32) -> Value {
    [
        "Mới",
        "Chờ xác nhận",
        "Đang hoạt động",
        "Đã hủy",
        "Đã khoá",
        "Chờ huỷ",
        "Chờ thu hồi",
        "Chờ khoá",
    ]
    .get(status.saturating_sub(1) as usize)
    .filter(|_| status > 0)
    .map_or_else(|| json!(status), |text| json!(text))
}

fn stable(value: &Value) -> String {
    match value {
        Value::Object(fields) => {
            let mut keys: Vec<_> = fields.keys().collect();
            keys.sort_unstable();
            let pairs = keys
                .into_iter()
                .map(|key| format!("{}:{}", json!(key), stable(&fields[key])))
                .collect::<Vec<_>>();
            format!("{{{}}}", pairs.join(","))
        }
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(stable).collect::<Vec<_>>().join(",")
        ),
        _ => value.to_string(),
    }
}

fn digest(value: &Value) -> String {
    hex::encode(Sha256::digest(stable(value)))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Cascade {
    configs: usize,
    config_hash: String,
    checks: usize,
    check_hash: String,
    labels: Vec<String>,
}

async fn cascade(
    db: &mut PgConnection,
    account: Uuid,
    group: Option<Uuid>,
    code: Option<&str>,
) -> ApiResult<Cascade> {
    let mut config_hash = Sha256::new();
    let mut check_hash = Sha256::new();
    let mut configs = 0;
    let mut checks = 0;
    let mut labels = Vec::new();
    let mut cursor = None::<Uuid>;
    loop {
        let batch = sqlx::query("SELECT id,label,threshold_mb,sim_id,group_id,product_code,rating_plan_id,sim_code_label,status,
            to_char(created_at,'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS created_iso FROM alert_configs
            WHERE account_id=$1 AND (($2::uuid IS NOT NULL AND group_id=$2) OR ($3::text IS NOT NULL AND sim_code_label=$3))
              AND ($4::uuid IS NULL OR id>$4) ORDER BY id LIMIT 500")
            .bind(account).bind(group).bind(code).bind(cursor).fetch_all(&mut *db).await?;
        configs += batch.len();
        for row in &batch {
            let id: Uuid = row.try_get("id")?;
            cursor = Some(id);
            let label: String = row.try_get("label")?;
            if labels.len() < 20 {
                labels.push(label.clone());
            }
            let item = json!({"id":id,"label":label,"thresholdMB":row.try_get::<i32,_>("threshold_mb")?,
                "simId":row.try_get::<Option<Uuid>,_>("sim_id")?,"groupId":row.try_get::<Option<Uuid>,_>("group_id")?,
                "productCode":row.try_get::<Option<String>,_>("product_code")?,"ratingPlanId":row.try_get::<Option<i32>,_>("rating_plan_id")?,
                "simCodeLabel":row.try_get::<Option<String>,_>("sim_code_label")?,"status":row.try_get::<i32,_>("status")?,
                "createdAt":row.try_get::<String,_>("created_iso")?});
            config_hash.update(stable(&item));
            config_hash.update(b"\n");
        }
        if batch.len() < 500 {
            break;
        }
    }
    if let Some(group) = group {
        let mut cursor = None::<Uuid>;
        loop {
            let batch = sqlx::query("SELECT ac.id,ac.sim_id,ac.alert_id,ac.checked,ac.checked_by,
                to_char(ac.triggered_at,'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS triggered,
                to_char(ac.checked_at,'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS checked_at
                FROM alert_checks ac JOIN alert_configs a ON a.account_id=$1 AND a.id=ac.alert_id
                WHERE ac.account_id=$1 AND a.group_id=$2 AND ($3::uuid IS NULL OR ac.id>$3) ORDER BY ac.id LIMIT 500")
                .bind(account).bind(group).bind(cursor).fetch_all(&mut *db).await?;
            checks += batch.len();
            for row in &batch {
                let id: Uuid = row.try_get("id")?;
                cursor = Some(id);
                let item = json!({"id":id,"simId":row.try_get::<Uuid,_>("sim_id")?,"alertId":row.try_get::<Uuid,_>("alert_id")?,
                    "checked":row.try_get::<bool,_>("checked")?,"triggeredAt":row.try_get::<Option<String>,_>("triggered")?,
                    "checkedAt":row.try_get::<Option<String>,_>("checked_at")?,"checkedBy":row.try_get::<Option<String>,_>("checked_by")?});
                check_hash.update(stable(&item));
                check_hash.update(b"\n");
            }
            if batch.len() < 500 {
                break;
            }
        }
    }
    Ok(Cascade {
        configs,
        config_hash: hex::encode(config_hash.finalize()),
        checks,
        check_hash: hex::encode(check_hash.finalize()),
        labels,
    })
}

pub(super) async fn review(
    db: &mut PgConnection,
    account: Uuid,
    conversation: Uuid,
    command: &Resolved,
) -> ApiResult<(Value, String)> {
    use Operation::*;
    command.validate()?;
    if let Some(group) = command.source_group_id
        && (resources::by_id(db, account, Resource::Groups, group)
            .await?
            .is_none()
            || group_members(db, account, group).await? != command.sim_ids)
    {
        return Err(ApiError::conflict(
            "Thành viên nhóm nguồn đã thay đổi; cần duyệt lại toàn nhóm",
        ));
    }
    if let Some(import) = command.source_import_id {
        let (_, current, _) = imports::source(db, account, conversation, import).await?;
        if current != command.sim_ids {
            return Err(ApiError::conflict(
                "Định danh trong danh sách đã thay đổi; cần nhập và duyệt lại",
            ));
        }
    }
    let op = command.operation;
    let target = target(db, account, command).await?;
    let name = target
        .as_ref()
        .map(|row| row.0.as_str())
        .unwrap_or_default();
    let sims = sims(db, account, &command.sim_ids).await?;
    let mut notices = Vec::new();
    let mut preview_columns = ID_COLUMNS.to_vec();
    let mut preview_rows = sims.iter().map(display_identity).collect::<Vec<_>>();
    let mut description = target
        .as_ref()
        .map(|(name, _)| format!("{}: {name}", if op.group() { "Nhóm" } else { "Mã SIM" }))
        .or_else(|| command.name.clone())
        .unwrap_or_else(|| "Thao tác trên dữ liệu nội bộ của tài khoản hiện tại".to_owned());
    let mut state = json!({"operation":op,"values":{}});
    if let (Some(id), Some((label, description))) = (command.target_id, &target) {
        state["target"] = json!({"id":id,"description":description});
        state["target"][if op.group() { "name" } else { "code" }] = json!(label);
    }
    if let Some(name) = &command.name {
        state["values"]["name"] = json!(name);
    }
    if let Some(description) = &command.description {
        state["values"]["description"] = json!(description);
    }
    if let Some(status) = command.status {
        state["values"]["status"] = json!(status);
    }
    if let Some(columns) = &command.columns {
        state["columns"] = json!(columns);
    }
    state["sims"] = Value::Array(
        sims.iter()
            .map(|sim| {
                if op == ExportSims {
                    return json!({"id":sim.0});
                }
                let mut row =
                    json!({"id":sim.0,"phoneNumber":sim.1,"imsi":sim.2,"internalImsi":sim.3});
                if op == SetSimStatus {
                    row["status"] = json!(sim.4);
                }
                if op.code_state() {
                    row["simCodeLabel"] = json!(sim.5);
                }
                row
            })
            .collect(),
    );
    if let Some(scope) = &command.scope_description {
        notices.push(format!("Phạm vi: {scope}"));
    }
    if command.input_count > 0 {
        notices.push(format!(
            "{} định danh đầu vào, {} SIM thực tế (đã loại trùng).",
            command.input_count,
            sims.len()
        ));
    }
    if op == SetSimStatus {
        let status = command.status.ok_or_else(invalid_command)?;
        if status == 3 && sims.iter().any(|sim| ![2, 3].contains(&sim.4)) {
            return Err(ApiError::bad(
                "Chỉ có thể xác nhận SIM đang chờ xác nhận. SIM đang hoạt động được giữ nguyên.",
            ));
        }
        preview_columns.extend([
            ("before", "Trạng thái nội bộ cũ"),
            ("after", "Trạng thái nội bộ mới"),
        ]);
        for (row, sim) in preview_rows.iter_mut().zip(&sims) {
            row["before"] = status_label(sim.4);
            row["after"] = status_label(status);
        }
        let changed = sims.iter().filter(|sim| sim.4 != status).count();
        notices.push(format!(
            "{changed} SIM cần thay đổi; {} SIM đã ở trạng thái đích.",
            sims.len() - changed
        ));
        if status == 1 {
            notices.push(
                "Chỉ đặt trạng thái Mới; giữ nguyên lịch sử, dung lượng và ngày sử dụng."
                    .to_owned(),
            );
        }
    }
    if matches!(op, AddGroupSims | RemoveGroupSims) {
        let members: Vec<Uuid> = sqlx::query_scalar("SELECT sim_id FROM sim_groups WHERE account_id=$1 AND group_id=$2 AND sim_id=ANY($3) ORDER BY sim_id LIMIT 500")
            .bind(account).bind(required_target(command)?).bind(&command.sim_ids).fetch_all(&mut *db).await?;
        state["membership"] = json!(members);
        let members: HashSet<_> = members.into_iter().collect();
        if op == RemoveGroupSims {
            require_members(&sims, |sim| members.contains(&sim.0), "nhóm")?;
        }
        preview_columns.extend([("before", "Thành viên hiện tại"), ("after", "Kết quả")]);
        for (row, sim) in preview_rows.iter_mut().zip(&sims) {
            row["before"] = json!(if members.contains(&sim.0) {
                name
            } else {
                "Chưa thuộc nhóm"
            });
            row["after"] = json!(if op == AddGroupSims {
                format!("Thuộc nhóm {name}")
            } else {
                format!("Gỡ khỏi {name}")
            });
        }
    }
    if matches!(op, CreateGroup | DeleteGroup) {
        preview_columns.push(("after", "Kết quả"));
        let label = if op == CreateGroup {
            format!("Thuộc nhóm {}", command.name.as_deref().unwrap_or_default())
        } else {
            format!("Gỡ khỏi {name}")
        };
        for row in &mut preview_rows {
            row["after"] = json!(label);
        }
    }
    if op == DeleteGroup {
        let id = required_target(command)?;
        state["membership"] = json!(group_members(db, account, id).await?);
        let cascade = cascade(db, account, Some(id), None).await?;
        notices.push(format!(
            "Bỏ liên kết {} SIM; xóa {} cấu hình cảnh báo và {} lịch sử kiểm tra theo cascade.",
            sims.len(),
            cascade.configs,
            cascade.checks
        ));
        if !cascade.labels.is_empty() {
            notices.push(format!(
                "Cấu hình cảnh báo bị xóa: {}{}",
                cascade.labels.join(", "),
                if cascade.configs > cascade.labels.len() {
                    "…"
                } else {
                    ""
                }
            ));
        }
        state["cascade"] = json!(cascade);
    }
    if matches!(op, CreateSimCode | UpdateSimCode)
        && let Some(name) = &command.name
    {
        let duplicate: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM sim_codes WHERE account_id=$1 AND code=$2 AND ($3::uuid IS NULL OR id<>$3))")
            .bind(account).bind(name).bind(command.target_id).fetch_one(&mut *db).await?;
        if duplicate {
            return Err(ApiError::conflict(format!("Mã SIM \"{name}\" đã tồn tại")));
        }
    }
    if code_membership(command) {
        state["membership"] =
            json!(scoped_ids(db, account, WRITE_LIMIT, None, Some(name), None).await?);
        let refs = cascade(db, account, None, Some(name)).await?;
        if refs.configs > 0 {
            notices.push(format!("{} cấu hình cảnh báo vẫn tham chiếu chuỗi mã {name}: {}. Các cấu hình này không được tự chuyển hoặc xóa.",refs.configs,refs.labels.join(", ")));
        }
        state["alertReferences"] = json!(refs);
    }
    if matches!(
        op,
        AssignSimCode | UnassignSimCode | CreateSimCode | DeleteSimCode
    ) || op == UpdateSimCode && command.name.is_some()
    {
        if op == UnassignSimCode {
            require_members(&sims, |sim| sim.5.as_deref() == Some(name), "mã SIM")?;
        }
        let next = if matches!(op, UnassignSimCode | DeleteSimCode) {
            None
        } else {
            command.name.as_deref().or(Some(name))
        };
        preview_columns.extend([("before", "Mã SIM hiện tại"), ("after", "Mã SIM mới")]);
        for (row, sim) in preview_rows.iter_mut().zip(&sims) {
            row["before"] = json!(sim.5);
            row["after"] = json!(next);
        }
    }
    if op == ExportSims {
        description = command
            .scope_description
            .clone()
            .unwrap_or_else(|| "Các SIM đã chọn".to_owned());
        if let Some(scope) = &command.scope_description {
            state["scopeDescription"] = json!(scope);
        }
        notices.push("Các đối tượng và cột được giữ cố định; giá trị dữ liệu được lấy tại thời điểm xuất file.".to_owned());
        let requested = export_columns(command.columns.as_deref().unwrap_or_default())?;
        notices.push(format!(
            "Cột xuất: {}",
            requested
                .iter()
                .map(|(_, label)| *label)
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    let mut preview = json!({"title":op.title(),"description":description,"columns":columns(&preview_columns),"rows":preview_rows,"total":sims.len(),"notices":notices});
    if op.create() || op.update() {
        let mut changes = Vec::new();
        if let Some(new) = &command.name {
            changes.push(json!({"field":if op.group() {"Tên nhóm"} else {"Mã SIM"},
                "before":target.as_ref().map(|value| &value.0),"after":new}));
        }
        if let Some(new) = &command.description {
            changes.push(json!({"field":"Mô tả","before":target.as_ref().and_then(|value| value.1.as_ref()),"after":new}));
        }
        preview["changes"] = json!(changes);
    }
    Ok((preview, digest(&state)))
}

fn require_members(
    sims: &[SimInfo],
    contains: impl Fn(&SimInfo) -> bool,
    resource: &str,
) -> ApiResult<()> {
    let missing: Vec<_> = sims
        .iter()
        .filter(|sim| !contains(sim))
        .map(|sim| format!("{} / {}", sim.1, sim.2.as_deref().unwrap_or("Chưa có IMSI")))
        .collect();
    if !missing.is_empty() {
        return Err(ApiError::bad(format!(
            "Các SIM không thuộc {resource} được yêu cầu gỡ: {}. Cần điều chỉnh phạm vi.",
            missing.join(", ")
        )));
    }
    Ok(())
}

async fn add_members(
    db: &mut PgConnection,
    account: Uuid,
    group: Uuid,
    ids: &[Uuid],
) -> Result<u64, sqlx::Error> {
    Ok(sqlx::query(
        "INSERT INTO sim_groups(account_id,sim_id,group_id) SELECT $1,s.id,$2 FROM sims s
        WHERE s.account_id=$1 AND s.id=ANY($3) ON CONFLICT (account_id,sim_id,group_id) DO NOTHING",
    )
    .bind(account)
    .bind(group)
    .bind(ids)
    .execute(db)
    .await?
    .rows_affected())
}

pub(super) async fn execute(
    db: &mut PgConnection,
    account: Uuid,
    command: &Resolved,
) -> Result<Value, super::actions::ActionError> {
    use Operation::*;
    command.validate()?;
    let ids = &command.sim_ids;
    let op = command.operation;
    let mut affected = 1;
    match op {
        CreateGroup => {
            let group = Uuid::new_v4();
            sqlx::query("INSERT INTO groups(id,account_id,name,description) VALUES($1,$2,$3,$4)")
                .bind(group)
                .bind(account)
                .bind(&command.name)
                .bind(&command.description)
                .execute(&mut *db)
                .await?;
            add_members(db, account, group, ids).await?;
        }
        UpdateGroup => {
            sqlx::query("UPDATE groups SET name=coalesce($3,name),description=coalesce($4,description) WHERE account_id=$1 AND id=$2")
                .bind(account).bind(required_target(command)?).bind(&command.name).bind(&command.description).execute(db).await?;
        }
        DeleteGroup => {
            sqlx::query("DELETE FROM groups WHERE account_id=$1 AND id=$2")
                .bind(account)
                .bind(required_target(command)?)
                .execute(db)
                .await?;
        }
        AddGroupSims => affected = add_members(db, account, required_target(command)?, ids).await?,
        RemoveGroupSims => {
            affected = sqlx::query(
                "DELETE FROM sim_groups WHERE account_id=$1 AND group_id=$2 AND sim_id=ANY($3)",
            )
            .bind(account)
            .bind(required_target(command)?)
            .bind(ids)
            .execute(db)
            .await?
            .rows_affected();
        }
        CreateSimCode => {
            sqlx::query(
                "INSERT INTO sim_codes(id,account_id,code,description) VALUES($1,$2,$3,$4)",
            )
            .bind(Uuid::new_v4())
            .bind(account)
            .bind(&command.name)
            .bind(&command.description)
            .execute(&mut *db)
            .await?;
            sqlx::query("UPDATE sims SET sim_code_id=$3 WHERE account_id=$1 AND id=ANY($2)")
                .bind(account)
                .bind(ids)
                .bind(&command.name)
                .execute(db)
                .await?;
        }
        UpdateSimCode => {
            // The compound SIM foreign key cascades code renames within this tenant.
            sqlx::query("UPDATE sim_codes SET code=coalesce($3,code),description=coalesce($4,description) WHERE account_id=$1 AND id=$2")
                .bind(account).bind(required_target(command)?).bind(&command.name).bind(&command.description).execute(db).await?;
        }
        DeleteSimCode => {
            let id = required_target(command)?;
            sqlx::query("UPDATE sims SET sim_code_id=NULL WHERE account_id=$1 AND sim_code_id=(SELECT code FROM sim_codes WHERE account_id=$1 AND id=$2)")
                .bind(account).bind(id).execute(&mut *db).await?;
            sqlx::query("DELETE FROM sim_codes WHERE account_id=$1 AND id=$2")
                .bind(account)
                .bind(id)
                .execute(db)
                .await?;
        }
        AssignSimCode => {
            affected = sqlx::query("UPDATE sims s SET sim_code_id=c.code FROM sim_codes c
                WHERE s.account_id=$1 AND c.account_id=$1 AND c.id=$2 AND s.id=ANY($3) AND s.sim_code_id IS DISTINCT FROM c.code")
                .bind(account).bind(required_target(command)?).bind(ids).execute(db).await?.rows_affected();
        }
        UnassignSimCode => {
            affected = sqlx::query("UPDATE sims s SET sim_code_id=NULL FROM sim_codes c
                WHERE s.account_id=$1 AND c.account_id=$1 AND c.id=$2 AND s.id=ANY($3) AND s.sim_code_id=c.code")
                .bind(account).bind(required_target(command)?).bind(ids).execute(db).await?.rows_affected();
        }
        SetSimStatus => {
            affected = sqlx::query("UPDATE sims SET status=$3,confirmed_at=CASE WHEN $3=3 THEN clock_timestamp() AT TIME ZONE 'UTC' ELSE confirmed_at END
                WHERE account_id=$1 AND id=ANY($2) AND status<>$3")
                .bind(account).bind(ids).bind(command.status.ok_or_else(invalid_command)?).execute(db).await?.rows_affected();
        }
        ExportSims => return Err(invalid_command().into()),
    }
    Ok(json!({"message":format!("{} thành công",op.title()),"affected":affected}))
}

fn export_columns(keys: &[String]) -> ApiResult<Vec<(&'static str, &'static str)>> {
    if keys.is_empty() || keys.len() > EXPORT_COLUMNS.len() {
        return Err(ApiError::bad("Cần chọn các cột xuất hợp lệ"));
    }
    let mut seen = HashSet::new();
    keys.iter()
        .filter(|key| seen.insert(*key))
        .map(|key| {
            EXPORT_COLUMNS
                .iter()
                .copied()
                .find(|(name, _)| *name == key)
                .ok_or_else(|| ApiError::bad("Cần chọn các cột xuất hợp lệ"))
        })
        .collect()
}

pub(super) async fn export(
    db: &mut PgConnection,
    account: Uuid,
    command: &Resolved,
) -> ApiResult<Value> {
    command.validate()?;
    if command.operation != Operation::ExportSims {
        return Err(ApiError::with_status(
            StatusCode::BAD_REQUEST,
            "Đề xuất này không phải export",
        ));
    }
    let columns = export_columns(command.columns.as_deref().unwrap_or_default())?;
    // Project only requested columns. Every fragment below is a static expression.
    let mut builder = QueryBuilder::<Postgres>::new("SELECT jsonb_build_object(");
    let mut parts = builder.separated(",");
    for (key, _) in &columns {
        let expression = match *key {
            "phone" => "s.phone_number",
            "imsi" => "s.imsi",
            "internalImsi" => "s.internal_imsi",
            "simCode" => "s.sim_code_id",
            "groupName" => "s.group_name",
            "contract" => "s.contract_code",
            "ratingPlan" => "coalesce(s.rating_plan_name,s.product_code)",
            "usedMB" => "s.used_mb",
            "activated" => "to_char(s.first_used_at,'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')",
            "vinaphoneActivatedAt" => {
                "to_char(s.vinaphone_activated_at,'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')"
            }
            "vinaphoneStatus" => {
                "coalesce(to_jsonb(CASE s.vinaphone_status WHEN 2 THEN 'Đang hoạt động' WHEN 3 THEN 'Khoá 1 chiều' WHEN 4 THEN 'Khoá 2 chiều' WHEN 5 THEN 'Đã hủy' END),to_jsonb(s.system_status),to_jsonb(s.vinaphone_status))"
            }
            "status" => "s.status",
            "sogMembership" => {
                "CASE WHEN s.sog_is_owner THEN 'Chủ nhóm' WHEN s.sog_is_owner=false THEN 'Thành viên' END"
            }
            "sogMembers" => {
                "CASE WHEN s.sog_is_owner AND s.sog_group_id IS NOT NULL THEN coalesce(s.sog_group_name,s.sog_group_id) END"
            }
            "simGroups" => {
                "coalesce((SELECT string_agg(g.name,', ' ORDER BY g.name COLLATE \"C\") FROM sim_groups sg JOIN groups g ON g.account_id=s.account_id AND g.id=sg.group_id WHERE sg.account_id=s.account_id AND sg.sim_id=s.id),'')"
            }
            "note" => "s.note",
            _ => return Err(invalid_command()),
        };
        parts
            .push_bind(*key)
            .push_unseparated("::text,")
            .push_unseparated(expression);
    }
    builder
        .push(") FROM sims s WHERE s.account_id=")
        .push_bind(account)
        .push(" AND s.id=ANY(")
        .push_bind(&command.sim_ids)
        .push(") ORDER BY s.id");
    let mut rows = builder.build_query_scalar::<Value>().fetch_all(db).await?;
    if rows.len() != command.sim_ids.len() {
        return Err(ApiError::conflict(
            "Có SIM trong phạm vi xuất đã bị xóa; cần chuẩn bị lại",
        ));
    }
    for row in &mut rows {
        if let Some(status) = row["status"].as_i64() {
            row["status"] = status_label(status as i32);
        }
    }
    Ok(
        json!({"columns":self::columns(&columns),"rows":rows,"total":rows.len(),"exportedAt":iso(chrono::Utc::now())}),
    )
}
