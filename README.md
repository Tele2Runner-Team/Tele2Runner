# Tele2Runner 1.0.0 (Full-Rust Ultimate)

Lightweight Tele2 Drive caching utility written in pure Rust + native Win32 API (zero external crates, zero Python runtime GUI).

Repository: https://github.com/Tele2Runner-Team/Tele2Runner

## What's New in 1.0.0
- **18 Languages** (+9 new languages added in `rust_core/src/i18n.rs`):
  `ru` · `en` · `it` · `ja` · `zh` · `de` · `fr` · `es` · `uk` · `pl` · `pt` · `tr` · `ko` · `nl` · `sv` · `cs` · `ro` · `kk`
- **New Pure-Rust Diagnostics Engine (`rust_core/src/diagnostics.rs`):** health score (0–100), virtual drive check, disk space check, `.t2bin`/`.xz` inventory, log size check, JSON export, and `--diag` CLI flag.
- **Built-in GitHub Update Checker:** targets `Tele2Runner-Team/Tele2Runner` releases (Settings button, Tray menu item, `--check-updates`).
- Auto-restart on Save, MIT `LICENSE`, `.gitattributes`, and EN + RU tutorial videos.

## Quick Start (Windows)
```bash
python setup_tele2_runner_ultra_rust_1.0.0.py
```
Or build the Rust core manually:
```bash
cd rust_core
cargo build --release
```
