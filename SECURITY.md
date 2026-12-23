# Security Policy

## Supported Versions

Security updates are provided only for the current stable release of **Tele2Runner**:

| Version       | Supported          |
| ------------- | ------------------ |
| 1.1 >         | :white_check_mark: |
| 1.0.x         | :white_check_mark: |
| 1.0 beta 1–2  | :x:                |
| < 1.0         | :x:                |

## Reporting a Vulnerability

If you discover a security vulnerability in **Tele2Runner** (for example, in the Rust core, native Win32 installer/updater, cache handling, or embedded assets), please **do not** open a public issue.

Instead, report it privately via GitHub Security Advisories:
- Go to the **Security** tab of `Tele2Runner-Team/Tele2Runner` → **Report a vulnerability**.

Please include:
- The affected version (e.g. `1.0.0`) and Windows version.
- Steps to reproduce or a minimal proof of concept.
- Potential impact and any suggested fix.

### What to Expect
- **Acknowledgment:** within **3–5 days** after your report is received.
- **Assessment & fix:** if the issue is confirmed, we will work on a patch release in the `1.0.x`, `1.1 >` line and publish an update with credit (if requested).
- **Declined reports:** if the issue is outside scope or cannot be reproduced, we will reply with a brief explanation.
