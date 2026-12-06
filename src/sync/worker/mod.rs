mod persist;
mod provider;

use super::{
    coordinator::{Advance, Failure, Policy, Session},
    model::{Job, Mode, StepId, Target, TargetKind, bytes_to_mb, digits, valid_mb},
};
use futures_util::stream::{self, StreamExt};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    time::Duration,
};
use tokio::time::sleep;
use uuid::Uuid;

#[derive(Clone)]
struct Sog {
    id: String,
    name: Option<String>,
    package: Option<String>,
    parent: Option<String>,
}

#[derive(Clone)]
struct SavedSim {
    id: Uuid,
    stored_phone: String,
    provider_phone: String,
    sog: Option<Sog>,
    master_code: Option<String>,
}

#[derive(Default)]
pub(super) struct Worker {
    sims: BTreeMap<String, SavedSim>,
    groups: BTreeMap<String, String>,
    resolved: HashMap<String, String>,
}

impl Worker {
    pub(super) async fn step(&mut self, session: &Session, id: StepId) {
        match id {
            StepId::RatingPlans | StepId::GroupSims => self.catalog(session, id).await,
            StepId::Sims => self.sims(session).await,
            StepId::Members => self.members(session).await,
            StepId::MasterUsage => self.master_usage(session).await,
            StepId::SimUsage => self.sim_usage(session).await,
            StepId::Finalize => self.finalize(session).await,
        }
    }

    async fn catalog(&self, session: &Session, step: StepId) {
        let (size, kind, key_field) = if step == StepId::RatingPlans {
            ("1000", "ratingPlan", "code")
        } else {
            ("20", "groupSim", "groupKey")
        };
        let operation = format!("fetch-{}", step.name());
        let persist = format!("persist-{}", step.name());
        let mut pages = provider::Pages::new(
            step,
            &operation,
            "/sim-mgmt/dropdown",
            vec![
                ("size", size.into()),
                ("type", kind.into()),
                ("sort", "name,asc".into()),
            ],
        );
        while let Some(page) = pages.next(session).await {
            set_total(session, step, page.total).await;
            for (index, item) in page.items.iter().enumerate() {
                let fields = integer(&item["id"])
                    .filter(|id| *id >= 0)
                    .zip(item["name"].as_str())
                    .zip(item[key_field].as_str());
                let Some(((id, name), key)) = fields else {
                    let target = Target::new(
                        TargetKind::Step,
                        format!("{}:{}:{index}", step.name(), page.index),
                    );
                    session
                        .issue(
                            step,
                            "validate-catalog",
                            target,
                            "DATA_MISSING",
                            "Bản ghi danh mục thiếu định danh hoặc thông tin bắt buộc.",
                        )
                        .await;
                    advance_commit(session, step, false).await;
                    continue;
                };
                let mut target = Target::new(TargetKind::Step, format!("{}:{id}", step.name()));
                target.endpoint = Some(step.name().into());
                let saved = session
                    .attempt(step, &persist, target, Policy::DB, || {
                        persist::catalog(session, step, id, name, key)
                    })
                    .await
                    .is_some();
                advance_commit(session, step, saved).await;
            }
        }
    }

