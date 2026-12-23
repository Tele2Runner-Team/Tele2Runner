#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use std::env;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use tele2runner_core::extras::{open_achievements_window, open_log_viewer_window, open_minigame_window, open_steam_manager_window};
use tele2runner_core::gui::{open_bottle_window, open_settings_window, open_tutorial_window, ProgressWindow};
use tele2runner_core::player::open_media_player_window;
use tele2runner_core::{
    check_github_updates, format_update_message, open_url_in_browser, tr_runner, tr_tray, tr_update,
    apply_process_priority, archive_all_bins, backup_config_file, beep_done, benchmark_cache_disk, check_drives_status, cleanup_expired_bins, clear_all_bins, close_steam_window_to_tray, deep_clean_cache, kill_steam_tree, restart_explorer, restore_latest_backup,
    collect_files, decompress_xz_if_needed, format_eta, format_stats_summary,
    get_daily_quote, human_size, load_config, log_line, roll_quote, show_popup, Config,
};

const TEMP_EXTS: &[&str] = &[".tmp", ".temp", ".bak", ".lock", ".log", ".part", ".crdownload"];

fn is_temp_file(path: &Path) -> bool {
    let lower = path.file_name().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    TEMP_EXTS.iter().any(|ext| lower.ends_with(ext))
}

fn is_on_virtual_drive(path: &Path, virtual_drive: &str) -> bool {
    let p = path.to_string_lossy().to_uppercase();
    let v = virtual_drive.trim().trim_end_matches('\\').to_uppercase();
    !v.is_empty() && p.starts_with(&v)
}

fn cache_path_for(src: &Path, cfg: &Config) -> PathBuf {
    let s = src.to_string_lossy();
    let v = cfg.virtual_drive.trim().trim_end_matches('\\');
    let rel = if s.to_uppercase().starts_with(&v.to_uppercase()) {
        s[v.len()..].trim_start_matches(['\\', '/'])
    } else {
        s.trim_start_matches(['\\', '/'])
    };
    cfg.cache_dir.join(rel)
}

fn should_skip_unity_file(path: &Path, cfg: &Config) -> bool {
    if !cfg.smart_skip_unity {
        return false;
    }
    let s = path.to_string_lossy().to_lowercase();
    s.contains("_data\\il2cpp_data\\") && s.ends_with(".bak")
}

fn needs_copy(src: &Path, dst: &Path) -> bool {
    let Ok(s_meta) = fs::metadata(src) else { return false; };
    let Ok(d_meta) = fs::metadata(dst) else { return true; };
    if s_meta.len() != d_meta.len() {
        return true;
    }
    match (s_meta.modified(), d_meta.modified()) {
        (Ok(sm), Ok(dm)) => sm > dm,
        _ => false,
    }
}

fn copy_file_chunked_ui(
    src: &Path,
    dst: &Path,
    chunk_mb: usize,
    ui: &mut Option<ProgressWindow>,
    done_before: u64,
    total_bytes: u64,
    started: Instant,
    cfg: &Config,
) -> io::Result<(u64, bool)> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut reader = File::open(src)?;
    let mut writer = File::create(dst)?;
    let mut buf = vec![0u8; chunk_mb.max(1) * 1024 * 1024];
    let mut total: u64 = 0;
    let file_name = src.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();

    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        writer.write_all(&buf[..n])?;
        total += n as u64;

        if let Some(win) = ui.as_mut() {
            let cur_done = done_before + total;
            let pct = if total_bytes > 0 { ((cur_done * 100) / total_bytes).min(100) as u32 } else { 100 };
            let elapsed = started.elapsed().as_secs_f64().max(0.001);
            let bps = cur_done as f64 / elapsed;
            let speed_mb = bps / (1024.0 * 1024.0);
            let rem_bytes = total_bytes.saturating_sub(cur_done) as f64;
            let eta_secs = if bps > 1.0 { (rem_bytes / bps) as u64 } else { 0 };

            let mut det = format!("{} / {} ({}%)", human_size(cur_done), human_size(total_bytes), pct);
            if cfg.show_speed {
                let mb_u = match cfg.language.as_str() { "ru" | "uk" => "МБ/с", "fr" => "Mo/s", _ => "MB/s" };
                det.push_str(&format!(" • {:.1} {}", speed_mb, mb_u));
            }
            if cfg.show_eta {
                let eta_u = match cfg.language.as_str() { "en" => "ETA", "it" => "rimanente", "ja" => "残り", "zh" => "剩余", "de" => "Rest", "fr" => "restant", "es" => "restante", "uk" => "залишилось", _ => "осталось" };
                det.push_str(&format!(" • {} ~{}", eta_u, format_eta(eta_secs)));
            }
            let alive = win.update(pct, &format!("{} {}: {}", match cfg.language.as_str() { "en" => "From", "it" => "Da", "ja" => "元", "zh" => "从", "de" => "Von", "fr" => "Depuis", "es" => "Desde", "uk" => "З диска", _ => "С диска" }, cfg.virtual_drive, file_name), &det, cfg.show_percent_in_title, &cfg.wait_title);
            if !alive {
                return Ok((total, true));
            }
        }
    }
    writer.flush()?;
    Ok((total, false))
}

