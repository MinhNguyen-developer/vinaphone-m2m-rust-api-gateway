use std::{collections::HashSet, sync::LazyLock};

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
use uuid::Uuid;

use super::{domain, query};
use crate::error::{ApiError, ApiResult};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Resource {
    Groups,
    SimCodes,
}

impl Resource {
    pub(super) fn sql_spec(self) -> (&'static str, &'static str, &'static str) {
        // These are the only table and column combinations that become SQL syntax.
        match self {
            Self::Groups => (
                "groups",
                "r.name",
                "(SELECT count(*)::int FROM sim_groups sg JOIN sims s ON s.account_id=$1 AND s.id=sg.sim_id WHERE sg.account_id=$1 AND sg.group_id=r.id)",
            ),
            Self::SimCodes => (
                "sim_codes",
                "r.code",
                "(SELECT count(*)::int FROM sims s WHERE s.account_id=$1 AND s.sim_code_id=r.code)",
            ),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Lookup {
    pub(super) user_text: String,
    pub(super) bindings: Vec<Binding>,
}

impl Lookup {
    pub(super) fn validate(&self) -> ApiResult<()> {
        let mut slots = HashSet::new();
        if self.user_text.encode_utf16().count() > 20000
            || self.bindings.len() > 400
            || self.bindings.iter().any(|binding| {
                !short_text(&binding.slot, 200)
                    || !short_text(&binding.label, 200)
                    || !short_text(&binding.requested, 200)
                    || !slots.insert(&binding.slot)
            })
        {
            return Err(ApiError::bad("Ngữ cảnh tài nguyên không hợp lệ"));
        }
        Ok(())
    }

    pub(super) fn set(&mut self, binding: Binding) {
        self.bindings
            .retain(|existing| existing.slot != binding.slot);
        self.bindings.push(binding);
    }

    pub(super) fn bound(&self, slot: &str) -> Option<&Binding> {
        self.bindings.iter().find(|binding| binding.slot == slot)
    }
}

fn short_text(value: &str, limit: usize) -> bool {
    !value.trim().is_empty() && value.encode_utf16().count() <= limit
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Binding {
    pub(super) slot: String,
    pub(super) resource: Resource,
    pub(super) requested: String,
    pub(super) id: Uuid,
    pub(super) label: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Candidate {
    pub(super) id: Uuid,
    pub(super) label: String,
    pub(super) sim_count: i32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct SelectedChoice {
    pub(super) request_id: Uuid,
    pub(super) candidate_id: Uuid,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Resolution {
    pub(super) version: u8,
    pub(super) id: Uuid,
    pub(super) resource: Resource,
    pub(super) requested: String,
    pub(super) slot: String,
    pub(super) candidates: Vec<Candidate>,
    pub(super) notices: Vec<String>,
    pub(super) status: String,
    pub(super) intent: Intent,
    pub(super) context: Lookup,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) selected_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) import_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) selection: Option<SelectedChoice>,
}

impl Resolution {
    pub(super) fn validate(&self) -> ApiResult<()> {
        self.context.validate()?;
        match &self.intent {
            Intent::Query { input } => input.validate()?,
            Intent::Command { command } => command.validate()?,
        }
        let mut candidates = HashSet::new();
        if self.version != 1
            || !short_text(&self.requested, 200)
            || !short_text(&self.slot, 200)
            || self.candidates.len() > 5
            || self.notices.len() > 20
            || self
                .notices
                .iter()
                .any(|notice| notice.encode_utf16().count() > 2000)
            || self
                .candidates
                .iter()
                .any(|c| !short_text(&c.label, 200) || c.sim_count < 0 || !candidates.insert(c.id))
        {
            return Err(ApiError::bad("Lựa chọn không hợp lệ"));
        }
        match (&*self.status, self.selected_id, &self.selection) {
            ("pending", None, None) => Ok(()),
            ("selected", Some(id), Some(choice))
                if id == choice.candidate_id && candidates.contains(&id) =>
            {
                Ok(())
            }
            _ => Err(ApiError::bad("Lựa chọn không hợp lệ")),
        }
    }

    pub(super) fn public(&self) -> Value {
        let mut preview = json!({"id":self.id,"resource":self.resource,"requested":self.requested,
            "slot":self.slot,"candidates":self.candidates,"notices":self.notices,"status":self.status});
        if let Some(id) = self.selected_id {
            preview["selectedId"] = json!(id);
        }
        preview
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub(super) enum Intent {
    Query { input: Box<query::Input> },
    Command { command: Box<domain::Command> },
}

#[derive(Debug)]
pub(super) struct Required {
    resource: Resource,
    target: String,
    slot: String,
    candidates: Vec<Candidate>,
    notice: &'static str,
}

impl Required {
    fn new(
        resource: Resource,
        target: &str,
        slot: &str,
        candidates: Vec<Candidate>,
        notice: &'static str,
    ) -> Self {
        Self {
            resource,
            target: target.to_owned(),
            slot: slot.to_owned(),
            candidates,
            notice,
        }
    }

    pub(super) fn resolution(
        self,
        intent: Intent,
        context: Lookup,
        import_id: Option<Uuid>,
    ) -> Resolution {
        Resolution {
            version: 1,
            id: Uuid::new_v4(),
            resource: self.resource,
            requested: self.target,
            slot: self.slot,
            candidates: self.candidates,
            notices: vec![self.notice.to_owned()],
            status: "pending".to_owned(),
            selected_id: None,
            selection: None,
            intent,
            context,
            import_id,
        }
    }
}

pub(super) enum Failure {
    Api(ApiError),
    Required(Required),
}

impl From<ApiError> for Failure {
    fn from(error: ApiError) -> Self {
        Self::Api(error)
    }
}

impl From<sqlx::Error> for Failure {
    fn from(error: sqlx::Error) -> Self {
        Self::Api(error.into())
    }
}

pub(super) type Work<T> = Result<T, Failure>;

pub(super) fn normal(value: &str) -> String {
    value
        .nfc()
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .split(|c: char| c.is_whitespace() || c == '\u{feff}')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

const SQL_SPACE: &str =
    "[\\s\u{00a0}\u{1680}\u{2000}-\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}]+";

pub(super) fn sql_normal(column: &'static str) -> String {
    format!("lower(trim(regexp_replace(normalize({column}, NFC), '{SQL_SPACE}', ' ', 'g')))")
}

pub(super) fn like(value: &str) -> String {
    let mut pattern = String::from("%");
    for character in value.chars() {
        if matches!(character, '\\' | '%' | '_') {
            pattern.push('\\');
        }
        pattern.push(character);
    }
    pattern.push('%');
    pattern
}

pub(super) fn has_literal(user: &str, target: &str) -> bool {
    static BEFORE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[\p{L}\p{N}_][._/+@:#-]*$").unwrap());
    static AFTER: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[._/+@:#-]*[\p{L}\p{N}_]").unwrap());
    let source = normal(user);
    let target = normal(target);
    !target.is_empty()
        && source.match_indices(&target).any(|(start, _)| {
            !BEFORE.is_match(&source[..start]) && !AFTER.is_match(&source[start + target.len()..])
        })
}

fn fold(value: &str) -> String {
    normal(value)
        .nfd()
        .filter(|&c| !is_combining_mark(c))
        .map(|c| if c == 'đ' { 'd' } else { c })
        .collect()
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<_> = b.chars().collect();
    let mut previous: Vec<_> = (0..=b.len()).collect();
    let mut next = previous.clone();
    for (i, a) in a.chars().enumerate() {
        next[0] = i + 1;
        for (j, &b) in b.iter().enumerate() {
            next[j + 1] = (next[j] + 1)
                .min(previous[j + 1] + 1)
                .min(previous[j] + usize::from(a != b));
        }
        std::mem::swap(&mut previous, &mut next);
    }
    previous[b.len()]
}

pub(super) async fn by_id(
    db: &mut PgConnection,
    account: Uuid,
    resource: Resource,
    id: Uuid,
) -> ApiResult<Option<(String, Option<String>)>> {
    let (table, label, _) = resource.sql_spec();
    Ok(sqlx::query_as(&format!(
        "SELECT {label},r.description FROM {table} r WHERE r.account_id=$1 AND r.id=$2"
    ))
    .bind(account)
    .bind(id)
    .fetch_optional(db)
    .await?)
}

pub(super) async fn resolve(
    db: &mut PgConnection,
    account: Uuid,
    resource: Resource,
    target: &str,
    slot: &str,
    context: &Lookup,
) -> Work<Binding> {
    context.validate()?;
    if !short_text(target, 200) || !short_text(slot, 200) {
        return Err(ApiError::bad("Ngữ cảnh tài nguyên không hợp lệ").into());
    }
    if let Some(binding) = context.bound(slot) {
        if binding.resource != resource || binding.requested != target {
            return Err(ApiError::conflict("Phạm vi đã chọn không còn khớp").into());
        }
        let current = by_id(db, account, resource, binding.id).await?;
        if current.as_ref().map(|(label, _)| label) != Some(&binding.label) {
            return Err(
                ApiError::conflict("Tài nguyên đã đổi tên hoặc bị xoá; hãy chọn lại").into(),
            );
        }
        return Ok(binding.clone());
    }
    if !has_literal(&context.user_text, target) {
        return Err(
            ApiError::bad("Tên tài nguyên không có trong yêu cầu hiện tại; hãy chọn rõ").into(),
        );
    }
    let (table, label, count) = resource.sql_spec();
    let normalized = sql_normal(label);
    let exact: Vec<(Uuid, String, i32)> = sqlx::query_as(&format!(
        "SELECT r.id,{label},{count} FROM {table} r WHERE r.account_id=$1 AND (r.id::text=$2 OR {normalized}=$3) ORDER BY {label},r.id LIMIT 6"))
        .bind(account).bind(target).bind(normal(target)).fetch_all(&mut *db).await?;
    if exact.len() == 1 {
        let (id, label, _) = exact.into_iter().next().expect("one exact row");
        return Ok(Binding {
            resource,
            requested: target.to_owned(),
            slot: slot.to_owned(),
            id,
            label,
        });
    }
    if !exact.is_empty() {
        return Err(Failure::Required(Required::new(
            resource,
            target,
            slot,
            candidates(exact),
            "Nhiều tên trùng sau chuẩn hoá; hãy chọn đúng tài nguyên.",
        )));
    }
    let total: i64 = sqlx::query_scalar(&format!(
        "SELECT count(*) FROM {table} r WHERE r.account_id=$1"
    ))
    .bind(account)
    .fetch_one(&mut *db)
    .await?;
    if total > 2000 {
        return Err(Failure::Required(Required::new(
            resource,
            target,
            slot,
            vec![],
            "Có hơn 2000 tên; hãy nhập rõ hơn hoặc dùng bảng tìm kiếm phân trang.",
        )));
    }
    let names: Vec<(Uuid, String, i32)> = sqlx::query_as(&format!("SELECT r.id,{label},{count} FROM {table} r WHERE r.account_id=$1 ORDER BY {label},r.id LIMIT 2001"))
        .bind(account).fetch_all(db).await?;
    let wanted = fold(target);
    let mut scored: Vec<_> = names
        .into_iter()
        .filter_map(|row| {
            let name = fold(&row.1);
            let prefix = !wanted.is_empty() && name.starts_with(&wanted);
            let score = distance(&wanted, &name) as f64
                / wanted.chars().count().max(name.chars().count()).max(1) as f64;
            (prefix || score <= 0.4).then_some((row, prefix, score))
        })
        .collect();
    scored.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then(a.2.total_cmp(&b.2))
            .then_with(|| normal(&a.0.1).cmp(&normal(&b.0.1)))
            .then(a.0.0.cmp(&b.0.0))
    });
    Err(Failure::Required(Required::new(
        resource,
        target,
        slot,
        candidates(scored.into_iter().take(5).map(|(row, _, _)| row).collect()),
        "Không tìm thấy tên chính xác. Gợi ý chưa được chọn.",
    )))
}

fn candidates(rows: Vec<(Uuid, String, i32)>) -> Vec<Candidate> {
    rows.into_iter()
        .take(5)
        .map(|(id, label, sim_count)| Candidate {
            id,
            label,
            sim_count,
        })
        .collect()
}

pub(super) async fn verify_choice(
    db: &mut PgConnection,
    account: Uuid,
    resolution: &Resolution,
    id: Uuid,
) -> ApiResult<Binding> {
    resolution.validate()?;
    let candidate = resolution
        .candidates
        .iter()
        .find(|candidate| candidate.id == id)
        .filter(|_| resolution.selected_id.is_none() || resolution.selected_id == Some(id))
        .ok_or_else(|| ApiError::bad("Ứng viên không thuộc lựa chọn"))?;
    let current = by_id(db, account, resolution.resource, id).await?;
    if current.as_ref().map(|(label, _)| label) != Some(&candidate.label) {
        return Err(ApiError::conflict(
            "Tài nguyên đã đổi tên hoặc bị xoá; hãy chọn lại",
        ));
    }
    Ok(Binding {
        resource: resolution.resource,
        requested: resolution.requested.clone(),
        slot: resolution.slot.clone(),
        id,
        label: candidate.label.clone(),
    })
}
