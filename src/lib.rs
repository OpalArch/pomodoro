use core::fmt;
use std::{
    str::{self, FromStr},
    time::{Duration, SystemTime},
};

use protocol::FromStrParseError;

pub mod protocol;

pub struct Pomodoro {
    config: PomodoroConfig,

    period: Period,

    undiffed_since: Option<SystemTime>,
    time_remaining: Duration,
}

impl Pomodoro {
    pub fn new(config: PomodoroConfig) -> Self {
        let time_remaining = config.work_duration;
        Self {
            config,

            period: Period::Work,

            undiffed_since: None,
            time_remaining,
        }
    }

    pub fn resume(&mut self) -> bool {
        if !self.is_running() {
            self.undiffed_since = Some(SystemTime::now());
            return true;
        }
        false
    }

    pub fn pause(&mut self) -> bool {
        if self.is_running() {
            self.update_time_remaining();
            self.undiffed_since = None;
            return true;
        }
        false
    }

    pub fn skip(&mut self) {
        self.finish_period();
    }

    pub fn period(&self) -> Period {
        self.period
    }

    pub fn time_left(&mut self) -> (Period, Duration, bool) {
        self.update_time_remaining();
        (self.period, self.time_remaining, self.is_running())
    }

    pub fn config(&self) -> PomodoroConfig {
        self.config
    }

    pub fn add(&mut self, time: Duration) {
        self.time_remaining = self.time_remaining.saturating_add(time);
    }

    pub fn subtract(&mut self, time: Duration) {
        self.time_remaining = self.time_remaining.saturating_sub(time);
        self.update_time_remaining();
    }

    pub fn is_running(&self) -> bool {
        self.undiffed_since.is_some()
    }

    fn update_time_remaining(&mut self) {
        let Some(undiffed_since) = self.undiffed_since else {
            return;
        };

        let Ok(elapsed) = undiffed_since.elapsed() else {
            self.undiffed_since = Some(SystemTime::now());
            return;
        };

        self.time_remaining = self.time_remaining.saturating_sub(elapsed);
        self.undiffed_since = Some(SystemTime::now());

        if self.time_remaining.is_zero() {
            self.finish_period();
        }
    }

    fn finish_period(&mut self) {
        (self.period, self.time_remaining) = match self.period {
            Period::Work => (Period::Break, self.config.break_duration),
            Period::Break => (Period::Work, self.config.work_duration),
        };
        self.undiffed_since = None;
    }
}

#[derive(Clone, Copy)]
pub struct PomodoroConfig {
    pub work_duration: Duration,
    pub break_duration: Duration,
}

#[derive(Clone, Copy)]
pub enum Period {
    Work,
    Break,
}

const WORK_STR: &str = "Work";
const BREAK_STR: &str = "Break";

impl fmt::Display for Period {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Period::Work => WORK_STR,
            Period::Break => BREAK_STR,
        })
    }
}

impl FromStr for Period {
    type Err = FromStrParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            WORK_STR => Ok(Period::Work),
            BREAK_STR => Ok(Period::Break),
            _ => Err(FromStrParseError),
        }
    }
}
