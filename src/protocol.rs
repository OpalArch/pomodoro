use core::fmt;
use std::{env, path::PathBuf, process, str::FromStr, time::Duration};

use crate::{Period, PomodoroConfig};

pub const HELP_MESSAGE: &str =
"
Usage: pomodoroctl <command> [options]

Commands:
    start <work duration> <break duration>              start timer with given values (default: work - 25m, break - 5m)
    stop                                                terminate daemon
    init <work duration> <break duration>               initialize timer without starting (default: same as `start`'s)
    status                                              get time remaining
    info                                                get timer info
    resume                                              resume timer
    pause                                               pause timer
    toggle                                              resume timer if paused, pause timer if running
    skip                                                skip current period
    add <duration>                                      add duration to timer
    sub|subtract <duration>                             subtract duration from timer
    help|--help|-h                                      show this message

Options:
    -m|--machine-readable                               print raw format

Duration must be either:
    a) positive integer in seconds (e.g. `start 1500 300` for 25 minutes work and 5 minutes break).
    b) <hours>h, <minutes>m, <seconds>s (e.g. 25m or 1h). Combine in one string if using multiple (e.g. 2m30s for 2 minutes and 30 seconds), in that order. Each unit is optional (i.e. 1h30s is allowed).

Combining the formats are allowed (e.g. start 15m 180).
";

const CODE_SUCCESS: &str = "OK";
const CODE_STATUS: &str = "STATUS";
const CODE_INFO: &str = "INFO";
const CODE_CLI_ERR: &str = "400";
const CODE_SRV_ERR: &str = "500";

pub enum Code {
    Success,
    Status,
    Info,
    ClientError,
    ServerError,
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Code::Success => CODE_SUCCESS,
            Code::Status => CODE_STATUS,
            Code::Info => CODE_INFO,
            Code::ClientError => CODE_CLI_ERR,
            Code::ServerError => CODE_SRV_ERR,
        };
        f.write_str(s)
    }
}

impl FromStr for Code {
    type Err = FromStrParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            CODE_SUCCESS => Ok(Code::Success),
            CODE_STATUS => Ok(Code::Status),
            CODE_INFO => Ok(Code::Info),
            CODE_CLI_ERR => Ok(Code::ClientError),
            CODE_SRV_ERR => Ok(Code::ServerError),
            _ => Err(FromStrParseError),
        }
    }
}

pub enum Response {
    Success(String),
    Status {
        period: Period,
        secs: u64,
        is_running: bool,
    },
    Info(PomodoroConfig),
    ClientError(String),
    ServerError(String),
}

impl fmt::Display for Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let code = self.code();
        match self {
            Response::Success(msg) => write!(f, "{code} {msg}"),
            Response::Status {
                period,
                secs,
                is_running,
            } => write!(f, "{code} {period} {secs} {is_running}"),
            Response::Info(config) => {
                let work_duration_secs = config.work_duration.as_secs();
                let break_duration_secs = config.break_duration.as_secs();
                write!(f, "{code} {work_duration_secs} {break_duration_secs}")
            }
            Response::ClientError(reason) => write!(f, "{code} {reason}"),
            Response::ServerError(reason) => write!(f, "{code} {reason}"),
        }
    }
}

impl FromStr for Response {
    type Err = FromStrParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let Some((code, rest)) = s.split_once(' ') else {
            return Err(FromStrParseError);
        };
        let Ok(code) = Code::from_str(code) else {
            return Err(FromStrParseError);
        };

        match code {
            Code::Success => Ok(Response::Success(rest.to_string())),
            Code::Status => {
                let mut args = rest.split_whitespace();
                let period = args.next().ok_or(FromStrParseError)?.parse::<Period>()?;
                let secs = args
                    .next()
                    .ok_or(FromStrParseError)?
                    .parse::<u64>()
                    .map_err(|_| FromStrParseError)?;
                let is_running = args
                    .next()
                    .ok_or(FromStrParseError)?
                    .parse::<bool>()
                    .map_err(|_| FromStrParseError)?;

                Ok(Response::Status {
                    period,
                    secs,
                    is_running,
                })
            }
            Code::Info => {
                let mut args = rest.split_whitespace();
                let work_duration_secs = args
                    .next()
                    .ok_or(FromStrParseError)?
                    .parse::<u64>()
                    .map_err(|_| FromStrParseError)?;
                let work_duration = Duration::from_secs(work_duration_secs);
                let break_duration_secs = args
                    .next()
                    .ok_or(FromStrParseError)?
                    .parse::<u64>()
                    .map_err(|_| FromStrParseError)?;
                let break_duration = Duration::from_secs(break_duration_secs);

                Ok(Response::Info(PomodoroConfig {
                    work_duration,
                    break_duration,
                }))
            }
            Code::ClientError => Ok(Response::ClientError(rest.to_string())),
            Code::ServerError => Ok(Response::ServerError(rest.to_string())),
        }
    }
}

