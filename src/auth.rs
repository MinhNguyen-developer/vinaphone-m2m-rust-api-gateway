mod crypto;

use axum::{
    Json, Router,
    extract::{FromRequestParts, Request, State},
    http::{HeaderMap, header::AUTHORIZATION, request::Parts},
    middleware::Next,
    response::Response,
    routing::post,
};
use chrono::{DateTime, SecondsFormat, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::{Uuid, Variant, uuid};

use crate::{
    AppState,
    error::{ApiError, ApiResult},
};

pub const LEGACY_ACCOUNT_ID: Uuid = uuid!("0f6462cc-2e64-4f50-931b-4e379023ad14");
const INVALID_CREDENTIALS: &str = "Email hoặc mật khẩu Vinaphone không đúng";

#[derive(Clone, Debug)]
pub struct Account {
    pub id: Uuid,
    pub email: String,
}

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: Uuid,
    email: String,
    exp: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    iat: Option<i64>,
}

#[derive(Deserialize)]
struct Login {
    email: String,
    password: String,
}

#[derive(Serialize)]
struct LoginResponse {
    access_token: String,
    expires_in: i64,
    expires_at: String,
}

#[derive(Deserialize)]
struct UpstreamLogin {
    id_token: String,
    exp: Value,
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/auth/login", post(login))
}

impl<S: Send + Sync> FromRequestParts<S> for Account {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> ApiResult<Self> {
        parts
            .extensions
            .get::<Self>()
            .cloned()
            .ok_or_else(|| ApiError::unauthorized("Unauthorized"))
    }
}

pub async fn require_account(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> ApiResult<Response> {
    let token = bearer(request.headers()).ok_or_else(|| ApiError::unauthorized("Unauthorized"))?;
    let account = account_from_token(&state, token)?;
    request.extensions_mut().insert(account);
    Ok(next.run(request).await)
}

pub fn bearer(headers: &HeaderMap) -> Option<&str> {
    let mut parts = headers
        .get(AUTHORIZATION)?
        .to_str()
        .ok()?
        .split_ascii_whitespace();
    let scheme = parts.next()?;
    let token = parts.next()?;
    (scheme.eq_ignore_ascii_case("bearer") && parts.next().is_none()).then_some(token)
}

fn account_from_token(state: &AppState, token: &str) -> ApiResult<Account> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.leeway = 0;
    let key = DecodingKey::from_secret(state.config.jwt_secret.as_bytes());
    let claims = decode::<Claims>(token, &key, &validation)
        .map_err(|_| ApiError::unauthorized("Unauthorized"))?
        .claims;
    if claims.exp <= Utc::now().timestamp()
        || !(1..=8).contains(&claims.sub.get_version_num())
        || claims.sub.get_variant() != Variant::RFC4122
    {
        return Err(ApiError::unauthorized("Unauthorized"));
    }
    Ok(Account {
        id: claims.sub,
        email: claims.email,
    })
}

pub fn issue_token(
    state: &AppState,
    account: &Account,
    expiry_epoch_seconds: i64,
) -> ApiResult<String> {
    let claims = Claims {
        sub: account.id,
        email: account.email.clone(),
        exp: expiry_epoch_seconds,
        iat: Some(Utc::now().timestamp()),
    };
    let key = EncodingKey::from_secret(state.config.jwt_secret.as_bytes());
    encode(&Header::new(Algorithm::HS256), &claims, &key)
        .map_err(|_| ApiError::internal("Could not create session"))
}

