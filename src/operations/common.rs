use crate::{
    error::{ApiError, ApiResult},
    query::Params,
};
use axum::{
    Json,
    extract::{FromRequest, Request},
};
use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime};
use serde_json::{Map, Value};
use sqlx::{PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

pub struct Body(Map<String, Value>);

impl<S: Send + Sync> FromRequest<S> for Body {
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let value: Value = crate::body::read(request, state).await?;
        match value {
            Value::Object(object) => Ok(Self(object)),
            _ => Err(ApiError::bad("Request body must be an object")),
        }
    }
}

impl Body {
    pub fn has(&self, field: &str) -> bool {
        self.0.contains_key(field)
    }

    pub fn string(&self, field: &str, max: Option<usize>) -> ApiResult<Option<&str>> {
        match self.0.get(field) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(value))
                if max.is_none_or(|limit| value.chars().count() <= limit) =>
            {
                Ok(Some(value))
            }
            _ => Err(ApiError::bad(format!("Invalid {field}"))),
        }
    }

    pub fn required_string(&self, field: &str, max: Option<usize>) -> ApiResult<&str> {
        self.string(field, max)?
            .ok_or_else(|| ApiError::bad(format!("{field} must be a string")))
    }

    pub fn int(&self, field: &str) -> ApiResult<Option<i32>> {
        match self.0.get(field) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Number(value)) => parse_integer(&value.to_string())
                .and_then(|value| i32::try_from(value).ok())
                .map(Some)
                .ok_or_else(|| ApiError::bad(format!("{field} must be an integer"))),
            _ => Err(ApiError::bad(format!("{field} must be an integer"))),
        }
    }

    pub fn number(&self, field: &str) -> ApiResult<Option<f64>> {
        match self.0.get(field) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Number(value)) => value
                .as_f64()
                .map(Some)
                .ok_or_else(|| ApiError::bad(format!("{field} must be a number"))),
            _ => Err(ApiError::bad(format!("{field} must be a number"))),
        }
    }

    pub fn required_bool(&self, field: &str) -> ApiResult<bool> {
        self.0
            .get(field)
            .and_then(Value::as_bool)
            .ok_or_else(|| ApiError::bad(format!("{field} must be a boolean")))
    }

    pub fn strings(&self, field: &str) -> ApiResult<Option<Vec<String>>> {
        match self.0.get(field) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Array(values)) => values
                .iter()
                .map(|value| {
                    value.as_str().map(str::to_owned).ok_or_else(|| {
                        ApiError::bad(format!("Each value of {field} must be a string"))
                    })
                })
                .collect::<ApiResult<_>>()
                .map(Some),
            _ => Err(ApiError::bad(format!("{field} must be an array"))),
        }
    }

    pub fn required_strings(&self, field: &str) -> ApiResult<Vec<String>> {
        self.strings(field)?
            .ok_or_else(|| ApiError::bad(format!("{field} must be an array")))
    }

    pub fn uuid(&self, field: &str) -> ApiResult<Option<Uuid>> {
        self.string(field, None)?
            .map(|value| uuid_v4(value, field))
            .transpose()
    }

    pub fn uuids(&self, field: &str) -> ApiResult<Vec<Uuid>> {
        self.strings(field)?
            .unwrap_or_default()
            .iter()
            .map(|value| uuid_v4(value, field))
            .collect()
    }

    pub fn bulk_identifiers(&self, field: &str) -> ApiResult<Vec<String>> {
        let Some(values) = self.0.get(field).filter(|value| !value.is_null()) else {
            return Ok(Vec::new());
        };
        let values = values
            .as_array()
            .map_or_else(|| std::slice::from_ref(values), Vec::as_slice);
        values
            .iter()
            .map(|value| match value {
                Value::String(value) => Ok(value.trim().to_owned()),
                Value::Number(value) => Ok(value
                    .as_f64()
                    .map_or_else(|| value.to_string(), |number| number.to_string())),
                _ => Err(ApiError::bad(format!(
                    "Each value of {field} must be a string"
                ))),
            })
            .filter(|value| !matches!(value, Ok(value) if value.is_empty()))
            .collect()
    }
}

