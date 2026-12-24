use std::{
    fs,
    io::{Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    process,
};

use pomodoro::Command;

fn main() {
    let socket_path = pomodoro::get_socket_path();
    let socket_path = socket_path.as_str();

    let _ = fs::remove_file(socket_path);

    let Ok(listener) = UnixListener::bind(socket_path) else {
        eprintln!("Couldn't bind to Unix socket {}", socket_path);
        process::exit(1);
    };

    for incoming in listener.incoming() {
        let Ok(stream) = incoming else {
            eprintln!("Error: failed to handle connection");
            continue;
        };
        handle_client(stream);
    }
}

fn handle_client(mut stream: UnixStream) {
    let mut buf = [0u8; 64];
    let Ok(size) = stream.read(&mut buf) else {
        stream_response(&mut stream, "ERR failed to read stream");
        return;
    };
    let Ok(cmd) = str::from_utf8(&buf[..size]) else {
        stream_response(&mut stream, "ERR failed to convert bytes to string");
        return;
    };

    let Ok(cmd) = Command::from_str(cmd) else {
        stream_response(&mut stream, "ERR invalid arguments");
        return;
    };

    let _ = stream.write_all(format!("command received: {}", cmd.to_str()).as_bytes());
}

fn stream_response(stream: &mut UnixStream, response: &str) {
    let _ = stream.write_all(response.as_bytes());
}
