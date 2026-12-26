use std::{
    env,
    io::{self, Read, Write},
    os::unix::net::UnixStream,
    process,
    str::FromStr,
};

use pomodoro::protocol::{self, HELP_MESSAGE};

fn main() {
    const HELP_CMDS: [&str; 3] = ["--help", "-h", "help"];

    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() || HELP_CMDS.contains(&args[0].as_str()) {
        println!("{}", HELP_MESSAGE);
        process::exit(0);
    }

    let cmd = args.join(" ");

    if let Ok(protocol::Command::Start(conf)) = protocol::Command::from_str(&cmd) {
        start_pomodorod(conf.work_duration.as_secs(), conf.break_duration.as_secs());
    } else if let Ok(protocol::Command::Stop) = protocol::Command::from_str(&cmd) {
        stop_pomodorod();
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

    let _ = io::stdout().write_all(response.as_bytes());
}

fn start_pomodorod(work_duration_secs: u64, break_duration_secs: u64) -> ! {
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

    let attempt = process::Command::new("pomodorod")
        .arg(work_duration_secs.to_string())
        .arg(break_duration_secs.to_string())
        .spawn();

    match attempt {
        Ok(_) => {
            println!("Pomodoro daemon launched");
            process::exit(0);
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
