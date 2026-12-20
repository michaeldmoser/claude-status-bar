# claude-status-bar

A fast [Claude Code](https://code.claude.com) status line, written in Rust. It shows how full your
context window is, and where your rate-limit windows are headed, not just where they are.

```
Opus 5.5 │ ctx 42% 84k │ 5h 31%→78% 3h00m │ 7d 18%→42% 4d
site/lib  ⎇ main
```

## What it shows

**Line 1**

- **Model**: the display name of the current model.
- **Context**: `ctx 42% 84k` is usage relative to the auto-compact threshold, plus the input token
  count. Colored on a gradient: green up to 50%, yellow by 70%, red by 90%.
- **5-hour and 7-day rate limits**: `5h 31%→78% 3h00m` is used now → projected at reset, then
  time until reset.

**Line 2** (dim): the working directory. Inside a git repo it's shown relative to the repo with the
current branch. Outside one, it's `~`-relative.

## How the projection works

Each window's start is `resets_at − length`. The projection assumes you keep the average pace you've
had since the window opened:

```
projected = used% / elapsed_fraction
```

- **Warm-up.** Early in a window the pace is meaningless (1% in two minutes projects to 150%). So
  for the first 20% of the 5h window and the first 15% of the 7d window, only the current
  percentage is shown, in a neutral color. The exception is heavy usage: ≥ 50% turns yellow and
  ≥ 80% turns red even during warm-up.
- **Gradient.** After warm-up the projection is colored green to 60%, fading to yellow by 75%,
  holding yellow to 85%, then fading to red by 95%.
- **Easing late in the window.** A 95% projection early on is a real risk. Near the end it's
  nearly settled, and it's under the limit. All stops slide up by `5 × elapsed_fraction`, so at
  the end of a window full red only appears if you'll actually go over.
- **Run-out warning.** If the projection passes 100%, it also shows when you'd hit the limit:
  `5h 60%→120% ⚠ out ~1h40m 2h30m`.
- At 100% used it shows `100% ⚠` in red. After the reset time passes it shows a dim `5h reset`
  until fresh data arrives.

Rate-limit data comes from Claude Code itself. It's only present for Pro, Max and Ultra
subscriptions, and only after the session's first API response. When it's absent, those segments
are left out.

## Install

Requires a Rust toolchain.

```sh
git clone https://github.com/michaeldmoser/claude-status-bar
cd claude-status-bar
cargo install --path .
```

Then add this to `~/.claude/settings.json`:

```json
"statusLine": {
  "type": "command",
  "command": "~/.cargo/bin/claude-status-bar",
  "refreshInterval": 60
}
```

`refreshInterval` keeps the countdowns and projections current while the session is idle.

Colors are 24-bit truecolor. Your terminal (and tmux, if you use it) needs truecolor support.

## Tuning

All thresholds, gradient stops, warm-up fractions and colors are constants in
[`src/config.rs`](src/config.rs). Edit them and run `cargo install --path .` again.

## Development

```sh
cargo test
cargo clippy --all-targets
```

The rendering logic lives in the library with the current time injected, so the window math is
tested deterministically.

## License

[MIT](LICENSE)
