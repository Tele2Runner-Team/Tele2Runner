# Tele2Runner 1.0 beta 1 (Full-Rust Ultimate)

Lightweight Tele2 Drive utility rewritten in pure Rust + native Win32 API (zero external crates, zero Python runtime GUI).

## Languages (9)
`ru` · `en` · `it` · `ja` · `zh` · `de` · `fr` · `es` · `uk`

## Repository Layout
- `setup_tele2_runner_ultra_rust_1.0.beta1.py` — GUI installer (Tkinter, stdlib only) with CLI fallback (`--cli`, `--export`, `--uninstall`, `--gnu`, `--lang=<code>`)
- `rust_core/` — full Rust workspace (`Cargo.toml`, `src/lib.rs`, `src/gui.rs`, `src/extras.rs`, `src/player.rs`, `src/bin/runner.rs`, `src/bin/tray.rs`)
- `assets/tele2runner.ico` — application icon
- `assets/tutorial_videos/` — 5 embedded MP4 tutorial videos
- `config.example.json` — default configuration template
- `quotes.txt` — default quotes list

## Build & Install (Windows)
Run the installer directly:
```bash
python setup_tele2_runner_ultra_rust_1.0.beta1.py
```
Or build the Rust core manually:
```bash
cd rust_core
cargo build --release
```
