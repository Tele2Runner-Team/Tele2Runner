#![allow(dead_code)]

use std::fs;
use std::path::Path;

use crate::{config_path, dir_size, free_space_for, human_size, log_path, Config};
use crate::i18n::{find_language, is_supported_language, language_count};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Ok,
    Warn,
    Error,
}

impl Severity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Severity::Ok => "OK",
            Severity::Warn => "WARN",
            Severity::Error => "ERR",
        }
    }
}

#[derive(Clone, Debug)]
pub struct DiagnosticCheck {
    pub id: &'static str,
    pub label: String,
    pub severity: Severity,
    pub detail: String,
}

#[derive(Clone, Debug)]
pub struct DiagnosticReport {
    pub app_version: &'static str,
    pub language_code: String,
    pub language_name: String,
    pub health_score: u8,
    pub cache_bytes: u64,
    pub bin_bytes: u64,
    pub bin_file_count: u64,
    pub xz_file_count: u64,
    pub log_bytes: u64,
    pub checks: Vec<DiagnosticCheck>,
}

fn count_ext_files(root: &Path, ext_lower: &str) -> (u64, u64) {
    let mut count = 0u64;
    let mut bytes = 0u64;
    let Ok(rd) = fs::read_dir(root) else {
        return (0, 0);
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let (c, b) = count_ext_files(&p, ext_lower);
            count += c;
            bytes += b;
        } else if let Some(ext) = p.extension().and_then(|s| s.to_str()) {
            if ext.eq_ignore_ascii_case(ext_lower) {
                count += 1;
                bytes += entry.metadata().map(|m| m.len()).unwrap_or(0);
            }
        }
    }
    (count, bytes)
}

pub fn run_full_diagnostics(cfg: &Config) -> DiagnosticReport {
    let mut checks = Vec::new();
    let mut score: i32 = 100;

    // 1. Language check
    let lang_meta = find_language(&cfg.language);
    if is_supported_language(&cfg.language) {
        checks.push(DiagnosticCheck {
            id: "language",
            label: "Language".to_string(),
            severity: Severity::Ok,
            detail: format!("{} ({}) — {}/18", lang_meta.native_name, lang_meta.code, language_count()),
        });
    } else {
        score -= 5;
        checks.push(DiagnosticCheck {
            id: "language",
            label: "Language".to_string(),
            severity: Severity::Warn,
            detail: format!("Unknown '{}' -> fallback '{}'", cfg.language, lang_meta.code),
        });
    }

    // 2. Config file check
    let cp = config_path();
    if cp.exists() {
        let sz = fs::metadata(&cp).map(|m| m.len()).unwrap_or(0);
        checks.push(DiagnosticCheck {
            id: "config",
            label: "config.json".to_string(),
            severity: Severity::Ok,
            detail: format!("{} ({})", cp.display(), human_size(sz)),
        });
    } else {
        score -= 10;
        checks.push(DiagnosticCheck {
            id: "config",
            label: "config.json".to_string(),
            severity: Severity::Warn,
            detail: format!("Not found yet: {}", cp.display()),
        });
    }

    // 3. Virtual drive check
    let v = cfg.virtual_drive.trim().trim_end_matches('\\');
    let v_root = if v.is_empty() { "Z:\\".to_string() } else { format!("{}\\", v) };
    if Path::new(&v_root).exists() {
        checks.push(DiagnosticCheck {
            id: "vdrive",
            label: "Virtual Drive".to_string(),
            severity: Severity::Ok,
            detail: format!("{} mounted", v_root),
        });
    } else {
        score -= 20;
        checks.push(DiagnosticCheck {
            id: "vdrive",
            label: "Virtual Drive".to_string(),
            severity: Severity::Warn,
            detail: format!("{} offline / unmounted", v_root),
        });
    }

    // 4. Local cache disk free space
    let min_bytes = cfg.min_free_gb.saturating_mul(1024 * 1024 * 1024);
    let drive_probe = cfg.cache_dir.to_string_lossy().chars().take(3).collect::<String>();
    let free_opt = free_space_for(if drive_probe.len() >= 2 { &drive_probe } else { "D:\\" });
    if let Some((free_b, total_b)) = free_opt {
        let sev = if free_b < min_bytes / 2 {
            score -= 25;
            Severity::Error
        } else if free_b < min_bytes {
            score -= 10;
            Severity::Warn
        } else {
            Severity::Ok
        };
        checks.push(DiagnosticCheck {
            id: "disk_space",
            label: "Cache Disk Space".to_string(),
            severity: sev,
            detail: format!("{} {} / {} (min {} GB)", human_size(free_b), lang_meta.free_word, human_size(total_b), cfg.min_free_gb),
        });
    } else {
        score -= 10;
        checks.push(DiagnosticCheck {
            id: "disk_space",
            label: "Cache Disk Space".to_string(),
            severity: Severity::Warn,
            detail: "Unable to query free disk space".to_string(),
        });
    }

    // 5. Cache & BinCache inventory
    let cache_bytes = dir_size(&cfg.cache_dir);
    let bin_bytes = dir_size(&cfg.bin_dir);
    let (bin_file_count, _) = count_ext_files(&cfg.bin_dir, "t2bin");
    let (xz_file_count, _) = count_ext_files(&cfg.bin_dir, "xz");
    checks.push(DiagnosticCheck {
        id: "cache",
        label: "Cache Usage".to_string(),
        severity: Severity::Ok,
        detail: format!("Cache: {} | BinCache: {} (.t2bin: {}, .xz: {})", human_size(cache_bytes), human_size(bin_bytes), bin_file_count, xz_file_count),
    });

    // 6. Log file size check
    let lp = log_path();
    let log_bytes = fs::metadata(&lp).map(|m| m.len()).unwrap_or(0);
    let max_log_b = cfg.log_max_mb.saturating_mul(1024 * 1024);
    let log_sev = if cfg.enable_logging && max_log_b > 0 && log_bytes > max_log_b {
        score -= 5;
        Severity::Warn
    } else {
        Severity::Ok
    };
    checks.push(DiagnosticCheck {
        id: "log",
        label: "Log File".to_string(),
        severity: log_sev,
        detail: format!("{} (limit {} MB)", human_size(log_bytes), cfg.log_max_mb),
    });

    // 7. Worker threads & chunk sanity
    let thr_detail = if cfg.worker_threads == 0 {
        format!("auto | chunk {} MB", cfg.chunk_mb)
    } else {
        format!("{} threads | chunk {} MB", cfg.worker_threads, cfg.chunk_mb)
    };
    checks.push(DiagnosticCheck {
        id: "perf",
        label: "Performance Profile".to_string(),
        severity: Severity::Ok,
        detail: thr_detail,
    });

    // 8. Pinned games summary
    checks.push(DiagnosticCheck {
        id: "pinned",
        label: "Pinned Games".to_string(),
        severity: Severity::Ok,
        detail: if cfg.pinned_games.is_empty() {
            "0".to_string()
        } else {
            format!("{} ({})", cfg.pinned_games.len(), cfg.pinned_games.join(", "))
        },
    });

    let health_score = score.clamp(0, 100) as u8;
    DiagnosticReport {
        app_version: "1.2.0",
        language_code: lang_meta.code.to_string(),
        language_name: lang_meta.native_name.to_string(),
        health_score,
        cache_bytes,
        bin_bytes,
        bin_file_count,
        xz_file_count,
        log_bytes,
        checks,
    }
}

