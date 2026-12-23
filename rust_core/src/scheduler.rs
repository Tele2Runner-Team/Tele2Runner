// Tele2Runner 1.2.0-closed-beta.1 — Pure-Rust Interval Task Scheduler
// Manages recurring local maintenance tasks with zero external crates.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

/// Maintenance tasks that can be scheduled inside Tele2Runner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TaskKind {
    CacheClean,
    DeepClean,
    BinCleanup,
    Diagnostics,
    UpdateCheck,
    VerifyIntegrity,
    CompactLogs,
    BackupConfig,
}

impl TaskKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskKind::CacheClean => "cache_clean",
            TaskKind::DeepClean => "deep_clean",
            TaskKind::BinCleanup => "bin_cleanup",
            TaskKind::Diagnostics => "diagnostics",
            TaskKind::UpdateCheck => "update_check",
            TaskKind::VerifyIntegrity => "verify_integrity",
            TaskKind::CompactLogs => "compact_logs",
            TaskKind::BackupConfig => "backup_config",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim() {
            "cache_clean" => Some(TaskKind::CacheClean),
            "deep_clean" => Some(TaskKind::DeepClean),
            "bin_cleanup" => Some(TaskKind::BinCleanup),
            "diagnostics" => Some(TaskKind::Diagnostics),
            "update_check" => Some(TaskKind::UpdateCheck),
            "verify_integrity" => Some(TaskKind::VerifyIntegrity),
            "compact_logs" => Some(TaskKind::CompactLogs),
            "backup_config" => Some(TaskKind::BackupConfig),
            _ => None,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            TaskKind::CacheClean => "Clean stale cache",
            TaskKind::DeepClean => "Deep cache cleanup",
            TaskKind::BinCleanup => "Remove .t2bin junk",
            TaskKind::Diagnostics => "Run health diagnostics",
            TaskKind::UpdateCheck => "Check for updates",
            TaskKind::VerifyIntegrity => "Verify SHA-256 manifest",
            TaskKind::CompactLogs => "Compact log files",
            TaskKind::BackupConfig => "Backup config.json",
        }
    }

    pub fn cli_flag(&self) -> &'static str {
        match self {
            TaskKind::CacheClean => "--clean-cache",
            TaskKind::DeepClean => "--deep-clean",
            TaskKind::BinCleanup => "--clean-bins",
            TaskKind::Diagnostics => "--diag",
            TaskKind::UpdateCheck => "--check-updates",
            TaskKind::VerifyIntegrity => "--verify",
            TaskKind::CompactLogs => "--logs",
            TaskKind::BackupConfig => "--backup-config",
        }
    }
}

impl fmt::Display for TaskKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Execution state for a scheduled task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskState {
    Idle,
    Due,
    Running,
    Disabled,
    Failed,
}

impl TaskState {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskState::Idle => "idle",
            TaskState::Due => "due",
            TaskState::Running => "running",
            TaskState::Disabled => "disabled",
            TaskState::Failed => "failed",
        }
    }
}

/// Repetition rule for a scheduled task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScheduleRule {
    EverySeconds(u64),
    EveryMinutes(u64),
    EveryHours(u64),
    Daily,
    Weekly,
}

impl ScheduleRule {
    pub fn interval_seconds(&self) -> u64 {
        match self {
            ScheduleRule::EverySeconds(s) => (*s).max(10),
            ScheduleRule::EveryMinutes(m) => (*m).max(1) * 60,
            ScheduleRule::EveryHours(h) => (*h).max(1) * 3600,
            ScheduleRule::Daily => 86_400,
            ScheduleRule::Weekly => 604_800,
        }
    }

