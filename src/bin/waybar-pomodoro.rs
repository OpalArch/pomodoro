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
    let Ok(status) = Command::new("pomodoroctl").arg("status").output() else {
        eprintln!("Error: Couldn't get status");
        process::exit(1);
    };
    let Ok(status) = str::from_utf8(&status.stdout) else {
        eprintln!("Error: Couldn't parse status");
        process::exit(1);
    };
    let status: Vec<&str> = status.split_whitespace().collect();
    // TODO : graciously handle when daemon is not started
    let (response, period, time_remaining, is_paused) = (
        Response::from_str(status[0]).unwrap(),
        Period::from_str(status[1]).unwrap(),
        status[2].parse::<u64>().unwrap(),
        status[3].parse::<bool>().unwrap(),
    );

    let icon = match period {
        Period::Work => Icon::Work,
        Period::Break => Icon::Break,
    };
    let minutes = time_remaining / 60;
    let seconds = time_remaining % 60;

    if minutes == 0 && seconds == 0 {
        send_notification(&period);
    }

    let text = format!("{icon}  {minutes}:{seconds:02}");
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