    fn identifiers(&self, session: &Session) -> Option<Vec<String>> {
        match session.scope.mode {
            Mode::All => return None,
            Mode::Selected => return Some(session.scope.identifiers.clone()),
            Mode::Retry => {}
        }
        // Monthly and finalization replays can require fresh SIM metadata from the original scope.
        if session.replay.iter().any(|step| {
            matches!(
                step,
                StepId::Sims
                    | StepId::Members
                    | StepId::MasterUsage
                    | StepId::SimUsage
                    | StepId::Finalize
            )
        }) {
            return (!session.scope.identifiers.is_empty())
                .then(|| session.scope.identifiers.clone());
        }
        let mut seen = HashSet::new();
        let mut found = Vec::new();
        for entry in &session.targets {
            let target = &entry.target;
            if matches!(target.kind, TargetKind::Sim | TargetKind::Identifier) {
                if matches!(
                    target.endpoint.as_deref(),
                    Some("ratingPlans" | "groupSims")
                ) {
                    continue;
                }
                if target.msisdns.is_empty()
                    && target.identifiers.is_empty()
                    && digits(&target.key, 10, 15)
                    && seen.insert(target.key.clone())
                {
                    found.push(target.key.clone());
                }
                for phone in &target.msisdns {
                    if seen.insert(phone.clone()) {
                        found.push(phone.clone());
                    }
                }
            }
            if target.kind != TargetKind::Group {
                for identifier in &target.identifiers {
                    if seen.insert(identifier.clone()) {
                        found.push(identifier.clone());
                    }
                }
            }
        }
        Some(found)
    }

    async fn sims(&mut self, session: &Session) {
        let identifiers = self.identifiers(session);
        match &identifiers {
            None => {
                let mut pages = quick_search("");
                while let Some(page) = pages.next(session).await {
                    set_total(session, StepId::Sims, page.total).await;
                    self.save_sims(session, page.items).await;
                }
            }
            Some(identifiers) => {
                for identifier in identifiers {
                    self.search_sim(session, identifier).await;
                    if !session.provider_available() {
                        break;
                    }
                }
            }
        }
        if session.jobs.contains(&Job::MonthlyUsage)
            && identifiers.is_some()
            && session.provider_available()
        {
            let parents: BTreeSet<_> = self
                .sims
                .values()
                .filter_map(|sim| sim.sog.as_ref()?.parent.clone())
                .collect();
            let mut added = 0;
            for parent in parents {
                if !self.sims.contains_key(&parent) {
                    let before = self.sims.len();
                    self.search_sim(session, &parent).await;
                    if self.sims.len() > before {
                        added += 1;
                    }
                    if !session.provider_available() {
                        break;
                    }
                }
            }
            if added > 0 {
                session
                    .advance(
                        StepId::Sims,
                        Advance {
                            progress: Some(format!(
                                "Đã bổ sung {added} SIM chủ làm ngữ cảnh dung lượng tháng."
                            )),
                            ..Advance::default()
                        },
                    )
                    .await;
            }
        }
    }

    async fn search_sim(&mut self, session: &Session, identifier: &str) {
        let step = StepId::Sims;
        let target = Target::new(TargetKind::Identifier, identifier);
        let mut search = identifier.to_owned();
        if !identifier.starts_with('0') && !identifier.starts_with("84") && identifier.len() < 15 {
            let local = session
                .attempt(
                    step,
                    "resolve-identifier",
                    target.clone(),
                    Policy::DB,
                    || async {
                        Ok(sqlx::query_scalar::<_, String>(
                    "SELECT phone_number FROM sims WHERE account_id=$1 AND internal_imsi=$2 LIMIT 2"
                )
                .bind(session.account)
                .bind(identifier)
                .fetch_all(&session.app.db)
                .await?)
                    },
                )
                .await;
            let Some(local) = local else { return };
            if local.len() != 1 {
                session
                    .issue(
                        step,
                        "resolve-identifier",
                        target,
                        "IDENTIFIER_AMBIGUOUS",
                        "IMSI nội bộ phải khớp duy nhất một SIM trong tài khoản.",
                    )
                    .await;
                return;
            }
            search = local[0].clone();
        }
        let imsi = digits(&search, 15, 15);
        if !imsi {
            search = api_phone(&Value::String(search));
        }

        let mut matches: BTreeMap<String, Value> = BTreeMap::new();
        let mut pages = quick_search(&search).identifier(identifier);
        while let Some(page) = pages.next(session).await {
            let mut phones = Vec::new();
            for item in page.items {
                let phone = api_phone(&item["msisdn"]);
                let exact = if imsi {
                    scalar(&item["imsi"]).as_deref() == Some(search.as_str())
                } else {
                    phone == search
                };
                if exact {
                    if imsi {
                        matches.insert(phone, item);
                    } else {
                        matches.insert(phone, Value::Null);
                        phones.push(item);
                    }
                }
            }
            if !imsi {
                self.save_sims(session, phones).await;
            }
        }

        if matches.is_empty() {
            if session.provider_available() && session.month_current() {
                session
                    .issue(
                        step,
                        "resolve-identifier",
                        target,
                        "NOT_FOUND",
                        "Không tìm thấy SIM khớp chính xác trong tài khoản Vinaphone.",
                    )
                    .await;
            }
        } else if matches.len() == 1 {
            let (phone, item) = matches.into_iter().next().unwrap();
            if imsi {
                self.save_sims(session, vec![item]).await;
            }
            self.resolved.insert(identifier.into(), phone);
        } else if imsi {
            session
                .issue(
                    step,
                    "resolve-identifier",
                    target,
                    "IDENTIFIER_AMBIGUOUS",
                    "IMSI khớp nhiều SIM; không mở rộng phạm vi đồng bộ.",
                )
                .await;
        }
    }

