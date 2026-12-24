use std::{
    env,
    path::PathBuf,
    time::{Duration, Instant},
};

pub struct PomodoroConfig {
    session_duration: Duration,
    break_duration: Duration,
}

pub struct Pomodoro {
    config: PomodoroConfig,

    period: Period,

    unpaused_since: Option<Instant>,
    time_remaining: Duration,
}

#[derive(Clone, Copy)]
pub enum Period {
    Session,
    Break,
}

pub const HELP_MESSAGE: &str = "pomodoroctl <command> [options]

- `stop`
- `pause`
- `resume`
- `skip`
- `status`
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
        let time_remaining = config.session_duration;
        Self {
            config,

            period: Period::Session,

            unpaused_since: None,
            time_remaining,
        }
    }

    pub fn resume(&mut self) {
        if self.unpaused_since.is_none() {
            self.unpaused_since = Some(Instant::now());
        }
    }

    pub fn pause(&mut self) {
        self.update();
        self.unpaused_since = None;
    }

    pub fn skip(&mut self) {
        (self.period, self.time_remaining) = match self.period {
            Period::Session => (Period::Break, self.config.break_duration),
            Period::Break => (Period::Session, self.config.session_duration),
        };
        self.unpaused_since = None;
    }

    pub fn time_left(&mut self) -> (Period, Duration) {
        self.update();
        (self.period, self.time_remaining)
    }

    pub fn add(&mut self, time: Duration) {
        self.time_remaining = self.time_remaining.saturating_add(time);
    }

    pub fn subtract(&mut self, time: Duration) -> bool {
        let remaining = self.time_remaining.checked_sub(time);
        self.time_remaining = remaining.unwrap_or(Duration::ZERO);
        remaining.is_some()
    }

    fn update(&mut self) {
        if let Some(running_since) = self.unpaused_since {
            self.time_remaining = self
                .time_remaining
                .checked_sub(running_since.elapsed())
                .unwrap_or(Duration::ZERO);
        }
    }
}

pub fn get_socket_path() -> String {
    const SOCKET_NAME: &str = "pomodorod.sock";
    const RUN_PATH: &str = "XDG_RUNTIME_DIR";
    const TMP_PATH: &str = "/tmp";
    let socket_dir = match env::var_os(RUN_PATH) {
        Some(run_dir) => PathBuf::from(run_dir),
        None => PathBuf::from(TMP_PATH),
    };
    let socket_path = PathBuf::from(socket_dir).join(SOCKET_NAME);
    socket_path.into_string().unwrap()
}