pub fn query_string<'a>(query: &'a Params, field: &str) -> ApiResult<Option<&'a str>> {
    if query.values(field).nth(1).is_some() {
        return Err(ApiError::bad(format!("{field} must be a single value")));
    }
    Ok(query.get(field))
}

pub fn query_int(query: &Params, field: &str) -> ApiResult<Option<i32>> {
    query_string(query, field)?
        .map(|value| {
            parse_integer(value)
                .and_then(|value| i32::try_from(value).ok())
                .ok_or_else(|| ApiError::bad(format!("{field} must be an integer")))
        })
        .transpose()
}

fn parse_integer(value: &str) -> Option<i64> {
    let value = value.trim();
    if value.is_empty() {
        return Some(0);
    }
    value.parse::<i64>().ok().or_else(|| {
        let value = value.parse::<f64>().ok()?;
        const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;
        (value.abs() <= MAX_SAFE_INTEGER && value.fract() == 0.0).then_some(value as i64)
    })
}

pub fn path_uuid(value: &str) -> ApiResult<Uuid> {
    Uuid::parse_str(value).map_err(|_| ApiError::bad("Invalid UUID"))
}

pub fn uuid_v4(value: &str, field: &str) -> ApiResult<Uuid> {
    let invalid = || ApiError::bad(format!("{field} must be a UUID v4"));
    let id = Uuid::parse_str(value).map_err(|_| invalid())?;
    if value.len() != 36 || id.get_version_num() != 4 || id.get_variant() != uuid::Variant::RFC4122
    {
        return Err(invalid());
    }
    Ok(id)
}

pub fn like(value: &str) -> String {
    format!("%{value}%")
}

pub fn activation_date(value: &str) -> ApiResult<NaiveDateTime> {
    if value.len() != 10 || !value.as_bytes()[..4].iter().all(u8::is_ascii_digit) {
        return Err(ApiError::bad("Ngày kích hoạt phải có định dạng YYYY-MM-DD"));
    }
    let date = NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| ApiError::bad("Ngày kích hoạt phải có định dạng YYYY-MM-DD"))?;
    Ok(date.and_time(chrono::NaiveTime::MIN) - Duration::hours(7))
}

pub fn first_used_at(value: &str, local_minute_only: bool) -> ApiResult<NaiveDateTime> {
    if value.len() == 16 && value.as_bytes()[10] == b' ' {
        return NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M")
            .map(|timestamp| timestamp - Duration::hours(7))
            .map_err(|_| ApiError::bad("firstUsedAt must be in format YYYY-MM-DD HH:mm"));
    }
    if !local_minute_only {
        if let Ok(timestamp) = DateTime::parse_from_rfc3339(value) {
            return Ok(timestamp.naive_utc());
        }
        for format in [
            "%Y-%m-%dT%H:%M:%S%.f",
            "%Y-%m-%d %H:%M:%S%.f",
            "%Y-%m-%dT%H:%M",
        ] {
            if let Ok(timestamp) = NaiveDateTime::parse_from_str(value, format) {
                return Ok(timestamp - Duration::hours(7));
            }
        }
        if let Ok(timestamp) = activation_date(value) {
            return Ok(timestamp);
        }
    }
    Err(ApiError::bad("firstUsedAt must be a valid date"))
}

pub fn month_valid(month: &str) -> bool {
    month.len() == 7
        && month.as_bytes()[..4].iter().all(u8::is_ascii_digit)
        && month.as_bytes()[4] == b'-'
        && month[5..]
            .parse::<u8>()
            .is_ok_and(|number| (1..=12).contains(&number))
        && month.as_bytes()[5..].iter().all(u8::is_ascii_digit)
}

#[derive(Clone, Copy)]
pub struct Page {
    pub number: i64,
    pub size: i64,
    offset: i64,
}

