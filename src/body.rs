use axum::{
    Json,
    extract::{FromRequest, Request, rejection::JsonRejection},
    http::{StatusCode, header::CONTENT_TYPE},
};
use serde::de::DeserializeOwned;

use crate::error::{ApiError, ApiResult};

pub async fn read<T: DeserializeOwned, S: Send + Sync>(
    request: Request,
    state: &S,
) -> ApiResult<T> {
    let is_form = request
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|header| header.to_str().ok())
        .is_some_and(|header| {
            header.split(';').next() == Some("application/x-www-form-urlencoded")
        });

    if is_form {
        let bytes = axum::body::Bytes::from_request(request, state)
            .await
            .map_err(|error| {
                ApiError::with_status(error.status(), "Could not read the request body")
            })?;
        return serde_qs::Config::new()
            .use_form_encoding(true)
            .duplicate_key_behavior(serde_qs::DuplicateKeyBehavior::Error)
            .deserialize_bytes(&bytes)
            .map_err(|_| ApiError::bad("Invalid request body"));
    }

    Json::<T>::from_request(request, state)
        .await
        .map(|Json(value)| value)
        .map_err(|error| match error {
            JsonRejection::BytesRejection(error)
                if error.status() == StatusCode::PAYLOAD_TOO_LARGE =>
            {
                ApiError::with_status(StatusCode::PAYLOAD_TOO_LARGE, "request entity too large")
            }
            _ => ApiError::bad("Invalid request body"),
        })
}
