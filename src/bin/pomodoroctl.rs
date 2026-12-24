use std::{
    env,
    io::{self, Read, Write},
    os::unix::net::UnixStream,
    process,
};

use pomodoro::HELP_MESSAGE;

fn main() {
    const HELP_CMDS: [&str; 3] = ["--help", "-h", "help"];

    let args: Vec<String> = env::args().skip(1).collect();

    let cmd = match args.join(" ") {
        cmd if HELP_CMDS.contains(&cmd.as_str()) => {
            println!("{}", HELP_MESSAGE);
            process::exit(0);
        }
        cmd => cmd,
    };

    let Ok(mut stream) = UnixStream::connect(pomodoro::get_socket_path()) else {
        eprintln!("Failed to connect to socket.");
        process::exit(1);
    };

    let _ = stream.write_all(&cmd.as_bytes());
    let mut response = [0u8; 64];
    let Ok(size) = stream.read(&mut response) else {
        eprintln!("Failed to read response from daemon.");
        process::exit(3);
    };
    let Ok(response) = str::from_utf8(&response[..size]) else {
        eprintln!("Failed to convert buffer response to string.");
        process::exit(3);
    };

    let _ = io::stdout().write_all(response.as_bytes());
}
