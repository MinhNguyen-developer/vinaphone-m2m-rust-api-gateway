//! API field names and date formats for typed database projections.

pub fn utc_timestamp(column: &str) -> String {
    format!(r#"to_char({column}::timestamp, 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"')"#)
}

fn local_timestamp(column: &str) -> String {
    format!("to_char({column} + interval '7 hours', 'YYYY-MM-DD HH24:MI')")
}

/// The caller supplies fixed column and key pairs from the original response DTO.
pub fn object(alias: &str, columns: &[(&str, &str)], utc_dates: &[(&str, &str)]) -> String {
    let fields = columns
        .iter()
        .map(|(key, column)| format!("'{key}', {alias}.{column}"))
        .chain(utc_dates.iter().map(|(key, column)| {
            format!("'{key}', {}", utc_timestamp(&format!("{alias}.{column}")))
        }))
        .collect::<Vec<_>>()
        .join(", ");
    format!("jsonb_build_object({fields})")
}

pub fn group(alias: &str) -> String {
    object(
        alias,
        &[
            ("id", "id"),
            ("accountId", "account_id"),
            ("name", "name"),
            ("description", "description"),
        ],
        &[("createdAt", "created_at")],
    )
}

pub fn sim_code(alias: &str) -> String {
    object(
        alias,
        &[
            ("id", "id"),
            ("accountId", "account_id"),
            ("code", "code"),
            ("description", "description"),
        ],
        &[("createdAt", "created_at")],
    )
}

pub fn sim_code_for_sim(alias: &str) -> String {
    format!(
        "(SELECT jsonb_build_object('id', sc.id, 'code', sc.code) FROM sim_codes sc WHERE sc.account_id = {alias}.account_id AND sc.code = {alias}.sim_code_id)"
    )
}

pub fn alert(alias: &str, raw: bool) -> String {
    let columns = [
        ("id", "id"),
        ("label", "label"),
        ("thresholdMB", "threshold_mb"),
        ("simId", "sim_id"),
        ("groupId", "group_id"),
        ("productCode", "product_code"),
        ("ratingPlanId", "rating_plan_id"),
        ("simCodeLabel", "sim_code_label"),
        ("status", "status"),
    ];
    if raw {
        let mut raw_columns = columns.to_vec();
        raw_columns.push(("accountId", "account_id"));
        object(alias, &raw_columns, &[("createdAt", "created_at")])
    } else {
        object(alias, &columns, &[])
    }
}

pub fn alert_check(alias: &str) -> String {
    object(
        alias,
        &[
            ("id", "id"),
            ("accountId", "account_id"),
            ("simId", "sim_id"),
            ("alertId", "alert_id"),
            ("checked", "checked"),
            ("checkedBy", "checked_by"),
        ],
        &[("triggeredAt", "triggered_at"), ("checkedAt", "checked_at")],
    )
}

pub fn usage(alias: &str, full: bool) -> String {
    let columns = [
        ("month", "month"),
        ("dataUsedMB", "data_used_mb"),
        ("totalData", "total_data"),
    ];
    if full {
        let mut raw_columns = columns.to_vec();
        raw_columns.extend([
            ("id", "id"),
            ("accountId", "account_id"),
            ("msisdn", "msisdn"),
            ("smsNoiMangUsed", "sms_noi_mang_used"),
            ("smsNgoaiMangUsed", "sms_ngoai_mang_used"),
            ("smsQuocTeUsed", "sms_quoc_te_used"),
            ("totalSmsNoiMang", "total_sms_noi_mang"),
            ("totalSmsNgoaiMang", "total_sms_ngoai_mang"),
            ("totalSmsQuocTe", "total_sms_quoc_te_used"),
        ]);
        object(alias, &raw_columns, &[])
    } else {
        object(alias, &columns, &[])
    }
}

pub fn usage_for_sim(alias: &str, full: bool) -> String {
    let item = usage("ud", full);
    format!(
        "ARRAY(SELECT {item} FROM monthly_data_usage ud WHERE ud.account_id = {alias}.account_id AND ud.msisdn = {alias}.phone_number ORDER BY ud.month)"
    )
}

pub fn sim_groups(alias: &str, full: bool) -> String {
    let group_value = if full {
        group("g")
    } else {
        object("g", &[("id", "id"), ("name", "name")], &[])
    };
    let item = if full {
        format!(
            "jsonb_build_object('accountId', sg.account_id, 'simId', sg.sim_id, 'groupId', sg.group_id, 'group', {group_value})"
        )
    } else {
        format!("jsonb_build_object('group', {group_value})")
    };
    format!(
        "ARRAY(SELECT {item} FROM sim_groups sg JOIN groups g ON g.account_id = sg.account_id AND g.id = sg.group_id WHERE sg.account_id = {alias}.account_id AND sg.sim_id = {alias}.id ORDER BY g.id)"
    )
}

const SIM_BASIC_FIELDS: &[(&str, &str)] = &[
    ("id", "id"),
    ("phoneNumber", "phone_number"),
    ("imsi", "imsi"),
    ("contractCode", "contract_code"),
    ("productCode", "product_code"),
    ("systemStatus", "system_status"),
    ("vinaphoneStatus", "vinaphone_status"),
    ("status", "status"),
    ("usedMB", "used_mb"),
    ("sogGroupId", "sog_group_id"),
    ("sogGroupName", "sog_group_name"),
    ("sogIsOwner", "sog_is_owner"),
    ("groupName", "group_name"),
];

const SIM_DETAIL_FIELDS: &[(&str, &str)] = &[
    ("masterSimCode", "master_sim_code"),
    ("sogMaGoi", "sog_ma_goi"),
    ("sogMaster", "sog_master"),
    ("simType", "sim_type"),
    ("contractInfo", "contract_info"),
    ("customerName", "customer_name"),
    ("customerCode", "customer_code"),
    ("provinceCode", "province_code"),
    ("simCodeLabel", "sim_code_id"),
];

const SIM_EXTRA_RAW_FIELDS: &[(&str, &str)] = &[
    ("accountId", "account_id"),
    ("internalImsi", "internal_imsi"),
    ("note", "note"),
    ("ratingPlanId", "rating_plan_id"),
    ("ratingPlanName", "rating_plan_name"),
];

const SIM_RAW_DATES: &[(&str, &str)] = &[
    ("firstUsedAt", "first_used_at"),
    ("confirmedAt", "confirmed_at"),
    ("resetDate", "reset_date"),
    ("createdAt", "created_at"),
    ("syncedAt", "synced_at"),
    ("contractDate", "contract_date"),
    ("vinaphoneActivatedAt", "vinaphone_activated_at"),
];

pub fn raw_sim(alias: &str) -> String {
    let columns = [SIM_BASIC_FIELDS, SIM_DETAIL_FIELDS, SIM_EXTRA_RAW_FIELDS].concat();
    object(alias, &columns, SIM_RAW_DATES)
}

pub fn sim_picker(alias: &str) -> String {
    let columns = [
        SIM_BASIC_FIELDS,
        &[
            ("internalImsi", "internal_imsi"),
            ("ratingPlanName", "rating_plan_name"),
            ("note", "note"),
        ],
    ]
    .concat();
    format!(
        "{} || jsonb_build_object('simGroups', {})",
        object(
            alias,
            &columns,
            &[
                ("firstUsedAt", "first_used_at"),
                ("vinaphoneActivatedAt", "vinaphone_activated_at")
            ]
        ),
        sim_groups(alias, false)
    )
}

pub fn sim_sog_member(alias: &str) -> String {
    let base = object(
        alias,
        &[
            ("id", "id"),
            ("phoneNumber", "phone_number"),
            ("imsi", "imsi"),
            ("internalImsi", "internal_imsi"),
            ("note", "note"),
            ("simCodeLabel", "sim_code_id"),
            ("ratingPlanName", "rating_plan_name"),
            ("status", "status"),
            ("usedMB", "used_mb"),
        ],
        &[],
    );
    format!(
        "{base} || jsonb_build_object('simCode', {})",
        sim_code_for_sim(alias)
    )
}

pub fn formatted_sim(alias: &str, include_alerts: bool) -> String {
    let columns = [SIM_BASIC_FIELDS, SIM_DETAIL_FIELDS].concat();
    let base = object(alias, &columns, &[("createdAt", "created_at")]);
    let first_used_at = local_timestamp(&format!("{alias}.first_used_at"));
    let confirmed_at = local_timestamp(&format!("{alias}.confirmed_at"));
    let activated_at = local_timestamp(&format!("{alias}.vinaphone_activated_at"));
    let sim_code = sim_code_for_sim(alias);
    let sim_groups = sim_groups(alias, false);
    let monthly_usage = usage_for_sim(alias, false);
    let alerts = if include_alerts {
        // SIM listings show related configurations using the legacy OR rule. Triggering uses its own scope rule.
        let alert = alert("a", true);
        format!("to_jsonb(ARRAY(SELECT {alert} FROM alert_configs a WHERE a.account_id = {alias}.account_id AND (
            (a.sim_id IS NULL AND a.group_id IS NULL AND a.product_code IS NULL) OR a.sim_id = {alias}.id
            OR a.product_code = {alias}.product_code OR EXISTS (SELECT 1 FROM sim_groups sg
                WHERE sg.account_id = {alias}.account_id AND sg.group_id = a.group_id AND sg.sim_id = {alias}.id))
            ORDER BY a.id))")
    } else {
        "'[]'::jsonb".into()
    };
    format!("{base} || jsonb_build_object('internalImsi', coalesce({alias}.internal_imsi, right(nullif({alias}.imsi, ''), 10)),
        'note', coalesce({alias}.note, ''), 'firstUsedAt', {first_used_at}, 'confirmedAt', {confirmed_at},
        'vinaphoneActivatedAt', {activated_at}, 'simCode', {sim_code}, 'simGroups', {sim_groups},
        'monthlyDataUsages', {monthly_usage}, 'alertConfigs', {alerts})")
}
