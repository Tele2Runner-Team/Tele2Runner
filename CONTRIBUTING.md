# Contributing to Tele2Runner

Thank you for your interest in contributing to **Tele2Runner**! Every bug report, translation improvement, and pull request helps make the project better.

## Code of Conduct

By participating in this project, you agree to follow our [Code of Conduct](CODE_OF_CONDUCT.md).

## How to Contribute

### Reporting Bugs
Before opening a new issue, please check if the problem has already been reported. When creating a bug report, include:
- Windows version and Rust toolchain (`msvc` or `gnu`).
- Tele2Runner version (e.g. `v1.0.0`).
- Steps to reproduce and the exact error output.
- Optional: output of `tele2runner_core --diag` (JSON diagnostic report).

### Suggesting Features
Open a GitHub Issue describing the use case, proposed behavior, and how it fits the project's lightweight design.

### Submitting Pull Requests
1. Fork the repository and create a new branch from `main`.
2. Keep changes focused and well-structured.
3. Make sure the project builds cleanly on Windows:
   ```bash
   cd rust_core
   cargo build --release
