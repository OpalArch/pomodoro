# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-31

### Added

- Get started with `pomodoroctl start`! No need to launch the daemon directly.
- Use `pomodoroctl init` to initialize the timer without starting. Useful for launching at startup.
- Terminate the timer with the `stop` command! Stopping and starting/initializing with new durations is the only way to change the values, for now...
- Pretty format in the form `<hours>h<minutes>m<seconds>s`! Set session durations in minutes easily instead of calculating in seconds. Example: just enter `pomodoroctl init 25m 5m` instead of typing the entire `pomodoroctl init $(( 60 * 25 )) $(( 60 * 5 ))` or doing/remembering numbers manually.
- Smart pause/resume with `pomodoroctl toggle`.
- See the improved help message with `pomodoroctl help`! Now with information about the commands.

### Changed

- Improved Waybar formatting! Always display seconds in two digits, add tooltip format, indicate when paused, and possibly other things I don't remember! Just see it for yourself.
- Human-readable CLI responses by default, so the CLI is usable without Waybar. Flag can still be toggled via `-m` or `--machine-readable`.
- Notification is now handled server-side so waybar integration isn't needed.

### Fixed

- Timer now uses `SystemTime` instead of `Instant`. `Instant` is not wall-time accurate and stops counting when the machine is suspended.
- Previously, typing only `pomodoroctl` traps the user (aka me) in the terminal due to a quirk in how the CLI buffers streams. Now, launching it without any arguments displays the help message.

## [0.1.0-alpha] - 2026-12-25

### Added

- Daemon, CLI, and Waybar integration! Very rough first draft, control is still scattered between the binaries.
