use std::{future::IntoFuture, net::SocketAddr, path::Path, time::Duration};

use anyhow::{Context, Result, bail};
use gateway::{AppState, ai, backup, config::Config, database, router, sync};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    let mut arguments = std::env::args().skip(1);
    let command = arguments.next();
    if arguments.next().is_some() {
        bail!("Usage: vinaphone-m2m-rust-api-gateway [serve|migrate|seed]");
    }
    if matches!(command.as_deref(), Some("help" | "--help" | "-h")) {
        println!("Usage: vinaphone-m2m-rust-api-gateway [serve|migrate|seed]");
        return Ok(());
    }

    let config = Config::from_env()?;
    tracing_subscriber::fmt()
        .with_env_filter(log_filter(&config.rust_log))
        .init();
    let database = database::connect(&config).await?;
    match command.as_deref().unwrap_or("serve") {
        "serve" => serve(AppState::new(database, config)?).await,
        "migrate" => {
            let count = database::migrate(&database, Path::new("migrations")).await?;
            println!("Applied {count} database migration(s)");
            Ok(())
        }
        "seed" => {
            database::seed(&database).await?;
            println!("Seed fixtures are available");
            Ok(())
        }
        _ => bail!("Usage: vinaphone-m2m-rust-api-gateway [serve|migrate|seed]"),
    }
}

async fn serve(state: AppState) -> Result<()> {
    let address = SocketAddr::new(state.config.host, state.config.port);
    let listener = TcpListener::bind(address)
        .await
        .context("Could not bind HTTP port")?;
    sync::recover_interrupted(&state).await?;
    backup::start_background(state.clone())?;
    ai::start_background(state.clone());

    tracing::info!(address = %listener.local_addr()?, "Vinaphone M2M API is listening");
    let (stop, stopping) = tokio::sync::oneshot::channel();
    let server = axum::serve(
        listener,
        router(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        let _ = stopping.await;
    })
    .into_future();
    tokio::pin!(server);
    tokio::select! {
        result = &mut server => result?,
        _ = shutdown_signal() => {
            let _ = stop.send(());
            // A browser can hold an SSE connection open indefinitely.
            match tokio::time::timeout(Duration::from_secs(10), server).await {
                Ok(result) => result?,
                Err(_) => tracing::warn!("Shutdown grace period elapsed"),
            }
        }
    }
    Ok(())
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut terminate) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {},
                _ = terminate.recv() => {},
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

fn log_filter(directives: &str) -> EnvFilter {
    // Rig logs the full provider payload at TRACE, including tenant data.
    EnvFilter::try_new(directives)
        .unwrap_or_else(|_| EnvFilter::new("info"))
        .add_directive("rig::completions=off".parse().unwrap())
        .add_directive("rig::streaming=off".parse().unwrap())
}

#[cfg(test)]
mod tests {
    #[test]
    fn trace_keeps_model_payloads_out_of_gateway_logs() {
        let subscriber = tracing_subscriber::fmt()
            .with_env_filter(super::log_filter("trace"))
            .finish();
        tracing::subscriber::with_default(subscriber, || {
            assert!(tracing::enabled!(target: "gateway", tracing::Level::TRACE));
            assert!(!tracing::enabled!(target: "rig::completions", tracing::Level::TRACE));
            assert!(!tracing::enabled!(target: "rig::streaming", tracing::Level::TRACE));
        });
    }
}