    async fn save_sims(&mut self, session: &Session, items: Vec<Value>) {
        let step = StepId::Sims;
        let mut distinct: Vec<(String, i32, Value)> = Vec::new();
        let mut slots = HashMap::new();
        for (index, item) in items.into_iter().enumerate() {
            let phone = api_phone(&item["msisdn"]);
            let Some(status) = integer(&item["status"]).filter(|_| valid_phone(&phone)) else {
                session
                    .issue(
                        step,
                        "validate-sim",
                        Target::new(TargetKind::Step, format!("sims:{index}")),
                        "DATA_MISSING",
                        "Bản ghi SIM thiếu định danh hoặc trạng thái hợp lệ.",
                    )
                    .await;
                advance_commit(session, step, false).await;
                continue;
            };
            if self.sims.contains_key(&phone) {
                continue;
            }
            if let Some(slot) = slots.get(&phone).copied() {
                distinct[slot] = (phone, status, item);
            } else {
                slots.insert(phone.clone(), distinct.len());
                distinct.push((phone, status, item));
            }
        }

        let missing: Vec<_> = distinct
            .iter()
            .filter(|(_, _, item)| bytes_to_mb(&item["usagedData"]).is_none())
            .map(|(phone, _, _)| phone.clone())
            .collect();
        let mut fallback = HashMap::new();
        for batch in missing.chunks(200) {
            if !session.provider_available() {
                break;
            }
            let body = phone_body(batch);
            let response = provider::request(
                session,
                step,
                "get-data-used",
                batch_target(batch),
                "/sim-mgmt/get-data-used",
                provider::RequestData::Json(&body),
                true,
            )
            .await;
            if let Some(rows) = response.as_ref().and_then(Value::as_array) {
                let phones: HashSet<_> = batch.iter().map(String::as_str).collect();
                for row in rows {
                    let phone = api_phone(&row["msisdn"]);
                    if let Some(used) =
                        bytes_to_mb(&row["usedData"]).filter(|_| phones.contains(phone.as_str()))
                    {
                        fallback.insert(phone, used);
                    }
                }
            }
        }

        for (phone, status, item) in distinct {
            let target = Target::sim(&phone);
            session
                .advance(
                    step,
                    Advance {
                        processed: 1,
                        ..Advance::default()
                    },
                )
                .await;
            if !session.ensure_month(step, target.clone(), 1).await {
                continue;
            }
            let used = bytes_to_mb(&item["usagedData"]).or_else(|| fallback.get(&phone).copied());
            let Some(used) = used else {
                session
                    .issue(
                        step,
                        "validate-usage",
                        target,
                        "DATA_MISSING",
                        "Không có dung lượng hợp lệ; giữ nguyên SIM và lịch sử đã lưu.",
                    )
                    .await;
                continue;
            };
            let mut sog = parse_sog(&item["sog"]);
            if sog.is_none() && session.provider_available() {
                let detail = provider::request(
                    session,
                    step,
                    "fetch-sog",
                    target.clone(),
                    &format!("/sim-mgmt/{phone}"),
                    provider::RequestData::Query(&[]),
                    false,
                )
                .await;
                sog = detail.as_ref().and_then(|detail| parse_sog(&detail["sog"]));
            }
            let system_status = status_label(status);
            let saved = session
                .attempt(
                    step,
                    "persist-sim-history",
                    target,
                    Policy::DB.monthly(true),
                    || {
                        persist::sim(
                            session,
                            &item,
                            &phone,
                            &system_status,
                            status,
                            used,
                            sog.as_ref(),
                        )
                    },
                )
                .await;
            if let Some(saved) = saved {
                if let Some(sog) = &sog {
                    self.groups
                        .insert(sog.id.clone(), sog.name.clone().unwrap_or_default());
                }
                self.sims.insert(phone, saved);
                session
                    .advance(
                        step,
                        Advance {
                            saved: 1,
                            ..Advance::default()
                        },
                    )
                    .await;
            }
        }
    }

