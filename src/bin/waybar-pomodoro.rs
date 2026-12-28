use core::fmt;
use std::{
    process::{self, Command},
    str::FromStr,
};

use pomodoro::{Period, protocol::Response};

enum Icon {
    Work,
    Break,
}

impl fmt::Display for Icon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Icon::Work => "",
            Icon::Break => "󰳑",
        })
    }
}

fn main() {
    let Ok(output) = Command::new("pomodoroctl")
        .arg("status")
        .arg("--machine-readable")
        .output()
    else {
        eprintln!("Error: Couldn't get output");
        process::exit(1);
    };
    if !output.stderr.is_empty() {
        match str::from_utf8(&output.stderr) {
            Ok(err) => {
                eprintln!("{err}");
                process::exit(1);
            }
            Err(err) => {
                eprintln!("Error parsing pomodoroctl error!\n{err}");
                process::exit(1);
            }
        }
    }
    let Ok(response) = str::from_utf8(&output.stdout) else {
        eprintln!("Error: Couldn't parse status");
        process::exit(1);
    };

    let Ok(response) = Response::from_str(response) else {
        eprintln!("Error: Malformed response shape\n\t{response}");
        process::exit(1);
    };

    let Response::Status {
        secs: time_remaining,
        period,
        is_running,
    } = response
    else {
        if let Response::ClientError(msg) = response {
            eprintln!("Request error: {msg}");
            process::exit(1);
        } else if let Response::ServerError(msg) = response {
            eprintln!("Daemon error: {msg}");
            process::exit(1);
        };

        eprintln!("Unexpected response: {response}");
        process::exit(1);
    };

    let icon = match period {
        Period::Work => Icon::Work,
        Period::Break => Icon::Break,
    };
    let pause_indicator = if is_running { "" } else { " (paused)" };
    let minutes = time_remaining / 60;
    let seconds = time_remaining % 60;

    if minutes == 0 && seconds == 0 {
        send_notification(&period);
    }

    let text = format!("{icon}  {minutes}:{seconds:02}{pause_indicator}");
    let tooltip = format!("{period} period");
    println!("{text}\n{tooltip}");
}

fn send_notification(period: &Period) {
    const APP_NAME: &str = "POMODORO";
    let _ = Command::new("notify-send")
        .arg(format!("--app-name={APP_NAME}"))
        .arg(format!("{period} over!"))
        .arg("--urgency=low")
        .output();
}
