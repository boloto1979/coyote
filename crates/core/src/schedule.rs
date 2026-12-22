use chrono::{DateTime, TimeDelta, TimeZone, Utc};

use crate::day::EditionDay;

const NOTICE_RETRY: TimeDelta = TimeDelta::minutes(1);
const OFFLINE_RETRY: TimeDelta = TimeDelta::minutes(1);
const QUIET_RETRY: TimeDelta = TimeDelta::hours(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckOutcome {
    Offline,
    Completed,
    NoticeFailed,
}

#[derive(Debug, Default)]
pub struct Schedule {
    last: Option<(DateTime<Utc>, EditionDay, CheckOutcome)>,
}

impl Schedule {
    pub fn record<Tz: TimeZone>(&mut self, now: &DateTime<Tz>, outcome: CheckOutcome) {
        self.last = Some((now.to_utc(), EditionDay::of(now), outcome));
    }

    pub fn only_notice_is_missing<Tz: TimeZone>(&self, now: &DateTime<Tz>) -> bool {
        matches!(self.last, Some((_, day, CheckOutcome::NoticeFailed)) if day == EditionDay::of(now))
    }

    pub fn is_due<Tz: TimeZone>(
        &self,
        now: &DateTime<Tz>,
        last_notified: Option<EditionDay>,
    ) -> bool {
        let today = EditionDay::of(now);
        if last_notified == Some(today) {
            return false;
        }
        match self.last {
            None => true,
            Some((_, day, _)) if day != today => true,
            Some((at, _, CheckOutcome::NoticeFailed)) => now.to_utc() - at >= NOTICE_RETRY,
            Some((at, _, CheckOutcome::Offline)) => now.to_utc() - at >= OFFLINE_RETRY,
            Some((at, _, CheckOutcome::Completed)) => now.to_utc() - at >= QUIET_RETRY,
        }
    }
}
