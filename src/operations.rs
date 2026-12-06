//! Tenant-scoped SIM management and reporting endpoints.

mod alerts;
mod catalogs;
mod common;
mod groups;
mod sim_codes;
mod sims;
mod views;

pub use alerts::sync_triggered_alerts_by_sim_ids;

use crate::AppState;
use axum::Router;

pub fn routes() -> Router<AppState> {
    Router::new()
        .merge(sims::routes())
        .merge(groups::routes())
        .merge(sim_codes::routes())
        .merge(alerts::routes())
        .merge(catalogs::routes())
}
