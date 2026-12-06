use super::super::{
    coordinator::{Failure, Session},
    model::StepId,
};
use super::{SavedSim, Sog, api_phone, integer, scalar};
use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

pub(super) async fn catalog(
    session: &Session,
    step: StepId,
    id: i32,
    name: &str,
    key: &str,
) -> Result<(), Failure> {
    let statement = match step {
        StepId::RatingPlans => {
            "INSERT INTO rating_plans (id, account_id, rating_plan_id, name, code, synced_at)
             VALUES ($1,$2,$3,$4,$5,(now() AT TIME ZONE 'UTC'))
             ON CONFLICT (account_id,rating_plan_id)
             DO UPDATE SET name=EXCLUDED.name, code=EXCLUDED.code, synced_at=EXCLUDED.synced_at"
        }
        _ => {
            r#"INSERT INTO "GroupSim" (id, account_id, group_id, name, group_key)
               VALUES ($1,$2,$3,$4,$5)
               ON CONFLICT (account_id,group_id)
               DO UPDATE SET name=EXCLUDED.name, group_key=EXCLUDED.group_key"#
        }
    };
    sqlx::query(statement)
        .bind(Uuid::new_v4())
        .bind(session.account)
        .bind(id)
        .bind(name)
        .bind(key)
        .execute(&session.app.db)
        .await?;
    Ok(())
}

pub(super) async fn sim(
    session: &Session,
    item: &Value,
    phone: &str,
    system_status: &str,
    vinaphone_status: i32,
    used: f64,
    sog: Option<&Sog>,
) -> Result<SavedSim, Failure> {
    check_month(session)?;
    let mut tx = session.app.db.begin().await?;
    let legacy = phone
        .strip_prefix("84")
        .map(|suffix| format!("0{suffix}"))
        .unwrap_or_else(|| phone.into());
    let stored_phone: String = sqlx::query_scalar(
        "SELECT phone_number FROM sims WHERE account_id=$1 AND phone_number IN ($2,$3)
         ORDER BY (phone_number=$2) DESC LIMIT 1",
    )
    .bind(session.account)
    .bind(phone)
    .bind(legacy)
    .fetch_optional(&mut *tx)
    .await?
    .unwrap_or_else(|| phone.into());
    let activated = provider_date(&item["activatedDate"]);
    let contract_date = provider_date(&item["contractDate"]).map(|at| at.date());
    let created = activated.unwrap_or_else(|| Utc::now().naive_utc()).date();
    let status = if used > 0.0 { 2_i32 } else { 1 };
    let rating_plan = integer(&item["ratingPlanId"]);
    let product = item["ratingPlanName"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| {
            rating_plan
                .map(|id| id.to_string())
                .unwrap_or_else(|| "unknown".into())
        });
    let imsi = scalar(&item["imsi"]);
    let contract = item["contractCode"].as_str();
    let sim_type = integer(&item["simType"]);

    // Preserve manual fields and the UUID of an existing zero-prefix SIM. Only NEW SIMs become ACTIVE.
    let row = sqlx::query(
        "INSERT INTO sims
           (id,account_id,phone_number,product_code,system_status,vinaphone_status,
            used_mb,status,first_used_at,created_at,synced_at,imsi,contract_code,sim_type,
            contract_date,vinaphone_activated_at,customer_name,customer_code,contract_info,
            province_code,rating_plan_id,rating_plan_name,group_name,
            sog_group_id,sog_group_name,sog_ma_goi,sog_is_owner,sog_master)
         VALUES
           ($1,$2,$3,$4,$5,$6,$7,$8,CASE WHEN $8=2 THEN (now() AT TIME ZONE 'UTC') ELSE NULL END,$9,(now() AT TIME ZONE 'UTC'),$10,$11,
            COALESCE($12,0),$13,$14,$15->>'customerName',$15->>'customerCode',$15->>'contractInfo',
            $15->>'provinceCode',$16,$15->>'ratingPlanName',$15->>'groupName',$17,$18,$19,$20,$21)
         ON CONFLICT (account_id,phone_number)
         DO UPDATE SET
           system_status=EXCLUDED.system_status, vinaphone_status=EXCLUDED.vinaphone_status,
           used_mb=EXCLUDED.used_mb, synced_at=EXCLUDED.synced_at,
           status=CASE WHEN sims.status=1 AND EXCLUDED.used_mb>0 THEN 2 ELSE sims.status END,
           first_used_at=CASE WHEN sims.status=1 AND EXCLUDED.used_mb>0 THEN (now() AT TIME ZONE 'UTC') ELSE sims.first_used_at END,
           imsi=COALESCE(EXCLUDED.imsi,sims.imsi),
           contract_code=COALESCE(EXCLUDED.contract_code,sims.contract_code),
           sim_type=COALESCE($12,sims.sim_type),
           contract_date=EXCLUDED.contract_date, vinaphone_activated_at=EXCLUDED.vinaphone_activated_at,
           customer_name=CASE WHEN $15 ? 'customerName' THEN EXCLUDED.customer_name ELSE sims.customer_name END,
           customer_code=CASE WHEN $15 ? 'customerCode' THEN EXCLUDED.customer_code ELSE sims.customer_code END,
           contract_info=CASE WHEN $15 ? 'contractInfo' THEN EXCLUDED.contract_info ELSE sims.contract_info END,
           province_code=CASE WHEN $15 ? 'provinceCode' THEN EXCLUDED.province_code ELSE sims.province_code END,
           rating_plan_id=CASE WHEN $15 ? 'ratingPlanId' THEN EXCLUDED.rating_plan_id ELSE sims.rating_plan_id END,
           rating_plan_name=CASE WHEN $15 ? 'ratingPlanName' THEN EXCLUDED.rating_plan_name ELSE sims.rating_plan_name END,
           group_name=CASE WHEN $15 ? 'groupName' THEN EXCLUDED.group_name ELSE sims.group_name END,
           sog_group_id=COALESCE(EXCLUDED.sog_group_id,sims.sog_group_id),
           sog_group_name=CASE WHEN $17 IS NOT NULL THEN EXCLUDED.sog_group_name ELSE sims.sog_group_name END,
           sog_ma_goi=CASE WHEN $17 IS NOT NULL THEN EXCLUDED.sog_ma_goi ELSE sims.sog_ma_goi END,
           sog_is_owner=COALESCE(EXCLUDED.sog_is_owner,sims.sog_is_owner),
           sog_master=CASE WHEN $17 IS NOT NULL THEN EXCLUDED.sog_master ELSE sims.sog_master END
         RETURNING id, phone_number, master_sim_code",
    )
    .bind(Uuid::new_v4())
    .bind(session.account)
    .bind(&stored_phone)
    .bind(product)
    .bind(system_status)
    .bind(vinaphone_status)
    .bind(used)
    .bind(status)
    .bind(created)
    .bind(imsi)
    .bind(contract)
    .bind(sim_type)
    .bind(contract_date)
    .bind(activated)
    .bind(json!(item))
    .bind(rating_plan)
    .bind(sog.map(|sog| &sog.id))
    .bind(sog.and_then(|sog| sog.name.as_deref()))
    .bind(sog.and_then(|sog| sog.package.as_deref()))
    .bind(sog.map(|sog| sog.parent.is_none()))
    .bind(sog.and_then(|sog| sog.parent.as_deref()))
    .fetch_one(&mut *tx)
    .await?;
    let id: Uuid = row.try_get("id")?;
    sqlx::query(
        "INSERT INTO usage_history (id,account_id,sim_id,month,used_mb)
         VALUES ($1,$2,$3,$4,$5)
         ON CONFLICT (account_id,sim_id,month) DO UPDATE SET used_mb=EXCLUDED.used_mb",
    )
    .bind(Uuid::new_v4())
    .bind(session.account)
    .bind(id)
    .bind(&session.month)
    .bind(used)
    .execute(&mut *tx)
    .await?;
    // A month rollover rolls back the SIM update together with its usage history.
    check_month(session)?;
    tx.commit().await?;
    Ok(SavedSim {
        id,
        stored_phone: row.try_get("phone_number")?,
        provider_phone: phone.into(),
        sog: sog.cloned(),
        master_code: row.try_get("master_sim_code")?,
    })
}

