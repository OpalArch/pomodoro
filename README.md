# Pomodoro

Pomodoro timer daemon and CLI for Linux, because it totally hasn't been made before!

..this one has **Waybar integration** though! Which, totally hasn't been made before, either! /s

_This is 100% hand-written. I did this to learn Rust and a bit of Linux/Unix systems programming. Also, I use the timer myself daily._

## How to use

Optional dependency: [`libnotify`](https://wiki.archlinux.org/title/Desktop_notifications#Libnotify) to get notified when a session timer is up.

Tl;dr:

1. Start timer with `pomodoroctl start`.
2. Run `pomodoroctl status` to see remaining time left.
3. Optionally, create a custom module in waybar (see [waybar-pomodoro](#waybar-pomodoro)).

There are three binaries:

### pomodorod

The daemon and owner of the pomodoro timer. You don't need to interact with this directly. You can use `pomodoroctl`.

### pomodoroctl

A CLI frontend that communicates with the daemon.

Run `pomodoroctl --help` for available commands.

Sample usage:

```bash
# Start the timer
pomodoroctl start

# Start the timer with work duration set to 15 minutes and break duration set to 5 minutes
pomodoroctl start 15m 5m

# See remaining time
pomodoroctl status

# Stop the timer
pomodoroctl stop
```

### waybar-pomodoro

The exec-script for [Waybar](https://github.com/Alexays/Waybar). Example usage:

```jsonc
{
  "modules-right": ["custom/pomodoro"],
  "custom/pomodoro": {
    "exec": "waybar-pomodoro",
    "on-click": "pomodoroctl toggle",
    "interval": 1,
  },
}
```

Then you can just click the module to resume or pause the timer.

### Misc

There is also `pomodoro` lib crate for pure domain models + some types, functions, etc. common to the binaries for end to end type safety.

## License

[MIT license](LICENSE)
