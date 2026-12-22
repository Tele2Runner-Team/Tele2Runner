# Accessibility

We want **Tele2Runner** to be practical and usable for as many people as possible, whether you use the Windows app, the installer, the command line, or contribute on GitHub. This document explains what we focus on, what currently has limitations, and how to report any barrier you run into.

## Priorities

Because **Tele2Runner** is built with the native Windows API (Win32) and offers a command-line interface alongside the desktop window and tray menu, we focus on:

- **Language support:** clear interface strings across **18 languages** (managed in `rust_core/src/i18n.rs`), so more people can use the tool in their preferred language.
- **Keyboard and CLI access:** core workflows (such as running diagnostics with `--diag` and checking updates with `--check-updates`) can be used directly from the command line without relying only on the mouse or system tray.
- **Readable layout and native controls:** using standard Windows controls so system font scaling, high-contrast themes, and built-in assistive tools have a consistent baseline.

These are ongoing goals rather than a certified accessibility audit.

## Contributor expectations

When changing user-facing text, controls, or installer flows:

- Keep labels clear and plain, avoiding jargon or symbols-only buttons without text descriptions.
- Update localization strings in `rust_core/src/i18n.rs` (at least English and Russian) when adding or renaming interface elements.
- Briefly note in your pull request if you tested keyboard navigation, resizing/scaling, or the CLI equivalent for the change.

## Reporting accessibility issues

If something makes **Tele2Runner** hard or impossible to use, please open a **GitHub Issue** in `Tele2Runner-Team/Tele2Runner`.

Helpful details (all optional — you never need to share personal or medical details):
- Which part was affected (installer, Settings window, tray menu, media player, or CLI).
- What you tried to do and what happened instead.
- Your Windows version, language setting, and any assistive tool or keyboard-only setup you were using.
- Screenshots or short clips are optional.

### Severity

Maintainers may label reported barriers during triage:
- **High:** blocks a core task completely (for example, cannot install, open settings, or run a required action without a workaround).
- **Medium:** makes a task noticeably harder, though a workaround exists (for example, via the CLI or config file).
- **Low:** minor discomfort or clarity issue (for example, truncated translated text or unclear button wording).

### How we respond

We aim to acknowledge new accessibility issues within **3–5 days**, share any available workaround (such as a CLI flag or `config.json` option), and follow up when a fix is ready to test in a new release.

## Ownership and maintenance

Accessibility in **Tele2Runner** is maintained by the **Tele2Runner-Team** repository maintainers. This statement is reviewed alongside major releases (such as `1.0.x`, `1.1 >`).

## Supported environments

- **Desktop app & installer:** Windows (native Win32 UI + Python Tkinter installer).
- **Input methods:** mouse and standard keyboard; core actions are also available via CLI flags.
- **Languages:** 18 interface languages in the installer and Rust core.

Combinations with specific screen readers or custom assistive software have not yet been formally evaluated — reports from real-world setups are welcome.

## Known limitations

- **Tutorial videos:** the embedded MP4 tutorial videos currently do not include captions or transcripts (English and Russian video sets are bundled separately).
- **Formal screen-reader testing:** the native Win32 Settings window, tray menu, and built-in media player have not yet undergone a full screen-reader evaluation.
- **System tray access:** interacting with the tray icon can be inconvenient with keyboard only; most actions are available through the Settings window or CLI flags instead.

## Feedback and improvements

If you have suggestions for improving this statement or making **Tele2Runner** easier to use, feel free to open an issue or pull request in `Tele2Runner-Team/Tele2Runner`. For active barriers that stop you from completing a task, please use the reporting steps above.