pub(super) async fn member(session: &Session, group: &str, item: &Value) -> Result<(), Failure> {
    sqlx::query(
        "INSERT INTO sim_group_members (id,account_id,group_id,msisdn,rating_plan_name,status,synced_at)
         VALUES ($1,$2,$3,$4,$5,$6,(now() AT TIME ZONE 'UTC'))
         ON CONFLICT (account_id,group_id,msisdn)
         DO UPDATE SET rating_plan_name=EXCLUDED.rating_plan_name,
                       status=EXCLUDED.status, synced_at=EXCLUDED.synced_at",
    )
    .bind(Uuid::new_v4())
    .bind(session.account)
    .bind(group)
    .bind(api_phone(&item["msisdn"]))
    .bind(item["ratingPlanName"].as_str())
    .bind(integer(&item["status"]))
    .execute(&session.app.db)
    .await?;
    Ok(())
}

pub(super) async fn monthly(
    session: &Session,
    sim: &SavedSim,
    used: f64,
    quota: i32,
) -> Result<(), Failure> {
    check_month(session)?;
    let mut tx = session.app.db.begin().await?;
    sqlx::query(
        "INSERT INTO monthly_data_usage (id,account_id,msisdn,month,data_used_mb,total_data)
         VALUES ($1,$2,$3,$4,$5,$6)
         ON CONFLICT (account_id,msisdn,month)
         DO UPDATE SET data_used_mb=EXCLUDED.data_used_mb, total_data=EXCLUDED.total_data",
    )
    .bind(Uuid::new_v4())
    .bind(session.account)
    .bind(&sim.stored_phone)
    .bind(&session.month)
    .bind(used)
    .bind(quota)
    .execute(&mut *tx)
    .await?;
    check_month(session)?;
    tx.commit().await?;
    Ok(())
}

pub(super) async fn aggregate(session: &Session, master_code: &str) -> Result<(), Failure> {
    sqlx::query(
        "UPDATE master_sims AS master
         SET used_mb=(SELECT COALESCE(SUM(sim.used_mb),0) FROM sims AS sim
                      WHERE sim.account_id=$1 AND sim.master_sim_code=$2), synced_at=(now() AT TIME ZONE 'UTC')
         WHERE master.account_id=$1 AND master.code=$2",
    )
    .bind(session.account)
    .bind(master_code)
    .execute(&session.app.db)
    .await?;
    Ok(())
}

fn check_month(session: &Session) -> Result<(), Failure> {
    if session.month_current() {
        Ok(())
    } else {
        Err(Failure::month_changed())
    }
}

fn provider_date(value: &Value) -> Option<NaiveDateTime> {
    let value = value.as_str()?;
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|at| at.naive_utc())
        .or_else(|| value.parse::<NaiveDateTime>().ok())
        .or_else(|| {
            NaiveDate::parse_from_str(value, "%Y-%m-%d")
                .ok()?
                .and_hms_opt(0, 0, 0)
        })
}