    pub fn label(&self) -> String {
        match self {
            ScheduleRule::EverySeconds(s) => format!("every {}s", s),
            ScheduleRule::EveryMinutes(m) => format!("every {}m", m),
            ScheduleRule::EveryHours(h) => format!("every {}h", h),
            ScheduleRule::Daily => String::from("daily"),
            ScheduleRule::Weekly => String::from("weekly"),
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        let low = s.trim().to_ascii_lowercase();
        match low.as_str() {
            "daily" => Some(ScheduleRule::Daily),
            "weekly" => Some(ScheduleRule::Weekly),
            _ if low.ends_with('s') => low[..low.len() - 1].parse::<u64>().ok().map(ScheduleRule::EverySeconds),
            _ if low.ends_with('m') => low[..low.len() - 1].parse::<u64>().ok().map(ScheduleRule::EveryMinutes),
            _ if low.ends_with('h') => low[..low.len() - 1].parse::<u64>().ok().map(ScheduleRule::EveryHours),
            _ => None,
        }
    }
}

/// Historical record of a single task execution.
#[derive(Clone, Debug)]
pub struct TaskExecutionRecord {
    pub task_id: String,
    pub kind: TaskKind,
    pub started_sec: u64,
    pub duration_ms: u64,
    pub success: bool,
    pub message: String,
}

/// Definition and runtime metadata for a scheduled maintenance task.
#[derive(Clone, Debug)]
pub struct ScheduledTask {
    pub id: String,
    pub kind: TaskKind,
    pub rule: ScheduleRule,
    pub enabled: bool,
    pub last_run_sec: u64,
    pub run_count: u64,
    pub failure_count: u64,
    pub state: TaskState,
}

impl ScheduledTask {
    pub fn new(id: impl Into<String>, kind: TaskKind, rule: ScheduleRule, enabled: bool) -> Self {
        Self {
            id: id.into(),
            kind,
            rule,
            enabled,
            last_run_sec: 0,
            run_count: 0,
            failure_count: 0,
            state: if enabled { TaskState::Idle } else { TaskState::Disabled },
        }
    }

    pub fn next_due_sec(&self) -> u64 {
        if !self.enabled {
            return u64::MAX;
        }
        if self.last_run_sec == 0 {
            return 0;
        }
        self.last_run_sec.saturating_add(self.rule.interval_seconds())
    }

    pub fn is_due(&self, now_sec: u64) -> bool {
        self.enabled && self.state != TaskState::Running && now_sec >= self.next_due_sec()
    }

    pub fn seconds_until_due(&self, now_sec: u64) -> u64 {
        if !self.enabled {
            return u64::MAX;
        }
        let next = self.next_due_sec();
        next.saturating_sub(now_sec)
    }

    pub fn serialize_line(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}",
            self.id,
            self.kind.as_str(),
            self.rule.interval_seconds(),
            if self.enabled { "1" } else { "0" },
            self.last_run_sec,
            self.run_count
        )
    }

    pub fn parse_line(line: &str) -> Option<Self> {
        let parts: Vec<&str> = line.trim().split('|').collect();
        if parts.len() < 4 {
            return None;
        }
        let id = parts[0].trim();
        let kind = TaskKind::from_str(parts[1])?;
        let secs = parts[2].trim().parse::<u64>().ok()?;
        let enabled = parts[3].trim() == "1" || parts[3].trim().eq_ignore_ascii_case("true");
        let last_run_sec = parts.get(4).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
        let run_count = parts.get(5).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
        let mut t = Self::new(id, kind, ScheduleRule::EverySeconds(secs), enabled);
        t.last_run_sec = last_run_sec;
        t.run_count = run_count;
        Some(t)
    }
}

/// Manages a list of scheduled tasks and their execution history.
#[derive(Clone, Debug, Default)]
pub struct TaskScheduler {
    tasks: Vec<ScheduledTask>,
    history: Vec<TaskExecutionRecord>,
    max_history: usize,
}

impl TaskScheduler {
    pub fn new(max_history: usize) -> Self {
        Self {
            tasks: Vec::new(),
            history: Vec::new(),
            max_history: max_history.max(16),
        }
    }

    pub fn default_closed_beta() -> Self {
        let mut s = Self::new(128);
        s.add_task(ScheduledTask::new("clean_bins", TaskKind::BinCleanup, ScheduleRule::EveryHours(6), true));
        s.add_task(ScheduledTask::new("deep_clean", TaskKind::DeepClean, ScheduleRule::Daily, true));
        s.add_task(ScheduledTask::new("diag_daily", TaskKind::Diagnostics, ScheduleRule::Daily, true));
        s.add_task(ScheduledTask::new("verify_weekly", TaskKind::VerifyIntegrity, ScheduleRule::Weekly, true));
        s.add_task(ScheduledTask::new("backup_cfg", TaskKind::BackupConfig, ScheduleRule::Weekly, true));
        s.add_task(ScheduledTask::new("update_chk", TaskKind::UpdateCheck, ScheduleRule::Daily, false));
        s
    }

