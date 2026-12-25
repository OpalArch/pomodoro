use core::fmt;
use std::{
    env,
    path::PathBuf,
    str::{self, FromStr},
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
pub struct PomodoroConfig {
    pub work_duration: Duration,
    pub break_duration: Duration,
}

pub struct Pomodoro {
    config: PomodoroConfig,

    period: Period,

    undiffed_since: Option<Instant>,
    time_remaining: Duration,
}

#[derive(Debug)]
pub struct FromStrParseError;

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

pub const HELP_MESSAGE: &str = "pomodoroctl <command> [options]

- `stop`
- `pause`
- `resume`
- `skip`
- `status`
- `info`
- `help` | `--help` | `-h`
- `add <seconds>`
- `sub <seconds>`
";

const RESUME_CMD: &str = "resume";
const PAUSE_CMD: &str = "pause";
const STOP_CMD: &str = "stop";
const SKIP_CMD: &str = "skip";
const STATUS_CMD: &str = "status";
const INFO_CMD: &str = "info";
const ADD_CMD: &str = "add";
const SUBTRACT_CMD: &str = "sub";

const RESPONSE_OK: &str = "OK";
const RESPONSE_ERR: &str = "ERR";

pub enum Response {
    Ok,
    Error,
}

impl fmt::Display for Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Response::Ok => RESPONSE_OK,
            Response::Error => RESPONSE_ERR,
        })
    }
}

impl FromStr for Response {
    type Err = FromStrParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            RESPONSE_OK => Ok(Response::Ok),
            RESPONSE_ERR => Ok(Response::Error),
            _ => Err(FromStrParseError),
        }
    }
}

pub enum Command {
    Resume,
    Pause,
    Skip,
    Status,
    Info,
    Stop,
    Add(Duration),
    Subtract(Duration),
}

impl Command {
    pub fn to_str(&self) -> String {
        match self {
            Command::Resume => RESUME_CMD.to_string(),
            Command::Pause => PAUSE_CMD.to_string(),
            Command::Skip => SKIP_CMD.to_string(),
            Command::Status => STATUS_CMD.to_string(),
            Command::Info => INFO_CMD.to_string(),
            Command::Stop => STOP_CMD.to_string(),
            Command::Add(dur) => format!("{} {}", ADD_CMD, dur.as_secs()),
            Command::Subtract(dur) => format!("{} {}", SUBTRACT_CMD, dur.as_secs()),
        }
    }

    pub fn from_str(cmd: &str) -> Result<Self, ()> {
        match cmd {
            RESUME_CMD => Ok(Command::Resume),
            PAUSE_CMD => Ok(Command::Pause),
            STOP_CMD => Ok(Command::Stop),
            SKIP_CMD => Ok(Command::Skip),
            INFO_CMD => Ok(Command::Info),
            STATUS_CMD => Ok(Command::Status),
            _ if cmd.starts_with(ADD_CMD) => Ok(Command::Add(Command::duration_parser(cmd)?)),
            _ if cmd.starts_with(SUBTRACT_CMD) => {
                Ok(Command::Subtract(Command::duration_parser(cmd)?))
            }
            _ => Err(()),
        }
    }

    fn duration_parser(cmd: &str) -> Result<Duration, ()> {
        let args: Vec<&str> = cmd.split_whitespace().collect();
        let dur = args.get(1).ok_or(())?;
        let secs: u64 = dur.trim().parse().map_err(|_| ())?;
        Ok(Duration::from_secs(secs))
    }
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
        if self.undiffed_since.is_none() {
            self.undiffed_since = Some(Instant::now());
            return true;
        }
        false
    }

    pub fn pause(&mut self) -> bool {
        if self.undiffed_since.is_some() {
            self.update_time_remaining();
            self.undiffed_since = None;
            return true;
        }
        false
    }

    pub fn skip(&mut self) {
        self.finish_period();
    }

    pub fn time_left(&mut self) -> (Period, Duration, bool) {
        self.update_time_remaining();
        (
            self.period,
            self.time_remaining,
            self.undiffed_since.is_some(),
        )
    }

    pub fn config(&self) -> PomodoroConfig {
        self.config
    }

    pub fn add(&mut self, time: Duration) {
        self.time_remaining = self.time_remaining.saturating_add(time);
    }

    pub fn subtract(&mut self, time: Duration) -> bool {
        let remaining = self.time_remaining.saturating_sub(time);
        if remaining.is_zero() {
            self.finish_period();
            return false;
        }
        true
    }

    fn update_time_remaining(&mut self) {
        let Some(undiffed_since) = self.undiffed_since else {
            return;
        };

        self.time_remaining = self.time_remaining.saturating_sub(undiffed_since.elapsed());
        self.undiffed_since = Some(Instant::now());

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

pub fn get_socket_path() -> PathBuf {
    const SOCKET_NAME: &str = "pomodorod.sock";
    const RUN_PATH: &str = "XDG_RUNTIME_DIR";
    const TMP_PATH: &str = "/tmp";
    let socket_dir = match env::var_os(RUN_PATH) {
        Some(run_dir) => PathBuf::from(run_dir),
        None => PathBuf::from(TMP_PATH),
    };
    let socket_path = socket_dir.join(SOCKET_NAME);
    socket_path
}
