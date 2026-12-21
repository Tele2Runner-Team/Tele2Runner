# Tele2Runner 1.0 beta 2 (Full-Rust Ultimate)

Lightweight Tele2 Drive caching utility written in pure Rust + native Win32 API (zero external crates, zero Python runtime GUI).

Repository: https://github.com/gckhjhnhcvz-gif/Tele2Runner

## What's New in 1.0 beta 2
- **Built-in GitHub Update Checker** (zero external crates!): checks `gckhjhnhcvz-gif/Tele2Runner` releases (including pre-releases) via PowerShell/TLS 1.2 in Rust (`--check-updates`, Settings window button, and Tray menu item) and via `urllib.request` in the Python GUI installer.
- Localized all `runner.rs` CLI & status popups across all 9 languages via `tr_runner()`.
- Includes `.gitattributes` so GitHub properly highlights **Rust** alongside **Python**.
- MIT `LICENSE` and both English (`assets/tutorial_videos/`) and Russian (`assets/tutorial_videos_ru/`) tutorial sets.

## Languages (9)
`ru` · `en` · `it` · `ja` · `zh` · `de` · `fr` · `es` · `uk`

## Quick Start (Windows)
```bash
python setup_tele2_runner_ultra_rust_1.0.beta2.py
```
Or build the Rust core manually:
```bash
cd rust_core
cargo build --release
```
