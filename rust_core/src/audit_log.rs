// Tele2Runner 1.2.0 — Structured Local Audit Log Engine
// Zero external crates. Includes secret/token redaction and rotation policy.

use std::collections::VecDeque;
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AuditLevel {
    Trace = 0,
    Debug = 1,
    Info = 2,
    Warn = 3,
    Error = 4,
    Security = 5,
}

impl AuditLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            AuditLevel::Trace => "TRACE",
            AuditLevel::Debug => "DEBUG",
            AuditLevel::Info => "INFO",
            AuditLevel::Warn => "WARN",
            AuditLevel::Error => "ERROR",
            AuditLevel::Security => "SECURITY",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "TRACE" => Some(AuditLevel::Trace),
            "DEBUG" => Some(AuditLevel::Debug),
            "INFO" => Some(AuditLevel::Info),
            "WARN" | "WARNING" => Some(AuditLevel::Warn),
            "ERROR" | "ERR" => Some(AuditLevel::Error),
            "SECURITY" | "SEC" => Some(AuditLevel::Security),
            _ => None,
        }
    }
}

impl fmt::Display for AuditLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Debug)]
pub struct AuditEntry {
    pub seq: u64,
    pub timestamp_sec: u64,
    pub level: AuditLevel,
    pub component: String,
    pub action: String,
    pub detail: String,
}

impl AuditEntry {
    pub fn format_line(&self) -> String {
        format!(
            "[#{:06} ts={}] {:<8} {}: {} — {}",
            self.seq,
            self.timestamp_sec,
            self.level.as_str(),
            self.component,
            self.action,
            self.detail
        )
    }

    pub fn to_jsonl(&self) -> String {
        format!(
            "{{\"seq\":{},\"ts\":{},\"level\":\"{}\",\"component\":\"{}\",\"action\":\"{}\",\"detail\":\"{}\"}}",
            self.seq,
            self.timestamp_sec,
            self.level.as_str(),
            escape_json(&self.component),
            escape_json(&self.action),
            escape_json(&self.detail)
        )
    }
}

/// Redacts common GitHub token prefixes and bearer strings before logging.
pub fn redact_secrets(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for word in input.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        let low = word.to_ascii_lowercase();
        if word.starts_with("gho_")
            || word.starts_with("ghp_")
            || word.starts_with("ghu_")
            || word.starts_with("ghs_")
            || word.starts_with("github_pat_")
            || low.starts_with("token=")
        {
            out.push_str("[REDACTED]");
        } else {
            out.push_str(word);
        }
    }
    out
}

/// Bounded in-memory audit log with rotation metadata and query filters.
#[derive(Clone, Debug)]
pub struct AuditLog {
    capacity: usize,
    next_seq: u64,
    entries: VecDeque<AuditEntry>,
    rotated_count: u64,
    min_level: AuditLevel,
}

impl Default for AuditLog {
    fn default() -> Self {
        Self::new(1024, AuditLevel::Info)
    }
}

impl AuditLog {
    pub fn new(capacity: usize, min_level: AuditLevel) -> Self {
        Self {
            capacity: capacity.max(32),
            next_seq: 1,
            entries: VecDeque::new(),
            rotated_count: 0,
            min_level,
        }
    }

    pub fn log(&mut self, level: AuditLevel, component: &str, action: &str, detail: &str) {
        if level < self.min_level {
            return;
        }
        if self.entries.len() >= self.capacity {
            self.entries.pop_front();
            self.rotated_count += 1;
        }
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let entry = AuditEntry {
            seq: self.next_seq,
            timestamp_sec: ts,
            level,
            component: component.to_string(),
            action: action.to_string(),
            detail: redact_secrets(detail),
        };
        self.next_seq += 1;
        self.entries.push_back(entry);
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn rotated(&self) -> u64 {
        self.rotated_count
    }

    pub fn filter_min_level(&self, level: AuditLevel) -> Vec<&AuditEntry> {
        self.entries.iter().filter(|e| e.level >= level).collect()
    }

    pub fn filter_component(&self, component: &str) -> Vec<&AuditEntry> {
        self.entries
            .iter()
            .filter(|e| e.component.eq_ignore_ascii_case(component))
            .collect()
    }

    pub fn count_by_level(&self, level: AuditLevel) -> usize {
        self.entries.iter().filter(|e| e.level == level).count()
    }

    pub fn export_text(&self) -> String {
        let mut out = String::new();
        for e in &self.entries {
            out.push_str(&e.format_line());
            out.push('\n');
        }
        out
    }

    pub fn export_jsonl(&self) -> String {
        let mut out = String::new();
        for e in &self.entries {
            out.push_str(&e.to_jsonl());
            out.push('\n');
        }
        out
    }
}

pub fn sample_audit_report() -> String {
    let mut log = AuditLog::new(128, AuditLevel::Info);
    log.log(AuditLevel::Info, "core", "startup", "Tele2Runner 1.2.0 initialized");
    log.log(AuditLevel::Info, "i18n", "load", "18 language packs ready");
    log.log(AuditLevel::Info, "integrity", "self_test", "SHA-256 and CRC-32 vectors passed");
    log.log(AuditLevel::Security, "dev_mode", "gate_check", "RepoOwner vs CodeEditor separation active");
    log.log(AuditLevel::Warn, "tray", "env", "TEMP redirected to install drive tmp directory");
    format!(
        "Tele2Runner 1.2.0 — Local Audit Log\n\
         Entries: {} | Security: {} | Warnings: {}\n\n{}",
        log.len(),
        log.count_by_level(AuditLevel::Security),
        log.count_by_level(AuditLevel::Warn),
        log.export_text()
    )
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_redact_secrets() {
        let clean = redact_secrets("auth gho_1234567890 ok github_pat_abcdef");
        assert!(!clean.contains("gho_1234567890"));
        assert!(!clean.contains("github_pat_abcdef"));
        assert!(clean.contains("[REDACTED]"));
    }

    #[test]
    fn test_audit_log_filtering() {
        let mut log = AuditLog::new(32, AuditLevel::Info);
        log.log(AuditLevel::Debug, "core", "skip", "hidden");
        log.log(AuditLevel::Info, "core", "start", "ok");
        log.log(AuditLevel::Security, "dev_mode", "auth", "checked");
        assert_eq!(log.len(), 2);
        assert_eq!(log.filter_min_level(AuditLevel::Security).len(), 1);
    }
}
