# oblio-compositor

The part of [Oblio](https://github.com/oblio-os)'s desktop that runs the windows: where they go, their borders and title bars, the
shortcuts, the mouse. In Rust, on [Smithay](https://github.com/Smithay/smithay). A work in progress, in an unstable state.

| | |
|---|---|
| `crates/oblio-world` | the rules: which windows there are, where they go, which one is in use. No graphics, so it's tested without a screen |
| `crates/oblio-compositor` | the real windows, screen, keyboard and mouse |
| `crates/oblio-settings` | the settings file: reading it, watching it, and changing only what it has to. The compositor and the shell use it |
| `crates/oblio-session` | keeps the desktop running: starts the compositor and the shell again when they stop |
| `crates/oblio-agreed` | how the compositor and the shell tell `oblio-session` that they work |
| `crates/oblio-say` | says what's wrong, in the log. `eprintln!` would stop the desktop on a full disk. The shell uses it too |

What you see besides windows is [oblio-shell](https://github.com/oblio-os/oblio-shell). It's built with some of these crates, so it needs this
repository in the folder next to it.

- Changing it on a computer that runs Oblio: `oblio-desktop try` swaps your version into the desktop you're using, and
  `oblio-desktop official` goes back.
- Opening it in a window on another desktop: `./try` in oblio-shell, with the two repositories next to each other.

## License

GPL-3.0-or-later.
