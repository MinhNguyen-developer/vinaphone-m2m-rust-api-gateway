use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgConnection, Postgres, QueryBuilder};
use uuid::Uuid;

use super::{
    Page, domain, iso,
    resources::{self, Failure, Lookup, Resource, Work},
};
use crate::{
    AppState,
    error::{ApiError, ApiResult},
};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Kind {
    Search,
    Statistics,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Source {
    Sims,
    Groups,
    SimCodes,
}

impl Source {
    fn resource(self) -> Option<Resource> {
        match self {
            Self::Sims => None,
            Self::Groups => Some(Resource::Groups),
            Self::SimCodes => Some(Resource::SimCodes),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Metric {
    Count,
    MonthlyUsage,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum GroupBy {
    Status,
    VinaphoneStatus,
    SimType,
    SogIsOwner,
    Group,
    SimCode,
    RatingPlan,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Field {
    Phone,
    Imsi,
    InternalImsi,
    Status,
    VinaphoneStatus,
    SimType,
    UsedMB,
    MonthlyUsedMB,
    FirstUsedAt,
    ActivatedAt,
    Label,
    SimCount,
    Count,
    Sum,
    Avg,
    Min,
    Max,
    OwnerSum,
}

impl Field {
    // The column identifiers are an exhaustive whitelist shared by all ORDER BY clauses.
    fn key(self) -> &'static str {
        use Field::*;
        match self {
            Phone => "phone",
            Imsi => "imsi",
            InternalImsi => "internalImsi",
            Status => "status",
            VinaphoneStatus => "vinaphoneStatus",
            SimType => "simType",
            UsedMB => "usedMB",
            MonthlyUsedMB => "monthlyUsedMB",
            FirstUsedAt => "firstUsedAt",
            ActivatedAt => "activatedAt",
            Label => "label",
            SimCount => "simCount",
            Count => "count",
            Sum => "sum",
            Avg => "avg",
            Min => "min",
            Max => "max",
            OwnerSum => "ownerSum",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Direction {
    Asc,
    Desc,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Sort {
    field: Field,
    direction: Direction,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Match {
    Exact,
    Contains,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Identifier {
    value: String,
    r#match: Match,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum SogRole {
    Owner,
    Member,
    Unknown,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum GroupMatch {
    Any,
    All,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct NumberRange {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    max: Option<f64>,
}

impl NumberRange {
    fn valid(&self) -> bool {
        (self.min.is_some() || self.max.is_some())
            && [self.min, self.max]
                .into_iter()
                .flatten()
                .all(|number| number.is_finite() && number >= 0.0)
            && self.min.zip(self.max).is_none_or(|(min, max)| min <= max)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct DateRange {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    to: Option<String>,
}

fn parsed_day(value: &str) -> Option<NaiveDate> {
    if value.len() != 10 || value.starts_with("0000") {
        return None;
    }
    let day = NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()?;
    (day.format("%Y-%m-%d").to_string() == value).then_some(day)
}

impl DateRange {
    fn valid(&self) -> bool {
        (self.from.is_some() || self.to.is_some())
            && [&self.from, &self.to]
                .into_iter()
                .flatten()
                .all(|value| parsed_day(value).is_some())
            && self
                .from
                .as_ref()
                .zip(self.to.as_ref())
                .is_none_or(|(from, to)| from <= to)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Filters {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    phone: Option<Identifier>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    imsi: Option<Identifier>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    internal_imsi: Option<Identifier>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    statuses: Option<Vec<i32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    vinaphone_statuses: Option<Vec<i32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sim_types: Option<Vec<i32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sog_roles: Option<Vec<SogRole>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    system_statuses: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    product_codes: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    contract_codes: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    groups: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    group_match: Option<GroupMatch>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sim_codes: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rating_plan_ids: Option<Vec<i32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rating_plan_names: Option<Vec<String>>,
    #[serde(default, rename = "usedMB", skip_serializing_if = "Option::is_none")]
    used_mb: Option<NumberRange>,
    #[serde(
        default,
        rename = "monthlyUsedMB",
        skip_serializing_if = "Option::is_none"
    )]
    monthly_used_mb: Option<NumberRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    first_used_at: Option<DateRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    activated_at: Option<DateRange>,
}

fn text_valid(value: &str, limit: usize) -> bool {
    !value.trim().is_empty() && value.encode_utf16().count() <= limit
}

fn array_valid<T>(list: &[T], valid: impl Fn(&T) -> bool) -> bool {
    (1..=20).contains(&list.len()) && list.iter().all(valid)
}

impl Filters {
    fn condition_count(&self) -> usize {
        json!(self).as_object().map_or(0, |value| {
            value.len() - usize::from(self.group_match.is_some())
        })
    }

    fn normalize(&mut self) {
        for identifier in [&mut self.phone, &mut self.imsi, &mut self.internal_imsi]
            .into_iter()
            .flatten()
        {
            identifier.value = identifier.value.trim().to_owned();
        }
        for values in [
            &mut self.system_statuses,
            &mut self.product_codes,
            &mut self.contract_codes,
            &mut self.groups,
            &mut self.sim_codes,
            &mut self.rating_plan_names,
        ]
        .into_iter()
        .flatten()
        {
            values
                .iter_mut()
                .for_each(|value| *value = value.trim().to_owned());
        }
    }

    fn valid(&self) -> bool {
        self.condition_count() > 0
            && (self.group_match.is_none() || self.groups.is_some())
            && [&self.phone, &self.imsi, &self.internal_imsi]
                .into_iter()
                .flatten()
                .all(|item| text_valid(&item.value, 50))
            && self
                .statuses
                .as_ref()
                .is_none_or(|items| array_valid(items, |n| (1..=8).contains(n)))
            && self
                .vinaphone_statuses
                .as_ref()
                .is_none_or(|items| array_valid(items, |n| (0..=100).contains(n)))
            && self
                .sim_types
                .as_ref()
                .is_none_or(|items| array_valid(items, |n| [0, 1].contains(n)))
            && self
                .sog_roles
                .as_ref()
                .is_none_or(|items| (1..=20).contains(&items.len()))
            && [
                &self.system_statuses,
                &self.product_codes,
                &self.contract_codes,
                &self.groups,
                &self.sim_codes,
                &self.rating_plan_names,
            ]
            .into_iter()
            .flatten()
            .all(|items| array_valid(items, |item| text_valid(item, 200)))
            && self
                .rating_plan_ids
                .as_ref()
                .is_none_or(|items| array_valid(items, |n| *n > 0))
            && [&self.used_mb, &self.monthly_used_mb]
                .into_iter()
                .flatten()
                .all(NumberRange::valid)
            && [&self.first_used_at, &self.activated_at]
                .into_iter()
                .flatten()
                .all(DateRange::valid)
    }

    fn owners_only(&self) -> bool {
        self.sog_roles.as_deref() == Some(&[SogRole::Owner])
    }

    fn named_filters(&self) -> [(&'static str, Resource, &[String]); 2] {
        [
            (
                "groups",
                Resource::Groups,
                self.groups.as_deref().unwrap_or_default(),
            ),
            (
                "simCodes",
                Resource::SimCodes,
                self.sim_codes.as_deref().unwrap_or_default(),
            ),
        ]
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Input {
    kind: Kind,
    resource: Source,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    query: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    filters: Option<Filters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    any_of: Option<Vec<Filters>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) month: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    metric: Option<Metric>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    group_by: Option<GroupBy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sort: Option<Sort>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    top: Option<i64>,
}

pub(super) fn parse_input(value: Value) -> ApiResult<Input> {
    domain::reject_null_fields(&value)?;
    let mut input: Input = serde_json::from_value(value).map_err(|_| invalid_query())?;
    input.query = input
        .query
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    for filters in input
        .filters
        .iter_mut()
        .chain(input.any_of.iter_mut().flatten())
    {
        filters.normalize();
    }
    input.validate()?;
    Ok(input)
}

fn invalid_query() -> ApiError {
    ApiError::bad("Truy vấn không hợp lệ")
}

impl Input {
    fn branches(&self) -> impl Iterator<Item = (String, &Filters)> {
        self.filters
            .iter()
            .map(|filters| ("filters".to_owned(), filters))
            .chain(
                self.any_of
                    .iter()
                    .flatten()
                    .enumerate()
                    .map(|(i, filters)| (format!("anyOf.{i}"), filters)),
            )
    }

    fn monthly(&self) -> bool {
        self.metric == Some(Metric::MonthlyUsage)
    }

    fn valid_sort(&self, field: Field) -> bool {
        use Field::*;
        match (self.kind, self.resource, self.group_by) {
            (Kind::Search, Source::Sims, _) => matches!(
                field,
                Phone
                    | Imsi
                    | InternalImsi
                    | Status
                    | VinaphoneStatus
                    | SimType
                    | UsedMB
                    | MonthlyUsedMB
                    | FirstUsedAt
                    | ActivatedAt
            ),
            (Kind::Search, _, _) => matches!(field, Label | SimCount),
            (Kind::Statistics, _, None) => field == Count,
            (Kind::Statistics, _, Some(_)) => {
                matches!(field, Label | Count)
                    || self.monthly() && matches!(field, Sum | Avg | Min | Max | OwnerSum)
            }
        }
    }

    pub(super) fn validate(&self) -> ApiResult<()> {
        if self
            .query
            .as_ref()
            .is_some_and(|value| !text_valid(value, 200))
            || self
                .any_of
                .as_ref()
                .is_some_and(|list| !(1..=5).contains(&list.len()))
            || self.branches().any(|(_, filters)| !filters.valid())
            || self
                .branches()
                .map(|(_, filters)| filters.condition_count())
                .sum::<usize>()
                > 20
            || self.kind == Kind::Search && (self.metric.is_some() || self.group_by.is_some())
            || self.kind == Kind::Statistics && self.metric.is_none()
            || self.resource != Source::Sims
                && (self.filters.is_some()
                    || self.any_of.is_some()
                    || self.group_by.is_some()
                    || self.monthly()
                    || self.month.is_some())
            || self.month.is_none()
                && (self.monthly()
                    || self.branches().any(|(_, f)| f.monthly_used_mb.is_some())
                    || self
                        .sort
                        .as_ref()
                        .is_some_and(|sort| sort.field == Field::MonthlyUsedMB))
            || self.month.as_ref().is_some_and(|month| {
                month.len() != 7 || parsed_day(&format!("{month}-01")).is_none()
            })
            || self
                .sort
                .as_ref()
                .is_some_and(|sort| !self.valid_sort(sort.field))
            || self.top.is_some_and(|top| {
                !(1..=1000).contains(&top)
                    || self.kind == Kind::Statistics && self.group_by.is_none()
            })
        {
            return Err(invalid_query());
        }
        Ok(())
    }

    fn owners_only(&self) -> bool {
        self.filters.as_ref().is_some_and(Filters::owners_only)
            || self
                .any_of
                .as_ref()
                .is_some_and(|filters| filters.iter().all(Filters::owners_only))
    }

    fn order(&self) -> String {
        let fallback = match (self.kind, self.resource) {
            (Kind::Statistics, _) => Field::Count,
            (Kind::Search, Source::Sims) => Field::Phone,
            _ => Field::Label,
        };
        let default_direction = if self.kind == Kind::Statistics {
            "DESC"
        } else {
            "ASC"
        };
        let (field, direction) = self
            .sort
            .as_ref()
            .map_or((fallback, default_direction), |sort| {
                (
                    sort.field,
                    match sort.direction {
                        Direction::Asc => "ASC",
                        Direction::Desc => "DESC",
                    },
                )
            });
        format!("r.\"{}\" {direction} NULLS LAST,r.id ASC", field.key())
    }
}

fn label(key: &str) -> &str {
    match key {
        "phone" => "Số điện thoại",
        "imsi" => "IMSI",
        "internalImsi" => "IMSI nội bộ",
        "statuses" | "status" => "Trạng thái nội bộ",
        "vinaphoneStatuses" | "vinaphoneStatus" => "Trạng thái Vinaphone",
        "simTypes" | "simType" => "Loại SIM",
        "sogRoles" | "sogRole" => "Vai trò SOG",
        "systemStatuses" => "Trạng thái hệ thống",
        "productCodes" => "Mã sản phẩm",
        "contractCodes" => "Mã hợp đồng",
        "groups" => "Nhóm nội bộ",
        "simCodes" | "simCode" => "Mã SIM",
        "ratingPlanIds" => "ID gói cước",
        "ratingPlanNames" => "Tên gói cước",
        "ratingPlan" => "Gói cước",
        "usedMB" => "Dung lượng hiện tại (MB)",
        "monthlyUsedMB" => "Dung lượng tháng (MB)",
        "firstUsedAt" => "Ngày sử dụng đầu tiên",
        "activatedAt" => "Ngày kích hoạt Vinaphone",
        "label" => "Tên / giá trị",
        "simCount" | "count" => "Số SIM",
        "sum" => "Tổng dung lượng SIM không phải chủ (MB)",
        "avg" => "Trung bình có dữ liệu (MB)",
        "min" => "Nhỏ nhất (MB)",
        "max" => "Lớn nhất (MB)",
        "ownerSum" => "Dung lượng nhóm cước, SIM chủ (MB)",
        "ownerMonthlyUsedMB" => "Dung lượng tháng của SIM chủ (MB)",
        _ => key,
    }
}

fn columns(input: &Input) -> Value {
    let keys = match (input.kind, input.resource) {
        (Kind::Statistics, _) if input.monthly() => {
            vec!["label", "count", "sum", "avg", "min", "max", "ownerSum"]
        }
        (Kind::Statistics, _) => vec!["label", "count"],
        (Kind::Search, Source::Sims) => {
            let mut cols = vec![
                "phone",
                "imsi",
                "internalImsi",
                "status",
                "vinaphoneStatus",
                "simType",
                "sogRole",
                "simCode",
                "ratingPlan",
                "usedMB",
                "firstUsedAt",
                "activatedAt",
            ];
            if input.month.is_some() {
                cols.extend(["monthlyUsedMB", "ownerMonthlyUsedMB"]);
            }
            cols
        }
        _ => vec!["label", "simCount"],
    };
    json!(
        keys.iter()
            .map(|key| {
                let label = match (*key, input.resource) {
                    ("count", Source::Groups) => "Số nhóm nội bộ",
                    ("count", Source::SimCodes) => "Số mã SIM",
                    _ => label(key),
                };
                json!({"key":key,"label":label})
            })
            .collect::<Vec<_>>()
    )
}

fn describe(input: &Input, context: &Lookup) -> String {
    fn branch(filters: &Filters, context: &Lookup, prefix: &str) -> String {
        let value = json!(filters);
        let fields = value.as_object().expect("filter fields are a struct");
        fields
            .iter()
            .filter(|(key, _)| *key != "groupMatch")
            .map(|(key, value)| {
                let detail = if let Some(values) = value.as_array() {
                    values
                        .iter()
                        .enumerate()
                        .map(|(i, value)| {
                            if let Some(binding) = context.bound(&format!("{prefix}.{key}.{i}")) {
                                return binding.label.clone();
                            }
                            if key == "sogRoles" {
                                return match value.as_str() {
                                    Some("owner") => "SIM chủ",
                                    Some("member") => "thành viên",
                                    _ => "chưa xác định",
                                }
                                .to_owned();
                            }
                            value
                                .as_str()
                                .map(str::to_owned)
                                .unwrap_or_else(|| value.to_string())
                        })
                        .collect::<Vec<_>>()
                        .join(" hoặc ")
                } else if let Some(identifier) = value["value"].as_str() {
                    format!(
                        "{} {identifier}",
                        if value["match"] == "exact" {
                            "chính xác"
                        } else {
                            "chứa"
                        }
                    )
                } else if value.get("from").is_some() || value.get("to").is_some() {
                    format!(
                        "từ {} đến hết {}",
                        value["from"].as_str().unwrap_or("không giới hạn"),
                        value["to"].as_str().unwrap_or("không giới hạn")
                    )
                } else {
                    let min = value
                        .get("min")
                        .map_or_else(|| "không giới hạn".to_owned(), Value::to_string);
                    let max = value
                        .get("max")
                        .map_or_else(|| "không giới hạn".to_owned(), Value::to_string);
                    format!("từ {min} đến {max}")
                };
                format!(
                    "{}{}: {detail}",
                    label(key),
                    if key == "groups" && filters.group_match == Some(GroupMatch::All) {
                        " (tất cả)"
                    } else {
                        ""
                    }
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    }
    let mut descriptions = vec!["Tài khoản hiện tại".to_owned()];
    if let Some(month) = &input.month {
        descriptions.push(format!("phạm vi SIM hiện tại, dung lượng tháng {month}"));
    }
    if let Some(query) = &input.query {
        descriptions.push(format!(
            "Từ khoá: {}",
            context
                .bound("query")
                .map_or(query, |binding| &binding.label)
        ));
    }
    if let Some(filters) = &input.filters {
        descriptions.push(branch(filters, context, "filters"));
    }
    if let Some(choices) = &input.any_of {
        descriptions.push(format!(
            "Và ít nhất một nhánh: {}",
            choices
                .iter()
                .enumerate()
                .map(|(i, filters)| format!(
                    "({})",
                    branch(filters, context, &format!("anyOf.{i}"))
                ))
                .collect::<Vec<_>>()
                .join(" hoặc ")
        ));
    }
    if let Some(top) = input.top {
        descriptions.push(format!(
            "Top {top}; tổng khớp trong phần thống kê là toàn bộ phạm vi"
        ));
    }
    if let Some(sort) = &input.sort {
        descriptions.push(format!(
            "Sắp xếp {} {}",
            label(sort.field.key()),
            match sort.direction {
                Direction::Asc => "tăng dần",
                Direction::Desc => "giảm dần",
            }
        ));
    }
    descriptions.join(" · ")
}

fn add_filters(
    builder: &mut QueryBuilder<'_, Postgres>,
    filters: &Filters,
    prefix: &str,
    lookup: &Lookup,
) -> ApiResult<()> {
    builder.push("(TRUE");
    for (field, identifier) in [
        ("s.phone_number", &filters.phone),
        ("s.imsi", &filters.imsi),
        ("s.internal_imsi", &filters.internal_imsi),
    ] {
        if let Some(identifier) = identifier {
            builder.push(" AND ").push(field);
            match identifier.r#match {
                Match::Exact => {
                    builder.push("=").push_bind(identifier.value.clone());
                }
                Match::Contains => {
                    builder
                        .push(" ILIKE ")
                        .push_bind(resources::like(&identifier.value));
                }
            }
        }
    }
    for (field, ids) in [
        ("s.status", &filters.statuses),
        ("s.vinaphone_status", &filters.vinaphone_statuses),
        ("s.sim_type", &filters.sim_types),
        ("s.rating_plan_id", &filters.rating_plan_ids),
    ] {
        if let Some(ids) = ids {
            builder
                .push(" AND ")
                .push(field)
                .push("=ANY(")
                .push_bind(ids.clone())
                .push(")");
        }
    }
    for (field, items) in [
        ("s.system_status", &filters.system_statuses),
        ("s.product_code", &filters.product_codes),
        ("s.contract_code", &filters.contract_codes),
    ] {
        if let Some(items) = items {
            builder
                .push(" AND ")
                .push(field)
                .push("=ANY(")
                .push_bind(items.clone())
                .push(")");
        }
    }
    if let Some(roles) = &filters.sog_roles {
        let mut conditions = builder.push(" AND (").separated(" OR ");
        for role in roles {
            conditions.push(match role {
                SogRole::Owner => "s.sog_is_owner IS TRUE",
                SogRole::Member => "s.sog_is_owner IS FALSE",
                SogRole::Unknown => "s.sog_is_owner IS NULL",
            });
        }
        conditions.push_unseparated(")");
    }
    for (key, resource, names) in filters.named_filters() {
        if names.is_empty() {
            continue;
        }
        let mut ids = names
            .iter()
            .enumerate()
            .map(|(i, _)| {
                lookup
                    .bound(&format!("{prefix}.{key}.{i}"))
                    .map(|binding| binding.id)
                    .ok_or_else(|| ApiError::bad("Mô tả thiếu tài nguyên đã xác minh"))
            })
            .collect::<ApiResult<Vec<_>>>()?;
        ids.sort_unstable();
        ids.dedup();
        if resource == Resource::Groups {
            let all = filters.group_match == Some(GroupMatch::All);
            if all {
                builder.push(" AND (SELECT count(*) FROM sim_groups sg JOIN groups g ON g.account_id=s.account_id AND g.id=sg.group_id WHERE sg.account_id=s.account_id AND sg.sim_id=s.id AND sg.group_id=ANY(")
                    .push_bind(ids.clone()).push("))=").push_bind(ids.len() as i64);
            } else {
                builder.push(" AND EXISTS(SELECT 1 FROM sim_groups sg JOIN groups g ON g.account_id=s.account_id AND g.id=sg.group_id WHERE sg.account_id=s.account_id AND sg.sim_id=s.id AND sg.group_id=ANY(")
                    .push_bind(ids).push("))");
            }
        } else {
            builder.push(" AND EXISTS(SELECT 1 FROM sim_codes c WHERE c.account_id=s.account_id AND c.code=s.sim_code_id AND c.id=ANY(")
                .push_bind(ids).push("))");
        }
    }
    if let Some(names) = &filters.rating_plan_names {
        builder.push(" AND EXISTS(SELECT 1 FROM rating_plans rp WHERE rp.account_id=s.account_id AND rp.rating_plan_id=s.rating_plan_id AND ")
            .push(resources::sql_normal("rp.name")).push("=ANY(").push_bind(names.iter().map(|name| resources::normal(name)).collect::<Vec<_>>()).push("))");
    }
    for (field, range) in [
        ("s.used_mb", &filters.used_mb),
        ("u.data_used_mb", &filters.monthly_used_mb),
    ] {
        if let Some(range) = range {
            if field == "u.data_used_mb" {
                builder.push(" AND u.data_used_mb>=0");
            }
            if let Some(value) = range.min {
                builder
                    .push(" AND ")
                    .push(field)
                    .push(">=")
                    .push_bind(value);
            }
            if let Some(value) = range.max {
                builder
                    .push(" AND ")
                    .push(field)
                    .push("<=")
                    .push_bind(value);
            }
        }
    }
    for (field, range) in [
        ("s.first_used_at", &filters.first_used_at),
        ("s.vinaphone_activated_at", &filters.activated_at),
    ] {
        if let Some(range) = range {
            // Inclusive Vietnam days become a half-open UTC range on timestamp columns.
            for (date, operator, offset) in [
                (range.from.as_deref(), ">=", -7),
                (range.to.as_deref(), "<", 17),
            ] {
                if let Some(date) = date {
                    let at = parsed_day(date)
                        .and_then(|day| day.and_hms_opt(0, 0, 0))
                        .and_then(|day| day.checked_add_signed(Duration::hours(offset)))
                        .ok_or_else(invalid_query)?;
                    builder
                        .push(" AND ")
                        .push(field)
                        .push(operator)
                        .push_bind(at);
                }
            }
        }
    }
    builder.push(")");
    Ok(())
}

const MONTHLY_AGG: &str = r#",count(m.id) FILTER(WHERE m.sog_is_owner IS NOT TRUE AND m.monthly_value>=0) AS valid,
count(m.id) FILTER(WHERE m.sog_is_owner IS NOT TRUE AND m.monthly_value IS NULL) AS missing,
count(m.id) FILTER(WHERE m.sog_is_owner IS NOT TRUE AND m.monthly_value<0) AS negative,
count(m.id) FILTER(WHERE m.sog_is_owner IS NULL) AS "unknownRoleCount",
sum(m.monthly_value) FILTER(WHERE m.sog_is_owner IS NOT TRUE AND m.monthly_value>=0) AS sum,
avg(m.monthly_value) FILTER(WHERE m.sog_is_owner IS NOT TRUE AND m.monthly_value>=0) AS avg,
min(m.monthly_value) FILTER(WHERE m.sog_is_owner IS NOT TRUE AND m.monthly_value>=0) AS min,
max(m.monthly_value) FILTER(WHERE m.sog_is_owner IS NOT TRUE AND m.monthly_value>=0) AS max,
count(m.id) FILTER(WHERE m.sog_is_owner IS TRUE) AS "ownerCount",
count(m.id) FILTER(WHERE m.sog_is_owner IS TRUE AND m.monthly_value>=0) AS "ownerValid",
count(m.id) FILTER(WHERE m.sog_is_owner IS TRUE AND m.monthly_value IS NULL) AS "ownerMissing",
count(m.id) FILTER(WHERE m.sog_is_owner IS TRUE AND m.monthly_value<0) AS "ownerNegative",
sum(m.monthly_value) FILTER(WHERE m.sog_is_owner IS TRUE AND m.monthly_value>=0) AS "ownerSum",
avg(m.monthly_value) FILTER(WHERE m.sog_is_owner IS TRUE AND m.monthly_value>=0) AS "ownerAvg",
min(m.monthly_value) FILTER(WHERE m.sog_is_owner IS TRUE AND m.monthly_value>=0) AS "ownerMin",
max(m.monthly_value) FILTER(WHERE m.sog_is_owner IS TRUE AND m.monthly_value>=0) AS "ownerMax""#;

fn aggregates(monthly: bool) -> String {
    // COUNT(m.id) keeps empty left-joined buckets at zero.
    format!(
        "count(m.id) AS count{}",
        if monthly { MONTHLY_AGG } else { "" }
    )
}

const SUMMARY: &[(&str, &str, &str, Option<&str>)] = &[
    ("matched", "SIM khớp phạm vi", "count", None),
    (
        "valid",
        "SIM không phải chủ có dung lượng hợp lệ",
        "valid",
        None,
    ),
    (
        "missing",
        "SIM không phải chủ thiếu bản ghi hoặc null",
        "missing",
        None,
    ),
    (
        "negative",
        "SIM không phải chủ có giá trị âm bị loại",
        "negative",
        None,
    ),
    (
        "unknownRoleCount",
        "SIM chưa xác định vai trò SOG",
        "unknownRoleCount",
        None,
    ),
    (
        "sum",
        "Tổng dung lượng SIM không phải chủ",
        "sum",
        Some("MB"),
    ),
    (
        "avg",
        "Trung bình SIM không phải chủ có dữ liệu",
        "avg",
        Some("MB"),
    ),
    ("min", "Nhỏ nhất của SIM không phải chủ", "min", Some("MB")),
    ("max", "Lớn nhất của SIM không phải chủ", "max", Some("MB")),
    ("ownerCount", "SIM chủ được tách riêng", "ownerCount", None),
    (
        "ownerValid",
        "SIM chủ có dung lượng hợp lệ",
        "ownerValid",
        None,
    ),
    (
        "ownerMissing",
        "SIM chủ thiếu bản ghi hoặc null",
        "ownerMissing",
        None,
    ),
    (
        "ownerNegative",
        "SIM chủ có giá trị âm bị loại",
        "ownerNegative",
        None,
    ),
    (
        "ownerSum",
        "Tổng dung lượng nhóm cước (SIM chủ)",
        "ownerSum",
        Some("MB"),
    ),
    (
        "ownerAvg",
        "Trung bình dung lượng nhóm cước (SIM chủ)",
        "ownerAvg",
        Some("MB"),
    ),
    (
        "ownerMin",
        "Nhỏ nhất của nhóm cước (SIM chủ)",
        "ownerMin",
        Some("MB"),
    ),
    (
        "ownerMax",
        "Lớn nhất của nhóm cước (SIM chủ)",
        "ownerMax",
        Some("MB"),
    ),
];

fn grouping(input: &Input) -> String {
    let aggregate = aggregates(input.monthly());
    match input.group_by {
        None => {
            format!("SELECT 'all'::text AS id,'Tổng SIM'::text AS label,{aggregate} FROM matched m")
        }
        Some(GroupBy::Group) => format!(
            "SELECT b.id,b.label,{aggregate} FROM (
            SELECT g.id::text AS id,g.name AS label FROM groups g WHERE g.account_id=$1
            UNION ALL SELECT 'null','Chưa gán'
        ) b LEFT JOIN (
            SELECT DISTINCT sg.group_id::text AS bucket_id,m.* FROM matched m
              JOIN sim_groups sg ON sg.account_id=$1 AND sg.sim_id=m.id
              JOIN groups g ON g.account_id=$1 AND g.id=sg.group_id
            UNION ALL
            SELECT 'null' AS bucket_id,m.* FROM matched m WHERE NOT EXISTS(
                SELECT 1 FROM sim_groups sg JOIN groups g ON g.account_id=$1 AND g.id=sg.group_id
                WHERE sg.account_id=$1 AND sg.sim_id=m.id)
        ) m ON m.bucket_id=b.id GROUP BY b.id,b.label"
        ),
        Some(group @ (GroupBy::SimCode | GroupBy::RatingPlan)) => {
            let (table, label, join) = if group == GroupBy::SimCode {
                ("sim_codes", "d.code", "d.code=m.sim_code_id")
            } else {
                (
                    "rating_plans",
                    "d.name",
                    "d.rating_plan_id=m.rating_plan_id",
                )
            };
            format!(
                "SELECT b.id,b.label,{aggregate} FROM (
                SELECT d.id::text AS id,{label} AS label FROM {table} d WHERE d.account_id=$1
                UNION ALL SELECT 'null','Chưa gán'
            ) b LEFT JOIN (
                SELECT coalesce(d.id::text,'null') AS bucket_id,m.* FROM matched m
                LEFT JOIN {table} d ON d.account_id=$1 AND {join}
            ) m ON m.bucket_id=b.id GROUP BY b.id,b.label"
            )
        }
        Some(group) => {
            let (dimension, label) = match group {
                GroupBy::Status => ("m.status", "coalesce(m.status::text,'Chưa xác định')"),
                GroupBy::VinaphoneStatus => (
                    "m.vinaphone_status",
                    "coalesce(m.vinaphone_status::text,'Chưa xác định')",
                ),
                GroupBy::SimType => (
                    "m.sim_type",
                    "CASE WHEN m.sim_type=0 THEN 'M2M' WHEN m.sim_type=1 THEN 'eSIM' ELSE 'Chưa xác định' END",
                ),
                GroupBy::SogIsOwner => (
                    "m.sog_is_owner",
                    "CASE WHEN m.sog_is_owner THEN 'SIM chủ' WHEN m.sog_is_owner=false THEN 'Thành viên' ELSE 'Chưa xác định' END",
                ),
                _ => unreachable!("resource groupings use their own branch"),
            };
            format!(
                "SELECT coalesce({dimension}::text,'null') AS id,{label} AS label,{aggregate} FROM matched m GROUP BY {dimension}"
            )
        }
    }
}

fn sim_search(input: &Input) -> String {
    let mut fields = String::from(
        r#"SELECT m.id::text AS id,m.phone_number AS phone,m.imsi,m.internal_imsi AS "internalImsi",
        m.status,m.vinaphone_status AS "vinaphoneStatus",m.sim_type AS "simType",m.used_mb AS "usedMB",
        CASE WHEN m.sog_is_owner THEN 'SIM chủ' WHEN m.sog_is_owner=false THEN 'Thành viên' ELSE 'Chưa xác định' END AS "sogRole",
        m.sim_code_id AS "simCode",m.rating_plan_name AS "ratingPlan",
        to_char(m.first_used_at,'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') AS "firstUsedAt",
        to_char(m.vinaphone_activated_at,'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') AS "activatedAt""#,
    );
    let only_owners = input.owners_only();
    if input.month.is_some() {
        fields.push_str(",CASE WHEN m.monthly_value>=0");
        if !only_owners {
            fields.push_str(" AND m.sog_is_owner IS NOT TRUE");
        }
        fields.push_str(r#" THEN m.monthly_value END AS "monthlyUsedMB",
            CASE WHEN m.sog_is_owner IS TRUE AND m.monthly_value>=0 THEN m.monthly_value END AS "ownerMonthlyUsedMB""#);
    }
    fields.push_str(" FROM matched m");
    if !only_owners
        && input
            .sort
            .as_ref()
            .is_some_and(|sort| sort.field == Field::MonthlyUsedMB)
    {
        fields.push_str(" WHERE m.sog_is_owner IS NOT TRUE");
    }
    fields
}

type Raw = (i64, Value, Value);

async fn query_sql(
    db: &mut PgConnection,
    account: Uuid,
    input: &Input,
    lookup: &Lookup,
    page: Page,
) -> ApiResult<Raw> {
    let mut builder = QueryBuilder::<Postgres>::new("WITH tenant AS (SELECT ");
    builder.push_bind(account).push("::uuid),matched AS (");
    let monthly = input.month.is_some();
    let rows;
    if let Some(resource) = input.resource.resource() {
        let (table, label, count) = resource.sql_spec();
        builder.push(format!("SELECT r.id::text AS id,{label} AS label,{count} AS \"simCount\" FROM {table} r WHERE r.account_id=$1"));
        if let Some(binding) = lookup.bound("query") {
            builder.push(" AND r.id=").push_bind(binding.id);
        } else if let Some(query) = &input.query {
            builder
                .push(" AND ")
                .push(resources::sql_normal(label))
                .push(" ILIKE ")
                .push_bind(resources::like(&resources::normal(query)));
        }
        rows = if input.kind == Kind::Statistics {
            "SELECT 'all'::text AS id,'Tổng tài nguyên'::text AS label,count(*) AS count FROM matched".to_owned()
        } else {
            "SELECT * FROM matched".to_owned()
        };
        builder.push(")");
    } else {
        builder.push("SELECT s.id,s.phone_number,s.imsi,s.internal_imsi,s.status,s.vinaphone_status,s.sim_type,s.sog_is_owner,s.sim_code_id,
            s.rating_plan_id,s.rating_plan_name,s.used_mb,s.first_used_at,s.vinaphone_activated_at,u.data_used_mb AS monthly_value
            FROM sims s LEFT JOIN monthly_data_usage u ON u.account_id=$1 AND u.msisdn=s.phone_number AND u.month=");
        builder
            .push_bind(input.month.clone().unwrap_or_default())
            .push(" WHERE s.account_id=$1");
        if let Some(filters) = &input.filters {
            builder.push(" AND ");
            add_filters(&mut builder, filters, "filters", lookup)?;
        }
        if let Some(branches) = &input.any_of {
            builder.push(" AND (");
            for (i, filters) in branches.iter().enumerate() {
                if i != 0 {
                    builder.push(" OR ");
                }
                add_filters(&mut builder, filters, &format!("anyOf.{i}"), lookup)?;
            }
            builder.push(")");
        }
        if let Some(query) = &input.query {
            let like = resources::like(query);
            builder
                .push(" AND (s.phone_number ILIKE ")
                .push_bind(like.clone())
                .push(" OR s.imsi ILIKE ")
                .push_bind(like.clone())
                .push(" OR s.internal_imsi ILIKE ")
                .push_bind(like)
                .push(")");
        }
        rows = if input.kind == Kind::Statistics {
            grouping(input)
        } else {
            sim_search(input)
        };
        builder
            .push("),aggregate_all AS (SELECT ")
            .push(aggregates(monthly))
            .push(" FROM matched m)");
    }
    let order = input.order();
    builder
        .push(",result_rows AS (")
        .push(rows)
        .push("),limited AS (SELECT r.* FROM result_rows r ORDER BY ")
        .push(&order)
        .push(" LIMIT ")
        .push_bind(input.top.unwrap_or(i64::from(i32::MAX)))
        .push("),page_rows AS (SELECT r.* FROM limited r ORDER BY ")
        .push(&order)
        .push(" LIMIT ")
        .push_bind(page.size)
        .push(" OFFSET ")
        .push_bind(page.offset())
        .push(
            ")
        SELECT (SELECT count(*) FROM limited),coalesce((SELECT jsonb_agg(to_jsonb(r) ORDER BY ",
        )
        .push(&order)
        .push(") FROM page_rows r),'[]'::jsonb),");
    if input.resource == Source::Sims {
        let parts = if monthly { SUMMARY } else { &SUMMARY[..1] };
        let mut out = builder.push("(SELECT jsonb_build_array(").separated(",");
        for (key, label, field, unit) in parts {
            out.push("jsonb_build_object('key',")
                .push_bind_unseparated(*key)
                .push_unseparated("::text,'label',")
                .push_bind_unseparated(*label)
                .push_unseparated(format!("::text,'value',a.\"{field}\""));
            if let Some(unit) = unit {
                out.push_unseparated(",'unit',")
                    .push_bind_unseparated(*unit)
                    .push_unseparated("::text");
            }
            out.push_unseparated(")");
        }
        out.push_unseparated(") FROM aggregate_all a)");
    } else {
        builder.push("(SELECT jsonb_build_array(jsonb_build_object('key','matched','label','Tài nguyên khớp phạm vi','value',count(*))) FROM matched)");
    }
    Ok(builder.build_query_as::<Raw>().fetch_one(db).await?)
}

const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

fn safe_number(value: &Value) -> bool {
    value.is_null()
        || value
            .as_f64()
            .is_some_and(|number| number.is_finite() && number.abs() <= MAX_SAFE)
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct StoredQuery {
    version: u8,
    pub(super) id: Uuid,
    input: Input,
    context: Lookup,
    pub(super) initial: Value,
}

impl StoredQuery {
    pub(super) fn validate(&self) -> ApiResult<()> {
        self.input.validate()?;
        self.context.validate()?;
        let parsed: Summary =
            serde_json::from_value(self.initial.clone()).map_err(|_| invalid_query())?;
        if self.version != 1 || self.id != parsed.id || !parsed.valid() {
            return Err(invalid_query());
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Summary {
    id: Uuid,
    title: String,
    description: String,
    read_at: String,
    total: i64,
    notices: Vec<String>,
    summary: Vec<SummaryItem>,
}

impl Summary {
    fn valid(&self) -> bool {
        self.title.encode_utf16().count() <= 500
            && self.description.encode_utf16().count() <= 12000
            && DateTime::parse_from_rfc3339(&self.read_at).is_ok()
            && self.total >= 0
            && (self.total as f64) <= MAX_SAFE
            && self.notices.len() <= 20
            && self
                .notices
                .iter()
                .all(|notice| notice.encode_utf16().count() <= 2000)
            && self.summary.len() <= 40
            && self.summary.iter().all(|item| {
                text_valid(&item.key, 200)
                    && item.label.encode_utf16().count() <= 500
                    && safe_number(&item.value)
                    && item.unit.as_ref().is_none_or(|unit| text_valid(unit, 200))
            })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SummaryItem {
    key: String,
    label: String,
    value: Value,
    unit: Option<String>,
}

pub(super) struct Output {
    pub(super) stored: StoredQuery,
    pub(super) result: Value,
}

pub(super) async fn execute(
    state: &AppState,
    account: Uuid,
    input: &Input,
    context: &mut Lookup,
    page: Page,
    id: Uuid,
) -> Work<Output> {
    input.validate()?;
    context.validate()?;
    if json!({"input":input,"context":context}).to_string().len() > 65536 {
        return Err(ApiError::bad("Mô tả truy vấn vượt giới hạn 64 KiB").into());
    }
    if input.resource != Source::Sims
        && let Some(target) = &input.query
        && context.bound("query").is_none()
        && !resources::has_literal(&context.user_text, target)
    {
        return Err(
            ApiError::bad("Tên tài nguyên không có trong yêu cầu hiện tại; hãy chọn rõ").into(),
        );
    }
    let mut db = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .execute(&mut *db)
        .await?;
    sqlx::query("SET LOCAL statement_timeout = '10s'")
        .execute(&mut *db)
        .await?;
    let mut checked = Lookup {
        user_text: context.user_text.clone(),
        bindings: Vec::new(),
    };
    for (prefix, filters) in input.branches() {
        for (key, resource, names) in filters.named_filters() {
            for (i, name) in names.iter().enumerate() {
                let binding = resources::resolve(
                    &mut db,
                    account,
                    resource,
                    name,
                    &format!("{prefix}.{key}.{i}"),
                    context,
                )
                .await?;
                context.set(binding.clone());
                checked.set(binding);
            }
        }
        if let Some(names) = &filters.rating_plan_names {
            let normalized = resources::sql_normal("rp.name");
            let stored: Vec<String> = sqlx::query_scalar(&format!("SELECT {normalized} FROM rating_plans rp WHERE rp.account_id=$1 AND {normalized}=ANY($2) LIMIT 41"))
                .bind(account).bind(names.iter().map(|name|resources::normal(name)).collect::<Vec<_>>()).fetch_all(&mut *db).await?;
            for name in names {
                let normalized = resources::normal(name);
                if stored
                    .iter()
                    .filter(|current| **current == normalized)
                    .count()
                    != 1
                {
                    return Err(ApiError::bad(format!(
                        "Gói cước “{name}” không duy nhất hoặc không tồn tại; hãy dùng ID gói cước"
                    ))
                    .into());
                }
            }
        }
    }
    if let (Some(resource), Some(name)) = (input.resource.resource(), &input.query)
        && context.bound("query").is_some()
    {
        checked.set(resources::resolve(&mut db, account, resource, name, "query", context).await?);
    }
    let mut data = query_sql(&mut db, account, input, &checked, page).await?;
    if let (Some(resource), Some(name)) = (input.resource.resource(), &input.query)
        && checked.bound("query").is_none()
        && data.2.get(0).and_then(|item| item["value"].as_i64()) == Some(0)
    {
        let binding =
            resources::resolve(&mut db, account, resource, name, "query", context).await?;
        checked.set(binding.clone());
        context.set(binding);
        data = query_sql(&mut db, account, input, &checked, page).await?;
    }
    db.commit().await?;
    let (total, rows, items) = data;
    if !rows.as_array().is_some_and(|rows| {
        rows.iter().all(|row| {
            row.as_object().is_some_and(|cells| {
                cells
                    .values()
                    .all(|value| value.is_string() || safe_number(value))
            })
        })
    }) {
        return Err(
            ApiError::bad("Số liệu vượt giới hạn chính xác hoặc kiểu ô không hợp lệ").into(),
        );
    }
    let mut notices = vec![
        "Mỗi trang đọc dữ liệu tại thời điểm mới; thay đổi dữ liệu có thể làm dịch chuyển kết quả.",
    ];
    if input.month.is_some() {
        notices.extend([
        "Chỉ dùng dung lượng tháng đang lưu; không thể xác nhận độ mới hoặc độ đúng của số 0 lịch sử. Thời điểm đọc không phải thời điểm đồng bộ.",
        "SIM chủ được tách riêng; không cộng dung lượng nhóm cước vào tổng SIM không phải chủ. Vai trò chưa xác định được giữ theo DB.",
    ]);
    }
    if input.group_by == Some(GroupBy::Group) {
        notices.push(
            "Nhóm có thể chồng lấn: một SIM được đếm ở từng nhóm, tổng chung chỉ đếm SIM duy nhất.",
        );
    }
    let title = format!(
        "{} {}",
        if input.kind == Kind::Statistics {
            "Thống kê"
        } else {
            "Tìm kiếm"
        },
        match input.resource {
            Source::Sims => "SIM",
            Source::Groups => "nhóm nội bộ",
            Source::SimCodes => "mã SIM",
        }
    );
    let summary = json!({"id":id,"title":title,"description":describe(input,&checked),
        "total":total,"readAt":iso(Utc::now()),"notices":notices,"summary":items});
    let stored = StoredQuery {
        version: 1,
        id,
        input: input.clone(),
        context: checked,
        initial: summary.clone(),
    };
    stored.validate()?;
    if json!(stored).to_string().len() > 65536 {
        return Err(ApiError::bad("Mô tả truy vấn vượt giới hạn 64 KiB").into());
    }
    let mut result = summary;
    result["version"] = json!(1);
    result["columns"] = columns(input);
    result["rows"] = rows;
    result["page"] = json!(page.number);
    result["pageSize"] = json!(page.size);
    Ok(Output { stored, result })
}

pub(super) async fn hydrate(
    state: &AppState,
    account: Uuid,
    mut stored: StoredQuery,
    page: Page,
) -> ApiResult<Value> {
    stored.validate()?;
    for (prefix, filters) in stored.input.branches() {
        for (key, _, names) in filters.named_filters() {
            for (i, name) in names.iter().enumerate() {
                if stored
                    .context
                    .bound(&format!("{prefix}.{key}.{i}"))
                    .is_none_or(|binding| binding.requested != *name)
                {
                    return Err(ApiError::bad("Mô tả thiếu tài nguyên đã xác minh"));
                }
            }
        }
    }
    match execute(
        state,
        account,
        &stored.input,
        &mut stored.context,
        page,
        stored.id,
    )
    .await
    {
        Ok(output) => Ok(output.result),
        Err(Failure::Api(error)) => Err(error),
        Err(Failure::Required(_)) => {
            Err(ApiError::conflict("Tài nguyên đã thay đổi; hãy chọn lại"))
        }
    }
}
