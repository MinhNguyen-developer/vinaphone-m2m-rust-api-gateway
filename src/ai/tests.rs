use super::{agent, domain, imports, query, resources};
use chrono::{TimeZone, Utc};
use serde_json::json;

#[test]
fn exact_resource_evidence_handles_accents_and_connected_names() {
    assert!(resources::has_literal("Nhóm \"NHÓM A\".", "Nho\u{301}m A"));
    for text in ["VN37-8", "VN37.8", "XVN37", "VN37_mới"] {
        assert!(!resources::has_literal(text, "VN37"), "{text}");
    }
}

#[test]
fn workbook_rows_keep_leading_zeros_and_require_distinct_columns() {
    let request = json!({
        "requestId": "e9a0fd3c-996f-40fe-a4be-60cd9a218cbc",
        "filename": "SIM.xlsx",
        "sheet": "Sheet 1",
        "mapping": {"phone": 0, "imsi": 2},
        "rows": [{"row": 2, "phone": "(091) 234-5678", "imsi": "001234567890123"}]
    });
    let input = imports::parse_input(request.clone()).unwrap();
    assert_eq!(input.rows[0].phone.as_deref(), Some("0912345678"));
    assert_eq!(input.rows[0].imsi.as_deref(), Some("001234567890123"));
    let mut duplicate = request;
    duplicate["mapping"]["imsi"] = json!(0);
    assert!(imports::parse_input(duplicate).is_err());
}

#[test]
fn write_identifiers_require_the_complete_current_user_token() {
    assert!(domain::identifier_evidence(
        "Đổi 091 234 5678",
        "+84912345678"
    ));
    assert!(!domain::identifier_evidence("Đổi 091234", "0912345678"));
    assert!(!domain::identifier_evidence(
        "Đổi 0912345678ABC",
        "0912345678"
    ));
    assert!(!domain::identifier_evidence(
        "Đổi A0912345678",
        "0912345678"
    ));
}

#[test]
fn month_evidence_uses_vietnam_time_and_rejects_a_range() {
    let now = Utc.with_ymd_and_hms(2026, 12, 31, 18, 0, 0).unwrap();
    assert!(agent::verified_month(
        "Tháng này cho VN37-8",
        "2027-01",
        now
    ));
    assert!(agent::verified_month("tháng 11 năm 2026", "2026-11", now));
    assert!(!agent::verified_month(
        "Tháng 10 đến tháng 11 năm 2026",
        "2026-11",
        now
    ));
    assert!(!agent::verified_month("10 đến 2026-11", "2026-11", now));
    assert!(!agent::month_only("Tháng 11 năm 2026 và xóa nhóm A"));
}

#[test]
fn query_validation_rejects_untrusted_sql_and_missing_months() {
    for data in [
        json!({"kind":"search","resource":"sims","sort":{"field":"phone;SELECT 1","direction":"asc"}}),
        json!({"kind":"statistics","resource":"sims","metric":"monthlyUsage"}),
        json!({"kind":"search","resource":"sims","filters":{"groupMatch":"all"}}),
        json!({"kind":"search","resource":"sims","filters":{"activatedAt":{"to":"2026-02-29"}}}),
    ] {
        assert!(query::parse_input(data).is_err());
    }
    assert!(
        query::parse_input(json!({
            "kind":"statistics","resource":"sims","metric":"monthlyUsage","month":"2026-11",
            "filters":{"groups":["VN38"],"groupMatch":"all"},"groupBy":"group",
            "sort":{"field":"ownerSum","direction":"desc"},"top":10
        }))
        .is_ok()
    );
}

#[test]
fn result_read_rate_limit_uses_the_peer_address() {
    let one = "192.0.2.1".parse().unwrap();
    let two = "192.0.2.2".parse().unwrap();
    for remaining in (0..100).rev() {
        assert!(matches!(
            super::limit_result(super::ResultTracker::Peer(one)),
            super::Rate::Allowed { remaining: actual, reset: 1..=60 } if actual == remaining
        ));
    }
    assert!(matches!(
        super::limit_result(super::ResultTracker::Peer(one)),
        super::Rate::Blocked { retry_after: 60 }
    ));
    assert!(matches!(
        super::limit_result(super::ResultTracker::Peer(two)),
        super::Rate::Allowed { remaining: 99, .. }
    ));
}