fn sync_dir_to_cache(src_dir: &Path, dst_dir: &Path, target_name: &str, cfg: &Config) -> (usize, u64, bool) {
    let mut files = Vec::new();
    collect_files(src_dir, &mut files);

    let mut queue: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut total_bytes: u64 = 0;
    for src in &files {
        if should_skip_unity_file(src, cfg) {
            continue;
        }
        let Ok(rel) = src.strip_prefix(src_dir) else { continue; };
        let dst = dst_dir.join(rel);
        if needs_copy(src, &dst) {
            total_bytes += fs::metadata(src).map(|m| m.len()).unwrap_or(0);
            queue.push((src.clone(), dst));
        }
    }

    if queue.is_empty() && cfg.skip_ui_if_cached {
        return (0, 0, false);
    }

    let (quote, is_rare) = roll_quote();
    let q_display = if is_rare { format!("✨ {}", quote) } else { quote };
    let mut ui = if !queue.is_empty() || !cfg.skip_ui_if_cached {
        Some(ProgressWindow::new(target_name, cfg, &q_display))
    } else {
        None
    };

    let mut copied = 0usize;
    let mut done_bytes = 0u64;
    let mut cancelled = false;
    let started = Instant::now();

    for (src, dst) in queue {
        match copy_file_chunked_ui(&src, &dst, cfg.chunk_mb, &mut ui, done_bytes, total_bytes, started, cfg) {
            Ok((n, was_cancelled)) => {
                copied += 1;
                done_bytes += n;
                if was_cancelled {
                    cancelled = true;
                    break;
                }
            }
            Err(e) => {
                log_line(cfg, &format!("Ошибка копирования {}: {}", src.display(), e));
            }
        }
    }

    if let Some(win) = ui {
        win.close();
    }
    (copied, done_bytes, cancelled)
}

fn sync_back_changes(cache_root: &Path, vdrive_root: &Path, started_at: std::time::SystemTime, cfg: &Config) {
    if !cfg.sync_back_to_vdrive {
        return;
    }
    let mut files = Vec::new();
    collect_files(cache_root, &mut files);
    for src in files {
        if cfg.ignore_temp_sync_back && is_temp_file(&src) {
            continue;
        }
        let Ok(meta) = fs::metadata(&src) else { continue; };
        if !meta.modified().map(|m| m > started_at).unwrap_or(false) {
            continue;
        }
        let Ok(rel) = src.strip_prefix(cache_root) else { continue; };
        let dst = vdrive_root.join(rel);
        if needs_copy(&src, &dst) {
            if let Some(parent) = dst.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Ok(n) = fs::copy(&src, &dst) {
                log_line(cfg, &format!("SYNC-BACK: {} ({})", dst.display(), human_size(n)));
            }
        }
    }
}

fn decompress_matching_xz_bins(cfg: &Config) {
    let mut files = Vec::new();
    collect_files(&cfg.bin_dir, &mut files);
    for f in files {
        let low = f.file_name().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
        if low.ends_with(".t2bin.xz") {
            let _ = decompress_xz_if_needed(&f, cfg);
        }
    }
}

