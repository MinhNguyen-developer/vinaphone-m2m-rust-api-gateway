use anyhow::{Context, Result, ensure};
use chrono::{DateTime, TimeZone};
use cron::{Schedule as CronSchedule, TimeUnitSpec};

pub struct Schedule {
    primary: CronSchedule,
    alternate: Option<CronSchedule>,
}

impl Schedule {
    pub fn next_after<Tz: TimeZone>(&self, now: &DateTime<Tz>) -> Option<DateTime<Tz>> {
        let primary = self.primary.after(now).next();
        let alternate = self
            .alternate
            .as_ref()
            .and_then(|schedule| schedule.after(now).next());
        primary.into_iter().chain(alternate).min()
    }
}

pub fn parse(expression: &str) -> Result<Schedule> {
    let expression = match expression.trim() {
        "@yearly" => "0 0 0 1 1 *",
        "@monthly" => "0 0 0 1 * *",
        "@weekly" => "0 0 0 * * 0",
        "@daily" => "0 0 0 * * *",
        "@hourly" => "0 0 * * * *",
        "@minutely" => "0 * * * * *",
        "@secondly" => "* * * * * *",
        "@weekdays" => "0 0 0 * * 1-5",
        "@weekends" => "0 0 0 * * 0,6",
        expression => expression,
    };
    let mut fields: Vec<_> = expression.split_whitespace().map(str::to_owned).collect();
    if fields.len() == 5 {
        fields.insert(0, "0".to_owned());
    }
    ensure!(
        fields.len() == 6,
        "Cron expects five fields, with optional seconds"
    );

    // Nest names Sunday 0 or 7. The Rust cron crate numbers Sunday as 1.
    fields[5] = weekday_field(&fields[5])?;
    let parsed: CronSchedule = fields.join(" ").parse().context("Invalid cron schedule")?;
    if parsed.days_of_month().count() == 31 || parsed.days_of_week().count() == 7 {
        return Ok(Schedule {
            primary: parsed,
            alternate: None,
        });
    }

    // Nest's cron library fires when either restricted day field matches.
    let weekday = std::mem::replace(&mut fields[5], "*".to_owned());
    let primary = fields
        .join(" ")
        .parse()
        .context("Invalid cron day of month")?;
    fields[3] = "*".to_owned();
    fields[5] = weekday;
    let alternate = fields.join(" ").parse().context("Invalid cron weekday")?;
    Ok(Schedule {
        primary,
        alternate: Some(alternate),
    })
}

fn weekday_field(field: &str) -> Result<String> {
    let mut selected = [false; 7];
    for item in field.split(',') {
        let (range, step) = match item.split_once('/') {
            Some((range, step)) => (
                range,
                step.parse::<usize>().context("Invalid weekday step")?,
            ),
            None => (item, 1),
        };
        ensure!(step > 0, "Weekday step must be positive");
        let (start, end) = if range == "*" {
            (0, 6)
        } else if let Some((start, end)) = range.split_once('-') {
            (weekday(start)?, weekday(end)?)
        } else {
            let start = weekday(range)?;
            (start, if item.contains('/') { 6 } else { start })
        };
        ensure!(start <= end, "Invalid weekday range");
        for day in (start..=end).step_by(step) {
            selected[day % 7] = true;
        }
    }
    Ok(selected
        .iter()
        .enumerate()
        .filter(|(_, yes)| **yes)
        .map(|(day, _)| (day + 1).to_string())
        .collect::<Vec<_>>()
        .join(","))
}

fn weekday(value: &str) -> Result<usize> {
    let day = match value.to_ascii_lowercase().as_str() {
        "sun" => 0,
        "mon" => 1,
        "tue" => 2,
        "wed" => 3,
        "thu" => 4,
        "fri" => 5,
        "sat" => 6,
        _ => value.parse().context("Invalid weekday")?,
    };
    ensure!(day <= 7, "Invalid weekday");
    Ok(day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};

    #[test]
    fn nest_weekdays_exclude_sunday_and_keep_saturday() {
        let schedule = parse("0 18 * * 1-6").unwrap();
        let saturday = Utc.with_ymd_and_hms(2026, 12, 5, 0, 0, 0).unwrap();
        let selected = schedule.next_after(&saturday).unwrap();
        assert_eq!(
            selected,
            Utc.with_ymd_and_hms(2026, 12, 5, 18, 0, 0).unwrap()
        );
        assert_eq!(
            schedule.next_after(&selected),
            Utc.with_ymd_and_hms(2026, 12, 7, 18, 0, 0).single()
        );
        assert_eq!(weekday_field("0,7,SUN").unwrap(), "1");
    }

    #[test]
    fn matches_either_day_when_both_fields_are_restricted() {
        let start = Utc.with_ymd_and_hms(2026, 12, 5, 18, 0, 0).unwrap();
        let schedule = parse("0 18 6 * 1").unwrap();
        let december_sixth = schedule.next_after(&start).unwrap();
        assert_eq!(
            december_sixth,
            Utc.with_ymd_and_hms(2026, 12, 6, 18, 0, 0).unwrap()
        );
        assert_eq!(
            schedule.next_after(&december_sixth),
            Utc.with_ymd_and_hms(2026, 12, 7, 18, 0, 0).single()
        );
        let sunday = parse("@weekly").unwrap().next_after(&start);
        assert_eq!(sunday, Utc.with_ymd_and_hms(2026, 12, 6, 0, 0, 0).single());
    }
}
