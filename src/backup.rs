use std::{path::Path, time::Duration};

use anyhow::{Context, Result, ensure};
use chrono::{DateTime, Datelike, Timelike, Utc};
use chrono_tz::Tz;
use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Attachment, MultiPart, SinglePart, header::ContentType},
    transport::smtp::authentication::Credentials,
};
use tempfile::Builder;
use tokio::process::Command;

use crate::{AppState, config::BackupConfig, database, schedule};

pub fn start_background(state: AppState) -> Result<()> {
    let settings = &state.config.backup;
    if !state.config.jobs_enabled
        || (settings.smtp_host.is_empty() && settings.recipient.is_empty())
    {
        return Ok(());
    }

    let timeline = schedule::parse(&settings.cron).context("Invalid BACKUP_CRON")?;
    let timezone: Tz = settings
        .timezone
        .parse()
        .context("Invalid BACKUP_TIMEZONE")?;
    let transport = smtp_transport(settings)?;
    ensure!(
        settings
            .recipient
            .parse::<lettre::message::Mailbox>()
            .is_ok(),
        "Invalid BACKUP_EMAIL_TO"
    );
    ensure!(
        settings
            .smtp_from
            .parse::<lettre::message::Mailbox>()
            .is_ok(),
        "Invalid SMTP_FROM"
    );

    tokio::spawn(async move {
        let mut last_completed = None;
        loop {
            let now = Utc::now();
            let Some(next) = timeline.next_after(&now.with_timezone(&timezone)) else {
                break;
            };
            let wait = (next.with_timezone(&Utc) - now)
                .to_std()
                .unwrap_or_default();
            tokio::time::sleep(wait).await;
            if !within_window(next) {
                tracing::info!("Backup skipped outside the allowed window");
                continue;
            }

            let run_key = next.format("%Y-%m-%d-%H-%M").to_string();
            if last_completed.as_ref() == Some(&run_key) {
                continue;
            }

            match run_backup(&state, &transport, &run_key).await {
                Ok(bytes) => {
                    tracing::info!(%run_key, bytes, "Backup completed");
                    last_completed = Some(run_key);
                }
                Err(error) => tracing::error!(%run_key, stage = %error, "Backup failed"),
            }
        }
    });
    Ok(())
}

fn within_window<T: chrono::TimeZone>(local: DateTime<T>) -> bool {
    local.weekday().number_from_monday() <= 6 && (7..19).contains(&local.hour())
}

async fn run_backup(
    state: &AppState,
    transport: &AsyncSmtpTransport<Tokio1Executor>,
    run_key: &str,
) -> Result<u64> {
    let settings = &state.config.backup;
    let prefix = &settings.artifact_prefix;
    ensure!(
        !prefix.is_empty()
            && prefix
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.')),
        "Invalid BACKUP_ARTIFACT_PREFIX"
    );
    let mut temporary = Builder::new();
    temporary.prefix("vinaphone-backup-");
    let workspace = match &settings.temp_directory {
        Some(directory) => temporary.tempdir_in(directory),
        None => temporary.tempdir(),
    }
    .context("create backup workspace")?;

    let name = format!("{prefix}-{run_key}.dump");
    let path = workspace.path().join(&name);
    create_dump(&state.config.database_url, &path)
        .await
        .context("pg_dump")?;
    let content = tokio::fs::read(&path)
        .await
        .context("read backup artifact")?;
    let bytes = content.len() as u64;
    let email = backup_email(settings, run_key, name, content).context("build backup email")?;
    transport
        .send(email)
        .await
        .context("deliver backup email")?;

    // TempDir also removes the dump when any earlier step returns an error.
    if workspace.close().is_err() {
        tracing::warn!(%run_key, "Could not remove backup workspace");
    }
    Ok(bytes)
}