    async fn members(&self, session: &Session) {
        let step = StepId::Members;
        let mut groups = self.groups.clone();
        if session.scope.mode == Mode::Retry && !session.replay.contains(&step) {
            for entry in &session.targets {
                if entry.step_id == step
                    && let Some(group) = &entry.target.group_id
                {
                    groups.entry(group.clone()).or_default();
                }
            }
        }
        let mut completed_total = 0;
        for (group, plan) in groups {
            let mut processed = 0;
            let mut group_total = 0;
            let mut pages = provider::Pages::new(
                step,
                "memberOfGr",
                "/sim-mgmt/memberOfGr",
                vec![
                    ("size", "500".into()),
                    ("id", group.clone()),
                    ("ratingPlanName", plan),
                ],
            )
            .group(&group);
            while let Some(page) = pages.next(session).await {
                processed += page.items.len();
                group_total = group_total
                    .max(page.total.unwrap_or_default())
                    .max(processed);
                set_total(session, step, Some(completed_total + group_total)).await;
                for (index, item) in page.items.iter().enumerate() {
                    let phone = api_phone(&item["msisdn"]);
                    let mut target = Target::new(TargetKind::Group, format!("{group}:{phone}"));
                    target.group_id = Some(group.clone());
                    if !valid_phone(&phone) {
                        target.key = format!("{group}:{}:{index}", page.index);
                        session
                            .issue(
                                step,
                                "validate-member",
                                target,
                                "DATA_MISSING",
                                "Thành viên nhóm thiếu định danh hợp lệ.",
                            )
                            .await;
                        advance_commit(session, step, false).await;
                        continue;
                    }
                    target.msisdns = vec![phone];
                    let saved = session
                        .attempt(step, "persist-member", target, Policy::DB, || {
                            persist::member(session, &group, item)
                        })
                        .await
                        .is_some();
                    advance_commit(session, step, saved).await;
                }
            }
            completed_total += group_total;
            if !session.provider_available() {
                break;
            }
        }
    }

