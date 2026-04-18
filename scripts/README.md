# Scripts

Helper scripts for (re)generating the game's audio assets.

## Files
- `gen_sounds.py` — generates `jump.wav` and `gameover.wav`
- `gen_music.py` — generates `music.wav` (~32s sci-fi loop)

## Usage

Run from the project root (or anywhere — paths are resolved relative to the script location):

```
python3 scripts/gen_sounds.py
python3 scripts/gen_music.py
```

Output is written to `../assets/` (created automatically if missing).

No third-party dependencies — only the Python standard library (`wave`, `struct`, `math`, `random`).
