use std::{
    collections::HashMap, env, fs, io::ErrorKind, net::IpAddr, path::PathBuf, sync::LazyLock,
    time::Duration,
};

use anyhow::{Context, Result, ensure};
use axum::http::HeaderValue;

pub struct Config {
    pub node_env: String,
    pub app_env: String,
    pub rust_log: String,
    pub host: IpAddr,
    pub port: u16,
    pub api_prefix: String,
    pub frontend_origin: HeaderValue,
    pub database_url: String,
    pub database_max_connections: u32,
    pub jwt_secret: String,
    pub token_encryption_key: String,
    pub vinaphone_base_url: String,
    pub oneiot_base_url: String,
    pub vinaphone_email: String,
    pub upstream_timeout: Duration,
    pub upstream_data_timeout: Duration,
    pub sync_cron: String,
    pub cron_secret: String,
    pub openai_api_key: String,
    pub openai_model: String,
    pub openai_base_url: String,
    pub jobs_enabled: bool,
    pub backup: BackupConfig,
}

pub struct BackupConfig {
    pub cron: String,
    pub timezone: String,
    pub recipient: String,
    pub artifact_prefix: String,
    pub temp_directory: Option<PathBuf>,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_secure: bool,
    pub smtp_user: String,
    pub smtp_password: String,
    pub smtp_from: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let file = match fs::read_to_string(".env") {
            Ok(text) => dotenv_values(&text),
            Err(error) if error.kind() == ErrorKind::NotFound => HashMap::new(),
            Err(error) => return Err(error).context("Could not read the local .env"),
        };
        Self::from_lookup(|name| env::var(name).ok().or_else(|| file.get(name).cloned()))
    }

    pub(crate) fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self> {
        let value = |name, default: &str| {
            lookup(name)
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| default.to_owned())
        };

        let node_env = value("NODE_ENV", "development");
        let app_env = value("APP_ENV", &node_env);
        let database_url = value("DATABASE_URL", "");
        ensure!(!database_url.is_empty(), "DATABASE_URL is required");

        let jwt_secret = value("JWT_SECRET", "");
        ensure!(
            !jwt_secret.is_empty()
                && (node_env != "production"
                    || !matches!(
                        jwt_secret.as_str(),
                        "changeme" | "change_me_to_a_long_random_string"
                    )),
            "JWT_SECRET must be set to the gateway signing key"
        );

        let prefix = lookup("API_PREFIX").unwrap_or_else(|| "api/v1".to_owned());
        let prefix = prefix.trim_matches('/');
        ensure!(
            prefix.is_empty()
                || prefix.split('/').all(|part| {
                    !part.is_empty()
                        && part != "."
                        && part != ".."
                        && part.bytes().all(|byte| {
                            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.')
                        })
                }),
            "API_PREFIX must contain plain URL path segments"
        );

        let frontend_origin = value("FRONTEND_URL", "http://localhost:5173");
        let frontend_url = url::Url::parse(&frontend_origin).context("Invalid FRONTEND_URL")?;
        ensure!(
            matches!(frontend_url.scheme(), "http" | "https")
                && frontend_url.origin().ascii_serialization() == frontend_origin,
            "FRONTEND_URL must be an HTTP(S) origin, such as http://localhost:5173"
        );
        let database_max_connections = value("DATABASE_MAX_CONNECTIONS", "10")
            .parse()
            .context("Invalid DATABASE_MAX_CONNECTIONS")?;
        ensure!(
            database_max_connections > 0,
            "DATABASE_MAX_CONNECTIONS must be positive"
        );

        let smtp_user = value("SMTP_USER", "");
        let smtp_from = value("SMTP_FROM", &smtp_user);
        let temp_directory = lookup("BACKUP_TEMP_DIRECTORY")
            .filter(|path| !path.is_empty())
            .map(PathBuf::from);

        Ok(Self {
            node_env,
            app_env,
            rust_log: value("RUST_LOG", "info"),
            host: value("HOST", "0.0.0.0").parse().context("Invalid HOST")?,
            port: value("PORT", "3000").parse().context("Invalid PORT")?,
            api_prefix: prefix.to_owned(),
            frontend_origin: frontend_origin.parse()?,
            database_url,
            database_max_connections,
            jwt_secret,
            token_encryption_key: value("VINAPHONE_TOKEN_ENCRYPTION_KEY", ""),
            vinaphone_base_url: value(
                "VINAPHONE_API_BASE_URL",
                "https://api-m2m.vinaphone.com.vn/api",
            ),
            oneiot_base_url: value(
                "VINAPHONE_ONEIOT_BASE_URL",
                "https://api-m2m.oneiot.com.vn/api",
            ),
            vinaphone_email: value("VINAPHONE_API_EMAIL", ""),
            upstream_timeout: milliseconds(
                value("VINAPHONE_API_TIMEOUT_MS", "10000"),
                "VINAPHONE_API_TIMEOUT_MS",
            )?,
            upstream_data_timeout: milliseconds(
                value("VINAPHONE_API_DATA_TIMEOUT_MS", "120000"),
                "VINAPHONE_API_DATA_TIMEOUT_MS",
            )?,
            sync_cron: value("SYNC_CRON", "*/10 * * * *"),
            cron_secret: value("CRON_SECRET", ""),
            openai_api_key: value("OPENAI_API_KEY", ""),
            openai_model: value("OPENAI_MODEL", ""),
            openai_base_url: value("OPENAI_BASE_URL", "https://api.openai.com/v1"),
            jobs_enabled: boolean(&value("JOBS_ENABLED", "true"), "JOBS_ENABLED")?,
            backup: BackupConfig {
                cron: value("BACKUP_CRON", "0 18 * * 1-6"),
                timezone: value("BACKUP_TIMEZONE", "Asia/Bangkok"),
                recipient: value("BACKUP_EMAIL_TO", ""),
                artifact_prefix: value("BACKUP_ARTIFACT_PREFIX", "vinaphone-backup"),
                temp_directory,
                smtp_host: value("SMTP_HOST", ""),
                smtp_port: value("SMTP_PORT", "587")
                    .parse()
                    .context("Invalid SMTP_PORT")?,
                smtp_secure: boolean(&value("SMTP_SECURE", "false"), "SMTP_SECURE")?,
                smtp_user,
                smtp_password: value("SMTP_PASS", ""),
                smtp_from,
            },
        })
    }
}