    pub fn add_task(&mut self, task: ScheduledTask) {
        if let Some(existing) = self.tasks.iter_mut().find(|t| t.id == task.id) {
            *existing = task;
        } else {
            self.tasks.push(task);
        }
    }

    pub fn remove_task(&mut self, id: &str) -> bool {
        let before = self.tasks.len();
        self.tasks.retain(|t| t.id != id);
        self.tasks.len() < before
    }

    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> bool {
        if let Some(t) = self.tasks.iter_mut().find(|t| t.id == id) {
            t.enabled = enabled;
            t.state = if enabled { TaskState::Idle } else { TaskState::Disabled };
            true
        } else {
            false
        }
    }

    pub fn due_tasks(&self, now_sec: u64) -> Vec<&ScheduledTask> {
        self.tasks.iter().filter(|t| t.is_due(now_sec)).collect()
    }

    pub fn mark_completed(&mut self, id: &str, now_sec: u64, duration_ms: u64, success: bool, msg: impl Into<String>) {
        if let Some(t) = self.tasks.iter_mut().find(|t| t.id == id) {
            t.last_run_sec = now_sec;
            t.run_count += 1;
            if success {
                t.state = if t.enabled { TaskState::Idle } else { TaskState::Disabled };
            } else {
                t.failure_count += 1;
                t.state = TaskState::Failed;
            }
            let rec = TaskExecutionRecord {
                task_id: t.id.clone(),
                kind: t.kind,
                started_sec: now_sec,
                duration_ms,
                success,
                message: msg.into(),
            };
            self.history.push(rec);
            if self.history.len() > self.max_history {
                let drop_n = self.history.len() - self.max_history;
                self.history.drain(0..drop_n);
            }
        }
    }

    pub fn tasks(&self) -> &[ScheduledTask] {
        &self.tasks
    }

    pub fn history(&self) -> &[TaskExecutionRecord] {
        &self.history
    }

    pub fn export_config(&self) -> String {
        let mut out = String::from("# Tele2Runner 1.2.0-closed-beta.1 Task Schedule\n");
        for t in &self.tasks {
            out.push_str(&t.serialize_line());
            out.push('\n');
        }
        out
    }

    pub fn import_config(&mut self, text: &str) -> usize {
        let mut loaded = 0usize;
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Some(task) = ScheduledTask::parse_line(trimmed) {
                self.add_task(task);
                loaded += 1;
            }
        }
        loaded
    }

    pub fn format_table(&self) -> String {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let mut out = String::from("Tele2Runner 1.2.0-closed-beta.1 — Maintenance Scheduler\n\n");
        out.push_str("ID              | ENABLED | INTERVAL   | CLI FLAG        | STATE    | DESCRIPTION\n");
        out.push_str("----------------+---------+------------+-----------------+----------+----------------------------\n");
        for t in &self.tasks {
            let state = if t.is_due(now) { "due" } else { t.state.as_str() };
            out.push_str(&format!(
                "{:<15} | {:<7} | {:<10} | {:<15} | {:<8} | {}\n",
                t.id,
                if t.enabled { "yes" } else { "no" },
                t.rule.label(),
                t.kind.cli_flag(),
                state,
                t.kind.display_name()
            ));
        }
        out.push_str(&format!("\nTotal tasks: {} | Recorded runs: {}\n", self.tasks.len(), self.history.len()));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schedule_rule_parse() {
        assert_eq!(ScheduleRule::parse("30m").unwrap().interval_seconds(), 1800);
        assert_eq!(ScheduleRule::parse("daily").unwrap().interval_seconds(), 86_400);
        assert_eq!(ScheduleRule::parse("weekly").unwrap().interval_seconds(), 604_800);
    }

    #[test]
    fn test_scheduler_due_and_roundtrip() {
        let mut sched = TaskScheduler::default_closed_beta();
        assert!(!sched.due_tasks(1000).is_empty());
        sched.mark_completed("clean_bins", 1000, 42, true, "ok");
        assert_eq!(sched.history().len(), 1);

        let exported = sched.export_config();
        let mut restored = TaskScheduler::new(32);
        let n = restored.import_config(&exported);
        assert_eq!(n, sched.tasks().len());
    }
}
