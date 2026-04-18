# Skytower

A vertical climbing platformer. Jump upward from platform to platform — if the bottom of the screen catches up to you, you lose.

Built in [Rust](https://www.rust-lang.org/) on top of the [macroquad](https://github.com/not-fl3/macroquad) game library. This is an experimental project — a playground for exploring 2D game development in Rust, not a polished product.

## Gameplay

<video src="docs/gameplay.mp4" autoplay loop muted playsinline width="480"></video>

## Controls
- `←` / `→` — move
- `Space` — jump (hold to auto-jump on every landing)
- `R` — restart (after game over)

## Run
```
cargo run --release
```

## Audio assets

The game expects three WAV files in `assets/`:
- `jump.wav` — jump sound effect
- `gameover.wav` — game over sound effect
- `music.wav` — looping background music

These can be (re)generated with the helper scripts in `scripts/`. See `scripts/README.md` for details.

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