    fn monthly_allowed(&self, session: &Session, step: StepId, sim: &SavedSim) -> bool {
        if session.scope.mode != Mode::Retry || session.replay.contains(&step) {
            return true;
        }
        let targets = || {
            session
                .targets
                .iter()
                .filter(|entry| entry.step_id.is_monthly())
        };
        let dependencies = || {
            session.targets.iter().filter(|entry| {
                matches!(entry.step_id, StepId::Sims | StepId::Members)
                    && entry.target.kind != TargetKind::Group
            })
        };
        let matches = |target: &Target, sim: &SavedSim| {
            std::iter::once(&target.key)
                .chain(&target.msisdns)
                .chain(&target.identifiers)
                .any(|id| {
                    api_phone(&Value::String(id.to_owned())) == sim.provider_phone
                        || self.resolved.get(id) == Some(&sim.provider_phone)
                })
        };
        if dependencies().any(|entry| {
            let target = &entry.target;
            session.replay.contains(&entry.step_id)
                && (target.kind == TargetKind::Step
                    || (target.kind == TargetKind::Page
                        && target.identifiers.is_empty()
                        && target.msisdns.is_empty()))
        }) {
            return true;
        }
        if step == StepId::SimUsage {
            return targets().any(|entry| {
                (entry.step_id == StepId::SimUsage || entry.code == "SOG_UNVERIFIED")
                    && matches(&entry.target, sim)
            }) || dependencies().any(|entry| matches(&entry.target, sim));
        }
        // A retried member can require its parent's package context for the monthly run.
        targets().any(|entry| entry.step_id == StepId::MasterUsage && matches(&entry.target, sim))
            || dependencies().any(|entry| matches(&entry.target, sim))
            || self.sims.values().any(|child| {
                child.sog.as_ref().and_then(|sog| sog.parent.as_ref()) == Some(&sim.provider_phone)
                    && (session.replay.contains(&StepId::SimUsage)
                        || dependencies().any(|entry| matches(&entry.target, child))
                        || targets().any(|entry| {
                            (entry.step_id == StepId::SimUsage || entry.code == "SOG_UNVERIFIED")
                                && matches(&entry.target, child)
                        }))
            })
    }