async fn login(State(state): State<AppState>, body: Request) -> ApiResult<Json<LoginResponse>> {
    let login: Login = crate::body::read(body, &state).await?;
    let email = login.email.trim().to_lowercase();
    let mut issues = Vec::new();
    if !email_address::EmailAddress::is_valid(&email) || email.len() > 255 {
        issues.push("email must be an email".into());
    }
    if login.password.is_empty() {
        issues.push("password should not be empty".into());
    }
    if !issues.is_empty() {
        return Err(ApiError::validation(issues));
    }

    let url = format!(
        "{}/auth/token",
        state.config.vinaphone_base_url.trim_end_matches('/')
    );
    let upstream = state
        .http
        .post(url)
        .timeout(state.config.upstream_timeout)
        .json(
            &serde_json::json!({ "email": email, "password": login.password, "rememberMe": true }),
        )
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|_| ApiError::unauthorized(INVALID_CREDENTIALS))?
        .json::<UpstreamLogin>()
        .await
        .map_err(|_| ApiError::unauthorized(INVALID_CREDENTIALS))?;
    let now = Utc::now().timestamp();
    let expiry = parse_expiry(&upstream.exp)
        .filter(|expiry| expiry.timestamp() > now && !upstream.id_token.trim().is_empty())
        .ok_or_else(|| ApiError::unauthorized(INVALID_CREDENTIALS))?;

    let token = crypto::encrypt_token(&upstream.id_token, &state.config.token_encryption_key)?;
    let password_hash = tokio::task::spawn_blocking(move || crypto::hash_password(&login.password))
        .await
        .map_err(|_| ApiError::internal("Could not store account credentials"))??;

    let legacy = state.config.vinaphone_email.trim().to_lowercase() == email;
    // Each conflict target matches the original account mapping. The SQL text is fixed by the app.
    let conflict_key = if legacy { "id" } else { "email" };
    let sql = format!(
        "INSERT INTO accounts (id, email, password_hash, vinaphone_token_ciphertext,
                               vinaphone_token_iv, vinaphone_token_tag, token_expires_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, now())
         ON CONFLICT ({conflict_key}) DO UPDATE SET
            email = EXCLUDED.email, password_hash = EXCLUDED.password_hash,
            vinaphone_token_ciphertext = EXCLUDED.vinaphone_token_ciphertext,
            vinaphone_token_iv = EXCLUDED.vinaphone_token_iv,
            vinaphone_token_tag = EXCLUDED.vinaphone_token_tag,
            token_expires_at = EXCLUDED.token_expires_at, updated_at = now()
         RETURNING id"
    );
    let id = sqlx::query_scalar::<_, Uuid>(&sql)
        .bind(if legacy {
            LEGACY_ACCOUNT_ID
        } else {
            Uuid::new_v4()
        })
        .bind(&email)
        .bind(password_hash)
        .bind(token.ciphertext)
        .bind(token.iv)
        .bind(token.tag)
        .bind(expiry)
        .fetch_one(&state.db)
        .await?;
    let access_token = issue_token(&state, &Account { id, email }, expiry.timestamp())?;
    Ok(Json(LoginResponse {
        access_token,
        expires_in: expiry.timestamp() - now,
        expires_at: expiry.to_rfc3339_opts(SecondsFormat::Millis, true),
    }))
}

fn parse_expiry(value: &Value) -> Option<DateTime<Utc>> {
    let seconds = match value {
        Value::Number(number) => number.as_f64(),
        Value::String(number) => number.trim().parse().ok(),
        _ => None,
    }?;
    if seconds.fract() != 0.0 || seconds.abs() > 9_007_199_254_740_991.0 {
        return None;
    }
    DateTime::from_timestamp(seconds as i64, 0)
}

pub async fn upstream_token(state: &AppState, id: Uuid) -> ApiResult<Option<String>> {
    let row = sqlx::query_as::<_, (Option<String>, Option<String>, Option<String>)>(
        "SELECT vinaphone_token_ciphertext, vinaphone_token_iv, vinaphone_token_tag
         FROM accounts WHERE id = $1 AND token_expires_at > now()",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?;

    match row {
        Some((Some(ciphertext), Some(iv), Some(tag))) => {
            crypto::decrypt_token(&ciphertext, &iv, &tag, &state.config.token_encryption_key)
                .map(Some)
        }
        _ => Ok(None),
    }
}

pub async fn eligible_accounts(state: &AppState) -> ApiResult<Vec<Uuid>> {
    Ok(sqlx::query_scalar(
        "SELECT id FROM accounts
         WHERE token_expires_at > now() AND vinaphone_token_ciphertext IS NOT NULL
         ORDER BY id",
    )
    .fetch_all(&state.db)
    .await?)
}