impl Response {
    pub fn code(&self) -> Code {
        match self {
            Response::Success(_) => Code::Success,
            Response::Status { .. } => Code::Status,
            Response::Info(_) => Code::Info,
            Response::ClientError(_) => Code::ClientError,
            Response::ServerError(_) => Code::ServerError,
        }
    }
}

const TOGGLE_CMD: &str = "toggle";
const RESUME_CMD: &str = "resume";
const PAUSE_CMD: &str = "pause";
const SKIP_CMD: &str = "skip";
const STATUS_CMD: &str = "status";
const INFO_CMD: &str = "info";
const START_CMD: &str = "start";
const STOP_CMD: &str = "stop";
const INIT_CMD: &str = "init";
const ADD_CMD: &str = "add";
const SUBTRACT_CMD: &str = "sub";

pub enum Command {
    Toggle,
    Resume,
    Pause,
    Skip,
    Status,
    Info,
    Start(Option<PomodoroConfig>),
    Stop,
    Initialize(Option<PomodoroConfig>),
    Add(Duration),
    Subtract(Duration),
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Command::Toggle => f.write_str(TOGGLE_CMD),
            Command::Resume => f.write_str(RESUME_CMD),
            Command::Pause => f.write_str(PAUSE_CMD),
            Command::Skip => f.write_str(SKIP_CMD),
            Command::Status => f.write_str(STATUS_CMD),
            Command::Info => f.write_str(INFO_CMD),
            Command::Start(conf) => match conf {
                None => f.write_str(START_CMD),
                Some(conf) => write!(
                    f,
                    "{} {} {}",
                    START_CMD,
                    conf.work_duration.as_secs(),
                    conf.break_duration.as_secs()
                ),
            },
            Command::Initialize(conf) => match conf {
                None => f.write_str(INIT_CMD),
                Some(conf) => write!(
                    f,
                    "{} {} {}",
                    INIT_CMD,
                    conf.work_duration.as_secs(),
                    conf.break_duration.as_secs()
                ),
            },
            Command::Stop => f.write_str(STOP_CMD),
            Command::Add(dur) => write!(f, "{} {}", ADD_CMD, dur.as_secs()),
            Command::Subtract(dur) => write!(f, "{} {}", SUBTRACT_CMD, dur.as_secs()),
        }
    }
}

impl FromStr for Command {
    type Err = FromStrParseError;
    fn from_str(cmd: &str) -> Result<Self, Self::Err> {
        match cmd {
            TOGGLE_CMD => Ok(Command::Toggle),
            RESUME_CMD => Ok(Command::Resume),
            PAUSE_CMD => Ok(Command::Pause),
            SKIP_CMD => Ok(Command::Skip),
            START_CMD => Ok(Command::Start(None)),
            _ if cmd.starts_with(START_CMD) => {
                let (_, conf_str) = cmd.split_once(' ').ok_or(FromStrParseError)?;
                let conf = PomodoroConfig::from_str(conf_str)?;
                Ok(Command::Start(Some(conf)))
            }
            INIT_CMD => Ok(Command::Initialize(None)),
            _ if cmd.starts_with(INIT_CMD) => {
                let (_, conf_str) = cmd.split_once(' ').ok_or(FromStrParseError)?;
                let conf = PomodoroConfig::from_str(conf_str)?;
                Ok(Command::Initialize(Some(conf)))
            }
            STOP_CMD => Ok(Command::Stop),
            INFO_CMD => Ok(Command::Info),
            STATUS_CMD => Ok(Command::Status),
            _ if cmd.starts_with(ADD_CMD) => {
                let (_, dur_arg) = cmd.split_once(' ').ok_or(FromStrParseError)?;
                Ok(Command::Add(to_duration(dur_arg)?))
            }
            _ if cmd.starts_with(SUBTRACT_CMD) => {
                let (_, dur_arg) = cmd.split_once(' ').ok_or(FromStrParseError)?;
                Ok(Command::Subtract(to_duration(dur_arg)?))
            }
            _ => Err(FromStrParseError),
        }
    }
}

