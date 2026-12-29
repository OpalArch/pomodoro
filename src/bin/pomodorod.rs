use std::{
    env, fs,
    io::{Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    process,
    str::FromStr,
    time::Duration,
};

use pomodoro::{
    Period, Pomodoro, PomodoroConfig,
    protocol::{self, Command, HELP_MESSAGE, LongPrettyDuration, Response},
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
        let reason = String::from("failed to read stream");
        let response = Response::ServerError(reason);
        stream_response(&mut stream, &response);
        return;
    };
    let Ok(cmd) = str::from_utf8(&buf[..size]) else {
        let reason = String::from("failed to convert bytes to string");
        let response = Response::ServerError(reason);
        stream_response(&mut stream, &response);
        return;
    };

    let Ok(mut cmd) = Command::from_str(cmd) else {
        let reason = format!("invalid arguments.\n{HELP_MESSAGE}");
        let response = Response::ServerError(reason);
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
                let (period, time_remaining, _) = pomodoro.time_left();
                sync_notification(time_remaining, period);
                Response::Success(String::new())
            } else {
                let reason = String::from("timer is already running");
                Response::ClientError(reason)
            };
            stream_response(&mut stream, &response);
        }
        Command::Pause => {
            let response = if pomodoro.pause() {
                Response::Success(String::new())
            } else {
                let reason = String::from("timer is already paused");
                Response::ClientError(reason)
            };
            stream_response(&mut stream, &response);
        }
        Command::Skip => {
            pomodoro.skip();
            stream_response(&mut stream, &Response::Success(String::new()));
        }
        Command::Status => {
            let (period, duration, is_running) = pomodoro.time_left();
            let response = Response::Status {
                secs: duration.as_secs(),
                period,
                is_running,
            };
            stream_response(&mut stream, &response);
        }
        Command::Info => {
            let config = pomodoro.config();
            let response = Response::Info(config);
            stream_response(&mut stream, &response);
        }
        Command::Add(dur) => {
            pomodoro.add(dur);
            let dur = LongPrettyDuration(dur);
            let msg = format!("Added {dur} from timer");
            stream_response(&mut stream, &Response::Success(msg));
        }
        Command::Subtract(dur) => {
            pomodoro.subtract(dur);
            let dur = LongPrettyDuration(dur);
            let msg = format!("Subtracted {dur} from timer");
            stream_response(&mut stream, &Response::Success(msg));
        }
        Command::Toggle => unreachable!("Toggle should have been resolved before this point"),
        Command::Start(_) => {
            let reason =
                String::from("`start` is handled by the CLI! The daemon is already running...");
            let response = Response::ClientError(reason);
            stream_response(&mut stream, &response);
        }
        Command::Initialize(_) => {
            let reason =
                String::from("`init` is handled by the CLI! The daemon is already running...");
            let response = Response::ClientError(reason);
            stream_response(&mut stream, &response);
        }
        Command::Stop => {
            let reason = String::from("`stop` requires client-side implementation! For now...");
            let response = Response::ClientError(reason);
            stream_response(&mut stream, &response);
        }
    }
}

fn stream_response(stream: &mut UnixStream, response: &Response) {
    let _ = stream.write_all(response.to_string().as_bytes());
}

fn sync_notification(delay: Duration, period: Period) {
    // sleep here
    // execute event here if not interrupted before delay
    todo!()
}
