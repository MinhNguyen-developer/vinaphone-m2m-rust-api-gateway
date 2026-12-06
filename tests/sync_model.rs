#[allow(dead_code)]
#[path = "../src/sync/model.rs"]
mod model;

use chrono::{TimeZone, Utc};
use model::{Job, Mode, Run, RunStatus, Scope, Source, StartInput, StepId, StepState};
use serde_json::json;

#[test]
fn a_monthly_run_orders_its_catalog_and_sim_prerequisites() {
    let ids: Vec<_> = model::build_plan(&[Job::MonthlyUsage])
        .into_iter()
        .map(|step| step.id)
        .collect();
    assert_eq!(
        ids,
        [
            StepId::RatingPlans,
            StepId::Sims,
            StepId::Members,
            StepId::MasterUsage,
            StepId::SimUsage,
            StepId::Finalize
        ]
    );
}

#[test]
fn selected_scope_normalizes_and_deduplicates_numbers_without_losing_zeros() {
    let input: StartInput = serde_json::from_value(json!({
        "jobs": ["sims", "sims"],
        "scope": {
            "mode": "selected",
            "identifiers": ["0912345678", "+84912345678", "452020123456789"]
        }
    }))
    .unwrap();
    let (jobs, scope) = input.validate().unwrap();
    assert_eq!(jobs, [Job::Sims]);
    assert_eq!(scope.mode, Mode::Selected);
    assert_eq!(scope.identifiers, ["84912345678", "452020123456789"]);
    assert!(
        serde_json::from_value::<StartInput>(
            json!({"scope": {"mode": "all", "identifiers": ["0912345678"]}})
        )
        .unwrap()
        .validate()
        .is_err()
    );
}

#[test]
fn bytes_preserve_decimals_and_distinguish_zero_from_missing_usage() {
    assert_eq!(model::bytes_to_mb(&json!("18675139")), Some(17.81));
    assert_eq!(model::bytes_to_mb(&json!(0)), Some(0.0));
    assert_eq!(model::bytes_to_mb(&json!(1.5)), None);
    assert_eq!(model::bytes_to_mb(&json!("1e7")), None);
    assert_eq!(model::bytes_to_mb(&json!(null)), None);
    assert_eq!(model::valid_mb(&json!("307200")), Some(307200.0));
}

#[test]
fn hcm_month_and_date_filters_observe_the_local_midnight() {
    let boundary = Utc.with_ymd_and_hms(2026, 11, 30, 17, 0, 0).unwrap();
    assert_eq!(model::month_at(boundary), "2026-12");
    assert_eq!(model::filter_date("2026-12-01", false).unwrap(), boundary);
    assert_eq!(
        model::filter_date("2026-12-01", true).unwrap(),
        boundary + chrono::Duration::days(1) - chrono::Duration::milliseconds(1)
    );
}

#[test]
fn interruption_replays_unfinished_metadata_without_replaying_an_old_month() {
    let mut run = Run::new(
        Source::Manual,
        vec![Job::MonthlyUsage],
        Scope::default(),
        None,
    );
    run.status = RunStatus::Interrupted;
    run.month = "2026-11".to_owned();
    run.steps[0].state = StepState::Completed;
    let plan = model::make_retry_plan(&run, &[], "2026-12".to_owned());
    assert!(plan.can_retry);
    assert_eq!(plan.jobs, [Job::Sims]);
    assert_eq!(
        plan.replay_steps,
        [StepId::Sims, StepId::Members, StepId::Finalize]
    );
    assert_eq!(plan.blocked_reasons.len(), 1);
}

#[test]
fn credentials_are_redacted_before_issue_messages_can_be_persisted() {
    let safe = model::safe_message(
        "upstream rejected Bearer secret-bearer password=topsecret token: encoded-token eyJabc.def.ghi",
    );
    for value in [
        "secret-bearer",
        "topsecret",
        "encoded-token",
        "eyJabc.def.ghi",
    ] {
        assert!(!safe.contains(value));
    }
}

#[test]
fn sync_json_timestamps_use_the_existing_millisecond_wire_format() {
    let mut run = Run::new(Source::Manual, vec![Job::Sims], Scope::default(), None);
    run.created_at = Utc.with_ymd_and_hms(2026, 12, 1, 0, 0, 0).unwrap();
    run.steps[0].started_at = Some(run.created_at + chrono::Duration::microseconds(12_771));
    let json = serde_json::to_value(run).unwrap();
    assert_eq!(json["createdAt"], "2026-12-01T00:00:00.000Z");
    assert_eq!(json["steps"][0]["startedAt"], "2026-12-01T00:00:00.012Z");
}