pub fn format_diagnostic_report(report: &DiagnosticReport) -> String {
    let mut out = format!(
        "Tele2Runner {} — System Diagnostics\nHealth Score: {}/100\nLanguage: {} ({})\n\n",
        report.app_version, report.health_score, report.language_name, report.language_code
    );
    for c in &report.checks {
        out.push_str(&format!("[{}] {}: {}\n", c.severity.as_str(), c.label, c.detail));
    }
    out
}

pub fn estimate_cache_savings_bytes(report: &DiagnosticReport) -> u64 {
    // Rough estimate of raw bytes saved by keeping archives compressed
    report.bin_bytes / 3
}

pub fn export_diagnostics_json(report: &DiagnosticReport, out_path: &Path) -> Result<(), String> {
    let mut checks_json = Vec::new();
    for c in &report.checks {
        let esc_label = c.label.replace('\\', "\\\\").replace('"', "\\\"");
        let esc_detail = c.detail.replace('\\', "\\\\").replace('"', "\\\"");
        checks_json.push(format!(
            "    {{\"id\": \"{}\", \"label\": \"{}\", \"severity\": \"{}\", \"detail\": \"{}\"}}",
            c.id, esc_label, c.severity.as_str(), esc_detail
        ));
    }
    let json = format!(
        "{{\n  \"app_version\": \"{}\",\n  \"language\": \"{}\",\n  \"health_score\": {},\n  \"cache_bytes\": {},\n  \"bin_bytes\": {},\n  \"bin_file_count\": {},\n  \"xz_file_count\": {},\n  \"log_bytes\": {},\n  \"checks\": [\n{}\n  ]\n}}\n",
        report.app_version,
        report.language_code,
        report.health_score,
        report.cache_bytes,
        report.bin_bytes,
        report.bin_file_count,
        report.xz_file_count,
        report.log_bytes,
        checks_json.join(",\n")
    );
    if let Some(parent) = out_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(out_path, json).map_err(|e| e.to_string())
}

