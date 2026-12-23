# game-audio

One audio director for the owner's games with a native backend (`kira`) and a browser backend (`web`).

## Boundaries

- `Director` (`crates/game-audio/src/director.rs`) decides everything: voice limits, priorities, cooldowns, duplicates, loops, distance and pan. It is pure and deterministic, turns calls into `Command`s and never touches a device.
- `src/backend/*` only executes commands. A rule added to a backend would differ between native and browser.
- `crates/game-audio-wasm` and `web/` are the JavaScript package around the same director.
- This repository stores nothing. Volume and mute are persisted by `settings`; games own their manifests and sound files.
- Tuning belongs in the JSON manifest or `DirectorConfig`, not in code.

## Checks

- Native: `cargo clippy --locked --workspace --all-targets --features game-audio/kira -- -D warnings` and `cargo test --locked --workspace --all-targets --features game-audio/kira`. Needs `libasound2-dev`.
- Browser: `scripts/build-web.sh`, then `bun test`.
- Without a sound device the tests still cover the director. Listening to `cargo run -p game-audio --example tones --features kira` is a separate, manual check.

Games use the browser package from the branch that `scripts/publish-git-dist.sh` writes in CI. Do not commit build output to `main`.
