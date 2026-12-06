use super::super::{
    coordinator::{Failure, Policy, Session},
    model::{StepId, Target, TargetKind},
};
use crate::auth;
use axum::http::{StatusCode, header};
use serde_json::Value;

#[derive(Clone, Copy)]
pub(super) enum RequestData<'a> {
    Query(&'a [(&'a str, String)]),
    Json(&'a Value),
}

pub(super) async fn request(
    session: &Session,
    step: StepId,
    operation: &str,
    target: Target,
    endpoint: &str,
    data: RequestData<'_>,
    monthly: bool,
) -> Option<Value> {
    let count = target.msisdns.len().max(1);
    session
        .attempt(
            step,
            operation,
            target,
            Policy::HTTP.count(count).monthly(monthly),
            || async {
                let token = auth::upstream_token(&session.app, session.account)
                    .await
                    .map_err(Failure::api)?
                    .ok_or_else(|| {
                        Failure::http(
                            Some(StatusCode::UNAUTHORIZED),
                            None,
                            "Token Vinaphone đã hết hạn; đăng nhập lại.",
                        )
                    })?;
                if let Some(error) = session.dependency_failure(true) {
                    return Err(error);
                }
                if monthly && !session.month_current() {
                    return Err(Failure::month_changed());
                }
                let config = &session.app.config;
                let url = format!(
                    "{}{endpoint}",
                    config.vinaphone_base_url.trim_end_matches('/')
                );
                let timeout = if endpoint == "/sim-mgmt/dropdown" {
                    config.upstream_timeout
                } else {
                    config.upstream_data_timeout
                };
                let request = match data {
                    RequestData::Json(body) => session.app.http.post(url).json(body),
                    RequestData::Query(params) => session.app.http.get(url).query(params),
                };
                let response = request
                    .bearer_auth(token)
                    .timeout(timeout)
                    .send()
                    .await
                    .map_err(|error| {
                        Failure::http(error.status(), None, error.without_url().to_string())
                    })?;
                let status = response.status();
                if !status.is_success() {
                    let retry = response
                        .headers()
                        .get(header::RETRY_AFTER)
                        .and_then(|value| value.to_str().ok());
                    return Err(Failure::http(
                        Some(status),
                        retry,
                        format!("Vinaphone HTTP {}", status.as_u16()),
                    ));
                }
                response.json::<Value>().await.map_err(|error| {
                    Failure::http(error.status(), None, error.without_url().to_string())
                })
            },
        )
        .await
}

pub(super) struct Page {
    pub index: u64,
    pub items: Vec<Value>,
    pub total: Option<usize>,
}

pub(super) struct Pages<'a> {
    step: StepId,
    operation: &'a str,
    endpoint: &'a str,
    params: Vec<(&'a str, String)>,
    next_page: Option<u64>,
    known_pages: Option<u64>,
    identifier: Option<String>,
    group: Option<String>,
}

impl<'a> Pages<'a> {
    pub(super) fn new(
        step: StepId,
        operation: &'a str,
        endpoint: &'a str,
        params: Vec<(&'a str, String)>,
    ) -> Self {
        Self {
            step,
            operation,
            endpoint,
            params,
            next_page: Some(0),
            known_pages: None,
            identifier: None,
            group: None,
        }
    }

    pub(super) fn identifier(mut self, identifier: &str) -> Self {
        self.identifier = Some(identifier.into());
        self
    }

    pub(super) fn group(mut self, group: &str) -> Self {
        self.group = Some(group.into());
        self
    }

    pub(super) async fn next(&mut self, session: &Session) -> Option<Page> {
        while let Some(index) = self.next_page.take() {
            let key = self
                .group
                .as_deref()
                .or_else(|| {
                    self.params
                        .iter()
                        .find(|(key, _)| *key == "keySearch")
                        .map(|(_, value)| value.as_str())
                })
                .unwrap_or_default();
            let mut target = Target::new(
                TargetKind::Page,
                format!("{}:{key}:{index}", self.operation),
            );
            target.page = Some(index);
            target.endpoint = Some(self.endpoint.into());
            target.group_id = self.group.clone();
            target.identifiers = self.identifier.iter().cloned().collect();
            let mut params = self.params.clone();
            params.push(("page", index.to_string()));
            let monthly = self.step == StepId::Sims;
            let result = request(
                session,
                self.step,
                self.operation,
                target.clone(),
                self.endpoint,
                RequestData::Query(&params),
                monthly,
            )
            .await;
            let future = index.checked_add(1);
            let known_future =
                future.filter(|next| self.known_pages.is_some_and(|last| *next < last));
            let Some(result) = result else {
                if session.provider_available() && (!monthly || session.month_current()) {
                    self.next_page = known_future;
                }
                continue;
            };
            let Some(items) = result.get("content").and_then(Value::as_array) else {
                session
                    .issue(
                        self.step,
                        self.operation,
                        target,
                        "DATA_MISSING",
                        "Trang nguồn không có danh sách bản ghi hợp lệ.",
                    )
                    .await;
                self.next_page = known_future;
                continue;
            };
            if let Some(total) = unsigned(&result["totalPages"]).filter(|pages| *pages > 0) {
                self.known_pages = Some(total);
            }
            // Only an explicit final page, known bounds, or an empty unbounded page ends pagination.
            if result["last"] != true && (!items.is_empty() || self.known_pages.is_some()) {
                self.next_page =
                    future.filter(|next| self.known_pages.is_none_or(|last| *next < last));
            }
            return Some(Page {
                index,
                items: items.clone(),
                total: unsigned(&result["totalElements"])
                    .and_then(|total| usize::try_from(total).ok()),
            });
        }
        None
    }
}

fn unsigned(value: &Value) -> Option<u64> {
    let value = value.as_f64()?;
    (value.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(&value))
        .then_some(value as u64)
}
