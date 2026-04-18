# Skytower

A vertical climbing platformer. Jump upward from platform to platform — if the bottom of the screen catches up to you, you lose.

## Controls
- `←` / `→` — move
- `Space` — jump
- `R` — restart (after game over)

## Run
```
cargo run --release
```

## Build modes: `cargo run` vs `cargo run --release`

`--release` enables compiler optimizations. The difference:

### `cargo run` (debug, default)
- Fast compilation, slow runtime
- Binary in `target/debug/`
- Suitable during development — fast feedback loop when making changes

### `cargo run --release`
- Slow compilation (especially the first time), fast runtime
- Binary in `target/release/`
- Optimizations: inlining, LLVM passes, stripped debug info
- Typically **10-100× faster runtime**

For a macroquad game this can be the difference between choppy 20 FPS and smooth 60 FPS — that's why `--release` is recommended. While editing code you can still use plain `cargo run`; compilation is snappier and the game remains playable.