impl Page {
    pub fn parse(query: &Params, default_size: i64, max_size: Option<i64>) -> ApiResult<Self> {
        let read = |field, default| -> ApiResult<i64> {
            query_string(query, field)?
                .map(|value| {
                    parse_integer(value)
                        .filter(|number| *number > 0)
                        .ok_or_else(|| ApiError::bad(format!("{field} must be a positive integer")))
                })
                .transpose()
                .map(|value| value.unwrap_or(default))
        };
        let number = read("page", 1)?;
        let size = read("pageSize", default_size)?;
        if let Some(limit) = max_size.filter(|limit| size > *limit) {
            return Err(ApiError::bad(format!("pageSize must not exceed {limit}")));
        }
        let offset = (number - 1)
            .checked_mul(size)
            .ok_or_else(|| ApiError::bad("page offset out of range"))?;
        Ok(Self {
            number,
            size,
            offset,
        })
    }
}

/// The same filtered CTE gives the page and its count a single statement snapshot.
pub fn matched<'a>(
    table: &'static str,
    alias: &'static str,
    account: Uuid,
) -> QueryBuilder<'a, Postgres> {
    let mut query = QueryBuilder::new(format!(
        "WITH matched AS NOT MATERIALIZED (SELECT {alias}.* FROM {table} {alias} WHERE {alias}.account_id = "
    ));
    query.push_bind(account);
    query
}

pub async fn paginate(
    db: &PgPool,
    mut query: QueryBuilder<'_, Postgres>,
    projection: &str,
    from_clause: &str,
    order: &str,
    page: Page,
    echo_pagination: bool,
) -> ApiResult<Json<Value>> {
    query
        .push(") SELECT jsonb_build_object('data', ARRAY(SELECT ")
        .push(projection)
        .push(" FROM matched ")
        .push(from_clause)
        .push(" ORDER BY ")
        .push(order)
        .push(" LIMIT ")
        .push_bind(page.size)
        .push(" OFFSET ")
        .push_bind(page.offset)
        .push("), 'total', (SELECT count(*) FROM matched)");
    if echo_pagination {
        query
            .push(", 'page', ")
            .push_bind(page.number)
            .push("::bigint, 'pageSize', ")
            .push_bind(page.size)
            .push("::bigint");
    }
    query.push(")");
    Ok(Json(
        query.build_query_scalar::<Value>().fetch_one(db).await?,
    ))
}

pub fn sort_parts(raw: Option<&str>, fields: &[(&str, &str)], nulls_last: &[&str]) -> Vec<String> {
    raw.unwrap_or_default()
        .split(',')
        .filter_map(|value| {
            let mut pieces = value.trim().split(':');
            let field = pieces.next()?;
            let direction = match pieces.next().unwrap_or("asc") {
                "asc" => "ASC",
                "desc" => "DESC",
                _ => return None,
            };
            let (_, expression) = fields.iter().find(|(name, _)| *name == field)?;
            let nulls = if nulls_last.contains(&field) {
                " NULLS LAST"
            } else {
                ""
            };
            Some(format!("{expression} {direction}{nulls}"))
        })
        .collect()
}

pub fn single_sort<'a>(raw: &'a str, default_field: &'a str) -> (&'a str, &'static str) {
    let mut pieces = raw.split(':');
    let field = pieces
        .next()
        .filter(|field| !field.is_empty())
        .unwrap_or(default_field);
    let direction = if pieces.next() == Some("desc") {
        "DESC"
    } else {
        "ASC"
    };
    (field, direction)
}

pub fn check_sort_shape(raw: Option<&str>, spaces_allowed: bool) -> ApiResult<()> {
    if let Some(raw) = raw {
        for (index, pair) in raw.split(',').enumerate() {
            let pair = if spaces_allowed && index > 0 {
                pair.trim_start()
            } else {
                pair
            };
            let valid = pair.split_once(':').is_some_and(|(field, direction)| {
                !field.is_empty()
                    && field.bytes().all(|byte| {
                        byte.is_ascii_alphabetic()
                            || (spaces_allowed && (byte.is_ascii_digit() || byte == b'_'))
                    })
                    && matches!(direction, "asc" | "desc")
            });
            if !valid {
                return Err(ApiError::bad(
                    "sort must be in the format field:asc,field2:desc",
                ));
            }
        }
    }
    Ok(())
}