    async fn monthly_sims<'a>(&'a self, session: &Session, step: StepId) -> Vec<&'a SavedSim> {
        let mut selected = Vec::new();
        for sim in self
            .sims
            .values()
            .filter(|sim| self.monthly_allowed(session, step, sim))
        {
            if let Some(sog) = &sim.sog {
                if sog.parent.is_none() == (step == StepId::MasterUsage) {
                    selected.push(sim);
                }
            } else if step == StepId::MasterUsage {
                session
                    .issue(
                        step,
                        "validate-sog",
                        Target::sim(&sim.provider_phone),
                        "SOG_UNVERIFIED",
                        "Không xác minh được SOG trong lượt hiện tại; giữ dữ liệu tháng cũ.",
                    )
                    .await;
                session
                    .advance(
                        step,
                        Advance {
                            skipped: 1,
                            ..Advance::default()
                        },
                    )
                    .await;
            }
        }
        selected
    }

    async fn master_usage(&self, session: &Session) {
        let step = StepId::MasterUsage;
        let sims = self.monthly_sims(session, step).await;
        set_total(session, step, Some(sims.len())).await;
        let mut batches = sims.chunks(50).peekable();
        while let Some(batch) = batches.next() {
            let phones: Vec<_> = batch.iter().map(|sim| sim.provider_phone.clone()).collect();
            let body = phone_body(&phones);
            let response = provider::request(
                session,
                step,
                "searchSanLuongThueBao",
                batch_target(&phones),
                "/sim-mgmt/searchSanLuongThueBao",
                provider::RequestData::Json(&body),
                true,
            )
            .await;
            let Some(response) = response else {
                session
                    .advance(
                        step,
                        Advance {
                            processed: batch.len(),
                            ..Advance::default()
                        },
                    )
                    .await;
                if !session.provider_available() || !session.month_current() {
                    break;
                }
                continue;
            };
            let rows: HashMap<_, _> = response
                .as_array()
                .into_iter()
                .flatten()
                .map(|row| (api_phone(&row["msisdn"]), row))
                .collect();
            for sim in batch {
                let row = rows
                    .get(&sim.provider_phone)
                    .copied()
                    .unwrap_or(&Value::Null);
                save_monthly(session, step, sim, &row["dataUsed"], &row["totalData"]).await;
            }
            if batches.peek().is_some() {
                sleep(Duration::from_secs(5)).await;
            }
        }
    }

    async fn sim_usage(&self, session: &Session) {
        let step = StepId::SimUsage;
        let sims = self.monthly_sims(session, step).await;
        set_total(session, step, Some(sims.len())).await;
        let mut batches = sims.chunks(10).peekable();
        while let Some(batch) = batches.next() {
            stream::iter(batch.iter().copied())
                .for_each_concurrent(10, |sim| async move {
                    let response = provider::request(
                        session,
                        step,
                        "detail-plan",
                        Target::sim(&sim.provider_phone),
                        &format!("/sim-mgmt/detail-plan/{}", sim.provider_phone),
                        provider::RequestData::Query(&[]),
                        true,
                    )
                    .await;
                    if let Some(response) = response {
                        save_monthly(
                            session,
                            step,
                            sim,
                            &response["dataUseInMonth"],
                            &response["limitDataUsage"],
                        )
                        .await;
                    } else {
                        session
                            .advance(
                                step,
                                Advance {
                                    processed: 1,
                                    ..Advance::default()
                                },
                            )
                            .await;
                    }
                })
                .await;
            if !session.provider_available() || !session.month_current() {
                break;
            }
            if batches.peek().is_some() {
                sleep(Duration::from_secs(5)).await;
            }
        }
    }

    async fn finalize(&self, session: &Session) {
        let step = StepId::Finalize;
        let sims: Vec<_> = self.sims.values().collect();
        for batch in sims.chunks(100) {
            let ids: Vec<_> = batch.iter().map(|sim| sim.id).collect();
            let phones: Vec<_> = batch.iter().map(|sim| sim.provider_phone.clone()).collect();
            let saved = session
                .attempt(
                    step,
                    "sync-alerts",
                    batch_target(&phones),
                    Policy::DB.count(ids.len()),
                    || async {
                        crate::operations::sync_triggered_alerts_by_sim_ids(
                            &session.app.db,
                            session.account,
                            &ids,
                        )
                        .await
                        .map_err(Failure::api)
                    },
                )
                .await
                .is_some();
            session
                .advance(
                    step,
                    Advance {
                        processed: ids.len(),
                        saved: if saved { ids.len() } else { 0 },
                        ..Advance::default()
                    },
                )
                .await;
        }
        let mut codes: BTreeSet<_> = sims
            .iter()
            .filter_map(|sim| sim.master_code.as_deref())
            .collect();
        for entry in &session.targets {
            if entry.step_id == step
                && entry.operation == "aggregate-master"
                && entry.target.kind == TargetKind::Group
            {
                codes.insert(&entry.target.key);
            }
        }
        for code in codes {
            session
                .attempt(
                    step,
                    "aggregate-master",
                    Target::new(TargetKind::Group, code),
                    Policy::DB,
                    || persist::aggregate(session, code),
                )
                .await;
        }
    }
}

async fn save_monthly(
    session: &Session,
    step: StepId,
    sim: &SavedSim,
    used: &Value,
    quota: &Value,
) {
    let target = Target::sim(&sim.provider_phone);
    session
        .advance(
            step,
            Advance {
                processed: 1,
                ..Advance::default()
            },
        )
        .await;
    if !session.ensure_month(step, target.clone(), 1).await {
        return;
    }
    let (used, endpoint, usage_field, quota_field) = if step == StepId::MasterUsage {
        (
            valid_mb(used),
            "searchSanLuongThueBao",
            "dataUsed",
            "totalData",
        )
    } else {
        (
            bytes_to_mb(used),
            "detail-plan",
            "dataUseInMonth",
            "limitDataUsage",
        )
    };
    let quota = valid_mb(quota).filter(|mb| mb.fract() == 0.0 && *mb <= f64::from(i32::MAX));
    let Some((used, quota)) = used.zip(quota) else {
        let mut missing = Vec::new();
        if used.is_none() {
            missing.push(usage_field);
        }
        if quota.is_none() {
            missing.push(quota_field);
        }
        session.issue(
            step, "validate-monthly", target, "DATA_MISSING",
            format!("API {endpoint} trả về trường thiếu hoặc không hợp lệ: {}; giữ cặp dữ liệu tháng cũ.", missing.join(", ")),
        ).await;
        return;
    };
    let result = session
        .attempt(
            step,
            "persist-monthly",
            target,
            Policy::DB.monthly(true),
            || persist::monthly(session, sim, used, quota as i32),
        )
        .await;
    if result.is_some() {
        session
            .advance(
                step,
                Advance {
                    saved: 1,
                    ..Advance::default()
                },
            )
            .await;
    }
}

