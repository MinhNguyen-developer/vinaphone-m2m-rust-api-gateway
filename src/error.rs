use std::{fmt, fmt::Display};

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{Map, Value, json};

pub type ApiResult<T> = Result<T, ApiError>;

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    body: Box<ErrorBody>,
}

#[derive(Debug)]
struct ErrorBody {
    message: Value,
    fields: Map<String, Value>,
}

impl ApiError {
    pub fn with_status(status: StatusCode, message: impl Into<String>) -> Self {
        Self::new(status, Value::String(message.into()))
    }

    fn new(status: StatusCode, message: Value) -> Self {
        Self {
            status,
            body: Box::new(ErrorBody {
                message,
                fields: Map::new(),
            }),
        }
    }

    pub fn with_field(mut self, key: &'static str, value: impl Into<Value>) -> Self {
        self.body.fields.insert(key.to_owned(), value.into());
        self
    }

    pub fn bad(message: impl Into<String>) -> Self {
        Self::with_status(StatusCode::BAD_REQUEST, message)
    }

    pub fn validation(messages: Vec<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, json!(messages))
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::with_status(StatusCode::UNAUTHORIZED, message)
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::with_status(StatusCode::FORBIDDEN, message)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::with_status(StatusCode::NOT_FOUND, message)
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::with_status(StatusCode::CONFLICT, message)
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::with_status(StatusCode::INTERNAL_SERVER_ERROR, message)
    }

    pub fn unavailable(message: impl Into<String>) -> Self {
        Self::with_status(StatusCode::SERVICE_UNAVAILABLE, message)
    }

    pub fn message(&self) -> &Value {
        &self.body.message
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let ErrorBody {
            message,
            fields: mut body,
        } = *self.body;
        body.insert("statusCode".to_owned(), json!(self.status.as_u16()));
        body.insert("message".to_owned(), message);
        if self.status != StatusCode::INTERNAL_SERVER_ERROR {
            let reason = self.status.canonical_reason().unwrap_or("Error");
            body.entry("error").or_insert_with(|| json!(reason));
        }
        (self.status, Json(body)).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        match error {
            sqlx::Error::RowNotFound => Self::not_found("Resource not found"),
            sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed => {
                Self::unavailable("Database temporarily unavailable")
            }
            sqlx::Error::Database(error) => {
                let code = error.code();
                tracing::error!(code = code.as_deref(), "PostgreSQL operation failed");
                Self::internal("Internal server error")
            }
            error => {
                tracing::error!(kind = ?std::mem::discriminant(&error), "Database operation failed");
                Self::internal("Internal server error")
            }
        }
    }
}

impl Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}", self.status, self.body.message)
    }
}

impl std::error::Error for ApiError {}