pub async fn create_dump(database_url: &str, destination: &Path) -> Result<()> {
    let schema = database::database_schema(database_url)?;
    let (connection, password) = dump_database_target(database_url)?;

    let mut dump = Command::new("pg_dump");
    dump.arg("--dbname")
        .arg(connection.as_str())
        .args([
            "--no-password",
            "--format=custom",
            "--no-owner",
            "--no-privileges",
        ])
        .arg("--file")
        .arg(destination)
        .kill_on_drop(true);
    if let Some(password) = password {
        dump.env("PGPASSWORD", password);
    }
    if let Some(schema) = schema {
        dump.arg("--schema").arg(format!("\"{schema}\""));
    }

    let output = dump.output().await?;
    ensure!(
        output.status.success(),
        "pg_dump exited with {}",
        output.status
    );
    Ok(())
}

fn dump_database_target(database_url: &str) -> Result<(url::Url, Option<String>)> {
    let mut connection = url::Url::parse(database_url)?;
    let mut password = connection
        .password()
        .map(|encoded| {
            percent_encoding::percent_decode_str(encoded)
                .decode_utf8()
                .map(|text| text.into_owned())
        })
        .transpose()?;
    connection
        .set_password(None)
        .map_err(|()| anyhow::anyhow!("Invalid PostgreSQL URL"))?;
    let mut options = Vec::new();
    for (name, value) in connection.query_pairs().into_owned() {
        match name.as_str() {
            "password" => password = Some(value),
            "schema" | "connection_limit" | "pool_timeout" | "pgbouncer" => {}
            _ => options.push((name, value)),
        }
    }
    connection.set_query(None);
    if !options.is_empty() {
        connection.query_pairs_mut().extend_pairs(options);
    }
    Ok((connection, password))
}

fn smtp_transport(settings: &BackupConfig) -> Result<AsyncSmtpTransport<Tokio1Executor>> {
    let builder = if settings.smtp_secure {
        AsyncSmtpTransport::<Tokio1Executor>::relay(&settings.smtp_host)?
    } else {
        AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&settings.smtp_host)?
    };
    let mut builder = builder
        .port(settings.smtp_port)
        .timeout(Some(Duration::from_secs(60)));
    if !settings.smtp_user.is_empty() {
        builder = builder.credentials(Credentials::new(
            settings.smtp_user.clone(),
            settings.smtp_password.clone(),
        ));
    }
    Ok(builder.build())
}

fn backup_email(
    settings: &BackupConfig,
    run_key: &str,
    name: String,
    content: Vec<u8>,
) -> Result<Message> {
    let attachment =
        Attachment::new(name).body(content, ContentType::parse("application/octet-stream")?);
    let message = Message::builder()
        .from(settings.smtp_from.parse()?)
        .to(settings.recipient.parse()?)
        .subject(format!("Vinaphone database backup {run_key}"))
        .multipart(
            MultiPart::mixed()
                .singlepart(SinglePart::plain(format!(
                    "Backup generated at {run_key} ({}).",
                    settings.timezone
                )))
                .singlepart(attachment),
        )?;
    Ok(message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn dump_target_retains_the_host_and_keeps_password_off_the_command_line() {
        let (url, password) = dump_database_target(
            "postgres://fixture:demo%40pass@127.0.0.1:56443/fixture_test?schema=public&sslmode=disable",
        ).unwrap();
        assert_eq!(
            url.as_str(),
            "postgres://fixture@127.0.0.1:56443/fixture_test?sslmode=disable"
        );
        assert_eq!(password.as_deref(), Some("demo@pass"));
    }

    #[test]
    fn respects_the_local_working_window() {
        let zone = chrono_tz::Asia::Bangkok;
        let local = |day, hour| {
            zone.with_ymd_and_hms(2026, 12, day, hour, 0, 0)
                .single()
                .unwrap()
        };
        assert!(within_window(local(5, 7)));
        assert!(within_window(local(5, 18)));
        assert!(!within_window(local(5, 19)));
        assert!(!within_window(local(5, 6)));
        assert!(!within_window(local(6, 8)));
    }
}