async fn advance_commit(session: &Session, step: StepId, saved: bool) {
    session
        .advance(
            step,
            Advance {
                processed: 1,
                saved: usize::from(saved),
                ..Advance::default()
            },
        )
        .await;
}

async fn set_total(session: &Session, step: StepId, total: Option<usize>) {
    if total.is_some() {
        session
            .advance(
                step,
                Advance {
                    total,
                    ..Advance::default()
                },
            )
            .await;
    }
}

fn quick_search(search: &str) -> provider::Pages<'static> {
    provider::Pages::new(
        StepId::Sims,
        "quickSearch",
        "/sim-mgmt/quickSearch",
        vec![
            ("size", "500".into()),
            ("sort", "msisdn,asc".into()),
            ("loggable", "true".into()),
            ("keySearch", search.into()),
        ],
    )
}

fn batch_target(phones: &[String]) -> Target {
    let digest = hex::encode(Sha256::digest(phones.join(",").as_bytes()));
    let mut target = Target::new(TargetKind::Sim, format!("batch:{digest}"));
    target.msisdns = phones.to_vec();
    target
}

fn phone_body(phones: &[String]) -> Value {
    json!(
        phones
            .iter()
            .filter_map(|phone| phone.parse::<u64>().ok())
            .collect::<Vec<_>>()
    )
}

fn scalar(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => {
            let value = number.as_f64()?;
            if !number.is_f64() {
                Some(number.to_string())
            } else if value.fract() == 0.0 && value.abs() <= 9_007_199_254_740_991.0 {
                Some(format!("{value:.0}"))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn integer(value: &Value) -> Option<i32> {
    let value = value.as_f64()?;
    (value.fract() == 0.0 && (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&value))
        .then_some(value as i32)
}

fn api_phone(value: &Value) -> String {
    let Some(text) = scalar(value) else {
        return String::new();
    };
    let text = text.trim();
    if let Some(suffix) = text.strip_prefix('0') {
        format!("84{suffix}")
    } else {
        text.into()
    }
}

fn valid_phone(phone: &str) -> bool {
    phone
        .strip_prefix("84")
        .is_some_and(|suffix| digits(suffix, 8, 12))
}

fn parse_sog(value: &Value) -> Option<Sog> {
    let parsed: Value = serde_json::from_str(value.as_str()?).ok()?;
    let first = parsed.as_array()?.first()?;
    let id = first["id"].as_str().filter(|id| !id.is_empty())?.into();
    let parent = match first.get("msisdn_chu_nhom")? {
        Value::Null => None,
        value => {
            let phone = api_phone(value);
            if !valid_phone(&phone) {
                return None;
            }
            Some(phone)
        }
    };
    Some(Sog {
        id,
        name: first["ten_goi"].as_str().map(str::to_owned),
        package: first["ma_goi"].as_str().map(str::to_owned),
        parent,
    })
}

fn status_label(status: i32) -> String {
    match status {
        2 => "Đang hoạt động".into(),
        3 => "Khoá 1 chiều".into(),
        4 => "Khoá 2 chiều".into(),
        5 => "Đã hủy".into(),
        _ => status.to_string(),
    }
}
