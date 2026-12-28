use std::{
    env,
    io::{self, Read, Write},
    os::unix::net::UnixStream,
    process,
    str::FromStr,
    thread,
    time::Duration,
};

use pomodoro::{
    PomodoroConfig,
    protocol::{self, HELP_MESSAGE, LongPrettyDuration, Response},
};

fn main() {
    const HELP_CMDS: [&str; 3] = ["--help", "-h", "help"];
    const MACHINE_READABLE: [&str; 2] = ["-m", "--machine-readable"];

    let mut args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() || HELP_CMDS.contains(&args[0].as_str()) {
        println!("{}", HELP_MESSAGE);
        process::exit(0);
    }

    let is_machine_readable = args
        .last()
        .is_some_and(|arg| MACHINE_READABLE.contains(&arg.as_str()));

    if is_machine_readable {
        args.pop();
    }

    let mut cmd = args.join(" ");

    match protocol::Command::from_str(&cmd) {
        Ok(protocol::Command::Start(conf)) => init_pomodorod(conf, true, &mut cmd),
        Ok(protocol::Command::Initialize(conf)) => init_pomodorod(conf, false, &mut cmd),
        Ok(protocol::Command::Stop) => stop_pomodorod(),
        _ => (),
    }

    let Ok(mut stream) = UnixStream::connect(protocol::get_socket_path()) else {
        eprintln!("Error: failed to connect to socket.");
        process::exit(1);
    };

    let Ok(_) = stream.write_all(&cmd.as_bytes()) else {
        eprintln!("Error: failed to stream commands.");
        process::exit(1);
    };
    let mut response = [0u8; 64];
    let Ok(size) = stream.read(&mut response) else {
        eprintln!("Error: failed to read response from daemon.");
        process::exit(3);
    };
    let Ok(response) = str::from_utf8(&response[..size]) else {
        eprintln!("Error: failed to convert buffer response to string.");
        process::exit(3);
    };

    if is_machine_readable {
        let _ = io::stdout().write_all(response.as_bytes());
    } else {
        let response = Response::from_str(response).unwrap();
        match response {
            Response::Success(msg) => println!("{msg}"),
            Response::Status {
                period,
                secs,
                is_running,
            } => {
                let mins = secs / 60;
                let secs = secs % 60;
                let running = if is_running { "RUNNING" } else { "PAUSED" };
                println!("Period: {period}\nTime remaining: {mins}:{secs:02}\n{running}");
            }
            Response::Info(PomodoroConfig {
                work_duration,
                break_duration,
            }) => {
                let work_duration = LongPrettyDuration(work_duration);
                let break_duration = LongPrettyDuration(break_duration);
                println!("Work duration: {work_duration}\nBreak duration: {break_duration}")
            }
            Response::ClientError(msg) => println!("Error: {msg}"),
            Response::ServerError(msg) => println!("Error: {msg}"),
        }
    }
}

fn init_pomodorod(conf: Option<PomodoroConfig>, also_start: bool, cmd: &mut String) {
    let Ok(output) = process::Command::new("pgrep").arg("pomodorod").output() else {
        eprintln!("Error: failed to execute `pgrep pomodorod`");
        process::exit(1);
    };
    match output.status.code() {
        Some(1) => (),
        Some(0) => {
            eprintln!("Error: Pomodoro daemon already running!");
            process::exit(2);
        }
        Some(c) => {
            eprintln!("Error: pgrep pomodorod threw status code {c}");
            process::exit(1);
        }
        None => {
            eprintln!("Error: `pgrep pomodorod` interrupted, somehow");
            process::exit(1);
        }
    }

    let (work_duration_secs, break_duration_secs) = match conf {
        Some(conf) => (conf.work_duration.as_secs(), conf.break_duration.as_secs()),
        None => {
            let def_conf = PomodoroConfig::default();
            (
                def_conf.work_duration.as_secs(),
                def_conf.break_duration.as_secs(),
            )
        }
    };

    let attempt = process::Command::new("pomodorod")
        .arg(work_duration_secs.to_string())
        .arg(break_duration_secs.to_string())
        .spawn();

    match attempt {
        Ok(_) => {
            println!("Pomodoro daemon launched");
            if also_start {
                *cmd = protocol::Command::Resume.to_string();
                thread::sleep(Duration::from_secs(1));
            } else {
                process::exit(0);
            }
        }
        Err(_) => {
            eprintln!("Error: Pomodoro daemon failed to start");
            process::exit(1);
        }
    }
}

fn stop_pomodorod() -> ! {
    let Ok(output) = process::Command::new("pkill").arg("pomodorod").output() else {
        eprintln!("Error: failed to execute `pkill pomodorod`");
        process::exit(1);
    };

    match output.status.code() {
        Some(0) => {
            println!("Pomodoro daemon stopped");
            process::exit(0);
        }
        Some(_) => {
            eprintln!("Error: pomodoro daemon not found");
            process::exit(1);
        }
        None => {
            eprintln!("Error: `pkill pomodorod` interrupted for some reason.");
            process::exit(1);
        }
    }
}