fn main() {
    let cfg = load_config();
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() || args.iter().any(|a| a == "--settings") {
        open_settings_window();
        return;
    }
    if args.iter().any(|a| a == "--version") {
        show_popup("Tele2Runner", "Tele2Runner 1.2.0 Full-Rust Ultimate (0 консолей, 0 Python GUI)");
        return;
    }
    if args.iter().any(|a| a == "--preview") {
        let msg = "Tele2Runner 1.2.0 — Полный предпоказ всех функций:\n\n• Ядро кэширования (0 консолей, чистый Rust + Win32)\n• 5 вкладок настроек (--settings): Основные, Кэш и скорость, Steam, Темы и логи, Профили и ещё\n• 4 темы (Telegram, Dark, Midnight, Light) и 4 быстрых профиля\n• Нативное окно прогресса с GDI-баром, скоростью, ETA, цитатой и троттлингом ~50 мс\n• Нативный медиа-плеер (--player) с 5 озвученными MP4-уроками\n• Анимированное видео-обучение (--tutorial)\n• Бутылка удачи (--bottle) и мини-игра «Поймай пакет (+50 МБ)» (--minigame)\n• Достижения и статистика (--achievements)\n• Менеджер игр Steam с поиском и Pin/Unpin (--steam-manager)\n• Живые логи (--logs), бенчмарк D: (--bench), проверка дисков (--check-drives)\n• Архивация .t2bin (.xz), очистка TTL, глубокая очистка (--deep-clean)\n• Бэкап/восстановление конфига (--backup-config / --restore-backup)\n• Аварийные утилиты: Убить Steam (--kill-steam) и Рестарт Проводника (--restart-explorer)\n• Фирменная иконка tele2runner.ico в трее и меню Проводника";
        show_popup("Полный предпоказ — Tele2Runner 1.2.0", msg);
        return;
    }
    if args.iter().any(|a| a == "--player") { open_media_player_window(); return; }
    if args.iter().any(|a| a == "--tutorial") {
        open_tutorial_window();
        return;
    }
    if args.iter().any(|a| a == "--bottle") {
        open_bottle_window();
        return;
    }
    if args.iter().any(|a| a == "--bench") {
        show_popup(tr_runner(&cfg.language, "bench_title"), &benchmark_cache_disk(&cfg));
        return;
    }
    if args.iter().any(|a| a == "--check-updates") {
        let l = cfg.language.as_str();
        match check_github_updates(true) {
            Ok(info) => {
                let text = format_update_message(&info, l);
                show_popup(tr_update(l, "title"), &text);
                if info.has_update {
                    open_url_in_browser(&info.html_url);
                }
            }
            Err(e) if e == "NONE" => show_popup(tr_update(l, "title"), tr_update(l, "no_rel")),
            Err(e) => show_popup(tr_update(l, "title"), &format!("{}:\n{}", tr_update(l, "err_net"), e)),
        }
        return;
    }

    if args.iter().any(|a| a == "--version") {
        show_popup("Tele2Runner 1.2.0", "Tele2Runner 1.2.0\nBuild: Stable Release 1.2.0\nPure Rust + Native Win32 API (zero external crates)\nModules: 12 | Languages: 18");
        return;
    }

    if args.iter().any(|a| a == "--diag") {
        let rep = tele2runner_core::diagnostics::run_full_diagnostics(&cfg);
        show_popup("Tele2Runner 1.2.0 — Diagnostics", &tele2runner_core::diagnostics::format_diagnostic_report(&rep));
        return;
    }

    if args.iter().any(|a| a == "--telemetry") {
        let store = tele2runner_core::telemetry::sample_closed_beta_snapshot();
        show_popup("Tele2Runner 1.2.0 — Telemetry (Local)", &store.format_summary());
        return;
    }

    if args.iter().any(|a| a == "--schedule") {
        let sched = tele2runner_core::scheduler::TaskScheduler::default_closed_beta();
        show_popup("Tele2Runner 1.2.0 — Scheduler", &sched.format_table());
        return;
    }

    if args.iter().any(|a| a == "--profiles") {
        show_popup("Tele2Runner 1.2.0 — Profiles", &tele2runner_core::profiles::format_presets_table());
        return;
    }

    if args.iter().any(|a| a == "--dev" || a == "--dev-panel") {
        tele2runner_core::dev_ui_editor::open_dev_panel_window();
        return;
    }

    if args.iter().any(|a| a == "--dev-status") {
        show_popup("Tele2Runner 1.2.0 — Developer Mode", &tele2runner_core::dev_mode::format_dev_status());
        return;
    }

    if args.iter().any(|a| a == "--dev-ui-editor") {
        tele2runner_core::dev_ui_editor::open_dev_ui_editor();
        return;
    }

    if args.iter().any(|a| a == "--release-stats") {
        show_popup("Tele2Runner 1.2.0 — Download Statistics", &tele2runner_core::release_stats::format_release_stats_report());
        return;
    }

    if args.iter().any(|a| a == "--ui-config" || a == "--ui") {
        show_popup("Tele2Runner 1.2.0 — UI Theme & Layout", &tele2runner_core::ui_config::format_ui_config_summary());
        return;
    }

    if args.iter().any(|a| a == "--audit") {
        show_popup("Tele2Runner 1.2.0 — Audit Log", &tele2runner_core::audit_log::sample_audit_report());
        return;
    }

    if args.iter().any(|a| a == "--bench-suite") {
        show_popup("Tele2Runner 1.2.0 — Benchmarks", &tele2runner_core::bench_suite::format_benchmark_report());
        return;
    }

    if args.iter().any(|a| a == "--dev-login") {
        tele2runner_core::dev_mode::open_github_auth_window();
        return;
    }

    if args.iter().any(|a| a == "--verify") {
        show_popup("Tele2Runner 1.2.0 — Integrity", &tele2runner_core::integrity::run_self_test());
        return;
    }

    if args.iter().any(|a| a == "--check-drives") {
        show_popup(tr_runner(&cfg.language, "drives_title"), &check_drives_status(&cfg));
        return;
    }
    if args.iter().any(|a| a == "--clean-bins") {
        let n = clear_all_bins(&cfg);
        show_popup(tr_runner(&cfg.language, "clean_bins"), &format!("{}: {}", tr_runner(&cfg.language, "deleted_files"), n));
        return;
    }
    if args.iter().any(|a| a == "--achievements") { open_achievements_window(); return; }
    if args.iter().any(|a| a == "--minigame") { open_minigame_window(); return; }
    if args.iter().any(|a| a == "--logs") { open_log_viewer_window(); return; }
    if args.iter().any(|a| a == "--steam-manager") { open_steam_manager_window(); return; }
    if args.iter().any(|a| a == "--deep-clean") {
        let (n, b) = deep_clean_cache(&cfg);
        show_popup(tr_runner(&cfg.language, "deep_clean"), &format!("{}: {}\n{}: {}", tr_runner(&cfg.language, "junk_deleted"), n, tr_runner(&cfg.language, "freed"), human_size(b)));
        return;
    }
    if args.iter().any(|a| a == "--kill-steam") { kill_steam_tree(); return; }
    if args.iter().any(|a| a == "--restart-explorer") { restart_explorer(); return; }
    if args.iter().any(|a| a == "--backup-config") {
        match backup_config_file() {
            Ok(p) => show_popup(tr_runner(&cfg.language, "backup_title"), &format!("{}:\n{}", tr_runner(&cfg.language, "saved_to"), p.display())),
            Err(e) => show_popup(tr_runner(&cfg.language, "backup_err"), &e),
        }
        return;
    }
    if args.iter().any(|a| a == "--restore-backup") {
        match restore_latest_backup() {
            Ok(p) => show_popup(tr_runner(&cfg.language, "restore_title"), &format!("{}:\n{}", tr_runner(&cfg.language, "restored_from"), p.display())),
            Err(e) => show_popup(tr_runner(&cfg.language, "err_title"), &e),
        }
        return;
    }
    if args.iter().any(|a| a == "--stats") {
        show_popup(tr_tray(&cfg.language, "p_stats"), &format_stats_summary(&cfg));
        return;
    }
    if args.iter().any(|a| a == "--daily-quote") {
        show_popup(tr_tray(&cfg.language, "p_daily"), &get_daily_quote());
        return;
    }
    if args.iter().any(|a| a == "--quote") {
        let (q, is_rare) = roll_quote();
        let title = if is_rare { tr_tray(&cfg.language, "p_rare") } else { tr_tray(&cfg.language, "p_quote") };
        show_popup(title, &q);
        return;
    }
    if args.iter().any(|a| a == "--clean-ttl") {
        let n = cleanup_expired_bins(&cfg);
        show_popup(tr_tray(&cfg.language, "p_ttl"), &format!("{}: {}", tr_tray(&cfg.language, "p_ttl_msg"), n));
        return;
    }
    if args.iter().any(|a| a == "--archive-bins") {
        let n = archive_all_bins(&cfg);
        show_popup(tr_runner(&cfg.language, "archive_title"), &format!("{}: {}", tr_runner(&cfg.language, "archived_files"), n));
        return;
    }
    if args.iter().any(|a| a == "--clean-cache") {
        let _ = fs::remove_dir_all(&cfg.cache_dir);
        let _ = fs::create_dir_all(&cfg.cache_dir);
        log_line(&cfg, "Кэш очищен вручную (--clean-cache).");
        show_popup("Tele2Runner", &format!("{}:\n{}", tr_runner(&cfg.language, "cache_cleared"), cfg.cache_dir.display()));
        return;
    }

    let _ = cleanup_expired_bins(&cfg);

    let mut wait_for_exit = false;
    let mut target_idx: Option<usize> = None;
    for (i, a) in args.iter().enumerate() {
        if a == "--wait" && target_idx.is_none() {
            wait_for_exit = true;
        } else if a == "--" {
            if i + 1 < args.len() {
                target_idx = Some(i + 1);
            }
            break;
        } else if target_idx.is_none() {
            target_idx = Some(i);
            break;
        }
    }

    let Some(t_idx) = target_idx else {
        open_settings_window();
        return;
    };

    let target = PathBuf::from(&args[t_idx]);
    let target_name = target.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "game.exe".into());
    let game_args = &args[t_idx + 1..];

    let launch_exe: PathBuf;
    let launch_cwd: Option<PathBuf>;
    let mut sync_pair: Option<(PathBuf, PathBuf)> = None;

    if is_on_virtual_drive(&target, &cfg.virtual_drive) {
        decompress_matching_xz_bins(&cfg);
        let cached_exe = cache_path_for(&target, &cfg);
        let src_dir = target.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
        let dst_dir = cached_exe.parent().unwrap_or(&cfg.cache_dir).to_path_buf();

        log_line(&cfg, &format!("START: {} -> {}", target.display(), cached_exe.display()));
        let (_copied, _bytes, cancelled) = sync_dir_to_cache(&src_dir, &dst_dir, &target_name, &cfg);
        if cancelled {
            log_line(&cfg, "CANCELLED пользователем.");
            return;
        }
        if cfg.beep_on_done {
            beep_done();
        }
        sync_pair = Some((dst_dir.clone(), src_dir));
        launch_exe = cached_exe;
        launch_cwd = Some(dst_dir);
    } else {
        launch_exe = target.clone();
        launch_cwd = target.parent().map(|p| p.to_path_buf());
    }

    if cfg.close_steam_window {
        close_steam_window_to_tray(&cfg);
    }
    if cfg.launch_delay_sec > 0 {
        thread::sleep(Duration::from_secs(cfg.launch_delay_sec));
    }

    let launch_time = std::time::SystemTime::now();
    let mut cmd = Command::new(&launch_exe);
    cmd.args(game_args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    if let Some(cwd) = &launch_cwd {
        cmd.current_dir(cwd);
    }

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            let msg = format!("{} {}: {}", tr_runner(&cfg.language, "launch_failed"), launch_exe.display(), e);
            log_line(&cfg, &msg);
            if cfg.open_cache_on_error { let _ = Command::new("explorer.exe").arg(&cfg.cache_dir).spawn(); }
            show_popup(tr_runner(&cfg.language, "launch_err"), &msg);
            return;
        }
    };

    apply_process_priority(&child, &cfg.process_priority);

    if wait_for_exit {
        let status = child.wait();
        log_line(&cfg, &format!("EXIT: {} -> {:?}", launch_exe.display(), status.map(|s| s.code())));
        if let Some((cache_root, vdrive_root)) = sync_pair {
            sync_back_changes(&cache_root, &vdrive_root, launch_time, &cfg);
            if cfg.cleanup_on_exit {
                let _ = fs::remove_dir_all(&cache_root);
                log_line(&cfg, &format!("CLEANUP: удалён кэш {}", cache_root.display()));
            }
        }
        if cfg.archive_bin_after_exit {
            let _ = archive_all_bins(&cfg);
        }
    }
}
