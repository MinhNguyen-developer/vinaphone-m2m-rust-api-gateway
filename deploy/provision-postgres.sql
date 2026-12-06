\getenv rust_db_password RUST_DB_PASSWORD

-- Keep the existence checks and creation serialized across deploys.
SELECT pg_advisory_lock(hashtext('vinaphone_m2m_rust:provision')) AS provision_lock \gset

DO $checks$
BEGIN
    IF EXISTS (
        SELECT 1 FROM pg_roles
        WHERE rolname = 'vinaphone_rust'
          AND (NOT rolcanlogin OR rolsuper OR rolcreatedb OR rolcreaterole OR rolreplication OR rolbypassrls)
    ) THEN
        RAISE EXCEPTION 'The existing vinaphone_rust role must be an unprivileged login';
    END IF;

    IF EXISTS (
        SELECT 1 FROM pg_database
        WHERE datname = 'vinaphone_m2m_rust'
          AND pg_get_userbyid(datdba) <> 'vinaphone_rust'
    ) THEN
        RAISE EXCEPTION 'The existing vinaphone_m2m_rust database must be owned by vinaphone_rust';
    END IF;
END;
$checks$;

SELECT format('CREATE ROLE vinaphone_rust LOGIN PASSWORD %L', :'rust_db_password')
WHERE NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'vinaphone_rust')
\gexec

SELECT NOT EXISTS (
    SELECT 1 FROM pg_database WHERE datname = 'vinaphone_m2m_rust'
) AS create_rust_db \gset
\if :create_rust_db
    CREATE DATABASE vinaphone_m2m_rust OWNER vinaphone_rust;
    REVOKE CONNECT ON DATABASE vinaphone_m2m_rust FROM PUBLIC;
\endif