fn milliseconds(value: String, name: &str) -> Result<Duration> {
    let number = value.parse().with_context(|| format!("Invalid {name}"))?;
    ensure!(number > 0, "{name} must be positive");
    Ok(Duration::from_millis(number))
}

fn boolean(value: &str, name: &str) -> Result<bool> {
    value.parse().with_context(|| format!("Invalid {name}"))
}

fn dotenv_values(text: &str) -> HashMap<String, String> {
    // Match dotenv's KEY=value syntax, including unquoted cron expressions.
    // Reading a local map avoids changing process-global variables from a runtime thread.
    static ENTRY: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(concat!(
            r#"(?m)^[ \t]*(?:export[ \t]+)?([A-Za-z0-9_.-]+)(?:[ \t]*=[ \t]*|:[ \t]+)"#,
            r#"('(?:\\'|[^'])*'|"(?:\\"|[^"])*"|`(?:\\`|[^`])*`|[^#\r\n]*)[ \t]*(?:\#[^\r\n]*)?\r?$"#,
        )).expect("static dotenv pattern")
    });
    ENTRY
        .captures_iter(text)
        .map(|captures| {
            let name = captures[1].to_owned();
            let value = captures[2].trim();
            let unquoted = ['\'', '"', '`']
                .into_iter()
                .find_map(|quote| {
                    value
                        .strip_prefix(quote)
                        .and_then(|inner| inner.strip_suffix(quote))
                })
                .unwrap_or(value);
            let value = if value.starts_with('"') && value.ends_with('"') {
                unquoted.replace("\\n", "\n").replace("\\r", "\r")
            } else {
                unquoted.to_owned()
            };
            (name, value)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_existing_node_dotenv_format_after_an_unquoted_cron() {
        let sample = r#"export BACKUP_CRON=0 18 * * 1-6
SMTP_PASS='fake # literal password'
CREDENTIAL="fake\nsecond"
JWT_SECRET=abc # inline comment
EMPTY=
AFTER_EMPTY=value
"#;
        let values = dotenv_values(sample);
        assert_eq!(values["BACKUP_CRON"], "0 18 * * 1-6");
        assert_eq!(values["SMTP_PASS"], "fake # literal password");
        assert_eq!(values["CREDENTIAL"], "fake\nsecond");
        assert_eq!(values["JWT_SECRET"], "abc");
        assert_eq!(values["EMPTY"], "");
        assert_eq!(values["AFTER_EMPTY"], "value");
    }
}