impl fmt::Display for PomodoroConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let work_sec = self.work_duration.as_secs();
        let break_sec = self.break_duration.as_secs();
        write!(f, "{work_sec} {break_sec}")
    }
}

impl FromStr for PomodoroConfig {
    type Err = FromStrParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut args = s.split_whitespace();
        let work_duration = args.next().ok_or(FromStrParseError)?;
        let work_duration = to_duration(work_duration)?;
        let break_duration = args.next().ok_or(FromStrParseError)?;
        let break_duration = to_duration(break_duration)?;
        Ok(PomodoroConfig {
            work_duration,
            break_duration,
        })
    }
}

impl Default for PomodoroConfig {
    fn default() -> Self {
        const DEFAULT_WORK_DURATION_MINS: u64 = 25;
        const DEFAULT_BREAK_DURATION_MINS: u64 = 5;
        PomodoroConfig {
            work_duration: Duration::from_mins(DEFAULT_WORK_DURATION_MINS),
            break_duration: Duration::from_mins(DEFAULT_BREAK_DURATION_MINS),
        }
    }
}

pub struct LongPrettyDuration(pub Duration);

impl fmt::Display for LongPrettyDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const SECONDS_IN_AN_HOUR: u64 = 3600;
        const MINUTES_IN_AN_HOUR: u64 = 60;
        const SECONDS_IN_A_MINUTE: u64 = 60;
        let total_secs = self.0.as_secs();
        let hours = total_secs / SECONDS_IN_AN_HOUR;
        let mins = total_secs % MINUTES_IN_AN_HOUR / SECONDS_IN_A_MINUTE;
        let secs = total_secs % SECONDS_IN_A_MINUTE;

        let hours = if hours == 1 {
            format!("{hours} hour, ")
        } else if hours > 1 {
            format!("{hours} hours, ")
        } else {
            format!("")
        };
        let mins = if mins == 1 {
            format!("{mins} minute, ")
        } else if mins == 1 {
            format!("{mins} minutes, ")
        } else {
            format!("")
        };
        let secs = if secs == 1 {
            format!("{secs} second")
        } else if secs > 1 {
            format!("{secs} seconds")
        } else {
            format!("")
        };

        write!(f, "{hours}{mins}{secs}")
    }
}

#[derive(Debug)]
pub struct FromStrParseError;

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

pub fn send_notification(period: Period) {
    const APP_NAME: &str = "POMODORO";
    let _ = process::Command::new("notify-send")
        .arg(format!("--app-name={APP_NAME}"))
        .arg(format!("{period} over!"))
        .arg("--urgency=low")
        .output();
}

// this could be better
fn to_duration(duration_str: &str) -> Result<Duration, FromStrParseError> {
    let mut duration = Duration::new(0, 0);
    let duration_str = duration_str.trim();

    // pure number -> secs
    if let Ok(secs) = duration_str.parse::<u64>() {
        duration += Duration::from_secs(secs);
        return Ok(duration);
    }

    // h m s compound identifiers
    let mut s = duration_str.to_ascii_lowercase();
    if let Some((hrs, rest)) = s.split_once('h') {
        let hrs = hrs.parse::<u64>().map_err(|_| FromStrParseError)?;
        duration += Duration::from_hours(hrs);
        s = rest.to_string();
    }
    if let Some((mins, rest)) = s.split_once('m') {
        let mins = mins.parse::<u64>().map_err(|_| FromStrParseError)?;
        duration += Duration::from_mins(mins);
        s = rest.to_string();
    }
    if let Some((secs, rest)) = s.split_once('s') {
        let secs = secs.parse::<u64>().map_err(|_| FromStrParseError)?;
        duration += Duration::from_secs(secs);
        s = rest.to_string();
    }

    if s.is_empty() {
        return Ok(duration);
    }

    Err(FromStrParseError)
}
