# yt-tui

Terminal YouTube player (Rust). yt-dlp finds streams, ffmpeg decodes video
frames (`src/video.rs`), mpv plays audio and is the master clock
(`src/audio.rs`), `src/player.rs` keeps them in sync. `~/.local/bin/yt-tui`
points at `target/release/yt-tui`, so finish with `cargo build --release`.

## Testing

- `cargo test` — must be green. Player logic is tested without real
  processes: `Player::with_audio` + `Decoder::fake` / `Audio::fake`
  (see the tests at the bottom of `src/player.rs`).
- Runtime (needs network): run headless in a private tmux server so nothing
  touches the real terminal, with graphics forced on so the player ticks:

  ```sh
  L=/path/to/scratch/run.log
  tmux -L ytt -f /dev/null new -d -s t -x 160 -y 45 \
    "YT_TUI_GRAPHICS=on YT_TUI_LOG=$L ./target/release/yt-tui 'https://www.youtube.com/watch?v=aqz-KE-bpKQ'"
  tmux -L ytt send-keys -t t 9      # drive it: space l h L 0-9 …
  tmux -L ytt capture-pane -p -t t  # read the screen
  tmux -L ytt kill-server           # always clean up
  ```

- `YT_TUI_LOG` writes `decoder:` lines on every (re)start and a `tick:`
  heartbeat once a second: clock, next frame's pts, frames shown/dropped,
  paused, mpv position, mpv ended. A frozen picture shows as `shown` not
  increasing while `clock` runs (or `pending` far ahead of `clock`).
- Wait for playback with a loop on the log (`grep -q "shown [1-9]"`), not
  fixed sleeps. Big Buck Bunny (above, 10:35) is a good test video.
