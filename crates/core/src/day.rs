use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, NaiveDate, TimeDelta, TimeZone};

pub const DAY_START_HOUR: i64 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EditionDay(NaiveDate);

impl EditionDay {
    pub fn of<Tz: TimeZone>(moment: &DateTime<Tz>) -> Self {
        Self((moment.naive_local() - TimeDelta::hours(DAY_START_HOUR)).date())
    }
}

impl fmt::Display for EditionDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for EditionDay {
    type Err = chrono::ParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}
