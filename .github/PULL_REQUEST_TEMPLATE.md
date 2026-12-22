## Summary
Describe what changed and why.

## Type of Change
- [ ] Bug fix
- [ ] New feature
- [ ] Localization update (`rust_core/src/i18n.rs`)
- [ ] Documentation / Community files
- [ ] Build / Packaging / Installer

## Checklist
- [ ] `rust_core/Cargo.toml` stays free of external crates (pure Rust + Win32 API).
- [ ] Builds cleanly on Windows (`cargo build --release`, or `--gnu` if MSVC hits memory limits).
- [ ] Updated `rust_core/src/i18n.rs` (English and Russian at minimum) for any new or changed UI text.
- [ ] Tested keyboard navigation / CLI equivalents (`--diag`, `--check-updates`) when touching user-facing flows.
- [ ] No embedded binary assets or configs were broken or leaked.

## Testing Notes
- Windows version:
- Rust toolchain (`msvc` / `gnu`):
- What was tested:
