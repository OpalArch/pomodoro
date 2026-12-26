use core::fmt;
use std::{env, path::PathBuf, str::FromStr, time::Duration};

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

const TOGGLE_CMD: &str = "toggle";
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

pub enum Code {
    Success,
    Error,
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Code::Success => RESPONSE_OK,
            Code::Error => RESPONSE_ERR,
        })
    }
}

impl FromStr for Code {
    type Err = FromStrParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            RESPONSE_OK => Ok(Code::Success),
            RESPONSE_ERR => Ok(Code::Error),
            _ => Err(FromStrParseError),
        }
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
