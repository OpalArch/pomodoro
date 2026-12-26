use std::{
    env, fs,
    io::{Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    process,
    str::FromStr,
    time::Duration,
};

use pomodoro::{
    Pomodoro, PomodoroConfig,
    protocol::{self, Code, Command},
};

fn main() {
    let args: Vec<String> = env::args().collect();
    let Some(session_duration) = args.get(1) else {
        eprintln!("Error: No session duration provided");
        process::exit(2);
    };
    let Some(break_duration) = args.get(2) else {
        eprintln!("Error: No break duration provided");
        process::exit(2);
    };
    let Ok(session_duration): Result<u64, _> = session_duration.parse() else {
        eprintln!("Error: u64 required for session duration");
        process::exit(2);
    };
    let Ok(break_duration): Result<u64, _> = break_duration.parse() else {
        eprintln!("Error: u64 required for break duration");
        process::exit(2);
    };

    let mut pomodoro = Pomodoro::new(PomodoroConfig {
        work_duration: Duration::from_secs(session_duration),
        break_duration: Duration::from_secs(break_duration),
    });

    let socket_path = protocol::get_socket_path();

    let _ = fs::remove_file(&socket_path);

    let Ok(listener) = UnixListener::bind(&socket_path) else {
        eprintln!(
            "Error: couldn't bind to Unix socket {}",
            socket_path.display()
        );
        process::exit(1);
    };

    println!("Now listening on {}", socket_path.display());

    for incoming in listener.incoming() {
        let Ok(stream) = incoming else {
            eprintln!("Error: failed to handle connection");
            continue;
        };
        handle_client(stream, &mut pomodoro);
    }
}

fn handle_client(mut stream: UnixStream, pomodoro: &mut Pomodoro) {
    let mut buf = [0u8; 64];
    let Ok(size) = stream.read(&mut buf) else {
        let reason = "failed to read stream";
        let response = format!("{} {}", Code::Error, reason);
        stream_response(&mut stream, &response);
        return;
    };
    let Ok(cmd) = str::from_utf8(&buf[..size]) else {
        let reason = "failed to convert bytes to string";
        let response = format!("{} {}", Code::Error, reason);
        stream_response(&mut stream, &response);
        return;
    };

    let Ok(mut cmd) = Command::from_str(cmd) else {
        let reason = "invalid arguments";
        let response = format!("{} {}", Code::Error, reason);
        stream_response(&mut stream, &response);
        return;
    };

    cmd = match cmd {
        Command::Toggle => {
            if pomodoro.is_running() {
                Command::Pause
            } else {
                Command::Resume
            }
        }
        other => other,
    };

    match cmd {
        Command::Resume => {
            let response = if pomodoro.resume() {
                Code::Success.to_string()
            } else {
                format!("{} timer is already running", Code::Error)
            };
            stream_response(&mut stream, &response);
        }
        Command::Pause => {
            let response = if pomodoro.pause() {
                Code::Success.to_string()
            } else {
                format!("{} timer is already paused", Code::Error)
            };
            stream_response(&mut stream, &response);
        }
        Command::Skip => {
            pomodoro.skip();
            stream_response(&mut stream, &Code::Success.to_string());
        }
        Command::Status => {
            let (period, duration, is_running) = pomodoro.time_left();
            let response = format!(
                "{} {} {} {}",
                Code::Success,
                period.to_string(),
                duration.as_secs(),
                is_running
            );
            stream_response(&mut stream, &response);
        }
        Command::Info => {
            let config = pomodoro.config();
            let response = format!(
                "{} {} {}",
                Code::Success,
                config.work_duration.as_secs(),
                config.break_duration.as_secs()
            );
            stream_response(&mut stream, &response);
        }
        Command::Stop => {
            todo!("Stop timer")
        }
        Command::Add(dur) => {
            pomodoro.add(dur);
            stream_response(&mut stream, &Code::Success.to_string());
        }
        Command::Subtract(dur) => {
            pomodoro.subtract(dur);
            stream_response(&mut stream, &Code::Success.to_string());
        }
        Command::Toggle => {
            eprintln!("This is unreachable code by business logic");
            process::exit(1);
        }
    }
}

fn stream_response(stream: &mut UnixStream, response: &str) {
    let _ = stream.write_all(response.as_bytes());
}
