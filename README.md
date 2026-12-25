# Pomodoro

Pomodoro timer daemon and CLI for Linux, because it totally hasn't been made before!

..this one has **Waybar integration** though!

_I did this to learn Rust and a bit of systems programming. This is 100% hand-written._

_Also, I use the timer myself daily. Or plan to, at the time of writing._

## How to use

Note: This is in early development. API might change.

Tl;dr:

1. Start `pomodorod <work_duration> <break_duration> &`.
2. Run `pomodoroctl status` to get info and `pomodoroctl resume` to continue.
3. Optionally, create a custom module in waybar (see [waybar-pomodoro](#waybar-pomodoro)).
4. Repeat step 2 every time a period finishes.

There are three binaries:

### pomodorod

The daemon and owner of the pomodoro timer.

Requires `work_duration` and `break_duration` arguments in seconds.

My tip is to use Bash's `$(( ))` operator to calculate in shell. Ex:

```bash
# Set work duration to 25 minutes and break duration to 5. Send it to background.
pomodorod $(( 60 * 25 )) $(( 60 * 5 )) &
```

### pomodoroctl

A CLI frontend that communicates with the daemon.

Run `pomodoroctl --help` for available commands.

The top two subcommands you'll most use are probably `status` and `resume`.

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
