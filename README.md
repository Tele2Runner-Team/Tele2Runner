# Tele2Runner 1.2.0 (Full-Rust Ultimate Edition)

Pure Rust + native Win32 API (**18 modules, 11,900+ lines**, zero external crates).

## What's New in 1.2.0
- **Developer Panel (`--dev`):** native Win32 control panel with **Advanced UI Editor**, **Download Stats**, **Developer Button**, and quick buttons for Telemetry, Benchmarks, Audit Log, and Integrity Self-Test.
- **Developer-ONLY Advanced UI Editor (`src/dev_ui_editor.rs`, `--dev-ui-editor`):** strictly gated behind verified Developer Mode (`RepoOwner` or `CodeEditor`); edit theme, title, accent color, font size, window dimensions, reset defaults, or export JSON.
- **Live GitHub Release Download Stats (`src/release_stats.rs`, `--release-stats`):** fetches every release from `Tele2Runner-Team/Tele2Runner` via GitHub API and shows downloads per version, per asset, and grand total.
- **All 18 languages**, live GitHub OAuth Device Flow (`Ov23liZPBfp8mhSDGPmQ`), and open `ui_config.txt` preserved.

## Quick Start (Windows)
```bash
python setup_tele2_runner_ultra_rust_1.2.0.py --gnu
```
