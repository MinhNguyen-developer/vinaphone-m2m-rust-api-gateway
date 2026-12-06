use std::{path::Path, str::FromStr, time::Duration};

use anyhow::{Context, Result, bail, ensure};
use sha2::{Digest, Sha256};
use sqlx::{
    PgPool, Postgres, Transaction,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use uuid::Uuid;

use crate::config::Config;

// Prisma's PostgreSQL migrator uses the same advisory lock key.
const MIGRATION_LOCK: i64 = 72_707_369;

pub async fn connect(config: &Config) -> Result<PgPool> {
    let options =
        PgConnectOptions::from_str(&config.database_url).context("Invalid DATABASE_URL")?;
    let options = if let Some(schema) = database_schema(&config.database_url)? {
        options.options([("search_path", schema.as_str())])
    } else {
        options
    };
    PgPoolOptions::new()
        .max_connections(config.database_max_connections)
        .acquire_timeout(Duration::from_secs(10))
        .after_connect(|connection, _| {
            Box::pin(async move {
                sqlx::query("SET TIME ZONE 'UTC'")
                    .execute(connection)
                    .await?;
                Ok(())
            })
        })
        .connect_with(options)
        .await
        .context("Could not connect to PostgreSQL")
}

pub(crate) fn database_schema(database_url: &str) -> Result<Option<String>> {
    let url = url::Url::parse(database_url).context("Invalid DATABASE_URL")?;
    let schema = url.query_pairs().find(|(name, _)| name == "schema");
    let Some((_, schema)) = schema else {
        return Ok(None);
    };
    ensure!(
        !schema.is_empty()
            && schema
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_'),
        "Prisma schema in DATABASE_URL must be a plain PostgreSQL identifier"
    );
    Ok(Some(schema.into_owned()))
}

pub async fn migrate(pool: &PgPool, directory: &Path) -> Result<usize> {
    let migrations = read_migrations(directory)?;
    let mut tx = pool.begin().await?;
    sqlx::query("SET LOCAL lock_timeout = '10s'")
        .execute(&mut *tx)
        .await?;
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(MIGRATION_LOCK)
        .execute(&mut *tx)
        .await?;
    ensure_migration_table(&mut tx).await?;

    let history = sqlx::query_as::<_, (String, String, bool)>(
        "SELECT migration_name, checksum, finished_at IS NOT NULL
         FROM _prisma_migrations WHERE rolled_back_at IS NULL ORDER BY started_at",
    )
    .fetch_all(&mut *tx)
    .await?;
    for (name, applied_checksum, completed) in &history {
        ensure!(*completed, "Database has an unfinished migration {name}");
        let (_, source) = migrations
            .iter()
            .find(|(candidate, _)| candidate == name)
            .with_context(|| format!("Database migration {name} is absent from this release"))?;
        ensure!(
            matches_checksum(source, applied_checksum),
            "Checksum mismatch for migration {name}"
        );
    }

    let mut applied = 0;
    for (name, source) in migrations {
        if history
            .iter()
            .any(|(applied_name, _, _)| applied_name == &name)
        {
            continue;
        }
        let statements = migration_statements(&source)?;
        sqlx::raw_sql(&statements)
            .execute(&mut *tx)
            .await
            .with_context(|| format!("Could not apply migration {name}"))?;
        sqlx::query(
            "INSERT INTO _prisma_migrations
             (id, checksum, finished_at, migration_name, applied_steps_count)
             VALUES ($1, $2, now(), $3, 1)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(checksum(&source))
        .bind(&name)
        .execute(&mut *tx)
        .await?;
        applied += 1;
    }

    tx.commit().await?;
    Ok(applied)
}

fn read_migrations(directory: &Path) -> Result<Vec<(String, String)>> {
    let mut migrations = Vec::new();
    for item in std::fs::read_dir(directory).context("Could not read the migrations directory")? {
        let item = item?;
        if !item.file_type()?.is_dir() {
            continue;
        }
        let name = item
            .file_name()
            .into_string()
            .map_err(|_| anyhow::anyhow!("Invalid migration directory name"))?;
        let source = std::fs::read_to_string(item.path().join("migration.sql"))
            .with_context(|| format!("Could not read migration {name}"))?;
        migrations.push((name, source));
    }
    ensure!(!migrations.is_empty(), "No PostgreSQL migrations found");
    migrations.sort_by(|first, second| first.0.cmp(&second.0));
    Ok(migrations)
}

async fn ensure_migration_table(tx: &mut Transaction<'_, Postgres>) -> Result<()> {
    sqlx::raw_sql(
        "CREATE TABLE IF NOT EXISTS _prisma_migrations (
            id VARCHAR(36) PRIMARY KEY NOT NULL,
            checksum VARCHAR(64) NOT NULL,
            finished_at TIMESTAMPTZ,
            migration_name VARCHAR(255) NOT NULL,
            logs TEXT,
            rolled_back_at TIMESTAMPTZ,
            started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            applied_steps_count INTEGER NOT NULL DEFAULT 0
        )",
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

fn checksum(sql: &str) -> String {
    hex::encode(Sha256::digest(sql.as_bytes()))
}

fn matches_checksum(sql: &str, stored: &str) -> bool {
    if checksum(sql) == stored {
        return true;
    }
    let lf = sql.replace("\r\n", "\n");
    checksum(&lf) == stored || checksum(&lf.replace('\n', "\r\n")) == stored
}

fn migration_statements(sql: &str) -> Result<String> {
    // Historical files with their own outer transaction use a single BEGIN/COMMIT pair.
    // The runner owns this boundary so the SQL and ledger entry commit together.
    let mut lines = sql.lines().peekable();
    let mut result = String::with_capacity(sql.len());
    while lines
        .peek()
        .is_some_and(|line| line.trim().is_empty() || line.trim_start().starts_with("--"))
    {
        if let Some(line) = lines.next() {
            result.push_str(line);
            result.push('\n');
        }
    }
    if !lines
        .peek()
        .is_some_and(|line| line.trim().eq_ignore_ascii_case("BEGIN;"))
    {
        return Ok(sql.to_owned());
    }
    lines.next();
    let mut committed = false;
    for line in lines {
        if line.trim().eq_ignore_ascii_case("COMMIT;") {
            ensure!(!committed, "Multiple COMMIT statements in a migration");
            committed = true;
        } else if committed && !line.trim().is_empty() && !line.trim_start().starts_with("--") {
            bail!("Unexpected statement after COMMIT in a migration");
        } else {
            result.push_str(line);
            result.push('\n');
        }
    }
    ensure!(committed, "Migration BEGIN is missing its closing COMMIT");
    Ok(result)
}

pub async fn seed(pool: &PgPool) -> Result<()> {
    let mut tx = pool.begin().await?;
    let name: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&mut *tx)
        .await?;
    ensure!(
        name.ends_with("_dev") || name.ends_with("_test"),
        "Seed only runs in a database ending in _dev or _test"
    );
    sqlx::raw_sql(include_str!("../fixtures/seed.sql"))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_preserves_plpgsql_and_handles_outer_transaction() {
        let body = "DO $$ BEGIN NULL; END $$;";
        let sql = format!("-- comment\nBEGIN;\n{body}\nCOMMIT;\n");
        assert_eq!(
            migration_statements(&sql).unwrap(),
            format!("-- comment\n{body}\n")
        );
        assert_eq!(migration_statements(body).unwrap(), body);
        assert!(migration_statements("BEGIN;\nSELECT 1;").is_err());
        assert!(migration_statements("BEGIN;\nCOMMIT;\nDELETE FROM sims;").is_err());
    }

    #[test]
    fn honors_prisma_history_checksums_on_windows_and_unix() {
        let sql = "SELECT 1;\nSELECT 2;\n";
        assert!(matches_checksum(sql, &checksum(&sql.replace('\n', "\r\n"))));
        assert!(!matches_checksum(sql, &checksum("SELECT 3;")));
    }
}
