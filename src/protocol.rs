use core::fmt;
use std::{env, path::PathBuf, str::FromStr, time::Duration};

use crate::{Period, PomodoroConfig};

pub const HELP_MESSAGE: &str = "pomodoroctl <command> [options]

- `toggle`
- `pause`
- `resume`
- `skip`
- `status`
- `info`
- `stop`
- `add <seconds>`
- `sub <seconds>`
- `help` | `--help` | `-h`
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
const STOP_CMD: &str = "stop";
const SKIP_CMD: &str = "skip";
const STATUS_CMD: &str = "status";
const INFO_CMD: &str = "info";
const ADD_CMD: &str = "add";
const SUBTRACT_CMD: &str = "sub";

#[derive(PartialEq)]
pub enum Command {
    Toggle,
    Resume,
    Pause,
    Skip,
    Status,
    Info,
    Stop,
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
            STOP_CMD => Ok(Command::Stop),
            SKIP_CMD => Ok(Command::Skip),
            INFO_CMD => Ok(Command::Info),
            STATUS_CMD => Ok(Command::Status),
            _ if cmd.starts_with(ADD_CMD) => Ok(Command::Add(Command::duration_parser(cmd)?)),
            _ if cmd.starts_with(SUBTRACT_CMD) => {
                Ok(Command::Subtract(Command::duration_parser(cmd)?))
            }
            _ => Err(FromStrParseError),
        }
    }
}

impl Command {
    fn duration_parser(cmd: &str) -> Result<Duration, FromStrParseError> {
        let args: Vec<&str> = cmd.split_whitespace().collect();
        let Some(dur) = args.get(1) else {
            return Err(FromStrParseError);
        };
        let Ok(secs): Result<u64, _> = dur.trim().parse() else {
            return Err(FromStrParseError);
        };
        Ok(Duration::from_secs(secs))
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
