# Tele2Runner 1.1.0 (Full-Rust Ultimate Edition)

Lightweight Tele2 Drive caching utility written in pure Rust + native Win32 API (**zero external crates**).

## What's New in 1.1.0
- **16 Rust modules (~11,500+ lines of pure Rust, zero external crates).**
- **18 supported languages** (`rust_core/src/i18n.rs`).
- **Customizable UI Theme & Layout for everyone** (`rust_core/src/ui_config.rs`): 5 themes (`light`, `dark`, `ocean_blue`, `tele2_slate`, `high_contrast`), font size, window dimensions, compact mode, custom title & accent color — editable in `ui_config.txt` without needing GitHub sign-in (`--ui-config`).
- **Developer Mode with live GitHub OAuth Device Flow window** (`rust_core/src/dev_mode.rs`): separates Repository Creator (`@gckhjhnhcvz-gif`) from Code Editor (`DEV_CODE_EDIT_UNLOCKED = true`), auto-copies code, opens browser via native Win32 `ShellExecuteW`, polls in background, and switches tray button label across all 18 languages.
- **Built-in engines:** `telemetry.rs`, `scheduler.rs`, `integrity.rs` (pure-Rust SHA-256 & CRC-32), `profiles.rs`, `audit_log.rs`, `bench_suite.rs`, `diagnostics.rs`.
- **New CLI flags:** `--ui-config`, `--dev`, `--dev-login`, `--audit`, `--bench-suite`, `--telemetry`, `--schedule`, `--profiles`, `--verify`, `--diag`, `--version`.

## Quick Start (Windows)
```bash
python setup_tele2_runner_ultra_rust_1.1.0.py
```
If MSVC runs low on memory, use `--gnu`:
```bash
python setup_tele2_runner_ultra_rust_1.1.0.py --gnu
```
